//! The settings as JSON for an assistant (`mcp::settings_json`): the parts of the settings
//! file (`settings_file`) it may read, and those it asks to change, each checked before the
//! user is asked about them all at once (`assistant_setup`).
//!
//! Only what is named here, so a new setting is not theirs until someone says so. Left out on
//! purpose, as for `mcp::setup::Knob`: what guards the user (remote pictures, where senders'
//! pictures come from, the undo delay, the attachment reminder, notifications, updates, AI,
//! where files are saved, whether Nimbra stays in the tray), and what names people, accounts,
//! servers, folders or labels, quick actions too.

use super::layout_presets::Layout;
use super::*;
use crate::mcp::settings_json::{SettingChange, SettingsAsked, SettingsNow};
use crate::shortcuts::Preset;
use nimbra_core::backup::Backup;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

const PREFERENCES: &str = "preferences";
const APP: &str = "app";
const SHORTCUTS: &str = "shortcuts";

const OFFERED: [(&str, &[&str]); 2] = [
    (
        PREFERENCES,
        &[
            "attachments_above",
            "badge_count",
            "check_every",
            "compose_in_window",
            "custom_colors",
            "dark_emails",
            "dock_badge",
            "done_after_answer",
            "language",
            "mark_read",
            "newest_first",
            "original_view",
            "quote_replies",
            "reader_text",
            "sidebar_auto_hide",
            "sidebar_hidden",
            "space_next_unread",
            "subject_own_line",
            "theme",
            "theme_colors",
        ],
    ),
    (
        APP,
        &[
            // Only a Mac shows it.
            #[cfg(target_os = "macos")]
            "app_icon",
            "conversations",
            "display",
            "list",
            "scrollbars",
            SHORTCUTS,
            "sidebar",
            "swipes",
        ],
    ),
];

/// How tall the list was dragged over the reading pane, among the list's settings: the user's
/// own, set by hand and nowhere in Settings.
const LIST_HEIGHT: &str = "list_height";

/// What Settings calls each setting, and the start of what it calls its values where they are
/// a choice. One missing here is told by its name in the file.
const TITLES: &[(&str, &str, &str)] = &[
    ("preferences.attachments_above", "settings-attachments", ""),
    ("preferences.badge_count", "settings-badge-counts", ""),
    ("preferences.check_every", "settings-check-every", ""),
    (
        "preferences.compose_in_window",
        "settings-compose-in-window",
        "",
    ),
    ("preferences.dark_emails", "settings-dark-emails", ""),
    ("preferences.dock_badge", "settings-badge", ""),
    (
        "preferences.done_after_answer",
        "settings-done-after-answer",
        "",
    ),
    ("preferences.language", "settings-language", ""),
    ("preferences.mark_read", "settings-mark-read", ""),
    ("preferences.newest_first", "settings-newest-first", ""),
    ("preferences.original_view", "settings-original", ""),
    ("preferences.quote_replies", "settings-quote", ""),
    ("preferences.reader_text", "settings-text-size", ""),
    (
        "preferences.sidebar_auto_hide",
        "app-assistant-settings-hide-sidebar",
        "",
    ),
    (
        "preferences.sidebar_hidden",
        "app-assistant-settings-hidden-mailboxes",
        "",
    ),
    (
        "preferences.space_next_unread",
        "settings-space-next-unread",
        "",
    ),
    (
        "preferences.subject_own_line",
        "settings-subject-own-line",
        "",
    ),
    ("preferences.theme", "settings-theme", "settings-theme-"),
    (
        "preferences.theme_colors",
        "settings-colors",
        "settings-colors-",
    ),
    #[cfg(target_os = "macos")]
    ("app.app_icon", "settings-app-icon", "settings-app-icon-"),
    ("app.conversations", "settings-conversations", ""),
    (
        "app.display.contrast",
        "settings-contrast",
        "settings-contrast-",
    ),
    (
        "app.display.follow_text_size",
        "settings-follow-text-size",
        "",
    ),
    ("app.display.interface_size", "settings-interface-size", ""),
    ("app.list.account_colors", "settings-account-colors", ""),
    ("app.list.below", "settings-pane-below", ""),
    ("app.list.deduplicate_mail", "settings-deduplicate-mail", ""),
    ("app.list.density", "settings-density", "settings-density-"),
    ("app.list.group_by_sender", "settings-group-by-sender", ""),
    ("app.list.hide_row_notes", "settings-row-notes", ""),
    ("app.list.keep_read", "settings-keep-read", ""),
    ("app.list.landing", "settings-landing", "settings-landing-"),
    ("app.list.no_file_pictures", "settings-file-pictures", ""),
    ("app.list.no_split", "settings-pane-no-split", ""),
    ("app.list.note_color", "settings-note-color", ""),
    (
        "app.list.separation",
        "settings-separation",
        "settings-separation-",
    ),
    ("app.list.starred_first", "settings-inbox-starred-first", ""),
    ("app.list.two_line_preview", "settings-two-line-preview", ""),
    ("app.list.unread_stand_out", "settings-unread-stand-out", ""),
    ("app.list.checkboxes", "settings-checkboxes", ""),
    ("app.list.column_titles", "settings-column-titles", ""),
    ("app.list.mark", "settings-mark", "settings-mark-"),
    ("app.list.names", "settings-mailbox-names", ""),
    ("app.list.worded_buttons", "settings-worded-buttons", ""),
    (
        "app.list.zero",
        "settings-inbox-zero",
        "settings-inbox-zero-",
    ),
    ("app.scrollbars.shown", "settings-scrollbars", ""),
    ("app.sidebar.hidden_row", "settings-sidebar-hidden-row", ""),
    (
        "app.sidebar.show_space_switcher",
        "settings-spaces-switcher",
        "",
    ),
    ("app.sidebar.titles_in_view", "settings-sidebar-titles", ""),
    ("app.swipes.left", "settings-swipe-left", "actions-swipe-"),
    (
        "app.swipes.left_full",
        "settings-swipe-left-full",
        "actions-swipe-",
    ),
    ("app.swipes.mouse", "settings-swipe-mouse", ""),
    ("app.swipes.right", "settings-swipe-right", "actions-swipe-"),
];

/// The custom colours, light and dark (`CustomPalette`), as Settings calls them.
const CUSTOM_COLORS: &str = "custom_colors";
const CUSTOM_TITLES: [(&str, &str); 10] = [
    ("background", "settings-custom-background"),
    ("text", "settings-custom-text"),
    ("sidebar", "settings-custom-sidebar"),
    ("sidebar_text", "settings-custom-sidebar-text"),
    ("sidebar_icons_plain", "settings-custom-icons"),
    ("accent", "settings-custom-accent"),
    ("gradient_end", "settings-custom-gradient-end"),
    ("alert", "settings-custom-alert"),
    ("star", "settings-custom-star"),
    ("done", "settings-custom-done"),
];

/// The mailboxes the sidebar can hide, by name (`keyboard::view_name`), as it calls them.
const MAILBOXES: [(&str, &str); 21] = [
    ("inbox", "app-view-inbox"),
    ("primary", "app-view-primary"),
    ("priority", "app-view-important"),
    ("updates", "app-view-updates"),
    ("promotions", "app-view-promotions"),
    ("social", "app-view-social"),
    ("other", "app-view-other"),
    ("starred", "app-view-starred"),
    ("important", "app-view-important"),
    ("snoozed", "app-view-snoozed"),
    ("reminders", "app-view-reminders"),
    ("scheduled", "app-view-scheduled"),
    ("screener", "app-view-screener"),
    ("files", "app-view-files"),
    ("drafts", "app-view-drafts"),
    ("sent", "app-view-sent"),
    ("done", "app-view-done"),
    ("all-mail", "app-view-all-mail"),
    ("spam", "app-view-spam"),
    ("trash", "app-view-trash"),
    (keyboard::SUBSCRIPTIONS, "subscriptions-title"),
];

fn mailbox(name: &Value) -> Option<&'static str> {
    let of = MAILBOXES.iter().find(|(mailbox, _)| name == mailbox);
    of.map(|(_, title)| *title)
}

/// Those whose switch in Settings says the opposite.
const OPPOSITE: [&str; 2] = ["app.list.hide_row_notes", "app.list.no_file_pictures"];

/// What Settings offers, so mail servers are asked no more often.
const CHECK_EVERY: [Option<u64>; 4] = [Some(10), Some(30), Some(60), Some(300)];

/// The most changes at once, and characters in a value: the user is shown all of it.
const MOST_CHANGES: usize = 40;
const MOST_CHARS: usize = 300;

/// Settings › Appearance › Presets, each as the change that puts it in place.
fn layout_presets() -> BTreeMap<String, Value> {
    Layout::PRESETS
        .into_iter()
        .map(|app| (app.name().to_string(), Layout::of(app).as_settings()))
        .collect()
}

/// The parts of the settings file `all` that assistants may read and ask to change.
fn offered(all: &Value) -> Value {
    let part = |(part, names): (&str, &[&str])| {
        let settings: Map<String, Value> = names
            .iter()
            .filter_map(|name| Some((name.to_string(), all.get(part)?.get(name)?.clone())))
            .collect();
        (part.to_string(), Value::Object(settings))
    };
    let mut offered = Value::Object(OFFERED.into_iter().map(part).collect());
    // Anything else there was written by hand: it could be a name.
    if let Some(Value::Array(hidden)) = offered[PREFERENCES].get_mut("sidebar_hidden") {
        hidden.retain(|name| mailbox(name).is_some());
    }
    if let Some(Value::Object(list)) = offered[APP].get_mut("list") {
        list.remove(LIST_HEIGHT);
    }
    // A key given to a label or an account in the palette goes by its name.
    if let Some(Value::Object(keys)) = offered[APP].get_mut(SHORTCUTS) {
        keys.retain(|id, _| !id.starts_with(crate::shortcuts::ROW));
    }
    offered
}

/// What in `change` is not for an assistant to change, or not there.
fn out_of_reach(change: &Value) -> Option<String> {
    let Some(parts) = change.as_object() else {
        return Some("give an object, like read_settings_json's".into());
    };
    for (part, settings) in parts {
        let Some((_, names)) = OFFERED.iter().find(|(offered, _)| offered == part) else {
            return Some(format!("{part} is not one of: {PREFERENCES}, {APP}"));
        };
        let Some(settings) = settings.as_object() else {
            return Some(format!("{part} is an object of settings"));
        };
        if let Some(name) = settings.keys().find(|name| !names.contains(&name.as_str())) {
            return Some(format!(
                "{part}.{name} is not a setting assistants may change (read_settings_json has them)"
            ));
        }
        if settings
            .get("list")
            .is_some_and(|list| list.get(LIST_HEIGHT).is_some())
        {
            return Some(format!(
                "{part}.list.{LIST_HEIGHT} is not a setting assistants may change"
            ));
        }
    }
    None
}

/// Puts `change` in `into`, an object setting by setting.
fn merge(into: &mut Value, change: &Value) {
    let Some(change) = change.as_object() else {
        into.clone_from(change);
        return;
    };
    if !into.is_object() {
        *into = Value::Object(Map::new());
    }
    let Some(into) = into.as_object_mut() else {
        return;
    };
    for (name, value) in change {
        merge(into.entry(name).or_insert(Value::Null), value);
    }
}

/// The shortcuts with those `asked` for in them: null has Nimbra's own keys again.
fn with_shortcuts(asked: Value) -> Result<Value, String> {
    let asked: BTreeMap<String, Option<Vec<String>>> = serde_json::from_value(asked)
        .map_err(|_| "app.shortcuts gives each action a list of keys, or null")?;
    let mut next = crate::shortcuts::current();
    for (id, keys) in &asked {
        next = crate::shortcuts::asked(&next, id, keys.as_deref(), &crate::fixed_keys())?;
    }
    let now = crate::shortcuts::current();
    for (id, keys) in &asked {
        let Some(shortcut) = crate::shortcuts::find(id) else {
            continue;
        };
        let has = crate::shortcuts::keys_in(&next, shortcut);
        let wanted = match keys {
            Some(keys) => (keys.iter().filter_map(|k| crate::shortcuts::normalize(k))).collect(),
            None => crate::shortcuts::defaults(id),
        };
        if let Some(key) = wanted.iter().find(|key| !has.contains(key)) {
            return Err(format!("{key} is asked for by {id} and by another action"));
        }
        // A quick action's, and one the user gave to a mailbox, a label or an account in the
        // palette, is theirs to give up. Which one it is isn't told.
        let had = crate::shortcuts::keys_in(&now, shortcut);
        let quick = has.iter().filter(|key| !had.contains(key)).find(|key| {
            let clashes = |k: &String| crate::shortcuts::clashes(k, key);
            let of_row = crate::shortcuts::rows(&now).any(|(_, keys)| keys.iter().any(clashes));
            let of_quick = !crate::quick_actions::with_key(key, "").is_empty();
            crate::shortcuts::in_mail(id) && (of_row || of_quick)
        });
        if let Some(key) = quick {
            return Err(format!(
                "{key} is the key of one of the user's quick actions, mailboxes or labels: \
                 give {id} another key"
            ));
        }
    }
    // However it came about, by the message editor's keys say: none of theirs is let go.
    if !crate::shortcuts::rows(&now).eq(crate::shortcuts::rows(&next)) {
        return Err(
            "a key asked for is the key of one of the user's mailboxes or labels: \
             give another key"
                .into(),
        );
    }
    Ok(serde_json::json!(next))
}

/// What differs from `before` to `after`, one setting at a time.
fn differences(before: &Value, after: &Value, at: &mut Vec<String>, into: &mut Vec<SettingChange>) {
    if before == after {
        return;
    }
    // None yet, as the custom colours at first: each part is new.
    let none = Map::new();
    let was = match before {
        Value::Null => Some(&none),
        before => before.as_object(),
    };
    let (Some(was), Some(is)) = (was, after.as_object()) else {
        into.push(SettingChange {
            at: at.clone(),
            from: before.clone(),
            to: after.clone(),
        });
        return;
    };
    let gone = was.keys().filter(|name| !is.contains_key(*name));
    for name in is.keys().chain(gone) {
        at.push(name.clone());
        let side = |of: &Map<String, Value>| of.get(name).cloned().unwrap_or_default();
        differences(&side(was), &side(is), at, into);
        at.pop();
    }
}

/// The setting at `at`: null with none.
fn found<'a>(settings: &'a Value, at: &[String]) -> &'a Value {
    at.iter()
        .try_fold(settings, |here, name| here.get(name))
        .unwrap_or(&Value::Null)
}

/// Puts `change` in `settings`.
fn put(settings: &mut Value, change: &SettingChange) {
    let Some((name, parts)) = change.at.split_last() else {
        return;
    };
    let mut within = settings;
    for part in parts {
        if within.is_null() {
            *within = Value::Object(Map::new());
        }
        let Some(here) = within.as_object_mut() else {
            return;
        };
        within = here.entry(part).or_insert(Value::Null);
    }
    if within.is_null() {
        *within = Value::Object(Map::new());
    }
    let Some(within) = within.as_object_mut() else {
        return;
    };
    if change.to.is_null() && change.shortcut().is_some() {
        within.remove(name);
    } else {
        within.insert(name.clone(), change.to.clone());
    }
}

/// Whether the user could not see all of a value they are asked about.
fn hides(value: &Value) -> bool {
    let words = value.to_string();
    words.chars().count() > MOST_CHARS || crate::mcp::text::clean(&words) != words
}

impl Nimbra {
    /// The settings as they are, and what `change` would change in them once read as the app
    /// reads them: `Err` says what can't be.
    fn settings_for_assistant(&self, change: Option<&Value>) -> Result<SettingsNow, String> {
        const BUSY: &str = "Nimbra can't read its settings right now: try again in a moment";
        let mine = self.settings_as_file().ok_or(BUSY)?;
        let settings = offered(&mine);
        let Some(change) = change else {
            return Ok(SettingsNow {
                settings,
                shortcuts: crate::shortcuts::all_keys(),
                layout_presets: layout_presets(),
                changes: Vec::new(),
            });
        };
        if let Some(why) = out_of_reach(change) {
            return Err(why);
        }
        let (mut change, mut wanted) = (change.clone(), mine.clone());
        if let Some(asked) = change
            .get_mut(APP)
            .and_then(Value::as_object_mut)
            .and_then(|app| app.remove(SHORTCUTS))
        {
            wanted[APP][SHORTCUTS] = with_shortcuts(asked)?;
        }
        merge(&mut wanted, &change);
        let mut changes = Vec::new();
        differences(&mine, &wanted, &mut Vec::new(), &mut changes);
        if changes.len() > MOST_CHANGES {
            return Err(format!("change at most {MOST_CHANGES} settings at once"));
        }
        let kept = Backup::read(wanted.to_string().as_bytes())
            .ok()
            .and_then(|backup| self.settings_file_with(&backup))
            .ok_or(BUSY)?;
        for change in &changes {
            let at = change.at.join(".");
            if hides(&change.to) || crate::mcp::text::clean(&at) != at {
                return Err(format!(
                    "{at} is too long to show the user, or has hidden characters"
                ));
            }
            if let Some(why) = self.no_such_value(change) {
                return Err(format!("{at} {why}"));
            }
            if found(&kept, &change.at) != &change.to {
                return Err(format!(
                    "{at} can't be {}: it is {} now",
                    change.to, change.from
                ));
            }
        }
        Ok(SettingsNow {
            settings,
            shortcuts: crate::shortcuts::all_keys(),
            layout_presets: layout_presets(),
            changes,
        })
    }

    /// Why the app would not do as `change` says, for what it would keep all the same.
    fn no_such_value(&self, change: &SettingChange) -> Option<String> {
        let (at, to) = (change.at.join("."), &change.to);
        let said = to.as_str().unwrap_or_default();
        if to.is_null() {
            let may = at == "preferences.language" || change.at[1] == SHORTCUTS;
            return (!may).then(|| "can't be null".into());
        }
        if change.at[1] == CUSTOM_COLORS {
            // Empty: the preset's.
            let color = said.is_empty() || crate::theme::hex_color(said).is_some();
            return (!color).then(|| "is a color like #6e5cf6".into());
        }
        match at.as_str() {
            "preferences.check_every" if !CHECK_EVERY.contains(&to.as_u64()) => {
                Some("is 10, 30, 60 or 300 seconds".into())
            }
            "preferences.language" if crate::i18n::Language::from_id(said).is_none() => {
                let ids = crate::i18n::Language::ALL.map(|language| language.id());
                Some(format!("is null or one of: {}", ids.join(", ")))
            }
            "preferences.sidebar_hidden" => {
                let names = to.as_array().map(Vec::as_slice).unwrap_or_default();
                if !to.is_array() || names.iter().any(|name| mailbox(name).is_none()) {
                    let all = MAILBOXES.map(|(name, _)| name);
                    return Some(format!("is a list of any of: {}", all.join(", ")));
                }
                let stays = !self.sidebar_now().can_hide(View::Inbox)
                    && names.iter().any(|name| name == "inbox");
                stays.then(|| "can't have inbox: it is the only way to it".into())
            }
            "app.app_icon" if crate::app_icon::find(said).is_none() => {
                Some("is not an icon Nimbra has".into())
            }
            "app.display.interface_size" => {
                let steps = crate::ui::ZOOM_STEPS;
                let one = steps
                    .iter()
                    .any(|step| to.as_u64() == Some(u64::from(*step)));
                (!one).then(|| format!("is one of: {steps:?}"))
            }
            "app.list.note_color" if to.as_u64().is_none_or(|color| color > 0xff_ff_ff) => {
                Some("is a color as a number, 0xrrggbb".into())
            }
            _ => None,
        }
    }

    /// Tells an assistant the settings, or what a change of them comes to: nothing is changed
    /// before the user is asked (`Setup::Settings`).
    pub(super) fn tell_settings_to_assistant(&self, asked: SettingsAsked) {
        let told = self.settings_for_assistant(asked.change.as_ref());
        let _ = asked.answer.send(told);
    }

    /// The user's yes: in effect as an edited settings file is, and in that file if there is
    /// one. Whether it was done.
    pub(super) fn change_settings_for_assistant(
        &mut self,
        changes: &[SettingChange],
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mine) = self.settings_as_file() else {
            return false;
        };
        let mut wanted = mine.clone();
        for change in changes {
            put(&mut wanted, change);
        }
        settings_file::keep_changes(&mut wanted, &mine);
        let Ok(backup) = Backup::read(wanted.to_string().as_bytes()) else {
            return false;
        };
        self.import_backup(&backup, cx);
        self.write_settings_file(false, cx);
        true
    }
}

impl SettingChange {
    /// The action it is the shortcut of.
    fn shortcut(&self) -> Option<&'static crate::shortcuts::Shortcut> {
        match &self.at[..] {
            [_, part, id] if part == SHORTCUTS => crate::shortcuts::find(id),
            _ => None,
        }
    }

    /// The setting as the user is told of it: a shortcut by what it does, another as Settings
    /// calls it.
    pub(super) fn name(&self) -> SharedString {
        if let Some(shortcut) = self.shortcut() {
            return t!("app-assistant-settings-shortcut", action = shortcut.name());
        }
        if let [_, part, side, color] = &self.at[..]
            && part == CUSTOM_COLORS
            && let Some((_, title)) = CUSTOM_TITLES.iter().find(|(name, _)| name == color)
        {
            let side = match side.as_str() {
                "dark" => t!("settings-theme-dark"),
                _ => t!("settings-theme-light"),
            };
            let (custom, title) = (
                t!("settings-colors-custom"),
                crate::i18n::lookup(title, None),
            );
            return format!("{custom} › {side} › {title}").into();
        }
        match self.titles() {
            // Choices of one row in Settings, each a switch in the file.
            Some((_, title @ ("settings-pane-below" | "settings-pane-no-split"), _)) => format!(
                "{} › {}",
                t!("settings-reading-pane"),
                crate::i18n::lookup(title, None)
            )
            .into(),
            Some((_, title, _)) => crate::i18n::lookup(title, None),
            None => self.at[1..].join(" › ").replace('_', " ").into(),
        }
    }

    fn titles(&self) -> Option<&'static (&'static str, &'static str, &'static str)> {
        let at = self.at.join(".");
        TITLES.iter().find(|(path, ..)| *path == at)
    }

    /// One of its values, as Settings says it.
    fn value(&self, value: &Value) -> String {
        if let Some(shortcut) = self.shortcut() {
            let own = serde_json::from_value(value.clone()).unwrap_or_default();
            return or_none(crate::shortcuts::shown_keys(shortcut, own));
        }
        let Some((path, _, choices)) = self.titles() else {
            let icons = self.at.last().is_some_and(|at| at == "sidebar_icons_plain");
            return match value {
                Value::Bool(true) if icons => t!("settings-custom-icons-plain").to_string(),
                Value::Bool(false) if icons => t!("settings-custom-icons-color").to_string(),
                _ => value_words(value),
            };
        };
        let said = match (*path, value) {
            ("preferences.attachments_above", Value::Bool(true)) => {
                t!("settings-attachments-above")
            }
            ("preferences.attachments_above", Value::Bool(false)) => {
                t!("settings-attachments-below")
            }
            ("preferences.badge_count", Value::String(which)) => match which.as_str() {
                "inbox" => t!("settings-notify-inbox"),
                _ => t!("settings-notify-all-folders"),
            },
            ("preferences.check_every", every) => match every.as_u64().unwrap_or_default() {
                seconds @ 0..60 => t!("settings-seconds", n = seconds),
                seconds => t!("settings-minutes", n = seconds / 60),
            },
            ("preferences.language", Value::Null) => t!("settings-language-system"),
            ("preferences.language", Value::String(id)) => {
                match crate::i18n::Language::from_id(id) {
                    Some(language) => language.label().into(),
                    None => return value_words(value),
                }
            }
            ("preferences.sidebar_hidden", Value::Array(names)) => {
                let title = |name: &Value| match mailbox(name) {
                    Some(title) => crate::i18n::lookup(title, None).to_string(),
                    None => value_words(name),
                };
                let titles: Vec<String> = names.iter().map(title).collect();
                return or_none(titles.join(", "));
            }
            ("app.display.interface_size", Value::Number(percent)) => {
                return format!("{percent}%");
            }
            ("app.list.names", Value::String(app)) => match app.as_str() {
                "applemail" => return Preset::AppleMail.name().into(),
                "outlook" => return Preset::Outlook.name().into(),
                _ => return Preset::Nimbra.name().into(),
            },
            ("app.list.note_color", color) => {
                let color = color.as_u64().unwrap_or(crate::notes::YELLOW.into());
                return format!("#{color:06x}");
            }
            ("preferences.mark_read", Value::String(when)) => match when.as_str() {
                "open" => t!("settings-mark-read-opened"),
                "delay" => t!("settings-mark-read-after", n = 2),
                _ => t!("settings-mark-read-manually"),
            },
            ("preferences.reader_text", size) => serde_json::from_value(size.clone())
                .map(text_size::size_name)
                .unwrap_or_default(),
            (path, Value::Bool(on)) if OPPOSITE.contains(&path) => {
                return value_words(&Value::Bool(!on));
            }
            (_, Value::String(choice)) if !choices.is_empty() => {
                crate::i18n::lookup(&format!("{choices}{choice}"), None)
            }
            _ => return value_words(value),
        };
        said.to_string()
    }

    /// Its value now, then the one it would have.
    pub(super) fn values(&self) -> SharedString {
        t!(
            "app-assistant-settings-change",
            from = self.value(&self.from),
            to = self.value(&self.to)
        )
    }
}

fn or_none(words: String) -> String {
    if words.is_empty() {
        t!("app-assistant-settings-none").to_string()
    } else {
        words
    }
}

fn value_words(value: &Value) -> String {
    match value {
        Value::Null => or_none(String::new()),
        Value::Bool(true) => t!("app-assistant-setting-on").to_string(),
        Value::Bool(false) => t!("app-assistant-setting-off").to_string(),
        Value::String(words) => or_none(words.replace('_', " ")),
        Value::Array(list) => {
            let words: Vec<String> = list.iter().map(value_words).collect();
            or_none(words.join(", "))
        }
        other => other.to_string(),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::app_tests::{OneApp, launched_with};
    use super::*;
    use crate::list_look::Density;
    use nimbra_core::settings::ThemeChoice;
    use serde_json::json;

    /// `client` allowed what `level` allows, for one test at a time (the MCP tests share it).
    /// Taken before the app is launched. Nothing is allowed once dropped.
    pub(in crate::app) struct Allowed(#[allow(dead_code)] tokio::sync::MutexGuard<'static, ()>);

    impl Allowed {
        pub(in crate::app) fn to(client: &str, level: crate::mcp::access::Level) -> Allowed {
            let serial = futures::executor::block_on(crate::mcp::tests_serial());
            let mut access = crate::mcp::access::Access::default();
            access.levels.insert("one".into(), level);
            access.clients.push(crate::mcp::access::Client {
                name: client.into(),
                allowed: true,
                answered_ms: 1,
                seen_ms: 0,
            });
            crate::mcp::access::set_loaded(access);
            Allowed(serial)
        }
    }

    impl Drop for Allowed {
        fn drop(&mut self) {
            crate::mcp::access::set_loaded(Default::default());
        }
    }

    fn launched(
        app: &mut gpui::TestAppContext,
    ) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
        (one, nimbra, cx)
    }

    #[test]
    fn it_is_told_what_it_may_change_and_no_more() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let told = nimbra
            .read_with(cx, |n, _| n.settings_for_assistant(None))
            .unwrap();
        for (part, names) in OFFERED {
            for name in names {
                assert!(told.settings[part].get(name).is_some(), "{part}.{name}");
            }
        }
        for guard in [
            "load_images",
            "images_from",
            "undo_send",
            "attachment_reminder",
            "notifications",
            "auto_update",
        ] {
            assert!(told.settings[PREFERENCES].get(guard).is_none(), "{guard}");
        }
        for own in ["ai", "saving", "tray", "quick_actions", "smart_mailboxes"] {
            assert!(told.settings[APP].get(own).is_none(), "{own}");
        }
        // Nor the height the list was dragged to.
        assert!(told.settings[APP]["list"].get(LIST_HEIGHT).is_none());
        let height = json!({"app": {"list": {LIST_HEIGHT: 300}}});
        let refused = nimbra.read_with(cx, |n, _| n.settings_for_assistant(Some(&height)).err());
        assert!(refused.unwrap().contains(LIST_HEIGHT));
    }

    #[test]
    fn what_it_changes_is_in_effect_and_the_rest_stays() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| {
            n.set_theme(ThemeChoice::Light, cx);
            let (undo, notes) = (n.settings.undo_send, n.look.hide_row_notes);
            let change = json!({
                "preferences": {"theme": "dark", "newest_first": n.settings.newest_first},
                "app": {"list": {"density": "compact"}, "shortcuts": {"mark-done": ["shift-o", "y"]}},
            });
            let told = n.settings_for_assistant(Some(&change)).unwrap();
            let at: Vec<String> = told.changes.iter().map(|c| c.at.join(".")).collect();
            let expected = [
                "preferences.theme",
                "app.list.density",
                "app.shortcuts.mark-done",
            ];
            assert_eq!(at, expected, "what is so already is no change");
            assert_eq!(n.settings.theme, ThemeChoice::Light, "only told so far");
            assert_eq!(told.changes[1].name(), "Density");
            assert_eq!(told.changes[1].values(), "Default → Compact");
            assert!(told.changes[2].name().starts_with("Shortcut: "));
            // ⇧O on a Mac, Shift+O elsewhere.
            assert!(told.changes[2].values().ends_with("O Y"));
            // On a drive that is not plugged in: not theirs, so left alone.
            let folder = Some(std::path::PathBuf::from("/nowhere/nimbra-assistant-test"));
            n.save_to.folder = folder.clone();
            assert!(n.change_settings_for_assistant(&told.changes, cx));
            assert_eq!(n.save_to.folder, folder);
            assert_eq!(n.settings.theme, ThemeChoice::Dark);
            assert_eq!(n.look.density, Density::Compact);
            assert_eq!(crate::shortcuts::current()["mark-done"], ["shift-o", "y"]);
            assert_eq!(n.settings.undo_send, undo);
            assert_eq!(n.look.hide_row_notes, notes);
            assert_eq!(n.settings.accounts.len(), 1);
            // And a shortcut goes back to Nimbra's own.
            let back = json!({"app": {"shortcuts": {"mark-done": null}}});
            let told = n.settings_for_assistant(Some(&back)).unwrap();
            assert!(n.change_settings_for_assistant(&told.changes, cx));
            assert!(!crate::shortcuts::current().contains_key("mark-done"));
        });
    }

    #[test]
    fn a_setting_is_told_as_settings_says_it() {
        use crate::i18n::{Language, lookup_in};
        let told = |at: &str, from: Value, to: Value| {
            let at = at.split('.').map(str::to_string).collect();
            let change = SettingChange { at, from, to };
            format!("{}: {}", change.name(), change.values())
        };
        let mark = told("preferences.mark_read", json!("open"), json!("never"));
        assert_eq!(mark, "Mark as read: When opened → Manually");
        let notes = told("app.list.hide_row_notes", json!(false), json!(true));
        assert_eq!(notes, "Show notes in list view: On → Off");
        let pane = told("app.list.no_split", json!(false), json!(true));
        assert_eq!(pane, "Reading Pane › No split: Off → On");
        let badge = told(
            "preferences.badge_count",
            json!("inbox"),
            json!("allfolders"),
        );
        assert_eq!(badge, "Badge counts: Inbox → All folders");
        let check = told("preferences.check_every", json!(30), json!(300));
        assert_eq!(check, "Check for new mail: 30 s → 5 min");
        let icons = "preferences.custom_colors.dark.sidebar_icons_plain";
        let icons = told(icons, Value::Null, json!(true));
        assert_eq!(icons, "Custom › Dark › Sidebar icons: None → One color");
        let hidden = told(
            "preferences.sidebar_hidden",
            json!([]),
            json!(["spam", "all-mail"]),
        );
        assert_eq!(hidden, "Hidden mailboxes: None → Spam, All Mail");
        let language = told("preferences.language", json!("en-US"), json!("de"));
        assert!(language.ends_with("English → Deutsch"), "{language}");
        let note = told("app.list.note_color", Value::Null, json!(0x6e5cf6));
        assert!(note.ends_with(" → #6e5cf6"), "{note}");
        let size = told("app.display.interface_size", json!(100), json!(125));
        assert!(size.ends_with(": 100% → 125%"), "{size}");
        let below = told("app.list.below", json!(false), json!(true));
        assert_eq!(below, "Reading Pane › Below list: Off → On");
        // Each is a setting it may change, with words for its values now.
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let now = nimbra
            .read_with(cx, |n, _| n.settings_for_assistant(None))
            .unwrap();
        for (path, title, choices) in TITLES {
            assert!(lookup_in(Language::English, title).is_some(), "{title}");
            let at: Vec<String> = path.split('.').map(str::to_string).collect();
            let value = found(&now.settings, &at);
            if !choices.is_empty() {
                let said = format!("{choices}{}", value.as_str().unwrap());
                assert!(lookup_in(Language::English, &said).is_some(), "{said}");
            } else if !["preferences.language", "app.list.note_color"].contains(path) {
                assert!(!value.is_null(), "{path}");
            }
        }
        // And none is told by its name in the file.
        fn leaves(value: &Value, at: &str, into: &mut Vec<String>) {
            match value.as_object() {
                Some(parts) => parts
                    .iter()
                    .for_each(|(name, value)| leaves(value, &format!("{at}.{name}"), into)),
                None => into.push(at.trim_start_matches('.').to_string()),
            }
        }
        let mut all = Vec::new();
        leaves(&now.settings, "", &mut all);
        for path in all {
            let titled = TITLES.iter().any(|(titled, ..)| *titled == path)
                || path.starts_with("app.shortcuts")
                || path.starts_with("preferences.custom_colors");
            assert!(titled, "{path} has no title");
        }
        let custom = serde_json::to_value(crate::settings::CustomPalette::default()).unwrap();
        for name in custom.as_object().unwrap().keys() {
            let title = CUSTOM_TITLES.iter().find(|(color, _)| color == name);
            assert!(lookup_in(Language::English, title.unwrap().1).is_some());
        }
        for (_, title) in MAILBOXES {
            assert!(lookup_in(Language::English, title).is_some(), "{title}");
        }
    }

    #[test]
    fn a_layout_preset_is_one_change_it_can_ask_for() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        for preset in Layout::PRESETS.into_iter().rev() {
            nimbra.update(cx, |n, cx| {
                let now = n.settings_for_assistant(None).unwrap();
                let change = &now.layout_presets[preset.name()];
                let told = n.settings_for_assistant(Some(change)).unwrap();
                let names = told
                    .changes
                    .iter()
                    .find(|c| c.at.ends_with(&["names".into()]));
                if preset == Preset::Outlook {
                    assert_eq!(names.unwrap().values(), "Nimbra → Outlook");
                }
                assert!(n.change_settings_for_assistant(&told.changes, cx));
                assert_eq!(Layout::now(n).nearest(), (preset, 0));
            });
            cx.run_until_parked();
        }
    }

    #[test]
    fn a_key_taken_from_another_action_is_shown_too() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.read_with(cx, |n, _| {
            let change = json!({"app": {"shortcuts": {"mark-done": ["r"]}}});
            let told = n.settings_for_assistant(Some(&change)).unwrap();
            let names: Vec<_> = told.changes.iter().map(|c| c.at[2].as_str()).collect();
            assert_eq!(names, ["mark-done", "reply"]);
            assert!(told.changes[1].values().starts_with('R'));
        });
    }

    #[test]
    fn a_labels_key_is_refused_and_the_label_not_told() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let id = format!("{}label:zoe", crate::shortcuts::ROW);
        crate::shortcuts::set_current([(id, vec!["ctrl-alt-9".to_string()])].into());
        let ask = |id: &str| json!({"app": {"shortcuts": {id: ["ctrl-alt-9"]}}});
        let (asked, read) = nimbra.read_with(cx, |n, _| {
            let read = n.settings_for_assistant(None).unwrap();
            // One of the mail list's, and one of the message editor's.
            let asked = ["mark-done", "send"].map(|id| n.settings_for_assistant(Some(&ask(id))));
            (asked, read)
        });
        crate::shortcuts::set_current(Default::default());
        for asked in asked {
            let why = asked.err().unwrap();
            assert!(why.contains("labels") && !why.contains("zoe"), "{why}");
        }
        assert!(!read.shortcuts.keys().any(|id| id.contains("zoe")));
        assert!(!read.settings.to_string().contains("zoe"));
    }

    #[test]
    fn a_quick_actions_key_is_refused_and_the_action_not_told() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let action = json!({"id": "q1", "name": "File Zoe", "key": "ctrl-alt-9", "star": true});
        crate::quick_actions::set_current(vec![serde_json::from_value(action).unwrap()]);
        let change = json!({"app": {"shortcuts": {"mark-done": ["ctrl-alt-9"]}}});
        let (asked, read) = nimbra.read_with(cx, |n, _| {
            (
                n.settings_for_assistant(Some(&change)),
                n.settings_for_assistant(None),
            )
        });
        // The run's, not this test's own: none for the next one.
        crate::quick_actions::set_current(Vec::new());
        let why = asked.err().unwrap();
        assert!(
            why.contains("quick action") && !why.contains("Zoe"),
            "{why}"
        );
        let read = read.unwrap();
        assert!(!read.settings.to_string().contains("Zoe"));
        assert!(!read.shortcuts.contains_key("q1"));
    }

    #[test]
    fn custom_colors_are_told_one_by_one_and_kept() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| {
            n.settings.custom_colors = None;
            let change = json!({"preferences": {"custom_colors": {"dark": {"accent": "#6e5cf6"}}}});
            let told = n.settings_for_assistant(Some(&change)).unwrap();
            assert_eq!(told.changes.len(), 1);
            assert_eq!(told.changes[0].name(), "Custom › Dark › Accent");
            assert_eq!(told.changes[0].values(), "None → #6e5cf6");
            assert!(n.change_settings_for_assistant(&told.changes, cx));
            let kept = n.settings.custom_colors.clone().unwrap();
            assert_eq!(kept.dark.accent, "#6e5cf6");
            assert_eq!(kept.light, Default::default());
            n.replace_colors(Default::default(), None, cx);
        });
    }

    #[test]
    fn the_sidebar_is_hidden_at_once() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| {
            for hide in [!n.settings.sidebar_auto_hide, n.settings.sidebar_auto_hide] {
                let change = json!({"preferences": {"sidebar_auto_hide": hide}});
                let told = n.settings_for_assistant(Some(&change)).unwrap();
                assert!(n.change_settings_for_assistant(&told.changes, cx));
                assert_eq!(n.sidebar_open, !hide);
            }
        });
    }

    #[test]
    fn what_it_may_not_or_cannot_change_is_refused_before_the_user_is_asked() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let refused = |change: Value, cx: &mut gpui::VisualTestContext| {
            nimbra
                .read_with(cx, |n, _| n.settings_for_assistant(Some(&change)))
                .err()
                .unwrap_or_else(|| panic!("{change} was taken"))
        };
        for (change, named) in [
            (json!([]), "object"),
            (json!({"accounts": []}), "accounts"),
            (
                json!({"preferences": {"load_images": true}}),
                "preferences.load_images",
            ),
            (
                json!({"preferences": {"undo_send": 0}}),
                "preferences.undo_send",
            ),
            (json!({"app": {"ai": {}}}), "app.ai"),
            (json!({"app": {"tray": {}}}), "app.tray"),
            (json!({"app": {"quick_actions": []}}), "app.quick_actions"),
            (json!({"app": {"list": null}}), "app.list can't be null"),
            (
                json!({"app": {"scrollbars": {"shown": null}}}),
                "app.scrollbars.shown can't be null",
            ),
            (
                json!({"app": {"display": {"interface_size": 101}}}),
                "app.display.interface_size",
            ),
            (
                json!({"app": {"list": {"note_color": 0x1_00_00_00}}}),
                "app.list.note_color",
            ),
            (
                json!({"preferences": {"language": "tlh"}}),
                "preferences.language",
            ),
            (
                json!({"preferences": {"custom_colors": {"dark": {"accent": "blue"}}}}),
                "a color like",
            ),
            (
                json!({"preferences": {"sidebar_hidden": ["Zoe"]}}),
                "a list of any of",
            ),
            // One account: the way to its inbox stays.
            (
                json!({"preferences": {"sidebar_hidden": ["inbox"]}}),
                "can't have inbox",
            ),
            (
                json!({"app": {"shortcuts": {"mark-done": ["y"], "reply": ["y"]}}}),
                "another action",
            ),
            (json!({"preferences": {"theme": "pink"}}), "pink"),
            (json!({"preferences": {"theme": null}}), "null"),
            (
                json!({"preferences": {"check_every": 1}}),
                "preferences.check_every",
            ),
            (
                json!({"app": {"list": {"density": "tiny"}}}),
                "app.list.density",
            ),
            (json!({"app": {"list": {"nothing": 1}}}), "app.list.nothing"),
            (
                json!({"app": {"shortcuts": {"nothing": ["y"]}}}),
                "no action nothing",
            ),
            // Always for quitting.
            (
                json!({"app": {"shortcuts": {"mark-done": ["cmd-q"]}}}),
                "-q is always",
            ),
            (json!({"app": {"shortcuts": {"mark-done": "y"}}}), "list"),
            (json!({"preferences": {"check_every": 1}}), "10, 30, 60"),
            (
                json!({"preferences": {"sidebar_hidden": ["a\u{200B}b"]}}),
                "hidden characters",
            ),
        ] {
            let why = refused(change, cx);
            assert!(why.contains(named), "{why}");
        }
    }

    #[test]
    fn it_is_asked_about_all_together_and_written_in_the_settings_file() {
        use crate::integration::Event;
        use crate::mcp::access::{self, Level};
        use crate::mcp::{Setup, SetupAsked};
        let _allowed = Allowed::to("claude", Level::Triage);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| n.set_theme(ThemeChoice::Light, cx));
        let change = json!({
            "preferences": {"theme": "dark"},
            "app": {"list": {"density": "compact"}},
        });
        let changes = nimbra
            .read_with(cx, |n, _| n.settings_for_assistant(Some(&change)))
            .unwrap()
            .changes;
        let ask = || {
            let (answer, answered) = futures::channel::oneshot::channel();
            let asked = SetupAsked {
                client: "claude".into(),
                what: Setup::Settings(changes.clone()),
                until: std::time::Instant::now() + crate::mcp::SEND_WAIT,
                answer,
            };
            (Event::McpSetup(Box::new(asked)), answered)
        };
        let (asked, mut answered) = ask();
        nimbra.update(cx, |n, cx| n.on_system_event(asked, cx));
        crate::app::a11y_tests::screen_reader_on(cx);
        crate::app::a11y_tests::redraw(cx);
        let tree = crate::app::a11y_tests::A11yTree::of(cx);
        tree.expect("AlertDialog", "Let Claude change 2 settings?");
        // Closed, which is its no too.
        nimbra.update(cx, |n, _| n.confirm = None);
        assert!(answered.try_recv().is_err());
        let as_it_was = |cx: &mut gpui::VisualTestContext| {
            nimbra.read_with(cx, |n, _| {
                assert_eq!(n.settings.theme, ThemeChoice::Light);
                assert_ne!(n.look.density, Density::Compact);
            });
        };
        as_it_was(cx);

        // Not answered in time: the question goes, and changes nothing.
        let (asked, mut answered) = ask();
        nimbra.update(cx, |n, cx| n.on_system_event(asked, cx));
        assert!(nimbra.read_with(cx, |n, _| n.confirm.is_some()));
        cx.executor().advance_clock(crate::mcp::SEND_WAIT);
        cx.run_until_parked();
        assert!(nimbra.read_with(cx, |n, _| n.confirm.is_none()));
        assert!(answered.try_recv().is_err());
        as_it_was(cx);

        // A yes once assistants may only read, or this one nothing.
        let allowed = access::loaded().unwrap();
        for forget in [false, true] {
            let (asked, mut answered) = ask();
            nimbra.update(cx, |n, cx| n.on_system_event(asked, cx));
            access::change(|access| match forget {
                true => access.clients.clear(),
                false => drop(access.levels.insert("one".into(), Level::Read)),
            })
            .unwrap();
            nimbra.update(cx, |n, cx| n.confirm_yes(cx));
            assert!(answered.try_recv().is_err());
            as_it_was(cx);
            access::set_loaded(allowed.clone());
        }

        let (asked, mut answered) = ask();
        nimbra.update(cx, |n, cx| {
            n.on_system_event(asked, cx);
            n.confirm_yes(cx);
            assert_eq!(n.settings.theme, ThemeChoice::Dark);
            assert_eq!(n.look.density, Density::Compact);
        });
        assert_eq!(answered.try_recv(), Ok(Some(true)));
    }
}

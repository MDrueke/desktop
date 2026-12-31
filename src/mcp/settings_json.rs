//! Nimbra's settings as JSON, for an assistant that changes several at once: those of the
//! settings file it may touch (`assistant_settings`). Read freely; the user is shown every
//! change of a call together, and only their yes makes them.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::{Json, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

use super::tools::{Tools, within_limit};
use super::{Setup, oneshot};

/// Asks the app for its settings, which it alone has all of, and with a change what it would
/// come to. Nothing is changed by it.
pub struct SettingsAsked {
    pub change: Option<Value>,
    pub answer: oneshot::Sender<Result<SettingsNow, String>>,
}

#[derive(Debug)]
pub struct SettingsNow {
    pub settings: Value,
    /// Every action that can have keys, with those it has.
    pub shortcuts: BTreeMap<String, Vec<String>>,
    /// Each layout preset, as the change that puts it in place.
    pub layout_presets: BTreeMap<String, Value>,
    /// What the change asked for would change, each checked. Empty: it is all so already.
    pub changes: Vec<SettingChange>,
}

/// One setting an assistant asks to change.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingChange {
    /// Where it is in the JSON: `["app", "list", "density"]`.
    pub at: Vec<String>,
    /// Null: none of its own.
    pub from: Value,
    pub to: Value,
}

#[derive(Serialize, JsonSchema)]
pub struct SettingsJsonOut {
    /// By part: `preferences`, and `app` for what is this app's alone.
    pub settings: Map<String, Value>,
    /// Every action that can have a keyboard shortcut, with the keys it has now. In
    /// `settings`, `app.shortcuts` has only those the user changed.
    pub shortcuts: BTreeMap<String, Vec<String>>,
    /// The layouts of Settings › Appearance › Presets, by name. Give one as
    /// change_settings_json's `settings` to lay Nimbra out like it.
    pub layout_presets: BTreeMap<String, Value>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ChangeSettingsIn {
    /// Only the settings to change, where read_settings_json has them, such as
    /// {"preferences": {"theme": "dark"}, "app": {"list": {"density": "compact"}}}. What is
    /// left out stays. A key given to an action is taken from the one that has it, but never
    /// from a quick action. A shortcut set to null has Nimbra's own keys again, and
    /// preferences.language set to null follows the system; nothing else can be null.
    pub settings: Map<String, Value>,
}

#[derive(Serialize, JsonSchema)]
pub struct ChangedOut {
    /// The settings that changed, by their place in the JSON. Empty: all were so already.
    pub changed: Vec<String>,
}

#[cfg(not(test))]
async fn ask_settings(change: Option<Value>) -> Result<SettingsNow, String> {
    use crate::integration::{self, Event};
    let (answer, answered) = oneshot::channel();
    integration::post(Event::McpSettings(Box::new(SettingsAsked {
        change,
        answer,
    })));
    match tokio::time::timeout(std::time::Duration::from_secs(10), answered).await {
        Ok(Ok(told)) => told,
        _ => Err("Nimbra is busy: try again in a moment".into()),
    }
}

/// Tests' app: its theme is light, and any change asked for is of the theme.
#[cfg(test)]
async fn ask_settings(change: Option<Value>) -> Result<SettingsNow, String> {
    let theme = change.map(|change| change["preferences"]["theme"].clone());
    let changes = theme.filter(|to| to != "light").map(|to| SettingChange {
        at: vec!["preferences".into(), "theme".into()],
        from: "light".into(),
        to,
    });
    Ok(SettingsNow {
        settings: serde_json::json!({"preferences": {"theme": "light"}, "app": {}}),
        shortcuts: BTreeMap::new(),
        layout_presets: BTreeMap::new(),
        changes: changes.into_iter().collect(),
    })
}

#[tool_router(router = settings_json_router, vis = "pub(super)")]
impl Tools {
    #[tool(
        description = "Nimbra's settings as JSON: appearance, reading, writing, the list, the sidebar, swipes and keyboard shortcuts, and the layout presets (Nimbra, Gmail, Apple Mail, Outlook). Read it before change_settings_json. What guards the user or names people, accounts or folders (remote pictures, undo send, notifications, AI, accounts, quick actions) isn't in it, and is theirs to change in Nimbra › Settings.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn read_settings_json(&self) -> Result<Json<SettingsJsonOut>, String> {
        let result = async {
            self.settings().await?;
            let now = ask_settings(None).await?;
            let settings = match now.settings {
                Value::Object(settings) => settings,
                _ => Map::new(),
            };
            Ok(Json(SettingsJsonOut {
                settings,
                shortcuts: now.shortcuts,
                layout_presets: now.layout_presets,
            }))
        }
        .await;
        self.logged("read_settings_json", "", String::new(), result)
    }

    #[tool(
        description = "Changes any of the settings read_settings_json gives, several at once: give only those that change, in the same shape. Nimbra shows the user every change, and only their yes makes them, all together (waits up to 5 minutes).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn change_settings_json(
        &self,
        Parameters(input): Parameters<ChangeSettingsIn>,
    ) -> Result<Json<ChangedOut>, String> {
        let mut detail = String::new();
        let result = async {
            within_limit("Nimbra", "settings", 10)?;
            self.settings().await?;
            let changes = ask_settings(Some(Value::Object(input.settings)))
                .await?
                .changes;
            let changed: Vec<String> = changes.iter().map(|c| c.at.join(".")).collect();
            detail = changed.join(", ");
            if !changes.is_empty() {
                // The app makes the changes itself, on the yes.
                self.ask_to(Setup::Settings(changes)).await?;
            }
            Ok(Json(ChangedOut { changed }))
        }
        .await;
        self.log_asked("change_settings_json", "", detail, &result);
        result
    }
}

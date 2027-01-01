//! Setting Nimbra up for the user: smart mailboxes, and the settings of how mail looks and
//! reads. All are read freely, and the user is asked about each change (`SetupAsked`), as
//! for a filter: an email can talk an assistant into one.
//!
//! The settings are those named in `Knob` and no other. Left out on purpose: accounts,
//! sign-ins and signatures, what assistants may do, and what guards the user (remote
//! pictures, the undo delay, the attachment reminder, notifications, updates).

use nimbra_core::settings::{MarkRead, Settings, TextSize, ThemeChoice};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{Json, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::Level;
use super::filters::DeletedOut;
use super::tools::{Tools, within_limit};
use super::{Setup, SetupAsked, ask_setup, text};
use crate::smart_mailboxes::{self, Condition, Field, How, SmartMailbox};

/// The most smart mailboxes there may be for an assistant to add one.
const MOST_MAILBOXES: usize = 50;
/// The most conditions in one it makes, and characters in its name or a value: all of it is
/// shown when the user is asked.
const MOST_CONDITIONS: usize = 20;
const MOST_CHARS: usize = 200;
const TOO_MUCH: &str =
    "too much to search for at once: give fewer or shorter conditions, or make two smart mailboxes";

// ----- Settings -----

/// A setting assistants may ask to change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Knob {
    /// Light, dark or as the system.
    Theme,
    /// Darken emails too while the theme is dark.
    DarkEmails,
    /// How large the text of emails is.
    TextSize,
    /// Group messages into conversations, rather than list each on its own.
    Conversations,
    /// Conversations open with the latest message at the top.
    NewestFirst,
    /// In the message list, the subject on a line of its own.
    SubjectOwnLine,
    /// When an opened email is marked read: at once, after two seconds, or by hand.
    MarkRead,
    /// Attachments above the message, rather than below it.
    AttachmentsAbove,
    /// At the end of a message, Space opens the next unread one.
    SpaceNextUnread,
    /// Replies quote the message they answer.
    QuoteReplies,
    /// Mark a conversation done (out of the inbox) once it is answered or forwarded.
    DoneAfterAnswer,
    /// New messages and replies open in a window of their own.
    ComposeInWindow,
}

/// Off first: a switch's value is its place here.
const SWITCH: &[&str] = &["off", "on"];

impl Knob {
    pub const ALL: [Knob; 12] = [
        Knob::Theme,
        Knob::DarkEmails,
        Knob::TextSize,
        Knob::Conversations,
        Knob::NewestFirst,
        Knob::SubjectOwnLine,
        Knob::MarkRead,
        Knob::AttachmentsAbove,
        Knob::SpaceNextUnread,
        Knob::QuoteReplies,
        Knob::DoneAfterAnswer,
        Knob::ComposeInWindow,
    ];

    /// The values it takes, as an assistant names them.
    pub fn values(self) -> &'static [&'static str] {
        match self {
            Knob::Theme => &["system", "light", "dark"],
            // `TextSize::ALL`'s order.
            Knob::TextSize => &[
                "small",
                "default",
                "medium",
                "large",
                "extra_large",
                "huge",
                "largest",
            ],
            Knob::MarkRead => &["when_opened", "after_two_seconds", "manually"],
            _ => SWITCH,
        }
    }

    /// Which of `values` it has now.
    pub fn now(self, settings: &Settings) -> usize {
        match self {
            Knob::Theme => match settings.theme {
                ThemeChoice::System => 0,
                ThemeChoice::Light => 1,
                ThemeChoice::Dark => 2,
            },
            Knob::TextSize => TextSize::ALL
                .iter()
                .position(|size| *size == settings.reader_text)
                .unwrap_or(1),
            Knob::MarkRead => match settings.mark_read {
                MarkRead::Open => 0,
                MarkRead::Delay => 1,
                MarkRead::Never => 2,
            },
            Knob::DarkEmails => settings.dark_emails.into(),
            Knob::Conversations => settings.conversations.into(),
            Knob::NewestFirst => settings.newest_first.into(),
            Knob::SubjectOwnLine => settings.subject_own_line.into(),
            Knob::AttachmentsAbove => settings.attachments_above.into(),
            Knob::SpaceNextUnread => settings.space_next_unread.into(),
            Knob::QuoteReplies => settings.quote_replies.into(),
            Knob::DoneAfterAnswer => settings.done_after_answer.into(),
            Knob::ComposeInWindow => settings.compose_in_window.into(),
        }
    }

    fn id(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|id| id.as_str().map(str::to_string))
            .unwrap_or_default()
    }
}

#[derive(Serialize, JsonSchema)]
pub struct SettingsOut {
    pub settings: Vec<SettingOut>,
}

#[derive(Serialize, JsonSchema)]
pub struct SettingOut {
    pub setting: Knob,
    pub value: String,
    /// The values it can have.
    pub values: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ChangeSettingIn {
    pub setting: Knob,
    /// One of the values list_settings gives for it.
    pub value: String,
}

fn setting_out(knob: Knob, value: usize) -> SettingOut {
    SettingOut {
        setting: knob,
        value: knob.values()[value].into(),
        values: knob.values().iter().map(|v| v.to_string()).collect(),
    }
}

// ----- Smart mailboxes -----

#[derive(Serialize, JsonSchema)]
pub struct SmartMailboxesOut {
    /// In the sidebar's order.
    pub smart_mailboxes: Vec<SmartOut>,
}

#[derive(Serialize, JsonSchema)]
pub struct SmartOut {
    pub id: String,
    #[serde(flatten)]
    pub mailbox: SmartIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Needed {
    /// Every condition has to match.
    All,
    /// Any one of them is enough.
    Any,
}

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct SmartIn {
    /// Its name in the sidebar.
    pub name: String,
    #[serde(rename = "match")]
    pub needed: Needed,
    pub conditions: Vec<ConditionIo>,
    /// Also list mail in Trash.
    #[serde(default)]
    pub include_trash: bool,
    /// Also list mail the user sent.
    #[serde(default)]
    pub include_sent: bool,
}

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct ConditionIo {
    pub field: Field,
    /// from, recipient, subject and attachment_name: contains (the default), contains_not,
    /// begins, ends or is. message: contains or contains_not. received: today, within or
    /// not_within (a number of days). account: is or is_not. The other fields take none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<How>,
    /// The words; the number of days (received within or not_within); the account's email
    /// address (account); or, for in_mailbox and not_in_mailbox, inbox, sent, drafts, trash,
    /// spam or the name of a label or folder. None for the other fields.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct UpdateSmartIn {
    /// Its id, from list_smart_mailboxes.
    pub id: String,
    /// All of it as it should be: what is left out here is no longer in it.
    #[serde(flatten)]
    pub mailbox: SmartIn,
}

#[derive(Deserialize, JsonSchema)]
pub struct DeleteSmartIn {
    /// Its id, from list_smart_mailboxes.
    pub id: String,
}

fn smart_out(mailbox: SmartMailbox) -> SmartOut {
    let conditions = mailbox.conditions.into_iter().map(|c| ConditionIo {
        how: (!c.field.hows().is_empty()).then_some(c.how),
        value: if c.has_value() {
            c.value
        } else {
            String::new()
        },
        field: c.field,
    });
    SmartOut {
        id: mailbox.id,
        mailbox: SmartIn {
            name: mailbox.name,
            needed: if mailbox.any {
                Needed::Any
            } else {
                Needed::All
            },
            conditions: conditions.collect(),
            include_trash: mailbox.trash,
            include_sent: mailbox.sent,
        },
    }
}

/// What `input` asks for, as it would be kept, or what is wrong with it. `accounts` are the
/// addresses assistants may know of.
fn checked(id: String, input: SmartIn, accounts: &[String]) -> Result<SmartMailbox, String> {
    // On one line, with nothing in it that the user would not see when asked.
    let tidy = |words: &str| -> Result<String, String> {
        let words = text::clean(words);
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        if words.chars().count() > MOST_CHARS {
            return Err(format!(
                "a name or value has at most {MOST_CHARS} characters"
            ));
        }
        Ok(words)
    };
    let name = tidy(&input.name)?;
    if name.is_empty() {
        return Err("give it a name".into());
    }
    if input.conditions.is_empty() || input.conditions.len() > MOST_CONDITIONS {
        return Err(format!("give 1 to {MOST_CONDITIONS} conditions"));
    }
    let mut conditions = Vec::new();
    for asked in input.conditions {
        let mut condition = Condition::blank(asked.field);
        let hows = asked.field.hows();
        if let Some(how) = asked.how.filter(|_| !hows.is_empty()) {
            if !hows.contains(&how) {
                return Err(format!(
                    "{} can't be matched that way: use one of {}",
                    word(&asked.field),
                    hows.iter().map(word).collect::<Vec<_>>().join(", ")
                ));
            }
            condition.how = how;
        }
        if condition.has_value() {
            condition.value = tidy(&asked.value)?;
        }
        // As the sheet keeps it, so it is found in its list.
        if matches!(condition.field, Field::InMailbox | Field::NotInMailbox)
            && let Some(place) = smart_mailboxes::PLACES
                .iter()
                .find(|place| place.eq_ignore_ascii_case(&condition.value))
        {
            condition.value = place.to_string();
        }
        if !condition.ready() {
            return Err(format!(
                "the condition on {} needs a value (a number of days from 1 to 3650 for received)",
                word(&asked.field)
            ));
        }
        if condition.field == Field::Account
            && !accounts
                .iter()
                .any(|a| a.eq_ignore_ascii_case(&condition.value))
        {
            return Err(format!(
                "no account {} that assistants may use (list_accounts names them)",
                condition.value
            ));
        }
        conditions.push(condition);
    }
    let mailbox = SmartMailbox {
        id,
        name,
        any: input.needed == Needed::Any,
        conditions,
        trash: input.include_trash,
        sent: input.include_sent,
    };
    if !mailbox.fits() {
        return Err(TOO_MUCH.into());
    }
    Ok(mailbox)
}

/// A field or a way to match, as an assistant names it.
fn word(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Whether `mailbox` names no account but `accounts`: one the user shares nothing of is
/// never named as being there.
fn tellable(mailbox: &SmartMailbox, accounts: &[String]) -> bool {
    mailbox
        .conditions
        .iter()
        .filter(|c| c.field == Field::Account)
        .all(|c| accounts.iter().any(|a| a.eq_ignore_ascii_case(&c.value)))
}

const NOT_READ: &str = "Nimbra hasn't read its smart mailboxes yet: try again in a moment";

#[tool_router(router = setup_router, vis = "pub(super)")]
impl Tools {
    #[tool(
        description = "Lists the user's smart mailboxes: searches kept under a name in Nimbra's sidebar, each showing the mail of every account that its conditions match, wherever it is. Nothing is moved.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_smart_mailboxes(&self) -> Result<Json<SmartMailboxesOut>, String> {
        let result = async {
            let accounts = self.addresses().await?;
            let mailboxes = smart_mailboxes::for_backup().ok_or(NOT_READ)?;
            Ok(Json(SmartMailboxesOut {
                smart_mailboxes: mailboxes
                    .into_iter()
                    .filter(|m| tellable(m, &accounts))
                    .map(smart_out)
                    .collect(),
            }))
        }
        .await;
        self.logged("list_smart_mailboxes", "", String::new(), result)
    }

    #[tool(
        description = "Makes a smart mailbox in Nimbra's sidebar: mail is only listed there, and stays where it is (create_filter files new mail instead). For mail sent to an address: field recipient, how contains. Nimbra shows it to the user, and only their yes makes it (waits up to 5 minutes).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn create_smart_mailbox(
        &self,
        Parameters(input): Parameters<SmartIn>,
    ) -> Result<Json<SmartOut>, String> {
        let detail = text::clean(&input.name);
        let result = async {
            within_limit("Nimbra", "setup", 10)?;
            let accounts = self.addresses().await?;
            let mailbox = checked(smart_mailboxes::new_id(), input, &accounts)?;
            let kept = smart_mailboxes::for_backup().ok_or(NOT_READ)?;
            if kept.len() >= MOST_MAILBOXES {
                return Err(format!("there are {} smart mailboxes already", kept.len()));
            }
            self.ask_to(Setup::AddMailbox(mailbox.clone())).await?;
            let made = mailbox.clone();
            if !smart_mailboxes::change(|list| list.push(made)) {
                return Err(NOT_READ.into());
            }
            Ok(Json(smart_out(mailbox)))
        }
        .await;
        self.log_asked("create_smart_mailbox", "", detail, &result);
        result
    }

    #[tool(
        description = "Changes a smart mailbox (id from list_smart_mailboxes): give all of it, as it should be. Nimbra shows it to the user, and only their yes changes it (waits up to 5 minutes).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn update_smart_mailbox(
        &self,
        Parameters(input): Parameters<UpdateSmartIn>,
    ) -> Result<Json<SmartOut>, String> {
        let detail = text::clean(&input.mailbox.name);
        let result = async {
            within_limit("Nimbra", "setup", 10)?;
            let accounts = self.addresses().await?;
            let was = known(&input.id, &accounts)?
                .ok_or("no such smart mailbox (list_smart_mailboxes names them)")?;
            let mailbox = checked(input.id, input.mailbox, &accounts)?;
            if mailbox == was {
                return Ok(Json(smart_out(mailbox)));
            }
            self.ask_to(Setup::ChangeMailbox {
                was: was.name.clone(),
                to: mailbox.clone(),
            })
            .await?;
            // Not one the user changed while they were asked about it.
            let mut changed = false;
            smart_mailboxes::change(|list| {
                if let Some(here) = list.iter_mut().find(|m| **m == was) {
                    *here = mailbox.clone();
                    changed = true;
                }
            });
            if !changed {
                return Err("it changed in Nimbra meanwhile: look at it again".into());
            }
            Ok(Json(smart_out(mailbox)))
        }
        .await;
        self.log_asked("update_smart_mailbox", "", detail, &result);
        result
    }

    #[tool(
        description = "Deletes a smart mailbox (id from list_smart_mailboxes). The mail it listed stays where it is. Nimbra shows it to the user, and only their yes deletes it (waits up to 5 minutes).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn delete_smart_mailbox(
        &self,
        Parameters(input): Parameters<DeleteSmartIn>,
    ) -> Result<Json<DeletedOut>, String> {
        let mut detail = input.id.clone();
        let result = async {
            within_limit("Nimbra", "setup", 10)?;
            let Some(was) = known(&input.id, &self.addresses().await?)? else {
                return Ok(Json(DeletedOut { deleted: false }));
            };
            detail = was.name.clone();
            self.ask_to(Setup::DeleteMailbox(was.clone())).await?;
            let mut deleted = false;
            smart_mailboxes::change(|list| {
                let before = list.len();
                list.retain(|m| *m != was);
                deleted = list.len() < before;
            });
            Ok(Json(DeletedOut { deleted }))
        }
        .await;
        self.log_asked("delete_smart_mailbox", "", detail, &result);
        result
    }

    #[tool(
        description = "Lists the Nimbra settings that change_setting can change (how mail looks and reads), with their value now and the values they take. The rest are the user's to change in Nimbra › Settings.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_settings(&self) -> Result<Json<SettingsOut>, String> {
        let result = async {
            let settings = self.settings().await?;
            Ok(Json(SettingsOut {
                settings: Knob::ALL
                    .into_iter()
                    .map(|knob| setting_out(knob, knob.now(&settings)))
                    .collect(),
            }))
        }
        .await;
        self.logged("list_settings", "", String::new(), result)
    }

    #[tool(
        description = "Changes one of the settings list_settings gives; change_settings_json changes several, and more of them. Nimbra shows the change to the user, and only their yes makes it (waits up to 5 minutes).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn change_setting(
        &self,
        Parameters(input): Parameters<ChangeSettingIn>,
    ) -> Result<Json<SettingOut>, String> {
        let knob = input.setting;
        let mut detail = knob.id();
        let result = async {
            within_limit("Nimbra", "setup", 10)?;
            let values = knob.values();
            let to = values
                .iter()
                .position(|v| v.eq_ignore_ascii_case(input.value.trim()))
                .ok_or_else(|| format!("{} is one of {}", knob.id(), values.join(", ")))?;
            detail = format!("{}: {}", knob.id(), values[to]);
            let from = knob.now(&*self.settings().await?);
            if from != to {
                // The app makes the change itself, on the yes.
                self.ask_to(Setup::Setting { knob, from, to }).await?;
            }
            Ok(Json(setting_out(knob, to)))
        }
        .await;
        self.log_asked("change_setting", "", detail, &result);
        result
    }
}

/// The smart mailbox `id`, if assistants may know of it.
fn known(id: &str, accounts: &[String]) -> Result<Option<SmartMailbox>, String> {
    let kept = smart_mailboxes::for_backup().ok_or(NOT_READ)?;
    Ok(kept
        .into_iter()
        .find(|m| m.id == id && tellable(m, accounts)))
}

impl Tools {
    /// The addresses of the accounts that allow reading.
    async fn addresses(&self) -> Result<Vec<String>, String> {
        Ok(self
            .readable()
            .await?
            .into_iter()
            .map(|a| a.email)
            .collect())
    }

    /// The settings now, which come with the accounts.
    pub(super) async fn settings(&self) -> Result<std::sync::Arc<Settings>, String> {
        let mut accounts = self.readable().await?;
        let account = accounts.pop();
        Ok(account
            .ok_or("no account that assistants may use")?
            .settings)
    }

    /// Shows the user `what`: only their yes is Ok. Asked again of what is allowed now, and
    /// by the app once the yes comes: these are no account's, so nothing else looks at the
    /// levels.
    pub(super) async fn ask_to(&self, what: Setup) -> Result<(), String> {
        const NOT_ALLOWED: &str = "Nimbra doesn't allow this: the user can change it in Nimbra › Settings › Assistants MCP";
        if !may_set_up(&self.client) {
            return Err(NOT_ALLOWED.into());
        }
        let (answer, answered) = futures::channel::oneshot::channel();
        let asked = SetupAsked {
            client: self.client.to_string(),
            what,
            until: std::time::Instant::now() + super::SEND_WAIT,
            answer,
        };
        let answer = ask_setup(asked, answered).await;
        answer.map_err(|why| match may_set_up(&self.client) {
            true => why,
            false => NOT_ALLOWED.into(),
        })
    }
}

/// Whether this assistant may ask to set Nimbra up now: the user allows it, and some account
/// lets assistants sort its mail.
pub(crate) fn may_set_up(client: &str) -> bool {
    let access = super::access::loaded().unwrap_or_default();
    access.allowed(client) == Some(true) && access.highest() >= Level::Triage
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(conditions: serde_json::Value) -> SmartIn {
        serde_json::from_value(serde_json::json!({
            "name": "Emailings", "match": "any", "conditions": conditions,
        }))
        .expect("what an assistant sends")
    }

    fn made(conditions: serde_json::Value) -> Result<SmartMailbox, String> {
        checked("1".into(), input(conditions), &["me@example.com".into()])
    }

    #[test]
    fn a_condition_is_kept_as_the_sheet_would() {
        let mailbox = made(serde_json::json!([
            {"field": "recipient", "value": " emailings@\u{200B}example.com "},
            {"field": "unread", "how": "is", "value": "ignored"},
            {"field": "account", "value": "Me@example.com"},
            {"field": "in_mailbox", "value": "inbox"},
        ]))
        .unwrap();
        assert!(mailbox.any && mailbox.ready());
        assert_eq!(mailbox.conditions[0].how, How::Contains);
        assert_eq!(mailbox.conditions[0].value, "emailings@example.com");
        assert_eq!(mailbox.conditions[1], Condition::blank(Field::Unread));
        assert_eq!(mailbox.conditions[3].value, "Inbox");
    }

    #[test]
    fn what_cannot_be_is_refused() {
        for conditions in [
            serde_json::json!([]),
            serde_json::json!([{"field": "recipient"}]),
            serde_json::json!([{"field": "message", "how": "begins", "value": "x"}]),
            serde_json::json!([{"field": "received", "how": "within", "value": "soon"}]),
            serde_json::json!([{"field": "subject", "value": "x".repeat(MOST_CHARS + 1)}]),
            // Nor is an account named that shares nothing.
            serde_json::json!([{"field": "account", "value": "hidden@example.com"}]),
        ] {
            assert!(made(conditions.clone()).is_err(), "{conditions}");
        }
    }

    #[test]
    fn one_too_long_to_open_is_refused() {
        let subject = |n: usize| serde_json::json!({"field": "subject", "value": "x".repeat(n)});
        assert!(made(vec![subject(20); 12].into()).is_ok());
        let error = made(vec![subject(MOST_CHARS); MOST_CONDITIONS].into()).unwrap_err();
        assert!(error.contains("too much"), "{error}");
    }

    #[test]
    fn every_setting_has_a_value_now() {
        let settings = Settings::default();
        for knob in Knob::ALL {
            assert!(knob.now(&settings) < knob.values().len(), "{knob:?}");
            assert!(!knob.id().is_empty());
        }
        assert_eq!(Knob::TextSize.values().len(), TextSize::ALL.len());
    }
}

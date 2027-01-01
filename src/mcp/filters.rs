//! The accounts' filters for assistants (`nimbra_core::filters`): list them, make one, or
//! delete one, which the user is asked about each time (`FilterAsked`): a filter goes on
//! changing mail long after, and an email can talk an assistant into one. Kept in each account's store on this computer; they act on new mail as it
//! arrives while Nimbra is open.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::{Json, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::{Level, Outcome};
use super::tools::{Tools, blocking, date, within_limit};
use super::{FilterAsked, ask_filter, text};
use nimbra_core::filters::{self, Filter};
use nimbra_core::store::Store;

#[derive(Deserialize, JsonSchema)]
pub struct FiltersIn {
    /// The account's email address.
    pub account: String,
}

#[derive(Serialize, JsonSchema)]
pub struct FiltersOut {
    /// In order: when two would move a message to different folders, the first does.
    pub filters: Vec<FilterOut>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct FilterOut {
    pub id: String,
    /// The search new mail must match (search_threads' words).
    pub query: String,
    /// Skip the inbox (archive).
    #[serde(default)]
    pub archive: bool,
    #[serde(default)]
    pub mark_read: bool,
    #[serde(default)]
    pub star: bool,
    /// Label ids (list_mailboxes) to add, where a message can have several.
    #[serde(default)]
    pub label_ids: Vec<String>,
    /// A folder id (list_mailboxes) to move to, where a message is in one folder.
    #[serde(default)]
    pub move_to_id: Option<String>,
    #[serde(default)]
    pub trash: bool,
    #[serde(default)]
    pub made: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct CreateFilterIn {
    /// The account's email address.
    pub account: String,
    /// The search new mail must match, in search_threads' words ("from:shop.example").
    pub query: String,
    #[serde(default)]
    pub archive: bool,
    #[serde(default)]
    pub mark_read: bool,
    #[serde(default)]
    pub star: bool,
    #[serde(default)]
    pub label_ids: Vec<String>,
    #[serde(default)]
    pub move_to_id: Option<String>,
    #[serde(default)]
    pub trash: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct DeleteFilterIn {
    /// The account's email address.
    pub account: String,
    /// The filter's id, from list_filters.
    pub id: String,
}

#[derive(Serialize, JsonSchema)]
pub struct DeletedOut {
    pub deleted: bool,
}

fn out(filter: Filter) -> FilterOut {
    FilterOut {
        id: filter.id,
        query: filter.query,
        archive: filter.archive,
        mark_read: filter.read,
        star: filter.star,
        label_ids: filter.labels,
        move_to_id: filter.move_to,
        trash: filter.trash,
        made: date(filter.made_ms),
    }
}

/// Whether an account can do what is asked: move mail to one folder where it is in
/// `folders`, or put labels on it anywhere else.
fn suits(folders: bool, labels: &[String], move_to: Option<&str>) -> Result<(), String> {
    if folders && !labels.is_empty() {
        return Err("this account keeps mail in folders: give move_to_id, not label_ids".into());
    }
    if !folders && move_to.is_some() {
        return Err(
            "this account has labels: give label_ids, and archive to skip the inbox".into(),
        );
    }
    Ok(())
}

#[tool_router(router = filters_router, vis = "pub(super)")]
impl Tools {
    #[tool(
        description = "Lists an account's filters: each a search that new mail must match and what Nimbra then does to it (archive, mark read, star, add labels, move to a folder, or trash). Kept on this computer.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_filters(
        &self,
        Parameters(input): Parameters<FiltersIn>,
    ) -> Result<Json<FiltersOut>, String> {
        let result = async {
            let linked = self.account(&input.account, Level::Read).await?;
            let id = linked.id.clone();
            let list = blocking(move || Ok(filters::list(&Store::open_quietly(&id)?))).await?;
            Ok(Json(FiltersOut {
                filters: list.into_iter().map(out).collect(),
            }))
        }
        .await;
        self.logged("list_filters", &input.account, String::new(), result)
    }

    #[tool(
        description = "Makes a filter, as the user would in Nimbra › Settings › Filters: new mail arriving in the inbox after now that matches the search gets what it says done to it while Nimbra is open (mail already there is left as it is). label_ids add labels (Gmail, JMAP); move_to_id moves to one folder (Microsoft and other IMAP accounts; not a tag); both are ids list_mailboxes gives. Nimbra shows the user the filter, and only their yes makes it (waits up to 5 minutes). Needs the account's triage level.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn create_filter(
        &self,
        Parameters(input): Parameters<CreateFilterIn>,
    ) -> Result<Json<FilterOut>, String> {
        let detail = input.query.clone();
        let result = async {
            let linked = self.account(&input.account, Level::Triage).await?;
            within_limit(&linked.email, "filter", 10)?;
            let (id, client) = (linked.id.clone(), linked.client.clone());
            // As the form in Settings: one folder where mail is in folders, else labels.
            let folders = matches!(linked.kind, "imap" | "microsoft")
                && !linked
                    .account
                    .servers
                    .as_ref()
                    .is_some_and(|s| s.is_gmail());
            suits(folders, &input.label_ids, input.move_to_id.as_deref())?;
            let filter = Filter {
                // Nothing in it that the user would not see when asked.
                query: text::clean(&input.query),
                archive: input.archive,
                read: input.mark_read,
                star: input.star,
                labels: input.label_ids,
                move_to: input.move_to_id,
                trash: input.trash,
                ..Filter::default()
            };
            let (filter, labels) = blocking(move || {
                let filter = filters::checked(filter)?;
                // Only a label the account has now: an old or made-up id is refused.
                let labels = client.labels()?;
                for place in filter.places() {
                    if !labels
                        .iter()
                        .any(|l| l.id == place && !(folders && l.is_tag()))
                    {
                        anyhow::bail!("no label or folder {place} (list_mailboxes names them)");
                    }
                }
                Ok((filter, labels))
            })
            .await?;
            self.ask_about(&linked.email, &filter, false, labels)
                .await?;
            let saved = blocking(move || filters::save(&Store::open_quietly(&id)?, filter)).await?;
            Ok(Json(out(saved)))
        }
        .await;
        self.log_asked("create_filter", &input.account, detail, &result);
        result
    }

    #[tool(
        description = "Deletes one of an account's filters (id from list_filters). Mail it already sorted stays where it is. Nimbra shows the user the filter, and only their yes deletes it (waits up to 5 minutes). Needs the account's triage level.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn delete_filter(
        &self,
        Parameters(input): Parameters<DeleteFilterIn>,
    ) -> Result<Json<DeletedOut>, String> {
        let mut detail = input.id.clone();
        let result = async {
            let linked = self.account(&input.account, Level::Triage).await?;
            within_limit(&linked.email, "filter", 10)?;
            let (account, id) = (linked.id.clone(), input.id.clone());
            let client = linked.client.clone();
            let found = blocking(move || {
                let list = filters::list(&Store::open_quietly(&account)?);
                let found = list.into_iter().find(|f| f.id == id);
                // Only to name its labels: without them the rest of it still shows.
                Ok(found.map(|filter| (filter, client.labels().unwrap_or_default())))
            })
            .await?;
            let Some((filter, labels)) = found else {
                return Ok(Json(DeletedOut { deleted: false }));
            };
            detail = filter.query.clone();
            self.ask_about(&linked.email, &filter, true, labels).await?;
            let account = linked.id.clone();
            let deleted = blocking(move || {
                let store = Store::open_quietly(&account)?;
                // Not one the user changed while it was asked about.
                let same = filters::list(&store).contains(&filter);
                if same {
                    filters::delete(&store, &filter.id)?;
                }
                Ok(same)
            })
            .await?;
            Ok(Json(DeletedOut { deleted }))
        }
        .await;
        self.log_asked("delete_filter", &input.account, detail, &result);
        result
    }
}

impl Tools {
    /// Shows the user `filter`, to make or `delete`: only their yes is Ok.
    async fn ask_about(
        &self,
        email: &str,
        filter: &Filter,
        delete: bool,
        labels: Vec<nimbra_core::mail::Label>,
    ) -> Result<(), String> {
        let (answer, answered) = futures::channel::oneshot::channel();
        let asked = FilterAsked {
            client: self.client.to_string(),
            email: email.to_string(),
            filter: filter.clone(),
            delete,
            labels,
            until: std::time::Instant::now() + super::SEND_WAIT,
            answer,
        };
        ask_filter(asked, answered).await
    }

    /// Logs a call the user is asked about: their no is a refusal.
    pub(super) fn log_asked<T>(
        &self,
        tool: &str,
        account: &str,
        detail: String,
        result: &Result<T, String>,
    ) {
        let outcome = match result {
            Ok(_) => Outcome::Done,
            Err(why) if why.contains("the user didn't") || why.contains("doesn't allow") => {
                Outcome::Refused
            }
            Err(_) => Outcome::Failed,
        };
        self.log(tool, account, detail, outcome);
    }
}

#[cfg(test)]
mod tests {
    use super::suits;

    #[test]
    fn folders_take_a_move_and_labels_take_labels() {
        let label = ["L".to_string()];
        assert!(suits(true, &[], Some("F")).is_ok());
        assert!(suits(true, &label, None).is_err());
        assert!(suits(false, &label, None).is_ok());
        assert!(suits(false, &[], Some("F")).is_err());
        assert!(suits(true, &[], None).is_ok() && suits(false, &[], None).is_ok());
    }
}

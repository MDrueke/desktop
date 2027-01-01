//! Changes an assistant suggests to a draft the user wrote. It never saves them: Nimbra asks
//! the user once for each draft, then opens it in the composer with the changes marked, to
//! accept or reject (`assistant_suggest.rs`). An email can talk an assistant into one, so the
//! user's yes comes first and each change is theirs to take.

use futures::channel::oneshot;
use nimbra_core::mail;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{Json, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::Level;
use super::tools::{Tools, blocking, within_limit};
use super::write::{Shown, held};
use super::{Linked, SEND_WAIT, drafts, text};
#[cfg(not(test))]
use crate::integration::{self, Event};

/// The most characters of a text suggested: past it, no one looks through the changes.
const MOST_CHARS: usize = 60_000;

/// Changes for the app to show, or first to ask about.
pub struct SuggestAsked {
    pub client: String,
    pub account: String,
    pub email: String,
    /// The draft as its server has it now.
    pub draft: mail::Draft,
    /// What it says there, without its signature and quote.
    pub written: String,
    /// The text the assistant changed: not what the draft says now, nothing is shown.
    pub was: String,
    pub body: String,
    /// When the assistant stops waiting: a yes after it does nothing.
    pub until: std::time::Instant,
    /// Dropped unanswered: the user said no.
    pub answer: oneshot::Sender<Result<Suggested, String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suggested {
    /// The user said yes to suggestions in this draft. It may have changed while they were
    /// asked: it is read again, and asked with again.
    Allowed,
    /// The changes are in the composer, marked.
    Shown,
}

/// Asks the app for what the user has typed in a draft since it was saved.
pub struct TypedAsked {
    pub client: String,
    pub account: String,
    pub draft: String,
    /// None: nothing, or not in a draft the user let this assistant suggest in.
    pub answer: oneshot::Sender<Option<String>>,
}

#[cfg(not(test))]
async fn ask(
    asked: SuggestAsked,
    answered: oneshot::Receiver<Result<Suggested, String>>,
) -> Result<Suggested, String> {
    integration::post(Event::McpSuggest(Box::new(asked)));
    answer(tokio::time::timeout(SEND_WAIT, answered).await)
}

/// Tests' app: what it answers, first to last (then nothing, a no), and the texts it was
/// asked to show.
#[cfg(test)]
pub static TEST_SUGGEST_APP: std::sync::Mutex<(Vec<Suggested>, Vec<String>)> =
    std::sync::Mutex::new((Vec::new(), Vec::new()));

#[cfg(test)]
async fn ask(
    asked: SuggestAsked,
    answered: oneshot::Receiver<Result<Suggested, String>>,
) -> Result<Suggested, String> {
    {
        let mut app = TEST_SUGGEST_APP
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        app.1.push(asked.body);
        match app.0.is_empty() {
            true => drop(asked.answer),
            false => drop(asked.answer.send(Ok(app.0.remove(0)))),
        }
    }
    answer(tokio::time::timeout(SEND_WAIT, answered).await)
}

fn answer<E>(
    answer: Result<Result<Result<Suggested, String>, oneshot::Canceled>, E>,
) -> Result<Suggested, String> {
    match answer {
        Ok(Ok(answer)) => answer,
        Ok(Err(_)) => Err("the user didn't agree (declined in Nimbra)".into()),
        Err(_) => Err("the user didn't answer in Nimbra, so nothing was changed".into()),
    }
}

/// What the user has typed since the draft was saved, if this assistant may know.
#[cfg(not(test))]
async fn typed(client: String, account: String, draft: String) -> Option<String> {
    let (answer, answered) = oneshot::channel();
    integration::post(Event::McpTyped(Box::new(TypedAsked {
        client,
        account,
        draft,
        answer,
    })));
    let wait = std::time::Duration::from_secs(10);
    tokio::time::timeout(wait, answered).await.ok()?.ok()?
}

#[cfg(test)]
async fn typed(_: String, _: String, _: String) -> Option<String> {
    None
}

#[derive(Deserialize, JsonSchema)]
pub struct UserDraftIn {
    /// The account's email address.
    pub account: String,
    /// The thread the draft is in (list_threads with mailbox drafts lists them).
    pub thread_id: String,
}

#[derive(Serialize, JsonSchema)]
pub struct UserDraftOut {
    pub account: String,
    pub draft_id: String,
    pub thread_id: String,
    pub to: String,
    pub subject: String,
    /// The text alone, without the signature and what it quotes.
    pub written: String,
    /// The draft quotes the message it answers or forwards.
    pub quotes: bool,
    pub note: &'static str,
}

#[derive(Deserialize, JsonSchema)]
pub struct SuggestIn {
    /// The account's email address.
    pub account: String,
    /// The draft, as read_user_draft gave it.
    pub draft_id: String,
    /// The text it was read with (written). Refused if the draft says something else now.
    pub if_written: String,
    /// The whole text as it would be, as plain text, without the signature and the quote.
    /// Nimbra marks what differs.
    pub body: String,
}

#[derive(Serialize, JsonSchema)]
pub struct SuggestOut {
    pub draft_id: String,
    pub state: &'static str,
    pub note: &'static str,
}

/// The draft as its server has it, when an assistant may suggest changes to it.
async fn free_draft(linked: &Linked, id: &str) -> Result<mail::Draft, String> {
    if let Some(queued) = Shown::has(&linked.id, id) {
        return Err(held(queued).into());
    }
    if linked.scheduled.iter().any(|scheduled| scheduled == id) {
        return Err("the user has scheduled this draft to be sent: they have to cancel that in Nimbra before it can be changed".into());
    }
    let client = linked.client.clone();
    let reading = id.to_string();
    let draft = blocking(move || match client.draft(&reading) {
        Ok(draft) => Ok(Some(draft)),
        Err(error) if mail::is_gone(&error) => Ok(None),
        Err(error) => Err(error),
    })
    .await?;
    draft.ok_or_else(|| {
        "this draft is no longer there under this id: it was saved again, sent or deleted. read_user_draft gives it as it is now".into()
    })
}

#[tool_router(router = suggest_router, vis = "pub(super)")]
impl Tools {
    #[tool(
        description = "A draft in a thread, also one the user wrote, to suggest changes to it (suggest_draft_changes). Its text is as last saved; once the user let this assistant suggest changes to the draft, it is what they have typed until now.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn read_user_draft(
        &self,
        Parameters(input): Parameters<UserDraftIn>,
    ) -> Result<Json<UserDraftOut>, String> {
        let detail = input.thread_id.clone();
        let result = async {
            let linked = self.account(&input.account, Level::Drafts).await?;
            within_limit(&linked.email, "read_draft", 30)?;
            let client = linked.client.clone();
            let thread = mail::thread_of_row(&input.thread_id).to_string();
            let draft = blocking(move || client.draft_for_thread(&thread)).await?;
            let saved = drafts::written(&linked.settings, &linked.account, &draft);
            let typed = typed(
                self.client.to_string(),
                linked.id.clone(),
                draft.id.clone(),
            )
            .await;
            Ok(Json(UserDraftOut {
                account: linked.email,
                draft_id: draft.id,
                thread_id: draft.thread_id,
                to: draft.to,
                subject: draft.subject,
                written: text::clean_to_edit(&typed.unwrap_or(saved)),
                quotes: draft.quoted.is_some(),
                note: "The user's own unsent text. Change it only through suggest_draft_changes, and only when they ask.",
            }))
        }
        .await;
        self.logged("read_user_draft", &input.account, detail, result)
    }

    #[tool(
        description = "Suggests changes to a draft the user wrote, when they ask for it. Nimbra asks the user first, once for each draft, then opens it with the changes marked, and they accept or reject them there. Nothing is saved or sent by this. For a draft this assistant wrote, use update_draft.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn suggest_draft_changes(
        &self,
        Parameters(input): Parameters<SuggestIn>,
    ) -> Result<Json<SuggestOut>, String> {
        let detail = input.draft_id.clone();
        let result = async {
            let body = text::clean_to_edit(&input.body);
            if body.trim().is_empty() {
                return Err("body is empty: give the whole text as it would be".to_string());
            }
            if body.chars().count() > MOST_CHARS {
                return Err(format!("body is too long: at most {MOST_CHARS} characters"));
            }
            if drafts::same_text(&input.if_written, &body) {
                return Err("body says what the draft says already".into());
            }
            let until = std::time::Instant::now() + SEND_WAIT;
            // Asked about, then shown: the second time with the draft as it is by then.
            for turn in 0..2 {
                let linked = self.account(&input.account, Level::Drafts).await?;
                if turn == 0 {
                    within_limit(&linked.email, "suggest", 10)?;
                }
                let draft = free_draft(&linked, &input.draft_id).await?;
                let written = drafts::written(&linked.settings, &linked.account, &draft);
                let (answer, answered) = oneshot::channel();
                let asked = SuggestAsked {
                    client: self.client.to_string(),
                    account: linked.id.clone(),
                    email: linked.email.clone(),
                    draft,
                    written,
                    was: input.if_written.clone(),
                    body: body.clone(),
                    until,
                    answer,
                };
                if ask(asked, answered).await? == Suggested::Shown {
                    return Ok(Json(SuggestOut {
                        draft_id: input.draft_id.clone(),
                        state: "shown",
                        note: "The changes are marked in Nimbra's composer. The user accepts or rejects them there: don't say they were made. read_user_draft gives the text as it is.",
                    }));
                }
            }
            Err("Nimbra is busy: try again in a moment".into())
        }
        .await;
        self.logged("suggest_draft_changes", &input.account, detail, result)
    }
}

//! The conversations' notes for assistants (`crate::notes`): find them, and write one.
//! They are the user's own, kept on this computer, so searching them asks no server.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::{Json, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::Level;
use super::tools::{Tools, UNTRUSTED, blocking, date, within_limit};

/// The most notes one search returns.
const MOST_FOUND: usize = 100;

#[derive(Deserialize, JsonSchema)]
pub struct NotesIn {
    /// Words to find in the notes and their conversations' subjects (all of them, any
    /// case); every note when left out.
    #[serde(default)]
    pub query: Option<String>,
    /// One account's email address; every allowed account when left out.
    #[serde(default)]
    pub account: Option<String>,
}

#[derive(Serialize, JsonSchema)]
pub struct NotesOut {
    /// Newest first.
    pub notes: Vec<NoteOut>,
    pub note: &'static str,
}

#[derive(Serialize, JsonSchema)]
pub struct NoteOut {
    pub account: String,
    pub thread_id: String,
    /// The conversation's subject when the note was written.
    pub subject: String,
    /// The user's note.
    pub text: String,
    pub updated: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct SetNoteIn {
    /// The account's email address.
    pub account: String,
    pub thread_id: String,
    /// The note (at most 2000 characters); blank removes it.
    pub text: String,
}

#[derive(Serialize, JsonSchema)]
pub struct SetNoteOut {
    /// False when the note was already so.
    pub changed: bool,
}

#[tool_router(router = notes_router, vis = "pub(super)")]
impl Tools {
    #[tool(
        description = "Finds the user's private notes on conversations (one per conversation, kept in Nimbra on this computer) by words in the note or the subject, or lists them all. Newest first; read_thread reads a note's conversation.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn search_notes(
        &self,
        Parameters(input): Parameters<NotesIn>,
    ) -> Result<Json<NotesOut>, String> {
        let query = input.query.unwrap_or_default();
        let result = async {
            let accounts = match &input.account {
                Some(email) => vec![self.account(email, Level::Read).await?],
                None => self.readable().await?,
            };
            if accounts.is_empty() {
                return Err("no account allows assistants to read it".into());
            }
            let mut notes: Vec<NoteOut> = accounts
                .iter()
                .flat_map(|linked| {
                    crate::notes::search(&linked.id, &query)
                        .into_iter()
                        .map(|(thread_id, note)| NoteOut {
                            account: linked.email.clone(),
                            thread_id,
                            subject: note.subject,
                            text: note.text,
                            updated: date(note.at_ms),
                        })
                })
                .collect();
            notes.sort_by(|a, b| b.updated.cmp(&a.updated));
            notes.truncate(MOST_FOUND);
            Ok(Json(NotesOut {
                notes,
                note: UNTRUSTED,
            }))
        }
        .await;
        let account = input.account.unwrap_or_default();
        self.logged("search_notes", &account, query, result)
    }

    #[tool(
        description = "Writes the user's private note on a conversation (one per conversation, replacing any note there), or removes it with blank text. Kept in Nimbra on this computer only: nobody else sees it.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn set_note(
        &self,
        Parameters(input): Parameters<SetNoteIn>,
    ) -> Result<Json<SetNoteOut>, String> {
        let thread_id = input.thread_id.clone();
        let result = async {
            let linked = self.account(&input.account, Level::Triage).await?;
            within_limit(&linked.email, "change", 30)?;
            // Its subject, to list the note by; and no note on a thread that isn't there.
            let client = linked.client.clone();
            let id = thread_id.clone();
            let summary = blocking(move || client.summary(&id, false)).await?;
            let changed = crate::notes::set(&linked.id, &thread_id, &input.text, &summary.subject);
            Ok(Json(SetNoteOut { changed }))
        }
        .await;
        self.logged("set_note", &input.account, thread_id, result)
    }
}

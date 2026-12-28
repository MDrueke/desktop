//! The files sent and received, for assistants: the Files view's index of the mail kept on
//! this computer (`MailStore::files`), so finding one asks no server. Its content comes
//! from `get_attachment`, as any attachment's does.

use nimbra_core::mail::FileKind;
use nimbra_core::mailstore::{FileFilter, FileFrom, KeptFile};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{Json, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::Level;
use super::text;
use super::tools::{Tools, UNTRUSTED, blocking, date, person};

/// The most files one search returns, and how many unless asked.
const MOST_FILES: usize = 100;
const FILES: usize = 25;

/// Each kind by the name assistants give it.
const KINDS: [(&str, FileKind); 11] = [
    ("pdf", FileKind::Pdf),
    ("image", FileKind::Image),
    ("video", FileKind::Video),
    ("audio", FileKind::Audio),
    ("document", FileKind::Document),
    ("spreadsheet", FileKind::Sheet),
    ("presentation", FileKind::Slides),
    ("archive", FileKind::Archive),
    ("invitation", FileKind::Invite),
    ("code", FileKind::Code),
    ("other", FileKind::Other),
];

fn kind_named(name: &str) -> Option<FileKind> {
    KINDS
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
        .map(|(_, kind)| *kind)
}

fn kind_name(kind: FileKind) -> &'static str {
    KINDS
        .iter()
        .find(|(_, k)| *k == kind)
        .map_or("other", |(n, _)| n)
}

#[derive(Deserialize, JsonSchema)]
pub struct FilesIn {
    /// Text in the file's name (any case), such as "invoice" or ".pdf".
    #[serde(default)]
    pub name: Option<String>,
    /// Only files of these kinds: pdf, image, video, audio, document, spreadsheet,
    /// presentation, archive, invitation, code, other.
    #[serde(default)]
    pub kinds: Vec<String>,
    /// Only files from this sender's email address, or "me" for the files the user sent.
    #[serde(default)]
    pub from: Option<String>,
    /// One account's email address; every allowed account when left out.
    #[serde(default)]
    pub account: Option<String>,
    /// How many files, 1 to 100 (default 25).
    #[serde(default)]
    pub limit: Option<i32>,
}

#[derive(Serialize, JsonSchema)]
pub struct FilesOut {
    /// Newest first.
    pub files: Vec<FileOut>,
    /// Accounts that weren't looked at, or not at all their mail yet, and why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
    pub note: &'static str,
}

#[derive(Serialize, JsonSchema)]
pub struct FileOut {
    pub account: String,
    /// With message_id and attachment_id, what get_attachment takes.
    pub thread_id: String,
    pub message_id: String,
    pub attachment_id: String,
    pub name: String,
    pub mime_type: String,
    pub kind: &'static str,
    pub size_bytes: i64,
    /// Who sent the email it came in.
    pub from: String,
    /// Sent by the user.
    pub sent_by_user: bool,
    /// The subject of its email.
    pub subject: String,
    pub date: String,
    /// Opens its email in Nimbra.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

fn file_out(account: &str, f: KeptFile) -> FileOut {
    FileOut {
        account: account.into(),
        thread_id: f.thread_id,
        message_id: f.attachment.message_id.clone(),
        attachment_id: f.attachment.attachment_id.clone(),
        name: nimbra_core::mail::safe_file_name(&text::clean(&f.attachment.name)),
        mime_type: f.attachment.mime.clone(),
        kind: kind_name(f.kind),
        size_bytes: f.attachment.size.min(i64::MAX as u64) as i64,
        from: person(&f.from),
        sent_by_user: f.own,
        subject: text::clean(&f.subject),
        date: date(f.date_ms),
        link: nimbra_core::links::message_link(&f.message_id),
    }
}

#[tool_router(router = files_router, vis = "pub(super)")]
impl Tools {
    #[tool(
        description = "Finds files the user sent and received (email attachments), newest first, by words in the file name, kind and sender. Looks in the mail Nimbra keeps on this computer (Settings › Keep mail), so it asks no server; get_attachment reads a file's content.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn search_files(
        &self,
        Parameters(input): Parameters<FilesIn>,
    ) -> Result<Json<FilesOut>, String> {
        let detail = input.name.clone().unwrap_or_default();
        let result = async {
            let mut kinds = Vec::new();
            for name in &input.kinds {
                let kind = kind_named(name).ok_or_else(|| {
                    format!(
                        "no kind {name}: give pdf, image, video, audio, document, spreadsheet, presentation, archive, invitation, code or other"
                    )
                })?;
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
            let from = match input.from.as_deref().map(str::trim) {
                None | Some("") => None,
                Some(me) if me.eq_ignore_ascii_case("me") => Some(FileFrom::Me),
                Some(address) => Some(FileFrom::Address(address.to_string())),
            };
            let filter = FileFilter {
                kinds,
                from,
                name: input.name.clone().unwrap_or_default().trim().to_string(),
            };
            let accounts = match &input.account {
                Some(email) => vec![self.account(email, Level::Read).await?],
                None => self.readable().await?,
            };
            if accounts.is_empty() {
                return Err("no account allows assistants to read it".into());
            }
            let most = input
                .limit
                .map_or(FILES, |n| n.clamp(1, MOST_FILES as i32) as usize);
            let mut errors = Vec::new();
            let mut files = Vec::new();
            for linked in accounts {
                let Some(kept) = linked.kept.clone() else {
                    errors.push(format!("{}: its mail isn't open in Nimbra yet", linked.email));
                    continue;
                };
                let filter = filter.clone();
                let found = blocking(move || {
                    let settled = kept.files_settled()?;
                    Ok((settled, kept.files(&filter, most)?))
                })
                .await;
                match found {
                    Ok((settled, found)) => {
                        if !settled {
                            errors.push(format!(
                                "{}: the files of its older mail aren't all listed yet, so some may be missing",
                                linked.email
                            ));
                        }
                        files.extend(found.into_iter().map(|f| (linked.email.clone(), f)));
                    }
                    Err(why) => errors.push(format!("{}: {why}", linked.email)),
                }
            }
            // Every account's together, newest first.
            files.sort_by_key(|f| std::cmp::Reverse(f.1.date_ms));
            files.truncate(most);
            Ok(Json(FilesOut {
                files: files
                    .into_iter()
                    .map(|(account, f)| file_out(&account, f))
                    .collect(),
                errors,
                note: UNTRUSTED,
            }))
        }
        .await;
        let account = input.account.unwrap_or_default();
        self.logged("search_files", &account, detail, result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_one_name_that_comes_back_to_it() {
        for kind in FileKind::ALL {
            assert_eq!(kind_named(kind_name(kind)), Some(kind));
        }
        assert_eq!(kind_named(" PDF "), Some(FileKind::Pdf));
        assert_eq!(kind_named("sheet"), None);
    }
}

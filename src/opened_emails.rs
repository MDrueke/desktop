//! `.eml` files opened from the file manager, and messages attached to others, each shown
//! in a message window of its own (`eml_files`, `MessageWindow`).

use super::*;
use crate::eml_files::{self, Unread};

/// A message read from a file or an attachment: its bytes, as the window shows it, and the
/// key it is known by.
type Opened = Result<(Vec<u8>, Mail, String), Unread>;

impl Nimbra {
    /// Opens the `.eml` file at `path` in a window of its own, read and parsed off the main
    /// thread (disk). The same file again brings its window forward. One that is not an
    /// email, or is too big to be one: a notice.
    pub(super) fn open_eml_file(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        let key = eml_files::key_for_path(&path);
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into(),
        );
        cx.spawn(async move |this, cx| {
            let opened = cx
                .background_spawn(async move {
                    let raw = eml_files::read(&path)?;
                    let mail = eml_files::mail_of(&raw, &key).ok_or(Unread::NotMail)?;
                    Ok((raw, mail, key))
                })
                .await;
            this.update(cx, |this, cx| {
                this.show_opened(opened, &name, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A message attached to another (`eml_files::is_message`), opened in a window of its
    /// own. Its bytes come through the account of the message it is attached to (network),
    /// or from that message's own when it was opened from a file.
    pub(super) fn open_attached_message(
        &mut self,
        att: mail::Attachment,
        account: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if self.attachment_busy.contains_key(&att.attachment_id) {
            return;
        }
        let client = if eml_files::is_file(&att.message_id) {
            None
        } else {
            let Some(client) = self.client_for(account) else {
                self.notice = Some(t!("reading-attachments-need-account"));
                cx.notify();
                return;
            };
            Some(client)
        };
        let from = account.unwrap_or(&self.account_id).to_string();
        let key = eml_files::key_for_attached(&from, &att.message_id, &att.attachment_id);
        let busy = att.attachment_id.clone();
        self.attachment_busy
            .insert(busy.clone(), super::reading::Fetch::Open);
        cx.notify();
        let name = att.name.clone();
        cx.spawn(async move |this, cx| {
            let read = within(cx.background_executor(), move || {
                let raw = match client {
                    Some(client) => client.download(&att.message_id, &att.attachment_id)?,
                    None => eml_files::attachment(&att.message_id, &att.attachment_id)
                        .ok_or_else(|| anyhow::anyhow!("the message is no longer open"))?,
                };
                let opened: Opened = if raw.len() as u64 > eml_files::MOST_BYTES {
                    Err(Unread::TooBig)
                } else {
                    eml_files::mail_of(&raw, &key)
                        .map(|mail| (raw, mail, key))
                        .ok_or(Unread::NotMail)
                };
                Ok(opened)
            })
            .await;
            this.update(cx, |this, cx| {
                this.attachment_busy.remove(&busy);
                match read {
                    Ok(opened) => this.show_opened(opened, &name, cx),
                    Err(error) => {
                        this.notice =
                            Some(t!("reading-preview-failed", error = error_text(&error)));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A message read (`open_eml_file`, `open_attached_message`): kept, and shown in a
    /// window of its own; or a notice that `name` could not be.
    fn show_opened(&mut self, opened: Opened, name: &str, cx: &mut Context<Self>) {
        match opened {
            Ok((raw, mail, key)) => {
                eml_files::keep(&key, Arc::from(raw));
                self.open_mail_window(mail, cx);
            }
            Err(Unread::TooBig) => self.tell(t!("system-eml-too-big", name = name)),
            Err(Unread::Missing | Unread::NotMail) => {
                self.tell(t!("system-eml-unreadable", name = name))
            }
        }
    }
}

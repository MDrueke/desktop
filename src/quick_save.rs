//! A quick action's Save attachments step (`QuickAction::save_to`). The files of every
//! conversation it runs on are saved first, off the main thread; only then are the other
//! steps done (`Nimbra::run_quick_saved`), and only on those whose files are all there: a
//! mail is never archived with a file of it missing. Undo leaves the files.

use super::reading::{download_attachment, save_unless_there};
use super::*;
use crate::checking::{interactive_if, within};
use crate::quick_actions::{Left, QuickAction};
use std::path::{Path, PathBuf};

/// What the step did, for the other steps' run after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Saved {
    folder: String,
    /// Files saved now, and those the folder had already.
    files: usize,
    before: usize,
    /// The conversations left alone, and why, with their accounts.
    pub(super) left: Vec<(Left, String)>,
    /// All that are to stay as they are, whatever may be possible by now (an account that
    /// connects meanwhile, say): what they have attached is not saved.
    pub(super) barred: HashSet<ThreadKey>,
    /// Some whose files are saved are no longer listed as they were, and are left too.
    changed: bool,
}

impl Saved {
    /// Nothing saved yet, to `folder`: `left` and `barred` could not be done anyway.
    pub(super) fn to(
        folder: String,
        left: Vec<(Left, String)>,
        barred: HashSet<ThreadKey>,
    ) -> Self {
        Self {
            folder,
            left,
            barred,
            ..Default::default()
        }
    }

    /// What the notice says of it.
    pub(super) fn said(&self) -> SharedString {
        let folder = crate::saving::folder_name(Path::new(&self.folder));
        let said = match (self.files, self.before) {
            (0, 0) => t!("quick-no-files"),
            (0, _) => t!("quick-saved-before", folder = folder),
            (n, _) => t!("quick-saved", folder = folder, n = n),
        };
        match self.changed {
            true => format!("{said} {}", t!("quick-saved-only")).into(),
            false => said,
        }
    }
}

/// A conversation whose files are saved.
struct Wanted {
    key: ThreadKey,
    client: Arc<mail::Client>,
    jmap: bool,
    /// Its newest message's time as listed when it started: a newer one by the end has not
    /// been looked at for files.
    newest_ms: i64,
}

/// Saves the files of one conversation to `dir`: how many are new there, and how many were
/// there already. Not its drafts', nor those of messages in Trash or Spam. Pictures in the
/// text are no files of it (`mail::Message::attachments`).
async fn save_files(
    executor: &gpui::BackgroundExecutor,
    wanted: &Wanted,
    dir: &Path,
) -> Result<(usize, usize), Left> {
    let (client, id, jmap) = (wanted.client.clone(), wanted.key.0.clone(), wanted.jmap);
    let messages = within(executor, move || {
        let messages = interactive_if(jmap, || super::mailbox::read_row(&*client, &id))?;
        anyhow::ensure!(!messages.is_empty(), "the conversation is empty");
        Ok(messages)
    })
    .await
    .map_err(|error| Left::NotRead(error.to_string()))?;
    let messages = || (messages.iter()).filter(|message| message.bin.is_none() && !message.draft);
    // What is in it can't be told, so it is not put away as if it had no files.
    let locked = crate::smime::Encryption::Locked;
    if messages().any(|message| message.security.encryption == locked) {
        return Err(Left::Locked);
    }
    let (mut files, mut before) = (0, 0);
    for file in messages().flat_map(|message| &message.attachments) {
        let name = mail::safe_file_name(&file.name);
        let (client, file, dir) = (wanted.client.clone(), file.clone(), dir.to_path_buf());
        let saved_as = name.clone();
        let new = within(executor, move || {
            let bytes = download_attachment(&*client, &file)?;
            // Given up on meanwhile: said as not saved, so not saved either.
            nimbra_core::quota::go_on()?;
            save_unless_there(&dir, &saved_as, &bytes)
        })
        .await
        .map_err(|error| Left::NotSaved(name, error.to_string()))?;
        match new {
            true => files += 1,
            false => before += 1,
        }
    }
    Ok((files, before))
}

/// Whether files can be saved to `dir` now. Never on the main thread: a network share that is
/// gone takes its time.
async fn is_there(executor: &gpui::BackgroundExecutor, dir: &Path) -> bool {
    let dir = dir.to_path_buf();
    let there = within(executor, move || Ok(dir.is_absolute() && dir.is_dir()));
    there.await.unwrap_or(false)
}

impl Nimbra {
    /// Saves the attachments of the conversations in `saves` to `saved`'s folder, then runs
    /// `action` on `rows`, but only on those whose files are saved now.
    pub(super) fn save_then_run(
        &mut self,
        action: &QuickAction,
        mut saved: Saved,
        saves: &[usize],
        rows: &[usize],
        only_remind: &[usize],
        cx: &mut Context<Self>,
    ) {
        let mut wanted: Vec<Wanted> = Vec::new();
        for &row in saves {
            let Some(key) = self.undo_key(row) else {
                continue;
            };
            // Its key pressed again meanwhile: the run before goes on with it.
            if self.quick_saving.contains(&key) {
                saved.barred.insert(key);
                continue;
            }
            match self.client_at(row) {
                Some(client) => wanted.push(Wanted {
                    client,
                    jmap: self.kind_of(&key.1) == Some(AccountKind::Jmap),
                    newest_ms: self.mails[row].timestamp_ms,
                    key,
                }),
                None => {
                    saved.left.push((Left::NotConnected, key.1.clone()));
                    saved.barred.insert(key);
                }
            }
        }
        self.notice = Some(t!("quick-saving", name = action.name.as_str()));
        cx.notify();
        if wanted.is_empty() && saved.left.is_empty() {
            return;
        }
        let keys = |rows: &[usize]| -> Vec<ThreadKey> {
            rows.iter().filter_map(|row| self.undo_key(*row)).collect()
        };
        let (all, only) = (keys(rows), keys(only_remind));
        self.quick_saving
            .extend(wanted.iter().map(|w| w.key.clone()));
        let (action, from) = (action.clone(), (self.mailbox, self.account_id.clone()));
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let dir = PathBuf::from(&saved.folder);
            let mut there = is_there(&executor, &dir).await;
            // Those with every file saved: no other is put away.
            let mut safe: Vec<&Wanted> = Vec::new();
            for one in &wanted {
                let done = match there {
                    true => save_files(&executor, one, &dir).await,
                    false => Err(Left::NoSaveFolder(saved.folder.clone())),
                };
                match done {
                    Ok((files, before)) => {
                        saved.files += files;
                        saved.before += before;
                        safe.push(one);
                    }
                    Err(why) => {
                        // A share that went off meanwhile is not waited for with each.
                        if matches!(why, Left::NotSaved(..)) {
                            there = is_there(&executor, &dir).await;
                        }
                        saved.barred.insert(one.key.clone());
                        saved.left.push((why, one.key.1.clone()));
                    }
                }
            }
            this.update(cx, |this, cx| {
                for one in &wanted {
                    this.quick_saving.remove(&one.key);
                }
                let here = from == (this.mailbox, this.account_id.clone());
                let listed = |this: &Self, (id, account): &ThreadKey| {
                    (this.row_of(id, account)).filter(|row| here && !this.done[*row])
                };
                // Gone from the list, or with a message that came meanwhile.
                for one in &safe {
                    let same = |row: usize| this.mails[row].timestamp_ms <= one.newest_ms;
                    if !listed(this, &one.key).is_some_and(same) {
                        saved.changed = true;
                        saved.barred.insert(one.key.clone());
                    }
                }
                let rows_of = |keys: &[ThreadKey]| -> Vec<usize> {
                    (keys.iter())
                        .filter(|key| !saved.barred.contains(key))
                        .filter(|key| only.contains(key) || safe.iter().any(|w| w.key == **key))
                        .filter_map(|key| listed(this, key))
                        .collect()
                };
                let (rows, only) = (rows_of(&all), rows_of(&only));
                let must_show = saved.changed || !saved.left.is_empty();
                let goes = |one: &&Wanted| !saved.barred.contains(&one.key);
                if safe.iter().any(goes) {
                    this.run_quick_saved(&action, rows, &only, Some(saved), cx);
                } else {
                    let said = (!safe.is_empty()).then(|| saved.said());
                    let said = said.into_iter().chain(this.quick_left(&saved.left));
                    let said: Vec<SharedString> = said.collect();
                    this.notice = Some(said.join(" ").into());
                    cx.notify();
                }
                // Another mailbox's list may still be on its way.
                if must_show {
                    this.must_show = this.notice.clone();
                }
            })
            .ok();
        })
        .detach();
    }
}

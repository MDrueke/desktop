//! Paperclips and invitations' calendars on Gmail rows. Whether a thread has files attached
//! or an invitation is not in Gmail's rows: it is asked apart from them
//! (`mailstore::attachment_flags`, a `has:attachment` list of the same mailbox, then a
//! `filename:ics` one), in the background once they are shown, so a list never waits for it
//! and the marks appear a moment after the rows. The answers are kept with the rows in the
//! account's store. IMAP and JMAP rows say it as they are listed: nothing to ask.

use super::*;
use nimbra_core::mail::Attached as Found;
use nimbra_core::mailstore;

/// Rows asked about at once: a run of the list as shown, as Gmail's own list reads it.
const RUN: usize = 50;

/// A row asked about: its account, thread and date. A thread that changes (a new message)
/// comes back not known, with a new date, and is asked about again.
pub(super) type FilesAsked = (String, String, i64);

/// A row of an account in the list: its thread, its date, and whether it does not say.
type Shown<'a> = (&'a str, i64, bool);

/// The next run of an account's rows (in the order shown) to ask about: the first of `RUN`
/// with a row that does not say and was not asked about at its date (`asked`).
fn next_run<'a, 'b>(
    rows: &'b [Shown<'a>],
    asked: impl Fn(&str, i64) -> bool,
) -> Option<&'b [Shown<'a>]> {
    rows.chunks(RUN).find(|run| {
        run.iter()
            .any(|(id, at, unknown)| *unknown && !asked(id, *at))
    })
}

impl Nimbra {
    /// Whether an account's rows need asking: Gmail's (IMAP's and JMAP's rows say).
    fn asks_files(&self, account: &str) -> bool {
        self.settings
            .accounts
            .iter()
            .any(|a| a.id == account && a.kind() == AccountKind::Gmail)
    }

    /// Asks, in the background, whether the rows shown that do not say have files attached:
    /// each Gmail account's rows in the list, in runs of `RUN` as they are listed (with the
    /// rows around the ones that do not know, which Gmail's list needs), each run once per
    /// thread and date, top first, one run at a time for an account (the next once it is
    /// answered), so a launch with a long list does not crowd what is opened. Called on
    /// every change, so it costs nothing when all is asked.
    pub(super) fn ask_attachment_flags(&mut self, cx: &mut Context<Self>) {
        // Nothing left that does not say (IMAP's and JMAP's rows never, Gmail's once
        // answered): this runs on every change of the window, so it stops before anything
        // is gathered.
        let unknown = |mail: &Mail| {
            !mail.beyond && (mail.has_attachments.is_none() || mail.has_invite.is_none())
        };
        if self.is_demo() || !self.mails.iter().any(unknown) {
            return;
        }
        let view = self.mailbox;
        let label = match view {
            View::Label(index) => self.labels.get(index).map(|label| label.id.clone()),
            View::Search => Some(self.query.clone()),
            _ => None,
        };
        if matches!(view, View::Label(_)) && label.is_none() {
            return;
        }
        // Each account's rows, in the order shown (All inboxes mixes them), borrowed: only
        // the runs asked about are copied.
        let mut accounts: Vec<(&str, Vec<Shown>)> = Vec::new();
        for mail in &self.mails {
            let Some(id) = mail
                .id
                .as_deref()
                .filter(|id| !super::composer::made_up(id))
            else {
                continue;
            };
            let account = self.account_of(mail);
            let row = (id, mail.timestamp_ms, unknown(mail));
            match accounts.iter_mut().find(|(a, _)| *a == account) {
                Some((_, rows)) => rows.push(row),
                None => accounts.push((account, vec![row])),
            }
        }
        // Each account's next run, its threads and their dates.
        let mut runs: Vec<(String, Vec<(String, i64)>)> = Vec::new();
        for (account, rows) in accounts {
            if self.files_asking.contains(account) {
                continue;
            }
            let asked = |id: &str, at: i64| {
                self.files_asked
                    .contains(&(account.to_string(), id.to_string(), at))
            };
            let Some(run) = next_run(&rows, asked) else {
                continue;
            };
            let run = run
                .iter()
                .map(|(id, at, _)| (id.to_string(), *at))
                .collect();
            runs.push((account.to_string(), run));
        }
        for (account, run) in runs {
            for (id, at) in &run {
                self.files_asked.insert((account.clone(), id.clone(), *at));
            }
            let newest = run.iter().map(|(_, at)| *at).max().unwrap_or(0);
            let ids = run.into_iter().map(|(id, _)| id).collect();
            self.ask_files(account, view, label.clone(), ids, newest, cx);
        }
    }

    /// One run of an account's rows (`ask_attachment_flags`, and the search panel's
    /// results): asked at the background's pace, so it gives way to what is opened, and set
    /// on the rows shown when it answers. Failing leaves them without a paperclip or calendar.
    pub(super) fn ask_files(
        &mut self,
        account: String,
        view: View,
        label: Option<String>,
        ids: Vec<String>,
        newest_ms: i64,
        cx: &mut Context<Self>,
    ) {
        if !self.asks_files(&account) {
            return;
        }
        let Some(client) = self.client_for(Some(&account)) else {
            return;
        };
        let db = self.db_of(&account);
        self.files_asking.insert(account.clone());
        cx.spawn(async move |this, cx| {
            let answer = cx
                .background_executor()
                .spawn(async move {
                    nimbra_core::quota::background(|| {
                        mailstore::attachment_flags(
                            &*client,
                            db.as_deref(),
                            view,
                            label.as_deref(),
                            &ids,
                            newest_ms,
                        )
                    })
                    .map(|flags| (ids, flags))
                })
                .await;
            this.update(cx, |this, cx| {
                this.files_asking.remove(&account);
                if let Ok((ids, flags)) = answer {
                    this.take_attachment_flags(&account, &ids, &flags);
                }
                // Also with nothing new: the account's next run is asked on this change.
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Sets what was found on the rows shown that do not know, in the list and the search
    /// panel.
    fn take_attachment_flags(&mut self, account: &str, ids: &[String], flags: &[Found]) {
        let found: HashMap<&str, Found> = ids
            .iter()
            .zip(flags)
            .filter(|(_, found)| **found != Found::default())
            .map(|(id, found)| (id.as_str(), *found))
            .collect();
        if found.is_empty() {
            return;
        }
        let shown = self.account_id.clone();
        for mail in &mut self.mails {
            let of = mail.account.as_deref().unwrap_or(&shown);
            if of == account
                && let Some(found) = mail.id.as_deref().and_then(|id| found.get(id))
            {
                take_found(mail, found);
            }
        }
        self.take_hit_flags(account, &found);
    }
}

/// Sets on a row what was found of it, as the store keeps it: what was found replaces what
/// the row said (a row kept before invitations were told apart counted one as a file), and
/// what was not found leaves it.
pub(super) fn take_found(row: &mut nimbra_core::listing::Row, found: &Found) {
    row.has_attachments = found.files.or(row.has_attachments);
    row.has_invite = found.invite.or(row.has_invite);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_run_is_the_first_with_a_row_not_asked_about_at_its_date() {
        let ids: Vec<String> = (0..120).map(|n| format!("t{n}")).collect();
        let rows: Vec<Shown> = (0..120)
            .map(|n| (ids[n].as_str(), 1_000 - n as i64, n == 70 || n == 110))
            .collect();
        // Rows 70 and 110 do not say: the second run (50 to 99), then the third.
        let run = next_run(&rows, |_, _| false).unwrap();
        assert_eq!((run[0].0, run.len()), ("t50", 50));
        let run = next_run(&rows, |id, _| id == "t70").unwrap();
        assert_eq!((run[0].0, run.len()), ("t100", 20));
        assert!(next_run(&rows, |id, _| id == "t70" || id == "t110").is_none());
        // Asked about at an older date (the thread changed since): asked again.
        let run = next_run(&rows, |id, at| id == "t70" && at == 1).unwrap();
        assert_eq!(run[0].0, "t50");
        // Every row says: nothing to ask.
        let known: Vec<Shown> = rows.iter().map(|(id, at, _)| (*id, *at, false)).collect();
        assert!(next_run(&known, |_, _| false).is_none());
    }

    #[test]
    fn what_was_found_replaces_what_a_row_said_and_the_rest_stays() {
        let mut row = nimbra_core::listing::Row {
            // Kept before invitations were told apart: the invitation counted as a file.
            has_attachments: Some(true),
            ..Default::default()
        };
        take_found(
            &mut row,
            &Found {
                files: Some(false),
                invite: Some(true),
            },
        );
        assert_eq!(
            (row.has_attachments, row.has_invite),
            (Some(false), Some(true))
        );
        // Not found (the invitations' list failed): what the row says stays.
        take_found(
            &mut row,
            &Found {
                files: Some(false),
                invite: None,
            },
        );
        assert_eq!(
            (row.has_attachments, row.has_invite),
            (Some(false), Some(true))
        );
    }
}

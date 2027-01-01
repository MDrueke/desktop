//! Move to a folder of another account (the Move to bar's rows under another account's
//! address). There is no such move on a server: every message of the conversation is read
//! whole from its own account and put into the other's folder
//! (`mail::Provider::import_message`), off the main thread, and only when all of them are
//! there does the conversation go to Trash where it was, as Delete would send it. A mail is
//! never trashed with a message of it missing over there: the conversation is read again
//! just before, and stays if one came meanwhile. Only its own account's copy goes, never
//! another account's that the row stands for (Combine duplicate emails), which may be the
//! very one put there. Undo brings it back from Trash; what was put into the other account
//! stays.

use super::*;
use std::sync::Arc;

/// Where a conversation goes: a folder of another account.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Across {
    /// The account's id.
    pub account: String,
    /// The folder's label id there (`INBOX` for its inbox), and its name as shown.
    pub label: String,
    pub name: String,
    /// A copy is put there, and the conversation stays where it is.
    pub copy: bool,
}

/// A conversation to take over.
struct Wanted {
    key: ThreadKey,
    client: Arc<mail::Client>,
    starred: bool,
    /// Its row, for when it is no longer the list shown that has it.
    mail: Mail,
    /// Its newest message's time as listed when it started: one that came by the end was
    /// not taken over, so the conversation stays.
    newest_ms: i64,
}

/// Where a conversation is put.
struct Target {
    client: Arc<mail::Client>,
    label: String,
    copy: bool,
    /// Its Gatekeeper lets through what is put into its inbox.
    store: Option<Arc<crate::store::Store>>,
}

/// What became of a conversation.
#[derive(Clone, Copy, PartialEq)]
enum Went {
    /// Not all of it is in the other account.
    Not,
    /// It is there, and stays where it was: a copy, or something came meanwhile.
    Copied,
    /// It is there, and can go where it was.
    Whole,
}

/// Why a conversation was not taken over whole.
struct Failed {
    why: String,
    /// Some of its messages are in the other account already.
    some_there: bool,
}

/// Puts every message of one conversation into the target's folder. Not what is in Trash
/// or Spam, nor its drafts: one with a draft is only copied, never moved. The Message-ID of
/// each put there, or what went wrong, in the language shown. Blocking (network), with no
/// limit of time: a large message takes as long as it takes to send.
fn take_over(wanted: &Wanted, target: &Target) -> Result<Vec<String>, Failed> {
    let mut there = Vec::new();
    let failed = |why: String, there: &[String]| Failed {
        why,
        some_there: !there.is_empty(),
    };
    let said = |error: anyhow::Error| crate::app::error_text(&error);
    let messages = super::mailbox::read_row(&*wanted.client, &wanted.key.0)
        .map_err(|error| failed(said(error), &there))?;
    // Moved, a draft of it would go to Trash with the rest, and be nowhere else.
    if !target.copy && messages.iter().any(|m| m.bin.is_none() && m.draft) {
        return Err(failed(t!("palette-across-has-draft").to_string(), &there));
    }
    let messages: Vec<&mail::Message> = messages
        .iter()
        .filter(|message| message.bin.is_none() && !message.draft)
        .collect();
    if messages.is_empty() {
        return Err(failed(t!("palette-across-nothing").to_string(), &there));
    }
    for message in messages {
        let put = put_there(wanted, message, target);
        put.map_err(|error| failed(said(error), &there))?;
        there.push(message.message_id.clone());
    }
    Ok(there)
}

/// Puts one message into the target's folder, with its own state.
fn put_there(wanted: &Wanted, message: &mail::Message, target: &Target) -> anyhow::Result<()> {
    let raw = super::reading::download_found(
        &*wanted.client,
        &message.key,
        &message.message_id,
        mail::ORIGINAL,
    )?;
    // Its star and date where the account knows them, else what its row and it say. Unread
    // as it is shown: the user's own is read, whatever the server's flag.
    let known = wanted.client.carried(&message.key);
    let state = mail::Carried {
        unread: message.unread,
        starred: known.as_ref().map_or(wanted.starred, |known| known.starred),
        received_ms: known
            .and_then(|known| known.received_ms)
            .or(Some(message.timestamp_ms)),
    };
    let row = target.client.import_message(&raw, &target.label, &state)?;
    // Put there by hand: its sender does not have to be let in first.
    if target.label == "INBOX"
        && let Some(store) = &target.store
        && nimbra_core::screener::let_through(store, mail::thread_of_row(&row)).is_err()
    {
        eprintln!("nimbra: could not save the Screener");
    }
    Ok(())
}

/// Whether the conversation still has only the messages in `there`: one that came since, or
/// a draft, would go to Trash with it and be nowhere else. Not when it can't be read.
/// Blocking (network).
fn unchanged(wanted: &Wanted, there: &[String]) -> bool {
    let Ok(messages) = super::mailbox::read_row(&*wanted.client, &wanted.key.0) else {
        return false;
    };
    let now: Vec<&mail::Message> = messages.iter().filter(|m| m.bin.is_none()).collect();
    now.len() <= there.len()
        && now
            .iter()
            .all(|m| !m.draft && there.contains(&m.message_id))
}

/// An address as its mailbox is told by: in lower case, and for Gmail without what Gmail
/// ignores (dots, a `+tag`, `googlemail.com`). None for a name that is no address: the same
/// one on two servers says nothing.
fn mailbox_address(address: &str) -> Option<String> {
    let address = address.trim().to_lowercase();
    let (name, domain) = address.rsplit_once('@')?;
    if !matches!(domain, "gmail.com" | "googlemail.com") {
        return Some(address);
    }
    let name = name.split('+').next().unwrap_or_default().replace('.', "");
    Some(format!("{name}@gmail.com"))
}

impl Nimbra {
    /// The folders of the other accounts the open or picked conversations can go to, a
    /// group for each account under its address: those of the Space shown that are
    /// connected and can take mail from elsewhere (`takes_mail`). None for conversations of
    /// several accounts. The sample has them only with its Spaces, and only each account's
    /// inbox: it has no folders.
    pub(super) fn across_places(&self) -> Vec<(String, Vec<Across>)> {
        let Some(own) = self.targets_account() else {
            return Vec::new();
        };
        if self.targets().is_empty() {
            return Vec::new();
        }
        self.across_accounts(&own)
            .into_iter()
            .map(|id| {
                let holders = crate::keyboard::Holders::of(self.labels_of(&id));
                let inbox = Across {
                    account: id.clone(),
                    label: "INBOX".into(),
                    name: t!("palette-inbox").to_string(),
                    copy: false,
                };
                let folders = self
                    .labels_of(&id)
                    .iter()
                    .filter(|label| label.shared.is_none() && !crate::keyboard::is_tag(label))
                    .filter(|label| !super::labels::moved_to_as_built_in(label))
                    .map(|label| Across {
                        account: id.clone(),
                        label: label.id.clone(),
                        name: crate::keyboard::shown_label(&label.name, holders).to_string(),
                        copy: false,
                    });
                let places = std::iter::once(inbox).chain(folders).collect();
                (self.email_of(&id).unwrap_or(id), places)
            })
            .collect()
    }

    /// The accounts that can take conversations of `own`: the others of the Space shown
    /// that are connected and keep mail in folders. In the sample with its Spaces, the
    /// others of the Space shown that are on; none in the sample without them. Not one that
    /// opens the same mailbox: a message would be found there as itself, then trashed.
    pub(super) fn across_accounts(&self, own: &str) -> Vec<String> {
        // Not what is not mail yet, nor what was thrown away: none of it is taken over.
        if self.in_drafts()
            || self.in_scheduled()
            || matches!(self.mailbox.base(), View::Trash | View::Spam)
        {
            return Vec::new();
        }
        if self.sample_with_spaces() {
            return self
                .settings
                .space_accounts()
                .filter(|account| account.id != own && !self.settings.is_off(&account.id))
                .map(|account| account.id.clone())
                .collect();
        }
        if self.is_demo() {
            return Vec::new();
        }
        self.settings
            .space_accounts()
            .map(|account| account.id.clone())
            .filter(|id| id != own && self.takes_mail(id) && !self.settings.is_off(id))
            .filter(|id| self.client_for(Some(id)).is_some())
            .filter(|id| !self.same_mailbox(own, id))
            .collect()
    }

    /// Whether two accounts open one mailbox: they sign in to the same server with the same
    /// name (an address and its alias), one of them in another way with the same address
    /// (Google's sign-in and an app password, JMAP and IMAP), or `other` is on its own a
    /// mailbox that `own` has as a shared one.
    fn same_mailbox(&self, own: &str, other: &str) -> bool {
        let login = |id: &str| {
            self.servers_of(id).map(|servers| {
                let (host, name) = (servers.imap.host, servers.username);
                (host.to_lowercase(), name.to_lowercase())
            })
        };
        if login(own).is_some_and(|own| login(other) == Some(own)) {
            return true;
        }
        // Not both over IMAP: there is no server to compare, so the addresses they sign in
        // with say it.
        if login(own).is_none() || login(other).is_none() {
            let (own, other) = (self.sign_in_addresses(own), self.sign_in_addresses(other));
            if own.iter().any(|address| other.contains(address)) {
                return true;
            }
        }
        let email = self.email_of(other).unwrap_or_default();
        self.settings
            .accounts
            .iter()
            .find(|account| account.id == own)
            .is_some_and(|account| account.shared_mailbox(&email).is_some())
    }

    /// The addresses an account signs in with, each as its mailbox is told by
    /// (`mailbox_address`): its own, and the names its servers know it by that are one.
    fn sign_in_addresses(&self, id: &str) -> Vec<String> {
        let Some(account) = self.settings.accounts.iter().find(|a| a.id == id) else {
            return Vec::new();
        };
        let jmap = account.jmap.as_ref();
        std::iter::once(account.email.as_str())
            .chain(account.servers.as_ref().map(|s| s.username.as_str()))
            .chain(jmap.map(|s| s.username.as_str()))
            .chain(jmap.and_then(|s| s.login.as_deref()))
            .filter_map(mailbox_address)
            .collect()
    }

    /// Moves the open or picked conversations into a folder of another account, or with
    /// `to.copy` only puts a copy of each there.
    pub(super) fn move_across(&mut self, to: Across, cx: &mut Context<Self>) {
        let address = self.email_of(&to.account).unwrap_or(to.account.clone());
        if self.sample_with_spaces() {
            return self.move_across_sample(&to, &address, cx);
        }
        let Some(client) = self.client_for(Some(&to.account)) else {
            self.notice = Some(t!(
                "palette-across-not-connected",
                account = address.as_str()
            ));
            return cx.notify();
        };
        let mut wanted: Vec<Wanted> = Vec::new();
        for row in self.targets() {
            let (Some(key), Some(client)) = (self.undo_key(row), self.client_at(row)) else {
                continue;
            };
            // Asked again meanwhile: the run before goes on with it.
            if key.1 == to.account || !self.moving_across.insert(key.clone()) {
                continue;
            }
            wanted.push(Wanted {
                key,
                client,
                starred: self.mails[row].starred,
                mail: self.mails[row].clone(),
                newest_ms: self.mails[row].timestamp_ms,
            });
        }
        if wanted.is_empty() {
            return;
        }
        let (folder, account) = (to.name.clone(), address.clone());
        self.notice = Some(match to.copy {
            true => t!(
                "palette-across-copying",
                folder = folder.as_str(),
                account = account.as_str()
            ),
            false => t!(
                "palette-across-moving",
                folder = folder.as_str(),
                account = account.as_str()
            ),
        });
        cx.notify();
        let (from, copy) = ((self.mailbox, self.account_id.clone()), to.copy);
        let target = Target {
            client,
            label: to.label.clone(),
            copy,
            store: self.store_of(&to.account),
        };
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let (wanted, failed) = executor
                .spawn(async move {
                    let mut failed: Option<Failed> = None;
                    let mut took = Vec::new();
                    for one in wanted {
                        // After one that failed the others are not tried: the same server.
                        let there = match failed {
                            None => take_over(&one, &target)
                                .map_err(|why| failed = Some(why))
                                .ok(),
                            Some(_) => None,
                        };
                        took.push((one, there));
                    }
                    // Read again once all are there: the first waited for the last.
                    let took: Vec<(Wanted, Went)> = took
                        .into_iter()
                        .map(|(one, there)| {
                            let went = match there {
                                None => Went::Not,
                                Some(there) if !copy && unchanged(&one, &there) => Went::Whole,
                                Some(_) => Went::Copied,
                            };
                            (one, went)
                        })
                        .collect();
                    (took, failed)
                })
                .await;
            this.update(cx, |this, cx| {
                for (one, _) in &wanted {
                    this.moving_across.remove(&one.key);
                }
                let here = from == (this.mailbox, this.account_id.clone());
                let mut rows = Vec::new();
                let mut away = 0;
                for (one, _) in wanted.iter().filter(|(_, went)| *went == Went::Whole) {
                    if here {
                        // Still listed as it was: not gone, and with no message since.
                        let row = this.row_of(&one.key.0, &one.key.1).filter(|row| {
                            !this.done[*row] && this.mails[*row].timestamp_ms <= one.newest_ms
                        });
                        rows.extend(row);
                    } else if this.change_unlisted(&one.mail, &one.key.1, mail::Change::Trash, cx) {
                        // Another mailbox is open by now: it goes all the same.
                        away += 1;
                    }
                }
                let there = wanted.iter().filter(|(_, went)| *went != Went::Not).count();
                let stayed = there - rows.len() - away;
                this.trash_moved(&rows, cx);
                let (folder, account) = (folder.as_str(), account.as_str());
                let said = match failed {
                    // Some went before one failed: those are there, and moved if listed.
                    Some(failed) if there > 0 => t!(
                        "palette-across-partly",
                        n = there,
                        account = account,
                        why = failed.why.as_str()
                    )
                    .to_string(),
                    Some(failed) => {
                        let why = failed.why.as_str();
                        let said = match copy {
                            true => {
                                t!("palette-across-copy-failed", account = account, why = why)
                            }
                            false => t!("palette-across-failed", account = account, why = why),
                        };
                        match failed.some_there {
                            true => {
                                let some = t!("palette-across-some-there", account = account);
                                format!("{said} {some}")
                            }
                            false => said.to_string(),
                        }
                    }
                    None if copy => t!(
                        "palette-across-copy-done",
                        folder = folder,
                        account = account
                    )
                    .to_string(),
                    None if stayed > 0 => t!(
                        "palette-across-copied",
                        folder = folder,
                        account = account,
                        n = stayed
                    )
                    .to_string(),
                    None if away > 0 => t!(
                        "palette-across-moved-away",
                        folder = folder,
                        account = account
                    )
                    .to_string(),
                    None => {
                        t!("palette-across-moved", folder = folder, account = account).to_string()
                    }
                };
                let said = SharedString::from(said);
                this.notice = Some(said.clone());
                this.must_show = Some(said);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The same in the sample with its Spaces, which has no server: each conversation is
    /// listed in the other account's inbox too, and but for a copy leaves its own as
    /// Delete takes it out, with the same Undo.
    fn move_across_sample(&mut self, to: &Across, address: &str, cx: &mut Context<Self>) {
        let rows: Vec<usize> = self
            .targets()
            .into_iter()
            .filter(|&row| self.account_of(&self.mails[row]) != to.account)
            .collect();
        if rows.is_empty() {
            return;
        }
        for &row in &rows {
            let mut there = self.mails[row].clone();
            there.account = Some(to.account.clone());
            self.mails.push(there);
            self.done.push(false);
        }
        if !to.copy {
            self.trash_moved(&rows, cx);
        }
        let (folder, account) = (to.name.as_str(), address);
        let said = match to.copy {
            true => t!(
                "palette-across-copy-done",
                folder = folder,
                account = account
            ),
            false => t!("palette-across-moved", folder = folder, account = account),
        };
        self.notice = Some(said.clone());
        self.must_show = Some(said);
        cx.notify();
    }
}

//! Emails saved as `.eml` files (RFC 5322), opened in Nimbra: from the file manager (Open
//! With, or a double-click once Nimbra is the app for them), and a message attached to
//! another (`message/rfc822`, a forward as an attachment).
//!
//! Such a message is in no account. It is read as untrusted mail with no one vouching for
//! its sender (`mail::Receiver::Nobody`) and no keys to open S/MIME with, and shown in a
//! message window of its own (`MessageWindow`, which then offers only what needs no
//! account: reading, replying from your own account, forwarding, printing and its source).
//! Its bytes are kept here, by its key, while it may be needed: its attachments and its
//! source are read from them rather than from a server.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::data::Mail;
use crate::{mail, smime};
use nimbra_core::listing::Row;

/// A message opened from a file is known by a key starting with this: as its thread's id
/// (`Mail::id`) and its message's (`mail::Attachment::message_id`). No account's ids start
/// with it.
const PREFIX: &str = "file:";

/// The largest file read: far more than any server accepts in one message.
pub const MOST_BYTES: u64 = 64 * 1024 * 1024;

/// The longest path taken from a launch (`one_instance::links_in`).
#[cfg(any(target_os = "windows", target_os = "linux", test))]
const PATH_MOST: usize = 4096;

/// The bytes of each message open from a file, by its key.
fn kept() -> &'static Mutex<HashMap<String, Arc<Vec<u8>>>> {
    static KEPT: std::sync::OnceLock<Mutex<HashMap<String, Arc<Vec<u8>>>>> =
        std::sync::OnceLock::new();
    KEPT.get_or_init(Default::default)
}

/// Whether `key` (a thread's id, or a message's) is a message opened from a file.
pub fn is_file(key: &str) -> bool {
    key.starts_with(PREFIX)
}

/// Whether `mail` is a message opened from a file.
pub fn is_file_mail(mail: &Mail) -> bool {
    mail.id.as_deref().is_some_and(is_file)
}

/// The key of the file at `path`: the same file opens in the window it already has.
pub fn key_for_path(path: &Path) -> String {
    format!("{PREFIX}{}", path.display())
}

/// The key of a message attached to another (`message_id` and `attachment_id` are the
/// attachment's), in the account `account`.
pub fn key_for_attached(account: &str, message_id: &str, attachment_id: &str) -> String {
    format!("{PREFIX}attached/{account}/{message_id}/{attachment_id}")
}

/// The account a message known by `key` came from: that of the email it is attached to
/// (`key_for_attached`), or that one's when it was itself attached. None for a file.
pub fn account_of(key: &str) -> Option<&str> {
    let attached = key.strip_prefix(PREFIX)?.strip_prefix("attached/")?;
    let (account, message) = attached.split_once('/')?;
    if is_file(message) {
        account_of(message)
    } else {
        Some(account)
    }
}

/// Whether a launch's argument (or a link another app handed over) names an `.eml` file:
/// a full path, or a `file:` URL, ending in `.eml` in any case. Only a path is taken from
/// it: nothing is read until it is opened (`path_of`, then `read`).
#[cfg(any(target_os = "windows", target_os = "linux", test))]
pub fn is_eml_arg(arg: &str) -> bool {
    arg.len() <= PATH_MOST && path_of(arg).is_some()
}

/// The path an argument names (`is_eml_arg`): a `file:` URL's, or the path itself when it
/// is a full one. `None` for anything else, and for a file not named `.eml`.
pub fn path_of(arg: &str) -> Option<PathBuf> {
    let path = if arg
        .get(..5)
        .is_some_and(|s| s.eq_ignore_ascii_case("file:"))
    {
        url::Url::parse(arg)
            .ok()
            .filter(|url| url.scheme() == "file")
            .filter(|url| {
                url.host_str()
                    .is_none_or(|h| h.eq_ignore_ascii_case("localhost"))
            })
            .and_then(|url| url.to_file_path().ok())?
    } else {
        PathBuf::from(arg)
    };
    let eml = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("eml"));
    (eml && path.is_absolute()).then_some(path)
}

/// Why a file could not be opened.
#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    /// Not there, not a file, or not readable.
    Missing,
    /// Over `MOST_BYTES`.
    TooBig,
    /// Not an email Nimbra can read.
    NotMail,
}

/// The bytes of the file at `path`, if it is a file no bigger than `MOST_BYTES`.
/// Blocking (disk).
pub fn read(path: &Path) -> Result<Vec<u8>, Unread> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|_| Unread::Missing)?;
    let meta = file.metadata().map_err(|_| Unread::Missing)?;
    if !meta.is_file() {
        return Err(Unread::Missing);
    }
    if meta.len() > MOST_BYTES {
        return Err(Unread::TooBig);
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    // Read no further than the limit, should the file grow meanwhile.
    file.take(MOST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Unread::Missing)?;
    if bytes.len() as u64 > MOST_BYTES {
        return Err(Unread::TooBig);
    }
    Ok(bytes)
}

/// The message in `raw`, as a conversation of one known by `key`: its headers, text, HTML
/// and attachments, as untrusted mail no one vouches for. `None` when it is not a message.
/// Blocking (parsing).
pub fn mail_of(raw: &[u8], key: &str) -> Option<Mail> {
    use nimbra_core::mime;
    let headers = mime::headers(raw)?;
    // Something with no From, no Date and no Message-ID is no email (a text file renamed).
    if headers.from.address.is_empty() && headers.message_id.is_empty() && headers.timestamp_ms == 0
    {
        return None;
    }
    let message = mime::message(raw, key, &mail::Receiver::Nobody, &smime::Keys::none())?;
    let mut row = Row {
        id: Some(key.to_string()),
        sender: message.sender.clone(),
        sender_address: message.address.clone(),
        subject: headers.subject,
        snippet: message.snippet.clone(),
        timestamp_ms: message.timestamp_ms,
        has_attachments: Some(!message.attachments.is_empty()),
        latest_message_id: (!message.message_id.is_empty()).then(|| message.message_id.clone()),
        ..Row::default()
    };
    row.fill(vec![message]);
    // A reply to it starts no thread of any account's: it is threaded by its headers alone.
    if let Some((_, reply)) = row.reply.as_mut() {
        reply.thread_id.clear();
    }
    Some(Mail::from(row))
}

/// Keeps the bytes of the message known by `key`, for its attachments and its source.
pub fn keep(key: &str, raw: Arc<Vec<u8>>) {
    if let Ok(mut kept) = kept().lock() {
        kept.insert(key.to_string(), raw);
    }
}

/// Lets the bytes of the message known by `key` go (its window closed).
pub fn forget(key: &str) {
    if let Ok(mut kept) = kept().lock() {
        kept.remove(key);
    }
}

/// The bytes of the message known by `key`, while it is kept.
pub fn raw_of(key: &str) -> Option<Arc<Vec<u8>>> {
    kept().lock().ok()?.get(key).cloned()
}

/// One of its files, as an account's `download` gives it: an attachment by its id, or the
/// whole message (`mail::ORIGINAL`). Blocking (parsing).
pub fn attachment(key: &str, attachment_id: &str) -> Option<Vec<u8>> {
    let raw = raw_of(key)?;
    if attachment_id == mail::ORIGINAL {
        return Some(raw.to_vec());
    }
    nimbra_core::mime::attachment(&raw, attachment_id, &smime::Keys::none())
}

/// Whether an attachment is a message (`message/rfc822`, or a file named `.eml`), which
/// opens in a window of its own.
pub fn is_message(name: &str, mime: &str) -> bool {
    mime.eq_ignore_ascii_case("message/rfc822")
        || Path::new(&mail::safe_file_name(name))
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("eml"))
}

#[cfg(test)]
#[path = "eml_files_tests.rs"]
mod tests;

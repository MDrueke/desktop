//! At launch, before the window exists: the account last shown is connected and its store
//! opened on a thread of its own, so the window's first frame has the mail. What the window
//! asks for is checked against what was read (`connection`, `store`); anything else is read
//! as it always was.

use super::*;
use mailbox::{StoreOpened, StoreRead};
use nimbra_core::mailstore;
use std::sync::{Condvar, Mutex, PoisonError};

enum State {
    /// Nothing read: a sample copy, or started too late.
    Off,
    Running,
    Done(Box<Read>),
}

struct Read {
    account: String,
    connection: Option<anyhow::Result<Option<Arc<mail::Client>>>>,
    /// The mailbox read, for the connection it was read with.
    store: Option<(View, Option<Arc<mail::Client>>, anyhow::Result<StoreOpened>)>,
}

static STATE: Mutex<State> = Mutex::new(State::Off);
static DONE: Condvar = Condvar::new();

/// Starts reading. First thing in `main`, once the folders are set.
pub(crate) fn start() {
    let screen = std::env::var_os("NIMBRA_SCREEN").is_some_and(|s| !s.is_empty());
    let other = ["NIMBRA_DEMO", "NIMBRA_MAILBOX", "NIMBRA_SEARCH"]
        .iter()
        .any(|name| std::env::var_os(name).is_some());
    if screen || other {
        return;
    }
    *STATE.lock().unwrap_or_else(PoisonError::into_inner) = State::Running;
    let started = std::thread::Builder::new()
        .name("nimbra-prefetch".into())
        .spawn(|| {
            let read = read();
            *STATE.lock().unwrap_or_else(PoisonError::into_inner) = match read {
                Some(read) => State::Done(Box::new(read)),
                None => State::Off,
            };
            DONE.notify_all();
        });
    if started.is_err() {
        *STATE.lock().unwrap_or_else(PoisonError::into_inner) = State::Off;
    }
}

/// The account `Nimbra::new` will show, as it chooses it (a guess: one it does not show is
/// read again, as it always was).
fn launch_account(
    settings: &crate::settings::Settings,
    gmail: bool,
) -> Option<&crate::settings::AccountRef> {
    let active = &settings.active;
    let listed = |id: &str| settings.accounts.iter().find(|a| a.id == id);
    let chosen = mail::is_account_id(active)
        .then(|| listed(active))
        .flatten();
    match chosen {
        Some(account) if gmail || account.kind() != AccountKind::Gmail => Some(account),
        _ if !gmail => settings
            .on_accounts()
            .find(|a| a.kind() != AccountKind::Gmail),
        _ => None,
    }
}

fn read() -> Option<Read> {
    let settings = crate::settings::load();
    let config = gmail::Config::load();
    let account = launch_account(&settings, config.is_some())?.clone();
    let connection = match account.kind() {
        AccountKind::Gmail => {
            let config = config?;
            gmail::stored_refresh_token(&account.id).map(|token| {
                token.map(|token| {
                    crate::contacts::wrap(
                        gmail::Client::new(config, token, account.id.clone())
                            .with_address(&account.email)
                            .with_mailboxes(&account.mailboxes)
                            .with_categories(crate::gmail_sorting::sorts(&settings, &account)),
                        if account.email.contains('@') {
                            &account.email
                        } else {
                            ""
                        },
                    )
                })
            })
        }
        _ => {
            let microsoft = if nimbra_core::accounts::is_microsoft(&account) {
                Some(crate::microsoft::Config::load()?)
            } else {
                None
            };
            accounts::stored_connection(
                &account,
                microsoft.as_ref(),
                crate::gmail_sorting::sorts(&settings, &account),
            )
        }
    };
    let client = match &connection {
        Ok(Some(client)) => Some(client.clone()),
        // Signed out, or the keychain said no: the window says so, with nothing to show.
        _ => {
            return Some(Read {
                account: account.id,
                connection: Some(connection),
                store: None,
            });
        }
    };
    let view = crate::place::load()
        .and_then(|place| mailbox::first_view(&place, &account.id))
        .unwrap_or(View::Inbox);
    // As `Nimbra::messages_in`.
    let messages = !settings.conversations && crate::app::can_list_messages(view);
    let opened = StoreRead {
        account: account.id.clone(),
        view,
        view_record: crate::app::record_of(view, None, messages),
        kept_label: mailstore::stored_name(view, None).map(|_| None),
        messages,
        window: kept::window_of(&settings, &account.id),
        client: client.clone(),
        open: None,
        // Every Space's sidebar lists their labels from the first frame.
        others: settings
            .on_accounts()
            .filter(|a| a.id != account.id)
            .map(|a| a.id.clone())
            .collect(),
    }
    .run(None);
    Some(Read {
        account: account.id,
        connection: Some(connection),
        store: Some((view, client, opened)),
    })
}

/// Waits while it is being read (`wait`), and takes what `take` finds in what was read.
fn with_read<T>(wait: bool, take: impl FnOnce(&mut Read) -> Option<T>) -> Option<T> {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    while wait && matches!(*state, State::Running) {
        state = DONE.wait(state).unwrap_or_else(PoisonError::into_inner);
    }
    match &mut *state {
        State::Done(read) => take(read),
        _ => None,
    }
}

/// Whether there is something read, or being read, for `account`'s sign-in.
pub(super) fn reading(account: &str) -> bool {
    match &*STATE.lock().unwrap_or_else(PoisonError::into_inner) {
        State::Running => true,
        State::Done(read) => read.account == account && read.connection.is_some(),
        State::Off => false,
    }
}

/// `account`'s sign-in, as the keychain had it. `wait`: blocking, while it is read.
pub(super) fn connection(
    account: &str,
    wait: bool,
) -> Option<anyhow::Result<Option<Arc<mail::Client>>>> {
    with_read(wait, |read| {
        (read.account == account)
            .then(|| read.connection.take())
            .flatten()
    })
}

/// The store, opened for `account` with `client`, and `view`'s mail in it. `wait`:
/// blocking, while it is read. Once asked for, what was read is let go, used or not.
pub(super) fn store(
    account: &str,
    view: View,
    client: Option<&Arc<mail::Client>>,
    wait: bool,
) -> Option<anyhow::Result<StoreOpened>> {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    while wait && matches!(*state, State::Running) {
        state = DONE.wait(state).unwrap_or_else(PoisonError::into_inner);
    }
    if matches!(*state, State::Running) {
        return None;
    }
    let State::Done(read) = std::mem::replace(&mut *state, State::Off) else {
        return None;
    };
    let (at, with, opened) = read.store?;
    let same = match (&with, client) {
        (Some(with), Some(client)) => Arc::ptr_eq(with, client),
        _ => false,
    };
    (read.account == account && at == view && same).then_some(opened)
}

/// Whether the store is still being read (`store` with `wait` then has it).
pub(super) fn running() -> bool {
    matches!(
        *STATE.lock().unwrap_or_else(PoisonError::into_inner),
        State::Running
    )
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{account, imap_servers};
    use super::*;

    /// Accounts `a` (IMAP), `b` (Gmail) and `c` (IMAP), `active` shown last.
    fn settings(active: &str) -> crate::settings::Settings {
        let mut settings = crate::settings::Settings::default();
        for (id, gmail) in [("a", false), ("b", true), ("c", false)] {
            let email = format!("{id}@example.com");
            let servers = (!gmail).then(|| imap_servers(&email));
            settings.accounts.push(account(id, &email, servers));
        }
        settings.active = active.to_string();
        settings
    }

    fn chosen(settings: &crate::settings::Settings, gmail: bool) -> Option<&str> {
        launch_account(settings, gmail).map(|a| a.id.as_str())
    }

    #[test]
    fn the_account_shown_last_is_read_ahead() {
        assert_eq!(chosen(&settings("c"), false), Some("c"));
        assert_eq!(chosen(&settings("b"), true), Some("b"));
    }

    #[test]
    fn without_gmail_set_up_the_first_other_account_on_is_read() {
        // Gmail's sign-in is not built in: its account cannot be shown.
        assert_eq!(chosen(&settings("b"), false), Some("a"));
        let mut off = settings("sample");
        off.off_accounts.insert("a".to_string());
        assert_eq!(chosen(&off, false), Some("c"));
    }

    #[test]
    fn no_guess_when_the_window_may_choose_otherwise() {
        // No account shown last (the sample mail, say): which one comes is the window's
        // choice, which may be Gmail's.
        assert_eq!(chosen(&settings("sample"), true), None);
    }
}

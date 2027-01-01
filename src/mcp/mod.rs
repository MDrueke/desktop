//! Nimbra's MCP server: how assistants (Claude, Cursor, VS Code…) read the user's mail and,
//! where the user allows it, write drafts and send them.
//!
//! The app is the server, so the engine keeps one owner: its sign-ins, stores and
//! connections are the app's, never a second process's. An assistant starts the
//! `nimbra-mcp` helper (`src/bin`), which passes MCP's bytes to this app over a socket
//! only the user can open (a named pipe on Windows). Here a tokio runtime on its own thread
//! accepts each connection, checks who is on the other end, asks the user the first time an
//! assistant connects, and serves the tools (`tools`) with the official SDK (`rmcp`).
//!
//! Off unless the user turns it on, and then each account allows nothing until the user
//! gives it a level (`access`). Anything that needs the user goes to the main thread as an
//! `integration::Event`, and the server waits for the answer; the main thread never waits
//! for the server.

pub mod access;
pub mod choices;
pub mod connect;
#[cfg(test)]
mod demo;
mod drafts;
mod files;
mod filters;
pub mod local;
mod notes;
pub(crate) mod peer;
pub mod place;
pub mod relay;
pub mod settings_json;
pub mod setup;
pub mod show;
pub mod suggest;
#[cfg(test)]
mod tests;
mod views;
// Also how the writing help (`ai::context`) reads mail.
pub(crate) mod text;
mod tools;
mod write;

pub use drafts::same_text;
pub use write::{Said, says};

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::channel::oneshot;
use nimbra_core::mail;
use nimbra_core::protection::Protection;
use nimbra_core::settings::{AccountRef, Settings};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::integration::{self, Event};
use crate::smart_mailboxes::SmartMailbox;

/// A signed-in account, as the tools need it.
pub struct Linked {
    pub id: String,
    pub email: String,
    /// gmail, microsoft, imap or jmap.
    pub kind: &'static str,
    pub client: Arc<mail::Client>,
    /// The account as Settings has it (its aliases, names), and Settings (signatures,
    /// whether replies quote), for writing drafts as the composer would.
    pub account: AccountRef,
    pub settings: Arc<Settings>,
    /// What a new message from it starts asking for (`Nimbra::new_protection`).
    pub protection: Protection,
    /// The drafts of this account the user has set to go out later. They go as the user
    /// left them, with nobody asked again: assistants keep their hands off them.
    pub scheduled: Vec<String>,
    /// The colour it is told apart by in lists (`Nimbra::account_color`).
    pub color: Option<String>,
    /// The mail that waits in its Screener.
    pub waiting: Vec<nimbra_core::listing::Row>,
    /// What the scam check says of those who wait, by their address (bare, lowercase).
    pub warnings: Vec<(String, choices::ChoiceWarning)>,
    /// Its kept mail, whose files `search_files` lists; none before it is open.
    pub kept: Option<Arc<nimbra_core::mailstore::MailStore>>,
}

impl Linked {
    /// What the scam check says of the mail waiting from this address, if anything.
    fn warning(&self, address: &str) -> Option<&choices::ChoiceWarning> {
        let address = mail::address_of(address).trim().to_lowercase();
        let found = self.warnings.iter().find(|(from, _)| *from == address);
        found.map(|(_, warning)| warning)
    }
}

/// An assistant's draft it wants sent, for the user to look at in Nimbra. The answer is
/// what the assistant is told: queued (with how long it can still be undone), or why not.
/// Dropped unanswered: the user said no.
pub struct SendAsked {
    pub client: String,
    pub account: String,
    pub email: String,
    pub draft: mail::Draft,
    /// What the draft in Drafts said when it was asked about (`says`), without what the user
    /// changed in the conversation: saying something else now, it has changed since.
    pub was: Said,
    /// It says more than what is in Drafts: changes made in the conversation.
    pub edited: bool,
    /// The question is whether to delete it, not to send it.
    pub delete: bool,
    /// When the assistant stops waiting (`SEND_WAIT` after it asked, not after the question
    /// opened): a yes after it does nothing.
    pub until: std::time::Instant,
    /// The user's yes (in words) or why not. Once it is dropped, nobody waits any more.
    pub answer: oneshot::Sender<Result<String, String>>,
    /// After a yes to send: what became of it once its Undo delay ended. Dropped untold when
    /// the answer was not a yes, or the question was to delete.
    pub ended: oneshot::Sender<SendEnded>,
}

/// What became of a message the user said yes to (`SendAsked::ended`).
#[derive(Clone, Debug, PartialEq)]
pub enum SendEnded {
    /// Its Undo delay is over: it is on its way, as anything sent here.
    Left,
    /// The user pressed Undo: it is still a draft, under this id now.
    Back(String),
}

/// An assistant's draft the user opens in Nimbra from the conversation.
pub struct OpenAsked {
    pub account: String,
    pub draft: mail::Draft,
    /// It says more than what is in Drafts: changes made in the conversation.
    pub edited: bool,
    pub answer: oneshot::Sender<Result<(), String>>,
}

/// A file of an email the user opens from the conversation.
pub struct PreviewAsked {
    pub account: String,
    pub name: String,
    pub bytes: Vec<u8>,
}

/// A filter an assistant wants made or deleted, for the user to look at in Nimbra. Only a
/// `true` does it, and the server does it then. Dropped unanswered: the user said no.
pub struct FilterAsked {
    pub client: String,
    pub email: String,
    /// As it is saved (`nimbra_core::filters::checked`): what is shown is what is made.
    pub filter: nimbra_core::filters::Filter,
    /// Delete it, rather than make it.
    pub delete: bool,
    /// The account's labels and folders, to name those of the filter.
    pub labels: Vec<mail::Label>,
    /// When the assistant stops waiting (`SEND_WAIT` after it asked): a yes after it does
    /// nothing.
    pub until: std::time::Instant,
    pub answer: oneshot::Sender<bool>,
}

/// Asks the user about a filter in Nimbra, and waits for the answer.
#[cfg(not(test))]
pub async fn ask_filter(
    asked: FilterAsked,
    answered: oneshot::Receiver<bool>,
) -> Result<(), String> {
    integration::post(Event::McpFilter(Box::new(asked)));
    filter_answer(tokio::time::timeout(SEND_WAIT, answered).await)
}

/// Tests' user: what they answer (None: nothing, closing the sheet), and the filters they
/// were asked about, with whether to delete each.
#[cfg(test)]
pub static TEST_FILTER_USER: Mutex<FilterUser> = Mutex::new((None, Vec::new()));
#[cfg(test)]
type FilterUser = (Option<bool>, Vec<(String, bool)>);

#[cfg(test)]
pub async fn ask_filter(
    asked: FilterAsked,
    answered: oneshot::Receiver<bool>,
) -> Result<(), String> {
    {
        let mut user = TEST_FILTER_USER
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        user.1.push((asked.filter.query.clone(), asked.delete));
        match user.0 {
            Some(yes) => drop(asked.answer.send(yes)),
            None => drop(asked.answer),
        }
    }
    filter_answer(tokio::time::timeout(SEND_WAIT, answered).await)
}

/// What an assistant wants set up (`setup`), for the user to look at in Nimbra. The server
/// keeps a smart mailbox on a `true`; the app has changed the setting by then. Dropped
/// unanswered: the user said no.
pub struct SetupAsked {
    pub client: String,
    pub what: Setup,
    /// When the assistant stops waiting (`SEND_WAIT` after it asked): a yes after it does
    /// nothing.
    pub until: std::time::Instant,
    pub answer: oneshot::Sender<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Setup {
    AddMailbox(SmartMailbox),
    ChangeMailbox {
        /// The name it has until then.
        was: String,
        to: SmartMailbox,
    },
    DeleteMailbox(SmartMailbox),
    /// `from` and `to` are places in the setting's `values`.
    Setting {
        knob: setup::Knob,
        from: usize,
        to: usize,
    },
    /// Those of the settings JSON, changed together.
    Settings(Vec<settings_json::SettingChange>),
}

/// Asks the user about it in Nimbra, and waits for the answer.
#[cfg(not(test))]
async fn ask_setup(asked: SetupAsked, answered: oneshot::Receiver<bool>) -> Result<(), String> {
    integration::post(Event::McpSetup(Box::new(asked)));
    filter_answer(tokio::time::timeout(SEND_WAIT, answered).await)
}

/// Tests' user: what they answer (None: nothing, closing the sheet), and what they were
/// asked about.
#[cfg(test)]
pub static TEST_SETUP_USER: Mutex<(Option<bool>, Vec<Setup>)> = Mutex::new((None, Vec::new()));

#[cfg(test)]
async fn ask_setup(asked: SetupAsked, answered: oneshot::Receiver<bool>) -> Result<(), String> {
    {
        let mut user = TEST_SETUP_USER
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        user.1.push(asked.what);
        match user.0 {
            Some(yes) => drop(asked.answer.send(yes)),
            None => drop(asked.answer),
        }
    }
    filter_answer(tokio::time::timeout(SEND_WAIT, answered).await)
}

fn filter_answer<E>(answer: Result<Result<bool, oneshot::Canceled>, E>) -> Result<(), String> {
    match answer {
        Ok(Ok(true)) => Ok(()),
        Ok(Ok(false)) => {
            Err("Nimbra can't ask the user about it right now: try again in a moment".into())
        }
        Ok(Err(_)) => Err("the user didn't agree (declined in Nimbra)".into()),
        Err(_) => Err("the user didn't answer in Nimbra, so nothing was changed".into()),
    }
}

/// A conversation on screen in Nimbra, for `get_open`: the account it is in (Nimbra's id,
/// never shown to an assistant), its thread id and its subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub account: String,
    pub thread: String,
    pub subject: String,
}

/// What the user has on screen in Nimbra, as an assistant may ask (`get_open`): the
/// conversation open in the window they used last, and the rows picked in the list. Asked
/// at the moment, never followed or kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnScreen {
    /// In a message window of its own (the one used last), else in the main window's reader.
    pub open: Option<Shown>,
    /// True when `open` is in a message window of its own.
    pub in_own_window: bool,
    /// Two or more rows picked in the list.
    pub picked: Vec<Shown>,
}

/// How long to wait for the main thread to name the accounts.
#[cfg(not(test))]
const ACCOUNTS_WAIT: Duration = Duration::from_secs(10);
/// How long the user has to look at a message an assistant wants to send, or a filter it
/// wants to make or delete.
pub const SEND_WAIT: Duration = Duration::from_secs(300);
/// How long the user has to answer whether an assistant may connect.
const PAIRING_WAIT: Duration = Duration::from_secs(120);
/// How long a new connection has to say hello.
const GREETING_WAIT: Duration = Duration::from_secs(5);

/// The signed-in accounts, from the app (which holds their connections).
#[cfg(not(test))]
pub async fn accounts() -> Result<Vec<Linked>, String> {
    let (answer, answered) = oneshot::channel();
    integration::post(Event::McpAccounts(answer));
    match tokio::time::timeout(ACCOUNTS_WAIT, answered).await {
        Ok(Ok(accounts)) => Ok(accounts),
        _ => Err("Nimbra is busy: try again in a moment".into()),
    }
}

/// What the user has on screen, from the app (`Nimbra::on_screen`).
#[cfg(not(test))]
pub async fn on_screen() -> Result<OnScreen, String> {
    let (answer, answered) = oneshot::channel();
    integration::post(Event::McpOnScreen(answer));
    match tokio::time::timeout(ACCOUNTS_WAIT, answered).await {
        Ok(Ok(shown)) => Ok(shown),
        _ => Err("Nimbra is busy: try again in a moment".into()),
    }
}

/// Tests' screen.
#[cfg(test)]
pub static TEST_ON_SCREEN: Mutex<Option<OnScreen>> = Mutex::new(None);

#[cfg(test)]
pub async fn on_screen() -> Result<OnScreen, String> {
    Ok(TEST_ON_SCREEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .unwrap_or_default())
}

/// Tests' accounts: (id, email, connection).
#[cfg(test)]
pub static TEST_ACCOUNTS: Mutex<Vec<(String, String, Arc<mail::Client>)>> = Mutex::new(Vec::new());

/// Tests' kept mail, by account id.
#[cfg(test)]
pub static TEST_KEPT: Mutex<Option<HashMap<String, Arc<nimbra_core::mailstore::MailStore>>>> =
    Mutex::new(None);

/// Tests' drafts set to go out later, in every account.
#[cfg(test)]
pub static TEST_SCHEDULED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Tests' mail that waits in the Screener, by account id.
#[cfg(test)]
pub static TEST_WAITING: Mutex<Vec<(String, nimbra_core::listing::Row)>> = Mutex::new(Vec::new());

/// Tests' scam check, by the address of who waits.
#[cfg(test)]
pub static TEST_WARNINGS: Mutex<Vec<(String, choices::ChoiceWarning)>> = Mutex::new(Vec::new());

/// Tests' accounts the user named and gave a colour: (id, name, colour).
#[cfg(test)]
pub static TEST_LOOKS: Mutex<Vec<(&str, &str, &str)>> = Mutex::new(Vec::new());

#[cfg(test)]
fn test_look(id: &str) -> (String, Option<String>) {
    let looks = TEST_LOOKS.lock().unwrap_or_else(PoisonError::into_inner);
    let look = looks.iter().find(|(account, _, _)| *account == id);
    look.map_or_else(Default::default, |(_, name, color)| {
        (name.to_string(), Some(color.to_string()))
    })
}

/// The end-to-end tests share the accounts and levels: one at a time.
#[cfg(test)]
pub async fn tests_serial() -> tokio::sync::MutexGuard<'static, ()> {
    static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    SERIAL.lock().await
}

#[cfg(test)]
pub async fn accounts() -> Result<Vec<Linked>, String> {
    Ok(TEST_ACCOUNTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .map(|(id, email, client)| Linked {
            id: id.clone(),
            email: email.clone(),
            kind: "imap",
            client: client.clone(),
            account: serde_json::from_value(serde_json::json!({
                "id": id,
                "email": email,
                "nickname": test_look(id).0,
            }))
            .expect("an account"),
            settings: Arc::new(Settings::default()),
            protection: Protection::default(),
            scheduled: TEST_SCHEDULED
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
            color: test_look(id).1,
            waiting: TEST_WAITING
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .iter()
                .filter(|(account, _)| account == id)
                .map(|(_, row)| row.clone())
                .collect(),
            warnings: TEST_WARNINGS
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
            kept: TEST_KEPT
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
                .and_then(|kept| kept.get(id).cloned()),
        })
        .collect())
}

/// The running server, to stop it.
struct Running {
    stop: tokio::sync::watch::Sender<bool>,
    /// Which start this is: a server that ends on its own clears only its own mark.
    started: u64,
}

fn running() -> &'static Mutex<Option<Running>> {
    static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
    &RUNNING
}

/// Starts the server if assistants are turned on and it isn't running. From any thread;
/// returns at once.
pub fn start_if_on() {
    if access::turned_on() {
        start();
    }
}

/// Whether this Nimbra shows sample mail (`NIMBRA_DEMO`, `NIMBRA_SCREEN`): it has no
/// accounts to offer and must not take the socket from the Nimbra the user runs.
pub(crate) fn sample_mail() -> bool {
    std::env::var_os("NIMBRA_DEMO").is_some()
        || std::env::var_os("NIMBRA_SCREEN").is_some_and(|screen| !screen.is_empty())
}

/// Starts the server if it isn't running. Never with sample mail (`sample_mail`).
pub fn start() {
    if sample_mail() {
        return;
    }
    start_serving(serve);
}

/// Runs `serve` on a thread of its own unless a server is running. When it ends on its
/// own (it couldn't listen, or the levels couldn't be read), it is no longer running, so
/// the next start tries again.
fn start_serving<F, Serving>(serve: F)
where
    F: FnOnce(tokio::sync::watch::Receiver<bool>) -> Serving + Send + 'static,
    Serving: std::future::Future<Output = ()>,
{
    static STARTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut mark = running().lock().unwrap_or_else(PoisonError::into_inner);
    if mark.is_some() {
        return;
    }
    let started = STARTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (stop, stopped) = tokio::sync::watch::channel(false);
    let spawned = std::thread::Builder::new()
        .name("nimbra-mcp".into())
        .spawn(move || {
            match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .max_blocking_threads(8)
                .thread_name("nimbra-mcp-worker")
                .enable_all()
                .build()
            {
                Ok(runtime) => {
                    runtime.block_on(serve(stopped));
                    // Calls still running end with the runtime.
                    runtime.shutdown_timeout(Duration::from_secs(2));
                }
                Err(error) => eprintln!("nimbra: assistants: {error}"),
            }
            // Ended without `stop` (which takes the mark first): this start's mark goes,
            // never a newer one's.
            let mut running = running().lock().unwrap_or_else(PoisonError::into_inner);
            if running.as_ref().is_some_and(|r| r.started == started) {
                *running = None;
            }
        });
    if spawned.is_ok() {
        *mark = Some(Running { stop, started });
    }
}

/// Stops the server and ends every assistant's connection.
pub fn stop() {
    if let Some(running) = running()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    {
        running.stop.send_replace(true);
    }
}

async fn serve(mut stopped: tokio::sync::watch::Receiver<bool>) {
    // The levels, before any connection needs them (opens the store: may block).
    match tokio::task::spawn_blocking(access::load).await {
        Ok(Ok(_)) => {}
        Ok(Err(error)) => return eprintln!("nimbra: assistants: {error:#}"),
        Err(_) => return,
    }
    // Turned off and on again quickly, the last server may still be letting go of the
    // socket: tried again for a moment before giving up.
    let mut tries = 0;
    let listener = loop {
        match peer::Listener::bind() {
            Ok(listener) => break listener,
            Err(_) if tries < 5 && !*stopped.borrow() => {
                tries += 1;
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            Err(error) => return eprintln!("nimbra: assistants: {error:#}"),
        }
    };
    loop {
        tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok(connection) => {
                    let stopped = stopped.clone();
                    tokio::spawn(connected(connection, stopped));
                }
                Err(error) => {
                    eprintln!("nimbra: assistants: {error}");
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            },
            _ = stopped.changed() => break,
        }
    }
    listener.close();
}

/// One assistant's connection, from hello to hang-up.
async fn connected(
    mut connection: peer::Connection,
    mut stopped: tokio::sync::watch::Receiver<bool>,
) {
    let mut hello = [0u8; 5];
    let said = tokio::time::timeout(GREETING_WAIT, connection.stream.read_exact(&mut hello)).await;
    if !matches!(said, Ok(Ok(_))) || &hello[..4] != place::GREETING {
        return;
    }
    let refusal = if hello[4] != place::VERSION {
        Some(place::UNKNOWN_VERSION)
    } else if !connection.trusted {
        Some(place::NOT_TRUSTED)
    } else if !access::turned_on() {
        Some(place::TURNED_OFF)
    } else if !allowed(&connection.client).await {
        Some(place::NOT_ALLOWED)
    } else {
        None
    };
    let client = connection.client.clone();
    let answer = refusal.unwrap_or(place::ACCEPTED);
    if connection.stream.write_all(&[answer]).await.is_err() || refusal.is_some() {
        let _ = connection.stream.shutdown().await;
        return;
    }
    let seen = client.clone();
    tokio::task::spawn_blocking(move || {
        let now = access::now_ms();
        let _ = access::change(|access| {
            if let Some(c) = access.clients.iter_mut().find(|c| c.name == seen) {
                c.seen_ms = now;
            }
        });
    });
    integration::post(Event::McpConnected {
        client: client.clone(),
        on: true,
    });
    use rmcp::ServiceExt;
    match tools::Tools::new(&client).serve(connection.stream).await {
        Ok(service) => {
            tokio::select! {
                _ = service.waiting() => {}
                _ = stopped.changed() => {}
            }
        }
        Err(error) => eprintln!("nimbra: assistants: {client}: {error}"),
    }
    integration::post(Event::McpConnected { client, on: false });
}

/// Whether the user allows this assistant, asking them the first time it connects. One
/// question per assistant: its other connections meanwhile (an assistant may connect more
/// than once as it starts) wait for the same answer.
async fn allowed(client: &str) -> bool {
    if let Some(answer) = access::loaded().and_then(|a| a.allowed(client)) {
        return answer;
    }
    type Asking = HashMap<String, tokio::sync::watch::Receiver<Option<bool>>>;
    static ASKING: Mutex<Option<Asking>> = Mutex::new(None);
    let mut waiting = {
        let mut asking = ASKING.lock().unwrap_or_else(PoisonError::into_inner);
        let asking = asking.get_or_insert_with(HashMap::new);
        match asking.get(client) {
            Some(waiting) => waiting.clone(),
            None => {
                let (tell, waiting) = tokio::sync::watch::channel(None);
                asking.insert(client.to_string(), waiting.clone());
                tokio::spawn(ask(client.to_string(), tell));
                waiting
            }
        }
    };
    return match tokio::time::timeout(PAIRING_WAIT, waiting.wait_for(Option::is_some)).await {
        Ok(Ok(answer)) => (*answer).unwrap_or(false),
        // Nobody answered: no, and asked again next time.
        _ => false,
    };

    /// Asks the user, records the answer, and tells everyone waiting for it.
    async fn ask(client: String, tell: tokio::sync::watch::Sender<Option<bool>>) {
        let (answer, answered) = oneshot::channel();
        integration::post(Event::McpPair {
            client: client.clone(),
            answer,
        });
        let allowed = match tokio::time::timeout(PAIRING_WAIT, answered).await {
            Ok(Ok(allowed)) => Some(allowed),
            _ => None,
        };
        if let Some(allowed) = allowed {
            let name = client.clone();
            let _ = tokio::task::spawn_blocking(move || {
                let now = access::now_ms();
                access::change(|access| {
                    access.clients.retain(|c| c.name != name);
                    access.clients.push(access::Client {
                        name,
                        allowed,
                        answered_ms: now,
                        seen_ms: 0,
                    });
                })
            })
            .await;
        }
        ASKING
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert_with(HashMap::new)
            .remove(&client);
        // No answer (the sheet was closed): a no for now.
        tell.send_replace(Some(allowed.unwrap_or(false)));
    }
}

/// The signed-in accounts as the tools need them: answered on the main thread, which holds
/// the connections.
pub fn linked(
    settings: &Settings,
    client_for: impl Fn(&str) -> Option<Arc<mail::Client>>,
    protection: impl Fn(&str) -> Protection,
    scheduled: impl Fn(&str) -> Vec<String>,
    kept: impl Fn(&str) -> Option<Arc<nimbra_core::mailstore::MailStore>>,
    color: impl Fn(&str) -> Option<String>,
    waiting: impl Fn(
        &str,
    ) -> (
        Vec<nimbra_core::listing::Row>,
        Vec<(String, choices::ChoiceWarning)>,
    ),
) -> Vec<Linked> {
    use nimbra_core::accounts::Kind;
    let shared = Arc::new(settings.clone());
    settings
        .on_accounts()
        .filter_map(|account| {
            let kind = match account.kind() {
                Kind::Gmail => "gmail",
                Kind::Microsoft => "microsoft",
                Kind::Imap => "imap",
                Kind::Jmap => "jmap",
            };
            let (waiting, warnings) = waiting(&account.id);
            Some(Linked {
                id: account.id.clone(),
                email: account.email.clone(),
                kind,
                client: client_for(&account.id)?,
                account: account.clone(),
                settings: shared.clone(),
                protection: protection(&account.id),
                scheduled: scheduled(&account.id),
                color: color(&account.id),
                waiting,
                warnings,
                kept: kept(&account.id),
            })
        })
        .collect()
}

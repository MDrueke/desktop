//! What the user does to mail from the view of emails (`mail.html`) with Nimbra asking first,
//! in its small window (`send_window`): leave a mailing list, accept or block someone who
//! writes for the first time, and, in apps that would ask with the raw call, archive or
//! snooze. The tools here only open the question and hear what came of it: nothing changes
//! before the user's yes in Nimbra, which an assistant can't give.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use futures::channel::oneshot;
use nimbra_core::mail::{self, Change};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::service::RequestContext;
use rmcp::{Json, RoleServer, tool, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use super::Linked;
use super::access::{self, Level};
use super::show::{self, ThreadRef};
use super::text;
use super::tools::{Tools, blocking, date, within_limit};
use super::views;
use super::write::{ANSWER_WAIT, change_each};
use crate::integration::{self, Event};

/// The most threads one question is about.
const MOST_ASKED: usize = 200;
/// The most threads looked at for a list to leave, in one call.
const MOST_LOOKED_AT: usize = 20;

/// What the question is about.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Archive,
    /// Back in the inbox, and no longer snoozed.
    Inbox,
    /// Until then.
    Snooze(i64),
    /// Leaves the list, by asking this site.
    Unsubscribe(String),
    LetIn,
    Block,
}

/// A question about mail, for the user to answer in Nimbra. `true` is the yes: Nimbra has
/// then let the sender in or blocked them, where that was the question; the server does the
/// rest. Dropped unanswered: the user said no.
pub struct ChoiceAsked {
    pub choice: Choice,
    /// The account of the first thread (its id), and the addresses of them all.
    pub account: String,
    pub emails: Vec<String>,
    /// Who the mail is from: name and address, each once.
    pub people: Vec<(String, String)>,
    /// To accept someone whose mail looks like a scam: why it does.
    pub warning: Option<ChoiceWarning>,
    /// When the card stops waiting (`SEND_WAIT` after it asked): a yes after it does nothing.
    pub until: std::time::Instant,
    pub answer: oneshot::Sender<Result<(), String>>,
}

/// What Nimbra's scam check says of someone who writes for the first time.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceWarning {
    /// Dangerous, rather than only suspicious.
    pub strong: bool,
    /// What to think of it, then on the next line why, in the user's language.
    pub why: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct ChoiceIn {
    /// archive, inbox, snooze, unsubscribe, accept or block.
    pub change: String,
    /// The threads; one alone to unsubscribe, accept or block.
    pub threads: Vec<ThreadRef>,
    /// For snooze: when they come back, as snooze_threads takes it.
    #[serde(default)]
    pub until: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ChoiceId {
    /// As ask_to_change gave it.
    pub id: u64,
}

#[derive(Clone, Serialize, JsonSchema)]
pub struct ChoiceOut {
    pub id: u64,
    /// asked: the user is looking at it in Nimbra. done: they said yes. no: they didn't.
    /// failed: they did, and it couldn't be done (why).
    pub state: &'static str,
    /// The threads it was done to.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changed: Vec<ThreadRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// When snoozed threads come back (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ListsIn {
    pub threads: Vec<ThreadRef>,
}

#[derive(Serialize, JsonSchema)]
pub struct ListsOut {
    /// Those from a list that takes the user off when Nimbra asks it, without a page to open.
    pub threads: Vec<ThreadRef>,
}

/// Who asked, and what came of it, by question.
type Asked = HashMap<(String, u64), watch::Receiver<ChoiceOut>>;
static ASKED: LazyLock<Mutex<Asked>> = LazyLock::new(Default::default);

/// Tests' user, who takes the questions there instead of a window.
#[cfg(test)]
pub(super) static TEST_CHOICES: Mutex<Option<tokio::sync::mpsc::UnboundedSender<ChoiceAsked>>> =
    Mutex::new(None);

/// Shows the user a question about mail, in Nimbra.
fn show_choice(asked: ChoiceAsked) {
    #[cfg(test)]
    if let Some(user) = &*TEST_CHOICES.lock().unwrap() {
        let _ = user.send(asked);
        return;
    }
    integration::post(Event::McpChoice(Box::new(asked)));
}

/// Asks the list itself to take the user off.
#[cfg(not(test))]
fn leave(link: &str) -> anyhow::Result<()> {
    nimbra_core::unsubscribe::leave(link)
}

/// Tests' lists, which nothing is asked of: the links left.
#[cfg(test)]
pub(super) static TEST_LEFT: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[cfg(test)]
fn leave(link: &str) -> anyhow::Result<()> {
    TEST_LEFT.lock().unwrap().push(link.into());
    Ok(())
}

/// The list a thread is from, if Nimbra can ask it to take the user off: its link, from the
/// latest message received.
fn list_of(messages: &[mail::Message]) -> Option<String> {
    let latest = messages.iter().rev().find(|m| !m.draft)?;
    latest.unsubscribe.clone().filter(|_| latest.one_click)
}

fn site_of(link: &str) -> Option<String> {
    Some(url::Url::parse(link).ok()?.host_str()?.to_string())
}

/// The threads of each account together, in the order asked.
fn by_account(threads: &[ThreadRef]) -> Vec<(String, Vec<String>)> {
    let mut accounts: Vec<(String, Vec<String>)> = Vec::new();
    for ThreadRef { account, thread_id } in threads {
        let account = account.trim().to_ascii_lowercase();
        let ids = match accounts.iter_mut().find(|(a, _)| *a == account) {
            Some((_, ids)) => ids,
            None => {
                accounts.push((account, Vec::new()));
                &mut accounts.last_mut().expect("just added").1
            }
        };
        if !ids.contains(thread_id) {
            ids.push(thread_id.clone());
        }
    }
    accounts
}

/// Carries out a yes. What was done, and why not the rest.
async fn carry_out(
    choice: Choice,
    accounts: Vec<(Linked, Vec<String>)>,
    link: Option<String>,
) -> (Vec<ThreadRef>, Option<String>) {
    let (mut changed, mut why) = (Vec::new(), None);
    for (linked, ids) in accounts {
        let done = match &choice {
            // Nimbra did it with the yes.
            Choice::LetIn | Choice::Block => Ok((ids, None)),
            Choice::Unsubscribe(_) => {
                let link = link.clone().unwrap_or_default();
                blocking(move || leave(&link)).await.map(|()| (ids, None))
            }
            Choice::Archive => {
                let client = linked.client.clone();
                blocking(move || {
                    Ok(change_each(&ids, |ids| {
                        client.change_many(ids, Change::Archive)
                    }))
                })
                .await
                .map(|out| (out.changed, out.errors.into_iter().next()))
            }
            Choice::Inbox => show::snooze(&linked, ids, None)
                .await
                .map(|out| (out.changed, out.errors.into_iter().next())),
            Choice::Snooze(until) => show::snooze(&linked, ids, Some(*until))
                .await
                .map(|out| (out.changed, out.errors.into_iter().next())),
        };
        match done {
            Ok((ids, error)) => {
                changed.extend(ids.into_iter().map(|thread_id| ThreadRef {
                    account: linked.email.clone(),
                    thread_id,
                }));
                why = why.or(error);
            }
            Err(error) => why = why.or(Some(error)),
        }
    }
    (changed, why)
}

#[tool_router(router = choices_router, vis = "pub(super)")]
impl Tools {
    #[tool(
        description = "Opens Nimbra's window on a change to mail the user pressed in a view, for them to say yes or no there. Only for Nimbra's own views: change_threads and snooze_threads are yours.",
        annotations(read_only_hint = true, open_world_hint = false),
        meta = views::for_views()
    )]
    async fn ask_to_change(
        &self,
        Parameters(input): Parameters<ChoiceIn>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<ChoiceOut>, String> {
        let ids: Vec<&str> = input.threads.iter().map(|t| t.thread_id.as_str()).collect();
        let detail = format!("{} {}", input.change, ids.join(" "));
        let account = input.threads.first().map(|t| t.account.clone());
        let result = async {
            if !views::shown_by(&context) {
                return Err("only for Nimbra's own views: use change_threads".to_string());
            }
            if ids.is_empty() || ids.len() > MOST_ASKED {
                return Err(format!("give 1 to {MOST_ASKED} threads"));
            }
            let one = ["unsubscribe", "accept", "block"].contains(&input.change.as_str());
            if one && ids.len() > 1 {
                return Err(format!("{} takes one thread at a time", input.change));
            }
            let mut accounts = Vec::new();
            let mut people: Vec<(String, String)> = Vec::new();
            for (account, ids) in by_account(&input.threads) {
                let linked = self.account(&account, Level::Triage).await?;
                within_limit(&linked.email, "change", 30)?;
                let (client, asked) = (linked.client.clone(), ids.clone());
                let found = blocking(move || client.summaries(&asked, false)).await?;
                for (id, summary) in ids.iter().zip(found) {
                    let s = summary.ok_or_else(|| format!("there is no thread {id}"))?;
                    let person = (text::clean(s.sender.trim()), s.sender_address);
                    if !people.iter().any(|(_, a)| *a == person.1) {
                        people.push(person);
                    }
                }
                accounts.push((linked, ids));
            }
            let (first, first_ids) = &accounts[0];
            let (mut link, mut warning) = (None, None);
            let choice = match input.change.as_str() {
                "archive" => Choice::Archive,
                "inbox" => Choice::Inbox,
                "snooze" => {
                    let until = input.until.as_deref().ok_or("until when?")?;
                    Choice::Snooze(show::until_of(until, access::now_ms())?)
                }
                "unsubscribe" => {
                    let (client, id) = (first.client.clone(), first_ids[0].clone());
                    let messages = blocking(move || client.thread(&id)).await?;
                    link = list_of(&messages);
                    let site = link.as_deref().and_then(site_of);
                    Choice::Unsubscribe(site.ok_or("Nimbra can't ask that list by itself")?)
                }
                "accept" | "block" => {
                    // Whoever waits, as the Screener has them: the thread's latest message may
                    // be someone else's.
                    let waits = |row: &&nimbra_core::listing::Row| {
                        row.id.as_deref().map(mail::thread_of_row) == Some(&first_ids[0])
                    };
                    let row = first.waiting.iter().find(waits);
                    let row = row.ok_or("nobody waits for an answer there any more")?;
                    let name = text::clean(row.sender.trim());
                    people = vec![(name, row.sender_address.clone())];
                    if input.change == "accept" {
                        warning = first.warning(&row.sender_address).cloned();
                        Choice::LetIn
                    } else {
                        Choice::Block
                    }
                }
                other => return Err(format!("{other} is not a change")),
            };
            Ok(Json(self.ask_choice(
                choice,
                accounts,
                (people, warning),
                link,
            )))
        }
        .await;
        let account = account.unwrap_or_default();
        let result = self.logged("ask_to_change", &account, detail, result);
        views::answered(&context, result)
    }

    #[tool(
        description = "What the user answered in Nimbra to ask_to_change. Only for Nimbra's own views.",
        annotations(read_only_hint = true, open_world_hint = false),
        meta = views::for_views()
    )]
    async fn change_answer(
        &self,
        Parameters(input): Parameters<ChoiceId>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<ChoiceOut>, String> {
        if !views::shown_by(&context) {
            return Err("only for Nimbra's own views: use change_threads".into());
        }
        let told = {
            let asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
            asked.get(&(self.client.to_string(), input.id)).cloned()
        };
        let told = told.ok_or("nothing was asked under that id".to_string());
        let mut told = views::answered(&context, told)?;
        let _ = tokio::time::timeout(ANSWER_WAIT, told.wait_for(|a| a.state != "asked")).await;
        let answer = told.borrow().clone();
        Ok(Json(answer))
    }

    #[tool(
        description = "Which of these threads come from a mailing list Nimbra can ask to take the user off, without opening a page. Only for Nimbra's own views.",
        annotations(read_only_hint = true, open_world_hint = false),
        meta = views::for_views()
    )]
    async fn find_lists(
        &self,
        Parameters(input): Parameters<ListsIn>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<ListsOut>, String> {
        let detail = format!("{} threads", input.threads.len());
        let result = async {
            if !views::shown_by(&context) {
                return Err("only for Nimbra's own views: they show it to the user".to_string());
            }
            if input.threads.len() > MOST_LOOKED_AT {
                return Err(format!("give at most {MOST_LOOKED_AT} threads"));
            }
            let mut threads = Vec::new();
            for (account, ids) in by_account(&input.threads) {
                let linked = self.account(&account, Level::Triage).await?;
                for thread_id in ids {
                    // As show_mail's reads: the user's own mail keeps up.
                    if within_limit(&linked.email, "show", 60).is_err() {
                        break;
                    }
                    let (client, id) = (linked.client.clone(), thread_id.clone());
                    let link = match blocking(move || client.thread(&id)).await {
                        Ok(messages) => list_of(&messages),
                        Err(_) => None,
                    };
                    if link.as_deref().and_then(site_of).is_some() {
                        threads.push(ThreadRef {
                            account: linked.email.clone(),
                            thread_id,
                        });
                    }
                }
            }
            Ok(Json(ListsOut { threads }))
        }
        .await;
        let result = self.logged("find_lists", "", detail, result);
        views::answered(&context, result)
    }
}

impl Tools {
    /// Opens Nimbra's question for the view, which hears what came of it from
    /// `change_answer`.
    fn ask_choice(
        &self,
        choice: Choice,
        accounts: Vec<(Linked, Vec<String>)>,
        (people, warning): (Vec<(String, String)>, Option<ChoiceWarning>),
        link: Option<String>,
    ) -> ChoiceOut {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let until = match &choice {
            Choice::Snooze(until) => Some(date(*until)),
            _ => None,
        };
        let out = move |state, changed, why: Option<String>| ChoiceOut {
            id,
            state,
            changed,
            why: why.map(|why| views::for_card(&why)),
            until: until.clone(),
        };
        let asked = out("asked", Vec::new(), None);
        let (tell, told) = watch::channel(asked.clone());
        {
            let mut all = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
            // Those answered a while ago have nobody left to ask about them.
            if all.len() > 100 {
                all.retain(|_, told| told.borrow().state == "asked");
            }
            all.insert((self.client.to_string(), id), told);
        }
        let (answer, answered) = oneshot::channel();
        show_choice(ChoiceAsked {
            choice: choice.clone(),
            account: accounts[0].0.id.clone(),
            emails: accounts.iter().map(|(l, _)| l.email.clone()).collect(),
            people,
            warning,
            until: std::time::Instant::now() + super::SEND_WAIT,
            answer,
        });
        tokio::spawn(async move {
            let answer = match tokio::time::timeout(super::SEND_WAIT, answered).await {
                Ok(Ok(Ok(()))) => match carry_out(choice, accounts, link).await {
                    (changed, why) if changed.is_empty() => out("failed", changed, why),
                    (changed, why) => out("done", changed, why),
                },
                Ok(Ok(Err(why))) => out("failed", Vec::new(), Some(why)),
                // The question closed: the user's no.
                _ => out("no", Vec::new(), None),
            };
            let _ = tell.send(answer);
        });
        asked
    }
}

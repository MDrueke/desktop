//! The mail kept on this Mac: each account's encrypted mail database
//! (`nimbra_core::mailstore`). Mailboxes open from it, page through it (the network only
//! past what it holds), follow the change feed in every mailbox at once, keep what was
//! opened, answer search offline, and fill in older mail in the background, back as far
//! as Settings says.

#[path = "kept/refresh.rs"]
mod refresh;

use super::diagnostics::AccountKind as FillKind;
use super::*;
use nimbra_core::listing;
use nimbra_core::mailstore::{self, Backfill, MailStore, Pace, Stalled, Window};
use std::time::{Instant, SystemTime};

/// How often what is kept is trimmed to the window and the budget while Nimbra runs.
const UPKEEP_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// The fill's pace for Gmail over IMAP, which has no quota of Nimbra's own to space it (the
/// Gmail API's has): Gmail allows an account about 2,500 MB of IMAP downloads a day and
/// holds it back for hours past that, so the fill downloads at most 2,000 MiB (about
/// 2,100 MB) in any 24 hours (`Pace::daily_bytes`, kept in the account's store), leaving
/// room for the mail you open and other apps. Under it, the usual pace.
const GMAIL_IMAP_PACE: Pace = Pace {
    daily_bytes: Some(2_000 * 1024 * 1024),
    ..Pace::DEFAULT
};

/// How an account's fill is started, and at what pace. An IMAP server with no limit to keep
/// to gives its mail without a pause (`Backfill::start_eager`); Microsoft, which slows an
/// account down without saying where its limit is, is left as long a pause as each page took.
fn fill_start(kind: FillKind) -> (StartFill, Pace) {
    match kind {
        FillKind::Imap => (Backfill::start_eager, Pace::DEFAULT),
        FillKind::Jmap | FillKind::Microsoft => (Backfill::start_adaptive, Pace::DEFAULT),
        FillKind::Gmail => (Backfill::start, Pace::DEFAULT),
        FillKind::GmailImap => (Backfill::start, GMAIL_IMAP_PACE),
    }
}

/// `Backfill::start` and its like.
type StartFill = fn(Arc<mail::Client>, Arc<MailStore>, Pace) -> Backfill;

/// A page of the store's rows asked for at once while scrolling.
const KEPT_PAGE: usize = 50;

/// How many rows to ask the store for with `listed` above them: more the further down the
/// list is, so that a long mailbox is not hundreds of pages to scroll through.
pub(super) fn kept_page(listed: usize) -> usize {
    (listed / 2).clamp(KEPT_PAGE, MOST_AT_ONCE)
}

/// The page of a mailbox after `cursor`, and whether it is all from the mail kept here:
/// then `most` rows, or all that are left. Past what is kept each conversation is a request
/// to the server, so there it is `usual` rows (`page_of`). Blocking (network).
#[allow(clippy::too_many_arguments)]
pub(super) fn page_after(
    client: &mail::Client,
    db: &MailStore,
    view: View,
    label_id: Option<&str>,
    cursor: &str,
    most: usize,
    usual: usize,
    messages: bool,
) -> anyhow::Result<(mailstore::Page, bool)> {
    let own = messages && client.lists_messages();
    let kept = db.page_of(view, label_id, Some(cursor), most, own)?;
    if kept.rows.len() == most || (kept.end && !kept.rows.is_empty()) {
        let page = mailstore::Page {
            rows: kept.rows,
            more: !kept.end,
            cursor: kept.cursor,
            ..Default::default()
        };
        return Ok((page, true));
    }
    let page = page_of(client, db, view, label_id, Some(cursor), usual, messages)?;
    Ok((page, false))
}

/// How often the sidebar and Settings are redrawn while a fill is under way.
const FILL_TICK: Duration = Duration::from_secs(2);
/// How long the sidebar says the download finished before it folds the note away.
const DOWNLOADED_FOR: Duration = Duration::from_secs(4);

/// How long after a fill what it took is handed back to the system: its account's store
/// lets go of the pages it keeps in memory 10 s after the last write.
const FILLED_QUIET: Duration = Duration::from_secs(15);

/// The most drafts the kept mail is looked at for (`drafts_listed`).
const DRAFTS_LOOKED_AT: usize = 500;

/// The sidebar's counts of `ids` as the server has them, Drafts' put right by the kept mail
/// (`drafts_listed`). Blocking (network).
pub(super) fn counts_of(
    client: &mail::Client,
    db: Option<&MailStore>,
    ids: &[String],
) -> crate::tally::Counts {
    drafts_listed(db, client.counts(ids))
}

/// `counts` with no more drafts than Drafts lists, where the kept mail has all of it: Gmail
/// can go on counting a conversation whose draft was sent or deleted, which showed a number
/// beside an empty Drafts until it was opened, and again after. Blocking (disk).
pub(super) fn drafts_listed(
    db: Option<&MailStore>,
    mut counts: crate::tally::Counts,
) -> crate::tally::Counts {
    if let Some((_, total)) = counts.get_mut("DRAFT")
        && *total > 0
        && let Some(db) = db
        && let Ok(kept) = db.page_of(View::Drafts, None, None, DRAFTS_LOOKED_AT, false)
        && kept.end
    {
        *total = (*total).min(kept.rows.len() as u32);
    }
    counts
}

/// Whether the server asked to slow down (too many requests, or the quota used up), after
/// the engine's own tries.
pub(super) fn is_busy(error: &anyhow::Error) -> bool {
    error.is::<mail::RateLimited>()
}

/// Gmail's IMAP reply once the account is over its bandwidth limit, which the engine does
/// not take for one: a bare `NO System Error (Failure)`. Only Gmail's (`Nimbra::limited`).
// ponytail: matched on words here; belongs in nimbra-core's `limited_said`, drop once it's there.
pub(super) fn gmail_limit_said(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause
            .to_string()
            .to_ascii_lowercase()
            .contains("system error (failure)")
    })
}

/// A JMAP read that could not get a request slot can wait for the next
/// page or sync attempt. Keep reporting failed edits that were not queued.
pub(super) fn retry_read(error: &anyhow::Error) -> bool {
    is_busy(error) || error.is::<mail::Busy>()
}

/// Whether a failed check is kept quiet (tried again at the next check): whenever the
/// server only asked to slow down, also for one the user asked for (Reload). A rate limit
/// passes by itself; Nimbra waits it out rather than saying so.
pub(super) fn quiet_failure(busy: bool) -> bool {
    busy
}

/// Marks a next-page token as the store's cursor rather than a server's page token. A
/// control character, which no server token has.
const KEPT_MARK: &str = "\u{1}kept:";

/// Where a search's next page starts in the kept mail, as kept among the next-page tokens
/// (`load_more_kept_search`): each account searched with its last row listed, or none
/// when none of its rows is listed yet. An account with no more is left out.
const KEPT_SEARCH_MARK: &str = "\u{1}kept-search:";

type SearchCursors = Vec<(String, Option<String>)>;

pub(super) fn kept_search_token(cursors: &SearchCursors) -> Option<String> {
    (!cursors.is_empty()).then(|| {
        format!(
            "{KEPT_SEARCH_MARK}{}",
            serde_json::to_string(cursors).unwrap_or_default()
        )
    })
}

/// The cursors of a kept search's next page, in a next-page token, when it is one.
pub(super) fn as_kept_search(token: &str) -> Option<SearchCursors> {
    serde_json::from_str(token.strip_prefix(KEPT_SEARCH_MARK)?).ok()
}

/// Each account's cursor once `listed` (newest first, `account_of` each) are shown after
/// `before`: its last row listed, or where it was. Accounts `ended` (they had no more) are
/// left out.
fn cursors_after(
    before: &SearchCursors,
    listed: &[Mail],
    account_of: impl Fn(&Mail) -> String,
    ended: &HashSet<String>,
) -> SearchCursors {
    before
        .iter()
        .filter(|(account, _)| !ended.contains(account))
        .map(|(account, at)| {
            let last = listed
                .iter()
                .rev()
                .find(|m| account_of(m) == *account)
                .and_then(|m| m.id.clone());
            (account.clone(), last.or_else(|| at.clone()))
        })
        .collect()
}

/// The store's cursor, as kept among the next-page tokens.
pub(super) fn kept_token(cursor: &str) -> String {
    format!("{KEPT_MARK}{cursor}")
}

/// The store's cursor in a next-page token, when it is one.
pub(super) fn as_kept(token: &str) -> Option<&str> {
    token.strip_prefix(KEPT_MARK)
}

/// Where the page after a store page starts, as a next-page token: none at the end.
pub(super) fn next_token(more: bool, cursor: Option<String>) -> Option<String> {
    cursor.filter(|_| more).map(|cursor| kept_token(&cursor))
}

/// What takes `change` back here: `Change::inverse`, and for the read state too, which the
/// engine leaves out.
pub(super) fn opposite(change: mail::Change) -> Option<mail::Change> {
    match change {
        mail::Change::MarkRead => Some(mail::Change::MarkUnread),
        mail::Change::MarkUnread => Some(mail::Change::MarkRead),
        _ => change.inverse(),
    }
}

/// The labels a change adds and takes off, as the store keeps them, so every kept mailbox
/// shows it before the change feed confirms it.
pub(super) fn relabeling(
    change: mail::Change,
) -> (&'static [&'static str], &'static [&'static str]) {
    use mail::Change::*;
    match change {
        Archive => (&[], &["INBOX"]),
        Unarchive => (&["INBOX"], &[]),
        Trash => (&["TRASH"], &["INBOX"]),
        Untrash => (&["INBOX"], &["TRASH"]),
        Star => (&["STARRED"], &[]),
        Unstar => (&[], &["STARRED"]),
        MarkRead => (&[], &["UNREAD"]),
        MarkUnread => (&["UNREAD"], &[]),
        Spam => (&["SPAM"], &["INBOX"]),
        NotSpam => (&["INBOX"], &["SPAM"]),
    }
}

/// A page of a mailbox from its account's kept mail (the server past what it holds): of its
/// messages one by one with `messages` (`mailstore::messages_page`), else of its
/// conversations (`mailstore::page`). Blocking (network, unless the store has the page).
pub(super) fn page_of(
    client: &mail::Client,
    db: &MailStore,
    view: View,
    label_id: Option<&str>,
    cursor: Option<&str>,
    count: usize,
    messages: bool,
) -> anyhow::Result<mailstore::Page> {
    if messages {
        mailstore::messages_page(client, db, view, label_id, cursor, count)
    } else {
        mailstore::page(client, db, view, label_id, cursor, count)
    }
}

/// The most rows the store reads at once (`mailstore::page`).
const MOST_AT_ONCE: usize = 500;

/// How deep a check lists a mailbox again when `listed` of its rows are listed: as far as
/// it is scrolled, but no further than the store reads at once. The rows below stay as they
/// are (`with_rows_below`). Read as deep as listed, a check fed the next one: the rows it
/// kept below its answer counted toward the next one's depth, so every check read further
/// and the list grew with each one.
pub(super) fn check_depth(listed: usize) -> usize {
    listed.clamp(listing::PAGE, MOST_AT_ONCE)
}

/// A mailbox's newest rows, `count` of them however many that is: its first page
/// (`page_of`), then on from it for as long as the store has them. Only the first page asks
/// the server, so checking a long list costs no more requests than a short one. Blocking
/// (network, unless the store has the first page).
pub(super) fn rows_down_to(
    client: &mail::Client,
    db: &MailStore,
    view: View,
    label_id: Option<&str>,
    count: usize,
    messages: bool,
) -> anyhow::Result<mailstore::Page> {
    let first = count.min(MOST_AT_ONCE);
    let mut page = page_of(client, db, view, label_id, None, first, messages)?;
    let messages = messages && client.lists_messages();
    while page.more && page.rows.len() < count {
        let Some(cursor) = page.cursor.as_deref() else {
            break;
        };
        let left = (count - page.rows.len()).min(MOST_AT_ONCE);
        let stored = db.page_of(view, label_id, Some(cursor), left, messages)?;
        page.more = !stored.end;
        if stored.rows.is_empty() {
            break;
        }
        page.rows.extend(stored.rows);
        page.cursor = stored.cursor;
    }
    // As many rows as asked for, which may be all there are: a list scrolled to its end is
    // read again just as deep, and would say there is more.
    if page.more
        && page.rows.len() >= count
        && let Some(cursor) = page.cursor.as_deref()
    {
        let past = db.page_of(view, label_id, Some(cursor), 1, messages)?;
        if past.end && past.rows.is_empty() {
            page.more = false;
            page.cursor = None;
        }
    }
    Ok(page)
}

/// A check's answer (`rows`, newest first, and where the page after them starts) with the
/// rows of `listed` it did not reach: a page that came while it was on its way, or what is
/// past the mail kept here. Those stay, and the list goes on from where it did (`from`).
/// Nothing is added to an answer that has the whole mailbox, or is not from kept mail.
pub(super) fn with_rows_below<'a>(
    rows: &mut Vec<Mail>,
    next: Option<String>,
    listed: impl Iterator<Item = &'a Mail>,
    from: Option<&String>,
) -> Option<String> {
    let next = next?;
    let Some(last) = rows.last().map(|mail| mail.timestamp_ms) else {
        return Some(next);
    };
    if as_kept(&next).is_none() {
        return Some(next);
    }
    let known: HashSet<String> = rows.iter().filter_map(|mail| mail.id.clone()).collect();
    let before = rows.len();
    let below = listed.filter(|mail| {
        mail.timestamp_ms <= last && mail.id.as_ref().is_some_and(|id| !known.contains(id))
    });
    rows.extend(below.cloned());
    match from {
        Some(from) if rows.len() > before => Some(from.clone()),
        _ => Some(next),
    }
}

/// Whether `page` (of `page_of`) is of a list of messages the store has just listed from
/// the server: the account's fill, if it had finished, still has their All Mail to list
/// (`Nimbra::refill`).
pub(super) fn refills(page: &mailstore::Page, messages: bool) -> bool {
    messages && page.fetched
}

/// A row read from the store, ready to draw (and marked with its account when the list
/// mixes accounts).
pub(super) fn kept_mail(row: crate::data::Row, account: Option<&str>) -> Mail {
    let mut mail = Mail::from(row);
    if let Some(account) = account {
        mail.account = Some(account.to_string());
    }
    mail
}

/// The window in effect for an account, from the setting.
pub(super) fn window_of(settings: &crate::settings::Settings, account: &str) -> Window {
    settings.keep_mail_of(account)
}

/// The Settings hint under "Keep mail on this Mac for": how far the fill has come.
pub(super) fn fill_hint(progress: &mailstore::Progress) -> Option<String> {
    if progress.done {
        let oldest = progress.oldest_ms?;
        // As far from the fixed day of the user flows' pictures as it is from today.
        #[cfg(test)]
        let oldest = oldest - (chrono::Utc::now().timestamp_millis() - composer::now_ms());
        let date = crate::when::millis(oldest, crate::when::MONTH_YEAR);
        if date.is_empty() {
            return None;
        }
        return Some(t!("app-kept-through", date = date).to_string());
    }
    // After the conversations, All Mail's messages one by one (with conversations off):
    // how many are listed so far.
    if progress.running && progress.listed && !progress.messages_listed {
        return Some(
            t!(
                "app-kept-listing-messages",
                n = progress.messages,
                count = crate::i18n::number(progress.messages)
            )
            .to_string(),
        );
    }
    if progress.running && progress.listed && progress.without_messages > 0 {
        return Some(
            t!(
                "app-kept-downloading",
                n = progress.without_messages,
                count = crate::i18n::number(progress.without_messages)
            )
            .to_string(),
        );
    }
    if progress.running && progress.threads > 0 {
        return Some(
            t!(
                "app-kept-filling",
                n = progress.threads,
                count = crate::i18n::number(progress.threads)
            )
            .to_string(),
        );
    }
    None
}

/// How far the messages are downloaded, for a bar: the share of the conversations kept
/// with their messages. `None` while rows are still coming (the conversations', or the
/// messages' one by one: no total yet), and once it is done or stopped.
pub(super) fn fill_fraction(progress: &mailstore::Progress) -> Option<f32> {
    let total = progress.with_messages + progress.without_messages;
    (progress.running && !progress.done && listed(progress) && total > 0)
        .then(|| progress.with_messages as f32 / total as f32)
}

/// Why a fill waits, and when it tries again, for under its bar: the mail service holding
/// the account back (`cooling`, the app's own wait, which pauses it), else why its last step
/// failed (`Progress::stalled`). `None` while it goes, and once done.
pub(super) fn paused_note(
    progress: &mailstore::Progress,
    cooling: Option<Duration>,
) -> Option<String> {
    paused_note_at(progress, cooling, SystemTime::now())
}

/// `paused_note`, as it is `now`.
fn paused_note_at(
    progress: &mailstore::Progress,
    cooling: Option<Duration>,
    now: SystemTime,
) -> Option<String> {
    if progress.done {
        return None;
    }
    let (why, at) = match cooling.filter(|_| progress.paused) {
        Some(left) => (Stalled::SlowDown, Some(now + left)),
        None => (progress.stalled?, progress.retry_at),
    };
    let why = match why {
        Stalled::Offline => t!("app-kept-paused-offline"),
        Stalled::SignedOut => t!("app-kept-paused-signed-out"),
        Stalled::SlowDown => t!("app-kept-paused-slow-down"),
        Stalled::NoAnswer => t!("app-kept-paused-no-answer"),
        Stalled::DailyLimit => t!("app-kept-paused-daily-limit"),
    };
    // Once that time has come it is trying again: only why.
    Some(match at.filter(|at| *at > now) {
        Some(at) => {
            let at: chrono::DateTime<chrono::Local> = at.into();
            let now: chrono::DateTime<chrono::Local> = now.into();
            // As long after the fixed day of the user flows' pictures as it is from now.
            #[cfg(test)]
            let (at, now) = match composer::now_local() {
                day if flow_tests::playing() => (day + (at - now), day),
                _ => (at, now),
            };
            // Past midnight (a daily limit's wait, say), with the day: "tomorrow at 9:41 AM".
            if crate::when::Ahead::of(at, now) == crate::when::Ahead::Today {
                let time = crate::when::local(at, crate::when::TIME);
                t!("app-kept-paused-retry", why = why, time = time).to_string()
            } else {
                let when = crate::when::soon(at, now);
                t!("app-kept-paused-retry-day", why = why, when = when).to_string()
            }
        }
        None => why.to_string(),
    })
}

/// Every row the fill lists is listed (the conversations', and the messages' one by one
/// where they are kept): what is left is downloading their messages.
fn listed(progress: &mailstore::Progress) -> bool {
    progress.listed && progress.messages_listed
}

/// What Settings says of kept mail.
#[derive(Default)]
pub(super) struct KeptHint {
    /// How far (`fill_hint`).
    pub hint: String,
    /// The bar's marks while messages download.
    pub bar: Option<(f32, f32)>,
    /// Why it waits (`paused_note`).
    pub paused: Option<String>,
    /// Every message in the window is kept.
    pub done: bool,
}

/// The fills under way, every account's together, for the sidebar.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Downloading {
    /// How far the messages are (`None` while any account's rows are still coming: no
    /// total yet).
    pub fraction: Option<f32>,
    /// The account, when only one is downloading.
    pub only: Option<String>,
    /// Conversations kept so far, shown while there is no `fraction`, so a long listing
    /// still moves.
    pub conversations: u64,
}

/// `Downloading` of the fills' progress by account; `None` when none is under way.
fn downloading_of(fills: &[(String, mailstore::Progress)]) -> Option<Downloading> {
    let going: Vec<&(String, mailstore::Progress)> =
        fills.iter().filter(|(_, p)| p.running && !p.done).collect();
    let only = match going.as_slice() {
        [] => return None,
        [(account, _)] => Some(account.clone()),
        _ => None,
    };
    let fraction = going.iter().all(|(_, p)| listed(p)).then(|| {
        let with: u64 = going.iter().map(|(_, p)| p.with_messages).sum();
        let without: u64 = going.iter().map(|(_, p)| p.without_messages).sum();
        with as f32 / (with + without).max(1) as f32
    });
    Some(Downloading {
        fraction,
        only,
        conversations: going.iter().map(|(_, p)| p.threads).sum(),
    })
}

/// How many of these fills are downloading: not done, nor waiting to try again (offline).
fn at_work(fills: &[(String, mailstore::Progress)]) -> usize {
    let works = |p: &mailstore::Progress| p.running && !p.done && p.stalled.is_none();
    fills.iter().filter(|(_, p)| works(p)).count()
}

/// How often the groups' mail is read again while older mail is downloaded.
const GROUPS_READ_EVERY: Duration = Duration::from_secs(5);

/// How long a fill is paused, or one of its steps runs, before the log says so.
const FILL_HELD_SAID: Duration = Duration::from_secs(120);
/// How often the log says how far a fill under way has come (or that it has not moved),
/// so a long one is never silent between its stages.
const FILL_PROGRESS_SAID: Duration = Duration::from_secs(300);

/// What the redraw tick watches of one fill (`watch_fills`), to say in the log what holds
/// it up: since when it has been paused, and the step it said ran long.
#[derive(Default)]
pub(super) struct FillWatch {
    paused_since: Option<Instant>,
    paused_said: bool,
    slow_said: Option<Instant>,
    /// When its progress was last said (or first seen), and how far it was then.
    progress_said: Option<(Instant, (u64, u64, u64))>,
}

impl FillWatch {
    /// What to say in the log of a fill as it is `now`, if anything: `why` is what pauses
    /// it.
    fn look(&mut self, progress: &mailstore::Progress, now: Instant, why: &str) -> Vec<String> {
        let mut said = Vec::new();
        if progress.paused {
            let since = *self.paused_since.get_or_insert(now);
            let paused = now.saturating_duration_since(since);
            if !self.paused_said && paused >= FILL_HELD_SAID {
                self.paused_said = true;
                said.push(format!(
                    "older mail paused for {} s ({why})",
                    paused.as_secs()
                ));
            }
        } else if let Some(since) = self.paused_since.take()
            && std::mem::take(&mut self.paused_said)
        {
            said.push(format!(
                "older mail resumed after {} s paused",
                now.saturating_duration_since(since).as_secs()
            ));
        }
        let mut slow = false;
        if let Some(step) = progress.step_since {
            let running = now.saturating_duration_since(step);
            slow = running >= FILL_HELD_SAID;
            if slow && self.slow_said != Some(step) {
                self.slow_said = Some(step);
                said.push(format!(
                    "older mail: a step has run {} s ({})",
                    running.as_secs(),
                    progress.stage().unwrap_or("done")
                ));
            }
        }
        said.extend(self.how_far(progress, now, slow));
        said
    }

    /// Every `FILL_PROGRESS_SAID` while the fill runs: how far it has come, or that it has
    /// not moved. Not while it is paused, or a step runs long: those are said already. The
    /// clock starts again after either.
    fn how_far(
        &mut self,
        progress: &mailstore::Progress,
        now: Instant,
        held: bool,
    ) -> Option<String> {
        let stage = progress.stage().filter(|_| progress.running)?;
        let mark = (progress.threads, progress.messages, progress.with_messages);
        if progress.paused || held {
            self.progress_said = None;
            return None;
        }
        let (since, before) = *self.progress_said.get_or_insert((now, mark));
        let quiet = now.saturating_duration_since(since);
        if quiet < FILL_PROGRESS_SAID {
            return None;
        }
        self.progress_said = Some((now, mark));
        Some(if mark == before {
            format!("older mail: no headway in {} s ({stage})", quiet.as_secs())
        } else {
            format!(
                "older mail: {stage} ({} threads, {} messages listed, {} without their messages)",
                progress.threads, progress.messages, progress.without_messages
            )
        })
    }
}

/// One account's next page in every account's mailbox: its rows, and where the page after
/// starts.
pub(super) type NextPage = (Vec<Mail>, Option<String>);

/// One account's next page in every account's mailbox: its id, the token it was asked
/// from, and the page (`NextPage`).
pub(super) type MoreOf = (String, String, anyhow::Result<NextPage>);

/// The next page of every account in every account's mailbox, put in the list (`pages`:
/// each account's next-page token, moved on). An answer for a page no longer next is left
/// out. The first error, if any.
pub(super) fn more_of_every(
    list: &mut Vec<Mail>,
    known: &HashSet<ThreadKey>,
    pages: &mut HashMap<String, String>,
    results: Vec<MoreOf>,
) -> Option<anyhow::Error> {
    let mut first_error = None;
    for (id, page, result) in results {
        if pages.get(&id) != Some(&page) {
            continue;
        }
        match result {
            Ok((rows, next)) => {
                match next {
                    Some(next) => pages.insert(id.clone(), next),
                    None => pages.remove(&id),
                };
                list.extend(rows.into_iter().filter(|mail| {
                    let thread = mail.id.clone().unwrap_or_default();
                    !known.contains(&(thread, id.clone()))
                }));
            }
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    listing::sort_newest_first(list);
    first_error
}

/// Checks a thread again in the kept mail, now that a draft of it is deleted. Whether Drafts
/// lists it no more: another draft in its conversation keeps it there.
fn draft_gone(client: &mail::Client, db: &MailStore, thread: &str) -> bool {
    match mailstore::recheck(client, db, thread) {
        Ok(row) => !row.is_some_and(|row| row.labels.iter().any(|label| label == "DRAFT")),
        Err(_) => {
            eprintln!("nimbra: a discarded draft could not be checked again");
            false
        }
    }
}

impl Nimbra {
    /// An account's kept mail, once its database is open.
    pub(super) fn db_of(&self, account: &str) -> Option<Arc<MailStore>> {
        self.dbs.get(account).cloned()
    }

    /// The label a mailbox of the account shown is kept under (`None` inside for one that
    /// is not a label), or `None` when the store does not keep it: a search, Snoozed,
    /// every account's, a label not known yet.
    pub(super) fn kept_label(&self, view: View) -> Option<Option<String>> {
        let label = match view {
            View::Label(index) => Some(self.labels.get(index)?.id.clone()),
            _ => None,
        };
        mailstore::stored_name(view, label.as_deref())?;
        Some(label)
    }

    /// Whether the open mailbox lists from the store.
    pub(super) fn lists_kept(&self, view: View) -> bool {
        self.kept_label(view).is_some() && self.dbs.contains_key(&self.account_id)
    }

    /// Opens an account's mail database (first time: brings in what the record store kept),
    /// keeps it to the window chosen in Settings and trims it to that window and the
    /// engine's contents budget (1 GB). Blocking (disk): off the main thread.
    pub(super) fn open_db(store: &crate::store::Store, window: Window) -> Option<Arc<MailStore>> {
        match MailStore::for_store(store) {
            Ok(db) => {
                // A new window prunes by itself.
                let trimmed = match db.window() {
                    Ok(kept) if kept == window => db.prune(),
                    _ => db.set_window(window),
                };
                if trimmed.is_err() {
                    eprintln!("nimbra: could not trim the kept mail");
                }
                Some(db)
            }
            Err(_) => {
                // Never the error's text: it could name a path with the account in it.
                eprintln!("nimbra: kept mail unavailable; listing from the server");
                None
            }
        }
    }

    /// An account's database is open: it is used from now on.
    pub(super) fn db_opened(
        &mut self,
        account: String,
        db: Arc<MailStore>,
        cx: &mut Context<Self>,
    ) {
        if !self.keeps(&account) {
            return;
        }
        // Its connection is made before its database opens: from now on it looks in the
        // database for rows it listed before, a relaunch ago too, instead of fetching them.
        if let Some(client) = self.client_for(Some(&account)) {
            client.keep_listed_in(&db);
        }
        self.dbs.insert(account, db);
        self.tend_fills(cx);
    }

    /// An account signed out or removed: its database and its fill are let go (the
    /// engine closes the database before its folder is removed). Let go off the main
    /// thread: the last hold on a database waits for the writes handed to it.
    pub(super) fn forget_db(&mut self, account: &str) {
        if let Some(fill) = self.fills.remove(account) {
            fill.stop();
        }
        if let Some(db) = self.dbs.remove(account) {
            std::thread::spawn(move || drop(db));
        }
    }

    /// Starts, pauses or resumes each account's background fill. It runs once a mailbox
    /// was checked this session (or could not be), and waits while a page of the account's
    /// mail is loading or a message of its is being sent, so it never stands in the way.
    pub(super) fn tend_fills(&mut self, cx: &mut Context<Self>) {
        if !self.fill_ready {
            return;
        }
        let accounts: Vec<String> = self.dbs.keys().cloned().collect();
        self.fills.retain(|account, fill| {
            let keep = accounts.contains(account);
            if !keep {
                fill.stop();
            }
            keep
        });
        for account in accounts {
            let Some(client) = self.client_for(Some(&account)) else {
                continue;
            };
            let Some(db) = self.db_of(&account) else {
                continue;
            };
            let entry = self.settings.accounts.iter().find(|a| a.id == account);
            let Some((start, pace)) = entry.map(|entry| fill_start(FillKind::of(entry))) else {
                continue;
            };
            let Some(fill) = self.fills.get(&account) else {
                self.start_fill(account, start, client, db, pace, cx);
                continue;
            };
            if self.fill_held_by(&account).is_some() {
                fill.pause();
            } else {
                fill.resume();
            }
        }
        self.watch_fills(cx);
    }

    /// Starts an account's fill in the background: starting reads how far it is from the
    /// store, which waits for the writes queued before it (at launch, the first sync's),
    /// so the window never does. Once started it is tended as the others, unless the
    /// account's store was closed or opened again meanwhile.
    fn start_fill(
        &mut self,
        account: String,
        start: StartFill,
        client: Arc<mail::Client>,
        db: Arc<MailStore>,
        pace: Pace,
        cx: &mut Context<Self>,
    ) {
        if !self.fills_starting.insert(account.clone()) {
            return;
        }
        let opened = db.clone();
        let started = cx
            .background_executor()
            .spawn(async move { Self::started_held(start, client, db, pace) });
        cx.spawn(async move |this, cx| {
            let fill = started.await;
            // A fill not wanted any more is dropped here, which stops it.
            this.update(cx, |this, cx| {
                this.fills_starting.remove(&account);
                // One that could not start is tried again at the next `tend_fills`.
                let Some(fill) = fill else {
                    return;
                };
                let same = this
                    .dbs
                    .get(&account)
                    .is_some_and(|db| Arc::ptr_eq(db, &opened));
                if same && !this.fills.contains_key(&account) {
                    this.fills.insert(account, fill);
                }
                // Lets it go on unless busy or cooling; or, its store opened again
                // meanwhile, starts the new store's (it was turned away while this one
                // was starting).
                this.tend_fills(cx);
            })
            .ok();
        })
        .detach();
    }

    /// A fill started and held at once, so it fetches nothing until `tend_fills` lets it
    /// go on: the window may have turned busy, or the server cooling, while it started.
    /// `None` if starting it panicked, so the account is not left starting for good.
    pub(super) fn started_held(
        start: StartFill,
        client: Arc<mail::Client>,
        db: Arc<MailStore>,
        pace: Pace,
    ) -> Option<Backfill> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let fill = start(client, db, pace);
            fill.pause();
            fill
        }))
        .ok()
    }

    /// `tend_fills`, once lists of messages were just kept for `accounts` (`refills`: the
    /// first, after conversations were turned off): a fill of theirs that had finished
    /// still has their messages' All Mail to list, so it is let go and started again.
    pub(super) fn refill(&mut self, accounts: &[String], cx: &mut Context<Self>) {
        for account in accounts {
            if self
                .fills
                .get(account)
                .is_some_and(|fill| !fill.progress().running)
            {
                self.fills.remove(account);
            }
        }
        self.tend_fills(cx);
    }

    /// Redraws every `FILL_TICK` while a fill is under way, so the sidebar and Settings
    /// show how far it has come; stops once none is.
    fn watch_fills(&mut self, cx: &mut Context<Self>) {
        if self.watching_fills || self.downloading().is_none() {
            return;
        }
        self.watching_fills = true;
        self.downloaded = None;
        self.glide_bars();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FILL_TICK).await;
                let going = this
                    .update(cx, |this, cx| {
                        this.look_at_fills(cx);
                        this.glide_bars();
                        let going = this.downloading().is_some();
                        let done = this.fills_just_done();
                        this.watching_fills = going;
                        // Finished, not stopped: said a moment, then folded away.
                        if !going && done {
                            this.downloaded = Some(false);
                            // The files of what it kept are known now.
                            if this.in_files() {
                                this.load_files(cx);
                            }
                        }
                        going
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
            cx.background_executor().timer(DOWNLOADED_FOR).await;
            this.update(cx, |this, cx| {
                if this.downloaded.is_some() {
                    this.downloaded = Some(true);
                    cx.notify();
                }
            })
            .ok();
            cx.background_executor().timer(sidebar::FOLD).await;
            this.update(cx, |this, cx| {
                if this.downloaded == Some(true) {
                    this.downloaded = None;
                    this.bars.clear();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The tick's look at the fills (`watch_fills`): redrawn only when what they show moved
    /// (a fill can sit on one step for minutes, and the whole window is redrawn), and what
    /// holds one up said in the log. A fill paused with nothing to hold it is resumed.
    fn look_at_fills(&mut self, cx: &mut Context<Self>) {
        let mut now: Vec<(String, mailstore::Progress)> = self
            .fills
            .iter()
            .map(|(account, fill)| {
                let mut progress = fill.progress();
                // Set and cleared at every step: nothing shown.
                progress.step_since = None;
                (account.clone(), progress)
            })
            .collect();
        now.sort_by(|a, b| a.0.cmp(&b.0));
        if at_work(&now) < at_work(&self.fills_drawn) {
            self.settle_fills(cx);
        }
        if now != self.fills_drawn {
            self.fills_drawn = now;
            self.groups_behind = true;
            cx.notify();
        }
        // The groups' mail takes a while to read in a large mailbox: now and then as the
        // download goes on, and once it is over.
        let lately = |read: Instant| read.elapsed() < GROUPS_READ_EVERY;
        if self.groups_behind
            && (self.downloading().is_none() || !self.groups_filled.is_some_and(lately))
        {
            self.groups_behind = false;
            self.groups_filled = Some(Instant::now());
            self.groups_due = true;
            cx.notify();
        }
        let at = Instant::now();
        let mut unheld = false;
        let accounts: Vec<String> = self.fills.keys().cloned().collect();
        self.fill_watch
            .retain(|account, _| accounts.contains(account));
        for account in accounts {
            let progress = self.fills[&account].progress();
            let why = self.fill_held_by(&account);
            unheld |= progress.paused && why.is_none();
            let said = self.fill_watch.entry(account).or_default().look(
                &progress,
                at,
                why.unwrap_or("nothing holds it"),
            );
            for line in said {
                eprintln!("nimbra: {line}");
            }
        }
        if unheld {
            eprintln!("nimbra: older mail was paused with nothing to hold it; resuming");
            self.tend_fills(cx);
        }
    }

    /// Hands back the memory a fill took, once its store let go of it too: the allocator
    /// keeps what is freed, and nothing else may ask for a long while in an app left alone.
    /// One timer at a time: another fill that finishes meanwhile starts it again.
    fn settle_fills(&mut self, cx: &mut Context<Self>) {
        self.fills_settling = Some(cx.spawn(async move |_, cx| {
            cx.background_executor().timer(FILLED_QUIET).await;
            crate::memory::settle();
        }));
    }

    /// What pauses an account's fill now (`tend_fills`), in a few words for the log; `None`
    /// when nothing should.
    fn fill_held_by(&self, account: &str) -> Option<&'static str> {
        if self.loading_more && self.loading_from.iter().any(|from| from == account) {
            Some("a page is loading")
        } else if self.sends.iter().any(|job| job.account == account) {
            Some("a message is sending")
        } else if self.cooling_left(account).is_some() {
            Some("the server asked to slow down")
        } else {
            None
        }
    }

    /// A fill under watch has just finished, before the next tick says so (`downloaded`).
    pub(super) fn fills_just_done(&self) -> bool {
        self.watching_fills && self.fill_progresses().iter().any(|(_, p)| p.done)
    }

    /// Each download bar's next mark: where it is now, the one before kept to glide from.
    fn glide_bars(&mut self) {
        let mut now: Vec<(Option<String>, f32)> = self
            .fills
            .iter()
            .filter_map(|(account, fill)| {
                Some((Some(account.clone()), fill_fraction(&fill.progress())?))
            })
            .collect();
        now.extend(
            self.downloading()
                .and_then(|d| d.fraction)
                .map(|f| (None, f)),
        );
        for (key, to) in now {
            let bar = self.bars.entry(key).or_insert((to, to));
            *bar = (bar.1, to);
        }
    }

    /// A download bar's marks to glide between (`glide_bars`), or `to` when it has none yet.
    pub(super) fn bar(&self, key: Option<&str>, to: f32) -> (f32, f32) {
        self.bars
            .get(&key.map(String::from))
            .copied()
            .unwrap_or((to, to))
    }

    /// A pretend fill for the sidebar (`NIMBRA_SCREEN=downloading`): the conversations
    /// listed, slowly at first and held a while as under a rate limit, then their messages,
    /// then done.
    pub(super) fn pretend_fill(&mut self, cx: &mut Context<Self>) {
        const THREADS: u64 = 2400;
        cx.spawn(async move |this, cx| {
            let set = |progress: Option<mailstore::Progress>,
                       this: &gpui::WeakEntity<Nimbra>,
                       cx: &mut gpui::AsyncApp| {
                this.update(cx, |this, cx| {
                    this.sample_fill = progress;
                    this.watch_fills(cx);
                    cx.notify();
                })
                .is_ok()
            };
            let going = mailstore::Progress {
                running: true,
                messages_listed: true,
                ..Default::default()
            };
            // Listing: a page now and then, and a long hold halfway.
            for step in 0..=24u64 {
                let wait = if step == 12 { 12 } else { 1 };
                cx.background_executor()
                    .timer(Duration::from_secs(wait))
                    .await;
                let threads = (THREADS * step / 24).max(1);
                // Before the hold: why, and when it goes on.
                let held = step == 11;
                let progress = mailstore::Progress {
                    threads,
                    without_messages: threads,
                    stalled: held.then_some(Stalled::SlowDown),
                    retry_at: held.then(|| SystemTime::now() + Duration::from_secs(12)),
                    ..going.clone()
                };
                if !set(Some(progress), &this, cx) {
                    return;
                }
            }
            // The messages.
            for step in 0..=20u64 {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let with = THREADS * step / 20;
                let progress = mailstore::Progress {
                    threads: THREADS,
                    listed: true,
                    with_messages: with,
                    without_messages: THREADS - with,
                    done: step == 20,
                    running: step < 20,
                    ..going.clone()
                };
                if !set(Some(progress), &this, cx) {
                    return;
                }
            }
        })
        .detach();
    }

    /// Every fill's progress by account, with the sample's (`NIMBRA_SCREEN=downloading`).
    fn fill_progresses(&self) -> Vec<(String, mailstore::Progress)> {
        let mut all: Vec<(String, mailstore::Progress)> = self
            .fills
            .iter()
            .map(|(account, fill)| (account.clone(), fill.progress()))
            .collect();
        all.extend(self.sample_fill.clone().map(|p| (String::new(), p)));
        all
    }

    /// The fills under way, for the sidebar (`Downloading`). `None` when no fill is.
    pub(super) fn downloading(&self) -> Option<Downloading> {
        downloading_of(&self.fill_progresses())
    }

    /// A page of the list did not load. When the server asked to slow down, it is tried
    /// again quietly after a pause, longer each time (a rate limit passes), and never said.
    /// Any other failure is said at once.
    pub(super) fn page_failed(&mut self, view: View, error: anyhow::Error, cx: &mut Context<Self>) {
        let waits = retry_read(&error) || self.limited(&self.account_id, &error);
        self.page_failures += 1;
        // A rate limit: tried again quietly, waiting longer each time, never said.
        if waits {
            if self.limited(&self.account_id, &error) {
                self.cool_down(&self.account_id.clone(), cx);
            }
            let wait = first_sync::busy_wait(self.page_failures);
            // Never the error's text: it is the server's.
            eprintln!(
                "nimbra: a page did not load; trying again in {} s",
                wait.as_secs()
            );
            // Held as loading meanwhile, so drawing does not ask at once, and the fills wait.
            self.loading_more = true;
            self.pause_fills(self.loading_from.clone());
            let generation = self.account_gen;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    if this.account_gen == generation {
                        this.loading_more = false;
                        this.tend_fills(cx);
                        cx.notify(); // drawing asks again
                    }
                })
                .ok();
            })
            .detach();
            return;
        }
        self.page_failures = 0;
        self.more_failed.insert(view);
        self.fail(error, cx);
    }

    /// A check failed. One the server asked to slow down is tried again at the next check,
    /// without a word. Any other failure is said.
    pub(super) fn check_failed(
        &mut self,
        _shown: bool,
        error: anyhow::Error,
        cx: &mut Context<Self>,
    ) {
        self.search_on_from_kept();
        // The fills waited for this first check: theirs may be other servers, and they wait
        // by themselves for one that does not answer.
        self.fill_ready = true;
        let busy = self.held_by_limit(&error);
        if busy {
            self.check_failures += 1;
        }
        if self.limited(&self.account_id, &error) {
            self.cool_down(&self.account_id.clone(), cx);
        }
        self.tend_fills(cx);
        if quiet_failure(busy) {
            eprintln!("nimbra: the server asked to slow down; checking again next time");
            self.reached.asked = false;
            self.sync_owed = true;
            // But for a search, which is never run again by itself (`keep_up`).
            if self.mailbox.base() == View::Search {
                self.search_not_answered();
            }
            cx.notify();
            return;
        }
        self.check_failures = 0;
        if self.quiet_check(&error, cx) {
            cx.notify();
            return;
        }
        self.reached.asked = false;
        self.fail(error, cx);
    }

    /// The search on screen is still being looked for in the kept mail, whether or not the
    /// servers have answered.
    pub(super) fn searching_here(&self) -> bool {
        self.search_here.is_some() && self.mailbox.base() == View::Search
    }

    /// Nothing could be loaded, and nothing is shown: says `why` in the list's place. A search
    /// this computer is still looking for in the kept mail goes on loading: it is said only
    /// once nothing is found there either (`search_kept_first`).
    pub(super) fn load_failed(&mut self, why: SharedString) {
        match &mut self.search_here {
            Some((_, unanswered)) if self.mailbox.base() == View::Search => *unanswered = Some(why),
            _ => self.status = Status::Failed(why),
        }
    }

    /// The server was too busy to search: said, with Try again, where the results would be, or
    /// over those this computer found.
    fn search_not_answered(&mut self) {
        let why = t!("errors-busy");
        if self.mails.is_empty() && self.status != Status::Ready {
            self.load_failed(why);
        } else {
            self.notice_action = Some((why.clone(), NoticeAction::CheckAgain));
            self.say_load_failure(why);
        }
    }

    /// Every fill takes its next step now (`Backfill::wake`): the network came back, or the
    /// computer woke.
    pub(super) fn wake_fills(&self) {
        for fill in self.fills.values() {
            fill.wake();
        }
    }

    /// Holds the fills of `accounts` after the page under way: a page of their mail is
    /// wanted (`loading_more`). The others go on.
    pub(super) fn pause_fills(&mut self, accounts: Vec<String>) {
        for fill in accounts.iter().filter_map(|id| self.fills.get(id)) {
            fill.pause();
        }
        self.loading_from = accounts;
    }

    /// Keep mail on this Mac for: in Privacy for every account (`None`; those that had
    /// their own take it too), on an account's page for it alone. The fills start again
    /// with the new window, and what is older goes.
    pub(super) fn set_keep_mail(
        &mut self,
        account: Option<&str>,
        window: Window,
        cx: &mut Context<Self>,
    ) {
        let changed = match account {
            Some(account) => self.settings.set_keep_mail_of(account, window),
            None => {
                let changed =
                    self.settings.keep_mail != window || !self.settings.keep_mail_for.is_empty();
                self.settings.keep_mail = window;
                self.settings.keep_mail_for.clear();
                changed
            }
        };
        if changed {
            self.save_settings(cx);
            self.apply_keep_mail(cx);
        }
    }

    /// Each account's database keeps its window (shorter: what is older goes now), then
    /// its fill starts again with it.
    pub(super) fn apply_keep_mail(&mut self, cx: &mut Context<Self>) {
        for (_, fill) in self.fills.drain() {
            fill.stop();
        }
        let dbs: Vec<(Arc<MailStore>, Window)> = self
            .dbs
            .iter()
            .map(|(account, db)| (db.clone(), self.settings.keep_mail_of(account)))
            .collect();
        cx.spawn(async move |this, cx| {
            cx.background_spawn(async move {
                for (db, window) in dbs {
                    if db.set_window(window).is_err() {
                        eprintln!("nimbra: could not change how long mail is kept");
                    }
                }
            })
            .await;
            this.update(cx, |this, cx| {
                this.tend_fills(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Trims every account's kept mail to the window and the contents budget.
    pub(super) fn prune_kept(&mut self, cx: &mut Context<Self>) {
        let dbs: Vec<Arc<MailStore>> = self.dbs.values().cloned().collect();
        cx.background_spawn(async move {
            for db in dbs {
                if db.prune().is_err() {
                    eprintln!("nimbra: could not trim the kept mail");
                }
            }
        })
        .detach();
    }

    /// Trims what is kept once a day while Nimbra stays open (it is trimmed at launch as
    /// each database opens).
    pub(super) fn watch_upkeep(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(UPKEEP_EVERY).await;
                if this.update(cx, |this, cx| this.prune_kept(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// What Settings says of an account's kept mail (`fill_hint`), and its bar while its
    /// messages download (`fill_fraction`).
    pub(super) fn kept_hint(&self, account: &str) -> KeptHint {
        let progress = self.fills.get(account).map(|fill| fill.progress());
        let hint = progress.as_ref().and_then(fill_hint).unwrap_or_default();
        let bar = progress.as_ref().and_then(fill_fraction);
        KeptHint {
            hint,
            bar: bar.map(|to| self.bar(Some(account), to)),
            paused: progress
                .as_ref()
                .and_then(|p| paused_note(p, self.cooling_left(account))),
            done: progress.is_some_and(|p| p.done),
        }
    }

    /// Why every fill under way waits (`paused_note`), when they all do: the first's. For
    /// the sidebar's note, and Privacy's while several download.
    pub(super) fn fills_paused(&self) -> Option<String> {
        let notes: Option<Vec<String>> = self
            .fill_progresses()
            .iter()
            .filter(|(_, p)| p.running && !p.done)
            .map(|(account, p)| paused_note(p, self.cooling_left(account)))
            .collect();
        notes?.into_iter().next()
    }

    /// `kept_hint` for every account, for Privacy: one account's own; while several
    /// download, how many conversations they all have left, with the sidebar's bar.
    pub(super) fn kept_hint_all(&self) -> KeptHint {
        match self.downloading().map(|d| (d.fraction, d.only)) {
            Some((_, Some(only))) => self.kept_hint(&only),
            Some((fraction, None)) => {
                let left: u64 = self
                    .fills
                    .values()
                    .map(|fill| fill.progress())
                    .filter(|p| p.running && listed(p))
                    .map(|p| p.without_messages)
                    .sum();
                let hint = if left > 0 {
                    t!(
                        "app-kept-downloading",
                        n = left,
                        count = crate::i18n::number(left)
                    )
                    .to_string()
                } else {
                    String::new()
                };
                KeptHint {
                    hint,
                    bar: fraction.map(|f| self.bar(None, f)),
                    paused: self.fills_paused(),
                    done: false,
                }
            }
            None if self.settings.accounts.len() == 1 => self.kept_hint(&self.account_id),
            None => KeptHint::default(),
        }
    }

    /// Quitting: the fills stop and what was handed to each database's writer is written.
    pub(super) fn close_kept(&mut self, deadline: std::time::Instant) {
        for (_, fill) in self.fills.drain() {
            fill.stop();
        }
        for db in self.dbs.values() {
            if !db.flush(deadline) {
                eprintln!("nimbra: some of the kept mail may not be saved");
            }
        }
    }

    /// A change made here, in every kept mailbox of its account at once. In the order
    /// made (the database's writer takes them in turn), without waiting.
    pub(super) fn relabel_kept(&self, account: &str, id: &str, change: mail::Change) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let (add, remove) = relabeling(change);
        let labels = |labels: &[&str]| labels.iter().map(|l| l.to_string()).collect();
        db.relabel_soon(id, labels(add), labels(remove));
    }

    /// A thread deleted for good (or gone from the server) leaves the store.
    pub(super) fn forget_kept(&self, account: &str, id: &str, cx: &mut Context<Self>) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let id = id.to_string();
        cx.background_spawn(async move {
            // Left in the store, it would be listed again: said, at least.
            if db.forget_thread(&id).is_err() {
                eprintln!("nimbra: a deleted thread could not leave the kept mail");
            }
        })
        .detach();
    }

    /// Quitting ends the time to undo of drafts deleted in Drafts (`discard_listed`): they are
    /// deleted now, each on a thread of its own. Says the account of each that is gone, for
    /// its count; ends once all were tried. `None` with none to delete. One that could not be
    /// deleted, offline say, stays in Drafts.
    pub(super) fn discard_listed_now(&mut self) -> Option<std::sync::mpsc::Receiver<String>> {
        let discarding = std::mem::take(&mut self.discarding);
        if discarding.is_empty() {
            return None;
        }
        let (gone, deleted) = std::sync::mpsc::channel();
        for (row, account) in discarding {
            let Some(client) = self.client_for(Some(&account)) else {
                continue;
            };
            let db = self.db_of(&account);
            let scheduled: Vec<_> = (self.waiting(true).into_iter())
                .filter(|w| w.account == account)
                .filter_map(|w| Some((self.store_of(&w.keeper)?, w.item.draft_id)))
                .collect();
            let gone = gone.clone();
            std::thread::spawn(move || {
                let thread = mail::thread_of_row(&row);
                let Ok(draft) = client.draft_for_thread(thread) else {
                    eprintln!("nimbra: a draft deleted just before quitting was not found");
                    return;
                };
                // Off the schedule first, whatever the server says, as in `discard_listed`.
                for (keeper, id) in scheduled.iter().filter(|(_, id)| *id == draft.id) {
                    crate::scheduled::remove(keeper, id).ok();
                }
                match client.delete_draft(&draft.id) {
                    Err(error) if !mail::is_gone(&error) && !error.is::<mail::DraftGone>() => {
                        eprintln!("nimbra: a draft deleted just before quitting is still there");
                    }
                    _ => {
                        if db.is_some_and(|db| draft_gone(&*client, &db, thread)) {
                            gone.send(account).ok();
                        }
                    }
                }
            });
        }
        Some(deleted)
    }

    /// Quitting deleted these discarded drafts (`discarded_threads`): their threads in the
    /// kept mail are checked again (`mailstore::recheck`), as the next launch opens on it and
    /// would list them in Drafts until the server answers. Not of one whose delete did not go
    /// through: it is still there, and deleted later (`Stage::Discarded`).
    pub(super) fn recheck_discarded(&mut self, discarded: Vec<(Arc<Job>, Vec<String>)>) {
        let (gone, left_drafts) = std::sync::mpsc::channel();
        for (job, threads) in discarded {
            let client = self.client_for(Some(&job.account));
            let (Some(client), Some(db)) = (client, self.db_of(&job.account)) else {
                continue;
            };
            if job.stage() != Stage::Over {
                continue;
            }
            let gone = gone.clone();
            std::thread::spawn(move || {
                for thread in threads {
                    if !matches!(db.thread(&thread), Ok(Some(_))) {
                        continue;
                    }
                    if draft_gone(&*client, &db, &thread) {
                        gone.send(job.account.clone()).ok();
                    }
                }
            });
        }
        drop(gone);
        let until = Instant::now() + CHANGES_WAIT;
        let left = || until.saturating_duration_since(Instant::now());
        while let Ok(account) = left_drafts.recv_timeout(left()) {
            // The count without it, as it shows here.
            self.keep_tally(&account);
        }
    }

    /// A thread just deleted for good leaves the store. One with messages outside Trash and
    /// Spam (a reply that came since, the user's own in Sent) is checked again, as those stay.
    pub(super) fn forget_deleted(&self, account: &str, id: &str, cx: &mut Context<Self>) {
        let (Some(db), Some(client)) = (self.db_of(account), self.client_for(Some(account))) else {
            return;
        };
        let (account, id) = (account.to_string(), id.to_string());
        cx.spawn(async move |this, cx| {
            let asked = id.clone();
            let whole = cx
                .background_executor()
                .spawn(async move { db.forget_deleted(&asked) })
                .await;
            match whole {
                Ok(true) => {}
                Ok(false) => {
                    this.update(cx, |this, cx| this.recheck_kept(&account, client, id, cx))
                        .ok();
                }
                // Left in the store, it would be listed again: said, at least.
                Err(_) => eprintln!("nimbra: a deleted thread could not leave the kept mail"),
            }
        })
        .detach();
    }

    /// Keeps the messages of a thread just loaded, so it opens at once later, offline
    /// too. Without waiting. Never a reply on its way shown there (`outgoing::kept_row`).
    pub(super) fn keep_loaded(&self, account: &str, row: &crate::data::Row) {
        if let Some(db) = self.db_of(account) {
            db.keep_content_soon(super::outgoing::kept_row(row).into_owned());
        }
    }

    /// Checks one thread of `account` again in its kept mail (`mailstore::recheck`), when
    /// the server just said its row is out of date, then brings the open mailbox up to date
    /// if it shows that account's kept mail (its own, or every account's): a row the server
    /// no longer lists there goes.
    pub(super) fn recheck_kept(
        &mut self,
        account: &str,
        client: Arc<mail::Client>,
        thread_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let account = account.to_string();
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { mailstore::recheck(&*client, &db, &thread_id) })
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                if result.is_err() {
                    // Never log subjects or addresses.
                    eprintln!("nimbra: a thread could not be checked again");
                    return;
                }
                let shown = this.mailbox.is_every()
                    || (account == this.account_id && this.lists_kept(this.mailbox));
                if shown {
                    this.refresh(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Brings the open mailbox up to date from its account's kept mail: the change feed
    /// applied to every kept mailbox at once (`mailstore::sync`), then its rows read again
    /// from the top, as deep as it is listed (a mailbox never listed is listed from the
    /// server and kept). False when the store does not keep it, so the caller asks the
    /// server as before.
    pub(super) fn refresh_stored(&mut self, cx: &mut Context<Self>) -> bool {
        let view = self.mailbox;
        let Some(label) = self.kept_label(view) else {
            return false;
        };
        let (Some(client), Some(db)) = (self.connection.clone(), self.db_of(&self.account_id))
        else {
            return false;
        };
        if self.fetching() {
            return true;
        }
        // The loading screen is only for a mailbox never listed before.
        if self.mails.is_empty() && !self.cache.contains_key(&view) {
            self.status = Status::Loading;
        }
        let check = self.checks.start(view, &self.query);
        let asked = Asked::now(self.changes_seen());
        // The account's address once a session per mailbox, as a first listing asks it.
        let first = !self.paged.contains(&view);
        let jmap = self.kind_of(&self.account_id) == Some(AccountKind::Jmap);
        let known_email = if jmap && first {
            self.email_of(&self.account_id)
        } else {
            None
        };
        let need_labels = self.needs_listing_labels();
        let count = need_labels
            || self
                .counted
                .is_none_or(|at| !at.stands(self.changes_seen()));
        let known_ids = listing::count_ids(self.labels.iter().map(|l| l.id.as_str()));
        let listed = self.listed_rows().count();
        let depth = check_depth(listed);
        let below = self
            .listed_rows()
            .skip(depth)
            .filter_map(|mail| mail.id.clone())
            .collect();
        let messages = self.messages_in(view);
        // Once shown from the kept mail, checked against the server too, not only the
        // change feed: once a session, and at each reload.
        let relist = !first && self.relisted.insert(view);
        let request = refresh::Refresh {
            view,
            relist,
            label,
            messages,
            depth,
            below,
            listed,
            first,
            jmap,
            known_email,
            need_labels,
            known_ids,
            count,
        };
        let generation = self.account_gen;
        let stamp = self.tally.stamp();
        let store = self.store.clone();
        let noted = self.account_id.clone();
        let stop = self.checks.stop_for(check);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = within_unless(cx.background_executor(), stop, move || {
                let refresh::Refreshed {
                    email,
                    labels,
                    counts,
                    count_after,
                    mut page,
                    changed,
                } = request.load(&*client, &db)?;
                crate::notes::follow(&*client, &noted);
                crate::reply_later::follow(&*client, &noted);
                super::mailbox::screened_new(
                    &*client,
                    store.as_deref(),
                    view,
                    &mut page.rows,
                    true,
                );
                let refills = refills(&page, messages);
                let rows: Vec<Mail> = page
                    .rows
                    .into_iter()
                    .map(|row| kept_mail(row, None))
                    .collect();
                anyhow::Ok((
                    email,
                    labels,
                    (counts, count_after),
                    rows,
                    next_token(page.more, page.cursor),
                    (changed, refills),
                ))
            })
            .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                // Kept whether or not its answer is still wanted.
                if let Ok((.., (_, true))) = &result {
                    let account = this.account_id.clone();
                    this.refill(std::slice::from_ref(&account), cx);
                }
                let shown = this.shows_checking();
                if !this.finish_check(check, cx) {
                    return;
                }
                match result {
                    Ok((email, labels, (counts, count_after), mut rows, next, (changed, _))) => {
                        let from = this.next_pages.get(&view);
                        let next = with_rows_below(&mut rows, next, this.listed_rows(), from);
                        this.check_failures = 0;
                        this.check_passed();
                        this.answered(&this.account_id.clone());
                        this.checked.insert(this.record_for(view), asked);
                        this.paged.insert(view);
                        if !this.writes.any() {
                            this.shifted.remove(&view);
                        }
                        match next {
                            Some(next) => this.next_pages.insert(view, next),
                            None => this.next_pages.remove(&view),
                        };
                        this.take_counts(counts, stamp, asked);
                        if let Some(labels) = labels {
                            this.take_listing_labels(labels);
                        }
                        // Count only; never log subjects or addresses.
                        eprintln!(
                            "nimbra: {view:?} from the kept mail ({changed} changed threads)"
                        );
                        match email {
                            Some(email) => this.show_inbox(email, rows, cx),
                            None => this.install(rows, cx),
                        }
                        this.fill_ready = true;
                        this.tend_fills(cx);
                        if !this.relisted.contains(&view) && this.mailbox == view {
                            this.refresh_stored(cx);
                        }
                        // Now that the page is shown.
                        if let Some(ids) = count_after {
                            this.count_shown(ids, cx);
                        }
                        // A change seen while this was loading may have come after it.
                        this.keep_up(cx);
                    }
                    Err(error) => this.check_failed(shown, error, cx),
                }
            })
            .ok();
        })
        .detach();
        true
    }

    /// The next page of the open mailbox from the store (the server past what it holds),
    /// from its cursor. Rows already listed are not listed twice.
    pub(super) fn load_more_kept(&mut self, token: String, cx: &mut Context<Self>) -> bool {
        let Some(cursor) = as_kept(&token).map(str::to_string) else {
            return false;
        };
        let view = self.mailbox;
        let (Some(label), Some(db)) = (self.kept_label(view), self.db_of(&self.account_id)) else {
            return false;
        };
        let Some(client) = self.connection.clone() else {
            return false;
        };
        self.loading_more = true;
        self.pause_fills(vec![self.account_id.clone()]);
        cx.notify();
        let jmap = self.kind_of(&self.account_id) == Some(AccountKind::Jmap);
        let messages = self.messages_in(view);
        let generation = self.account_gen;
        let store = self.store.clone();
        let most = kept_page(self.mails.len());
        cx.spawn(async move |this, cx| {
            let result = within(cx.background_executor(), move || {
                let (mut page, here) = crate::checking::interactive_if(jmap, || {
                    page_after(
                        &*client,
                        &db,
                        view,
                        label.as_deref(),
                        &cursor,
                        most,
                        KEPT_PAGE,
                        messages,
                    )
                })?;
                super::mailbox::screened_new(
                    &*client,
                    store.as_deref(),
                    view,
                    &mut page.rows,
                    false,
                );
                let refills = refills(&page, messages);
                let rows: Vec<Mail> = page
                    .rows
                    .into_iter()
                    .map(|row| kept_mail(row, None))
                    .collect();
                anyhow::Ok((rows, next_token(page.more, page.cursor), refills, here))
            })
            .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                this.loading_more = false;
                let refilled = match &result {
                    Ok((_, _, true, _)) => vec![this.account_id.clone()],
                    _ => Vec::new(),
                };
                this.refill(&refilled, cx);
                if this.mailbox != view {
                    cx.notify();
                    return;
                }
                if this.next_pages.get(&view) != Some(&token) {
                    cx.notify(); // drawing asks again, from where the next page starts now
                    return;
                }
                match result {
                    Ok((rows, next, _, here)) => {
                        this.page_failures = 0;
                        this.pages_here = here;
                        match next {
                            Some(next) => this.next_pages.insert(view, next),
                            None => this.next_pages.remove(&view),
                        };
                        let known = this.loaded_among(rows.iter().filter_map(|m| m.id.as_deref()));
                        let fresh: Vec<Mail> = rows
                            .into_iter()
                            .filter(|m| m.id.as_ref().is_none_or(|id| !known.contains(id)))
                            .collect();
                        this.append_page(fresh, cx);
                    }
                    Err(error) => this.page_failed(view, error, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// The next page of a search answered from the kept mail alone (`search_kept_only`):
    /// each account's next matches after its cursor (`as_kept_search`), newest first, a page
    /// of them. False when it cannot be asked.
    pub(super) fn load_more_kept_search(&mut self, token: String, cx: &mut Context<Self>) -> bool {
        let Some(cursors) = as_kept_search(&token) else {
            return false;
        };
        let view = self.mailbox;
        let query = self.query.clone();
        let Some(request) = finder::read_query(&query) else {
            return false;
        };
        let anywhere = request.has_place();
        let request = searchable(&request);
        let Some(asked) = cursors
            .iter()
            .map(|(id, at)| Some((id.clone(), self.db_of(id)?, at.clone())))
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        let own: HashMap<String, Vec<String>> = cursors
            .iter()
            .map(|(id, _)| (id.clone(), self.own_addresses(id)))
            .collect();
        let labels = self.label_ids();
        let every = view.is_every();
        let shown = self.account_id.clone();
        let generation = self.account_gen;
        let count = kept_page(self.mails.len()).max(listing::PAGE);
        self.loading_more = true;
        // Read from the store: no account's download waits for it.
        self.pause_fills(Vec::new());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move {
                    let mut mails = Vec::new();
                    let mut ended = HashSet::new();
                    for (account, db, at) in asked {
                        let label = |name: &str| labels.id(Some(&account), name);
                        let request = with_me(&request, &own, &account);
                        let rows = match &at {
                            Some(last) => db.search_after(&request, count, label, last),
                            None => db.search(&request, count, label),
                        }?;
                        if rows.len() < count {
                            ended.insert(account.clone());
                        }
                        let mark = (every || account != shown).then_some(account.as_str());
                        mails.extend(rows.into_iter().map(|row| kept_mail(row, mark)));
                    }
                    mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
                    // Past the page: an account's rows not taken are asked for again next.
                    let cut = mails.len() > count;
                    mails.truncate(count);
                    if cut {
                        ended.clear();
                    }
                    anyhow::Ok((mails, ended))
                })
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                this.loading_more = false;
                if this.mailbox != view
                    || this.query != query
                    || this.next_pages.get(&view) != Some(&token)
                {
                    cx.notify();
                    return;
                }
                match found {
                    Ok((mails, ended)) => {
                        this.pages_here = true;
                        let next = cursors_after(
                            &cursors,
                            &mails,
                            |m| this.account_of(m).to_string(),
                            &ended,
                        );
                        match kept_search_token(&next).filter(|_| !mails.is_empty()) {
                            Some(next) => this.next_pages.insert(view, next),
                            None => this.next_pages.remove(&view),
                        };
                        let known: HashSet<_> =
                            this.mails.iter().map(|m| this.thread_key(m)).collect();
                        let fresh: Vec<Mail> = mails
                            .into_iter()
                            .filter(|m| {
                                found_by_search(&m.labels, anywhere)
                                    && !known.contains(&this.thread_key(m))
                            })
                            .collect();
                        let from = this.mails.len();
                        this.done.extend(std::iter::repeat_n(false, fresh.len()));
                        this.mails.extend(fresh);
                        this.keep_page(from);
                    }
                    Err(error) => this.page_failed(view, error, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// Whether the kept mail answers a search of `view` with its messages kept one by one: a
    /// list of messages, beside the servers' messages. Offline, the kept conversations stand
    /// in for them, as more of the mail is kept so.
    fn kept_messages(&self, view: View) -> bool {
        self.messages_in(view) && !self.offline
    }

    /// The finder's results from every kept mail in scope, put in at their dates (`add_hits`):
    /// what was kept months ago is found offline too.
    pub(super) fn kept_hits(&mut self, query: &str, generation: u64, cx: &mut Context<Self>) {
        // As `search_kept_first`: messages beside the servers' messages, never conversations.
        let messages = self.kept_messages(View::Search);
        let Some(query) = finder::read_query(query).filter(mailstore::can_search) else {
            return;
        };
        let labels = self.label_ids();
        let anywhere = query.has_place();
        let query = searchable(&query);
        let scope = self.scope();
        // Every account is the Space shown's: never another Space's kept mail.
        let asked: Vec<(String, Arc<MailStore>)> = self
            .dbs
            .iter()
            .filter(|(id, _)| match &scope {
                Scope::All => self.settings.space_accounts().any(|a| a.id == **id),
                Scope::Account(account) => *id == account,
            })
            .map(|(id, db)| (id.clone(), db.clone()))
            .collect();
        if asked.is_empty() {
            return;
        }
        let own = self.own_of(&asked);
        self.finder_coming.kept = true;
        let shown = self.account_id.clone();
        let stop = self.finder_stop.clone();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move {
                    // Until something else is typed: a search nobody waits for any more only
                    // holds up the one after it.
                    nimbra_core::quota::unless(&stop, || {
                        let mut mails: Vec<Mail> = Vec::new();
                        for (account, db) in asked {
                            let label = |name: &str| labels.id(Some(&account), name);
                            let query = with_me(&query, &own, &account);
                            let rows = if messages {
                                db.search_messages(&query, FINDER_HITS, label)
                            } else {
                                db.search(&query, FINDER_HITS, label)
                            };
                            let Ok(rows) = rows else {
                                continue;
                            };
                            let mark = (account != shown).then_some(account.as_str());
                            mails.extend(
                                rows.into_iter()
                                    .filter(|row| found_by_search(&row.labels, anywhere))
                                    .map(|row| kept_mail(row, mark)),
                            );
                        }
                        mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
                        mails
                    })
                })
                .await;
            this.update(cx, |this, cx| {
                if this.finder_gen != generation {
                    return;
                }
                this.finder_coming.kept = false;
                this.add_hits(found.iter().map(Hit::from_mail).collect());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Nimbra {
    /// The addresses each of these accounts sends from (`own_addresses`), for a search's
    /// `from:me` (`with_me`).
    fn own_of(&self, asked: &[(String, Arc<MailStore>)]) -> HashMap<String, Vec<String>> {
        asked
            .iter()
            .map(|(id, _)| (id.clone(), self.own_addresses(id)))
            .collect()
    }

    /// Whether `account`'s mail service is holding it back: it said to slow down
    /// (`is_busy`), or it is Gmail over IMAP and said `System Error (Failure)`
    /// (`gmail_limit_said`), which from any other server is no limit. What waits a cooldown
    /// out (`first_sync::cool_down`).
    pub(super) fn limited(&self, account: &str, error: &anyhow::Error) -> bool {
        is_busy(error) || (gmail_limit_said(error) && self.gmail_imap(account))
    }

    /// The account is Gmail added with an app password (over IMAP), not through Gmail's API.
    pub(super) fn gmail_imap(&self, account: &str) -> bool {
        self.servers_of(account).is_some_and(|s| s.is_gmail())
    }

    /// Whether `error` came of Gmail's limit: it said to slow down, or a check ran out of
    /// time (`TooSlow`) while the account's requests waited on that limit, which is no slow
    /// server. Said and tried again as a slow-down, not as "took too long".
    pub(super) fn held_by_limit(&self, error: &anyhow::Error) -> bool {
        retry_read(error)
            || self.limited(&self.account_id, error)
            || (error.is::<crate::checking::TooSlow>()
                && nimbra_core::quota::held_back(&self.account_id))
    }

    /// A search the kept mail answers whole, when every account searched keeps all its mail
    /// (everything, all downloaded): listed from it at once, the servers not asked. Anything
    /// else, or a full page (there may be more), goes to the servers (`server_search`).
    /// Whether it was listed so.
    pub(super) fn search_kept_only(&mut self, cx: &mut Context<Self>) -> bool {
        let query = self.query.clone();
        // The kept mail finds conversations: a list of messages asks the servers.
        if self.server_search.as_ref() == Some(&query) || self.messages_in(self.mailbox) {
            return false;
        }
        let Some(request) = finder::read_query(&query).filter(mailstore::answers_whole) else {
            return false;
        };
        let view = self.mailbox;
        let ids: Vec<String> = if view.is_every() {
            self.every_accounts(view)
                .into_iter()
                .map(|(id, ..)| id)
                .collect()
        } else {
            vec![self.account_id.clone()]
        };
        let Some(asked) = self.kept_whole(&ids) else {
            return false;
        };
        let own = self.own_of(&asked);
        let labels = self.label_ids();
        let generation = self.account_gen;
        let shown = self.account_id.clone();
        cx.spawn(async move |this, cx| {
            let mails = cx
                .background_spawn(kept_search_rows(
                    asked,
                    own,
                    request,
                    labels,
                    view.is_every(),
                    shown,
                    false,
                ))
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation || this.mailbox != view || this.query != query {
                    return;
                }
                let full = mails.len() >= listing::PAGE;
                eprintln!(
                    "nimbra: Search from the kept mail alone ({} threads)",
                    mails.len()
                );
                // A full page goes on from the kept mail as the list is scrolled; its total
                // is the servers' count until the last page is in (`search_total`).
                let start: SearchCursors = ids.iter().map(|id| (id.clone(), None)).collect();
                let cursors = cursors_after(
                    &start,
                    &mails,
                    |m| this.account_of(m).to_string(),
                    &HashSet::new(),
                );
                match kept_search_token(&cursors).filter(|_| full) {
                    Some(token) => {
                        this.next_pages.insert(view, token);
                    }
                    None => {
                        this.next_pages.remove(&view);
                        this.search_total = Some((query, (mails.len(), true)));
                    }
                }
                this.install(mails, cx);
                this.status = Status::Ready;
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// The kept mail of each account in `ids`, when every one keeps all its mail and has it
    /// all: then it answers a search whole (`mailstore::answers_whole`). `None` otherwise.
    fn kept_whole(&self, ids: &[String]) -> Option<Vec<(String, Arc<MailStore>)>> {
        let complete = |id: &String| {
            window_of(&self.settings, id) == Window::Everything
                && self.fills.get(id).is_some_and(|fill| {
                    let progress = fill.progress();
                    progress.done && progress.stalled.is_none()
                })
        };
        let asked: Vec<(String, Arc<MailStore>)> = ids
            .iter()
            .filter_map(|id| Some((id.clone(), self.db_of(id)?)))
            .collect();
        (!ids.is_empty() && asked.len() == ids.len() && ids.iter().all(complete)).then_some(asked)
    }

    /// How many conversations a search finds in all, counted in the kept mail when it
    /// answers the search whole (`kept_whole`): exact, where the servers can only estimate.
    /// `None` when it does not, the servers counting instead (`count_search`). Given up on once
    /// `stop` is set.
    pub(super) fn kept_count(
        &self,
        query: &str,
        asked: &[(Option<String>, Arc<nimbra_core::mail::Client>)],
        stop: Arc<std::sync::atomic::AtomicBool>,
    ) -> Option<impl std::future::Future<Output = Option<(usize, bool)>> + use<>> {
        if self.messages_in(View::Search) {
            return None;
        }
        let request = finder::read_query(query).filter(mailstore::answers_whole)?;
        let ids: Vec<String> = asked
            .iter()
            .map(|(id, _)| id.clone().unwrap_or_else(|| self.account_id.clone()))
            .collect();
        let asked = self.kept_whole(&ids)?;
        let own = self.own_of(&asked);
        let labels = self.label_ids();
        Some(async move {
            let request = searchable(&request);
            let mut total = 0;
            for (account, db) in asked {
                let label = |name: &str| labels.id(Some(&account), name);
                let request = with_me(&request, &own, &account);
                total +=
                    nimbra_core::quota::unless(&stop, || db.search_count(&request, label)).ok()?;
            }
            Some((total, true))
        })
    }

    /// A search lists what the kept mail has at once, while the servers are asked
    /// (`check`): their answer, which goes further back, goes in beside it when it comes
    /// (`with_found_here`), and it beside theirs when it comes after them. The kept mail
    /// matches any case and accent, and words by their start, so it finds what a server may
    /// not (Gmail matches whole words). The account shown's kept mail for its own search; for every
    /// account's (`View::every(View::Search)`), that of each account searched, newest first.
    /// Only what the kept mail surely finds (`MailStore::search`).
    /// Nothing when no account searched keeps mail.
    pub(super) fn search_kept_first(&mut self, check: u64, cx: &mut Context<Self>) {
        self.search_here = None;
        // A list of messages is answered with the messages kept one by one, never mixed
        // with conversations (`kept_messages`).
        let messages = self.kept_messages(self.mailbox);
        let query = self.query.clone();
        let Some(request) = finder::read_query(&query).filter(mailstore::can_search) else {
            return;
        };
        let view = self.mailbox;
        let asked = self.kept_searched();
        if asked.is_empty() {
            return;
        }
        let own = self.own_of(&asked);
        let labels = self.label_ids();
        let generation = self.account_gen;
        let shown = self.account_id.clone();
        self.search_here = Some((check, None));
        cx.spawn(async move |this, cx| {
            let mails = cx
                .background_spawn(kept_search_rows(
                    asked,
                    own,
                    request,
                    labels,
                    view.is_every(),
                    shown,
                    messages,
                ))
                .await;
            this.update(cx, |this, cx| {
                // Why no server answered, if none did meanwhile.
                let unanswered = match &this.search_here {
                    Some((of, _)) if *of == check => {
                        // No longer looking (`searching_here`), whatever was found.
                        cx.notify();
                        this.search_here.take().and_then(|(_, why)| why)
                    }
                    _ => None,
                };
                // The search changed, or another check started since: not for it. A check
                // over already had its servers' answer (or every account's, failed or out of
                // time): the kept mail's hits go in beside it.
                let current = this.checks.is_current(check, view, &query);
                if this.account_gen != generation
                    || this.mailbox != view
                    || this.query != query
                    || !this.checks.is_latest(check)
                {
                    return;
                }
                if mails.is_empty() {
                    if let Some(why) = unanswered
                        && this.mails.is_empty()
                        && this.status == Status::Loading
                    {
                        this.status = Status::Failed(why);
                        cx.notify();
                    }
                    return;
                }
                this.search_found_here = Some((check, mails.clone()));
                // Some servers have answered already: the hits go in at their dates, those of
                // accounts still to answer until their servers do, those of the others
                // beside their answers (as new as their last rows, while they have more).
                if !current || (view.is_every() && this.status != Status::Loading) {
                    let pages = if view.is_every() {
                        this.all_next.get(&view)
                    } else {
                        None
                    };
                    let more = |id: &str| {
                        if view.is_every() {
                            this.search_heard_from(check, id)
                                && pages.is_some_and(|pages| pages.contains_key(id))
                        } else {
                            this.next_pages.contains_key(&view)
                        }
                    };
                    let mut list = this.listed();
                    let before = list.len();
                    crate::listing::with_found_here(
                        &mut list,
                        mails,
                        |m| this.account_of(m).to_string(),
                        |id| more(id),
                        |m| this.thread_key(m),
                        |m| m.timestamp_ms,
                    );
                    if list.len() > before {
                        eprintln!(
                            "nimbra: Search from the kept mail, beside the servers' ({} threads)",
                            list.len() - before
                        );
                        this.install_found_here(list, current, cx);
                        // Every server failed, but this Mac has matches: they show, not the
                        // error.
                        if unanswered.is_some() || matches!(this.status, Status::Failed(_)) {
                            this.status = Status::Ready;
                            this.search_on_from_kept();
                        }
                        cx.notify();
                    }
                    return;
                }
                // Count only; never the words searched for.
                eprintln!(
                    "nimbra: Search from the kept mail ({} threads)",
                    mails.len()
                );
                this.install_found_here(mails, true, cx);
                if this.status == Status::Loading {
                    this.status = Status::Ready;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The accounts the search shown looks in, with their kept mail.
    fn kept_searched(&self) -> Vec<(String, Arc<MailStore>)> {
        let ids: Vec<String> = if self.mailbox.is_every() {
            let accounts = self.every_accounts(self.mailbox).into_iter();
            accounts.map(|(id, ..)| id).collect()
        } else {
            vec![self.account_id.clone()]
        };
        ids.into_iter()
            .filter_map(|id| Some((id.clone(), self.db_of(&id)?)))
            .collect()
    }

    /// No server answered the search shown: it goes on from the kept mail, after what is
    /// listed of it, as far back as this computer keeps mail (`load_more_kept_search`).
    fn search_on_from_kept(&mut self) {
        let view = self.mailbox;
        if view.base() != View::Search
            || self.kept_messages(view)
            || self.mails.is_empty()
            || self.next_pages.contains_key(&view)
            || !finder::read_query(&self.query).is_some_and(|q| mailstore::can_search(&q))
        {
            return;
        }
        let start = (self.kept_searched().into_iter())
            .map(|(id, _)| (id, None))
            .collect();
        let cursors = cursors_after(
            &start,
            &self.mails,
            |m| self.account_of(m).to_string(),
            &HashSet::new(),
        );
        if let Some(token) = kept_search_token(&cursors) {
            self.more_failed.remove(&view);
            self.next_pages.insert(view, token);
        }
    }

    /// Lists the kept mail's hits for a search (`search_kept_first`). While the servers are
    /// still to answer (`waiting`), a result opened from the search panel waits for them
    /// (`search_opened`), which keeps it listed while it is open even if they do not find it.
    fn install_found_here(&mut self, rows: Vec<Mail>, waiting: bool, cx: &mut Context<Self>) {
        let opened = self.search_opened.clone();
        self.install(rows, cx);
        if waiting {
            self.search_opened = opened;
        }
    }
}

/// The kept mail's answer to a search, newest first: each account's threads (`asked`), or
/// its messages kept one by one with `messages` (`MailStore::search_messages`),
/// marked with their account's when `every` account is searched or it is not the one shown.
/// Trash and Spam only when the search says to look there (`in:`), as the servers.
async fn kept_search_rows(
    asked: Vec<(String, Arc<MailStore>)>,
    own: HashMap<String, Vec<String>>,
    request: nimbra_core::query::Query,
    labels: LabelIds,
    every: bool,
    shown: String,
    messages: bool,
) -> Vec<Mail> {
    let anywhere = request.has_place();
    let request = searchable(&request);
    let mut mails: Vec<Mail> = Vec::new();
    for (account, db) in asked {
        let label = |name: &str| labels.id(Some(&account), name);
        let request = with_me(&request, &own, &account);
        let rows = if messages {
            db.search_messages(&request, listing::PAGE, label)
        } else {
            db.search(&request, listing::PAGE, label)
        }
        .unwrap_or_default();
        let mark = (every || account != shown).then_some(account.as_str());
        mails.extend(
            rows.into_iter()
                .filter(|row| found_by_search(&row.labels, anywhere))
                .map(|row| kept_mail(row, mark)),
        );
    }
    mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
    mails.truncate(listing::PAGE);
    mails
}

/// `query` as the kept mail is asked it: without `in:`, Trash and Spam left out by the
/// search itself (`hidden_from_search`), so a page is filled past newer mail in them rather
/// than cut short when they are dropped after (and taken for the whole answer).
pub(super) fn searchable(query: &nimbra_core::query::Query) -> nimbra_core::query::Query {
    use nimbra_core::query::{Group, Place, Term, What};
    let mut query = query.clone();
    if !query.has_place() {
        for place in [Place::Trash, Place::Spam] {
            query.groups.push(Group(vec![Term {
                not: true,
                what: What::In(place),
            }]));
        }
    }
    query
}

/// `query` with `from:me` and the like as `account`'s own addresses (`Query::with_me`):
/// the kept mail would take "me" as a word and find anyone whose name starts so.
fn with_me(
    query: &nimbra_core::query::Query,
    own: &HashMap<String, Vec<String>>,
    account: &str,
) -> nimbra_core::query::Query {
    let addresses: Vec<&str> = own
        .get(account)
        .map(|a| a.iter().map(String::as_str).collect())
        .unwrap_or_default();
    query.with_me(&addresses)
}

/// Whether a row with these labels is a search result: never a shared mailbox's
/// (`mail::SHARED`), which is listed in its own folders alone; one in Trash or Spam only
/// when the search looks there (`anywhere`, `hidden_from_search`).
pub(super) fn found_by_search(labels: &[String], anywhere: bool) -> bool {
    !labels.iter().any(|label| label == mail::SHARED) && (anywhere || !hidden_from_search(labels))
}

/// What Gmail's search leaves out unless asked: Trash and Spam.
fn hidden_from_search(labels: &[String]) -> bool {
    labels
        .iter()
        .any(|label| label == "TRASH" || label == "SPAM")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_of_the_kept_mail_grows_with_the_list() {
        for (listed, page) in [(0, 50), (50, 50), (100, 50), (300, 150), (90_000, 500)] {
            assert_eq!(kept_page(listed), page, "{listed} listed");
        }
    }

    #[test]
    fn a_search_of_kept_mail_fills_its_page_past_newer_trash() {
        use nimbra_core::testing::Fake;
        let fake = Fake::new("me@example.com");
        let now = nimbra_core::query::midnight(nimbra_core::query::today()) * 1000;
        // The newest matches deleted, older ones in the inbox.
        for n in 0..40 {
            fake.add(Fake::thread(&format!("t{n}"), &["TRASH"], now - n * 60_000));
        }
        for n in 40..140 {
            fake.add(Fake::thread(&format!("i{n}"), &["INBOX"], now - n * 60_000));
        }
        let db = MailStore::temp();
        let page = nimbra_core::mailstore::page;
        page(&*fake, &db, View::Inbox, None, None, 200).unwrap();
        page(&*fake, &db, View::Trash, None, None, 200).unwrap();
        let found = |text: &str| {
            futures::executor::block_on(kept_search_rows(
                vec![("a".into(), db.clone())],
                HashMap::new(),
                finder::read_query(text).unwrap(),
                LabelIds::default(),
                false,
                "a".into(),
                false,
            ))
        };
        let rows = found("subject");
        assert_eq!(rows.len(), listing::PAGE, "a full page: there is more");
        assert!(rows.iter().all(|m| !m.labels.iter().any(|l| l == "TRASH")));
        assert_eq!(found("subject in:trash").len(), listing::PAGE);
    }

    #[test]
    fn from_me_in_kept_mail_is_the_accounts_own_addresses() {
        let own = HashMap::from([("a".to_string(), vec!["me@example.org".to_string()])]);
        let query = finder::read_query("from:me").unwrap();
        assert_eq!(
            with_me(&query, &own, "a").to_string(),
            "from:me@example.org"
        );
        assert_eq!(with_me(&query, &own, "b").to_string(), "from:me");
    }

    #[test]
    fn in_anywhere_says_where_to_look_not_what_to_find() {
        let can = |text: &str| {
            finder::read_query(text).is_some_and(|q| mailstore::can_search(&q))
                && finder::read_query(text).is_some_and(|q| q.has_place())
        };
        assert!(can("x11 in:anywhere"));
        assert!(can("IN:ANYWHERE x11"));
        // Nothing to find in the kept mail, only where to look.
        assert!(!finder::read_query("in:anywhere").is_some_and(|q| mailstore::can_search(&q)));
    }

    #[test]
    fn a_kept_cursor_is_told_apart_from_a_server_token() {
        let token = kept_token("1700000000000:42");
        assert_eq!(as_kept(&token), Some("1700000000000:42"));
        assert_eq!(as_kept("08123456789"), None);
        assert_eq!(as_kept(""), None);
    }

    #[test]
    fn there_is_a_next_page_only_when_there_is_more() {
        assert_eq!(
            next_token(true, Some("c".into()))
                .as_deref()
                .and_then(as_kept),
            Some("c")
        );
        assert_eq!(next_token(false, Some("c".into())), None);
        assert_eq!(next_token(true, None), None);
    }

    #[test]
    fn each_change_relabels_the_kept_thread_and_undo_reverses_it() {
        use mail::Change::*;
        for change in [
            Archive, Unarchive, Trash, Untrash, Star, Unstar, MarkRead, MarkUnread, Spam, NotSpam,
        ] {
            let (add, remove) = relabeling(change);
            assert!(!add.is_empty() || !remove.is_empty());
            assert!(add.iter().all(|l| !remove.contains(l)));
            if let Some(undo) = change.inverse() {
                let (undo_add, undo_remove) = relabeling(undo);
                assert_eq!(undo_add, remove, "{change:?}");
                assert_eq!(undo_remove, add, "{change:?}");
            }
        }
        assert_eq!(relabeling(MarkRead), (&[][..], &["UNREAD"][..]));
    }

    #[test]
    fn each_kind_of_account_is_filled_at_its_own_pace() {
        let same = |a: StartFill, b: StartFill| std::ptr::fn_addr_eq(a, b);
        for (kind, start, budget) in [
            (FillKind::Imap, Backfill::start_eager as StartFill, None),
            (
                FillKind::GmailImap,
                Backfill::start,
                GMAIL_IMAP_PACE.daily_bytes,
            ),
            (FillKind::Gmail, Backfill::start, None),
            (FillKind::Microsoft, Backfill::start_adaptive, None),
            (FillKind::Jmap, Backfill::start_adaptive, None),
        ] {
            let (starts, pace) = fill_start(kind);
            assert!(same(starts, start), "{kind:?}");
            assert_eq!(pace.daily_bytes, budget, "{kind:?}");
            assert_eq!(pace.pause, Duration::from_secs(1), "{kind:?}");
        }
    }

    #[test]
    fn the_hint_says_how_far_the_fill_has_come() {
        let filling = mailstore::Progress {
            threads: 4120,
            running: true,
            ..Default::default()
        };
        assert_eq!(
            fill_hint(&filling).as_deref(),
            Some("Counting mail: 4,120 conversations so far")
        );
        assert_eq!(fill_fraction(&filling), None);
        // With conversations off, the messages one by one are listed next: how many so
        // far, with no share yet (nothing is done, though every conversation is).
        let listing = mailstore::Progress {
            threads: 27869,
            listed: true,
            messages: 12350,
            with_messages: 27869,
            running: true,
            ..Default::default()
        };
        assert_eq!(
            fill_hint(&listing).as_deref(),
            Some("Listing messages: 12,350 messages so far")
        );
        assert_eq!(fill_fraction(&listing), None);
        let downloading = mailstore::Progress {
            threads: 9000,
            listed: true,
            messages_listed: true,
            with_messages: 7750,
            without_messages: 1250,
            running: true,
            ..Default::default()
        };
        assert_eq!(
            fill_hint(&downloading).as_deref(),
            Some("Downloading mail: 1,250 conversations left")
        );
        assert_eq!(fill_fraction(&downloading), Some(7750. / 9000.));
        let done = mailstore::Progress {
            threads: 9000,
            done: true,
            // Mid-March 2025, far from a month's edge in any time zone.
            oldest_ms: Some(1_742_000_000_000),
            ..Default::default()
        };
        assert_eq!(fill_hint(&done).as_deref(), Some("Kept since March 2025"));
        assert_eq!(fill_hint(&mailstore::Progress::default()), None);
    }

    #[test]
    fn a_waiting_fill_says_why_and_when_it_goes_on() {
        use chrono::TimeZone as _;
        // At a time of its own: near midnight, a minute from now is tomorrow.
        let clock = |hour, minute| -> SystemTime {
            let at = chrono::Local.with_ymd_and_hms(2026, 6, 10, hour, minute, 30);
            at.unwrap().into()
        };
        let noon = clock(12, 0);
        let paused_note = |progress: &_, cooling| paused_note_at(progress, cooling, noon);
        let going = mailstore::Progress {
            running: true,
            ..Default::default()
        };
        assert_eq!(paused_note(&going, None), None);
        let offline = mailstore::Progress {
            stalled: Some(Stalled::Offline),
            ..going.clone()
        };
        assert_eq!(
            paused_note(&offline, None).as_deref(),
            Some("You’re offline")
        );
        // With when it tries again, while that is still ahead.
        let later = mailstore::Progress {
            retry_at: Some(noon + Duration::from_secs(300)),
            ..offline.clone()
        };
        let note = paused_note(&later, None).unwrap_or_default();
        assert!(note.starts_with("You’re offline. Retrying "), "{note}");
        // A daily limit's wait runs past midnight: the day says so.
        let limit = mailstore::Progress {
            stalled: Some(Stalled::DailyLimit),
            retry_at: Some(noon + Duration::from_secs(24 * 3600)),
            ..going.clone()
        };
        let note = paused_note(&limit, None).unwrap_or_default();
        assert!(
            note.starts_with("Daily download limit reached. Retrying tomorrow at "),
            "{note}"
        );
        // The account held back by its mail service pauses the fill: that is why.
        let held = mailstore::Progress {
            paused: true,
            ..going.clone()
        };
        let note = paused_note(&held, Some(Duration::from_secs(60))).unwrap_or_default();
        assert!(
            note.starts_with("The server asked to slow down. Retrying at "),
            "{note}"
        );
        // Held back just before midnight, it goes on the day after.
        let note = paused_note_at(&held, Some(Duration::from_secs(60)), clock(23, 59));
        let note = note.unwrap_or_default();
        assert!(
            note.starts_with("The server asked to slow down. Retrying tomorrow at "),
            "{note}"
        );
        // Not once done.
        let done = mailstore::Progress {
            done: true,
            ..offline
        };
        assert_eq!(paused_note(&done, None), None);
    }

    #[test]
    fn what_holds_a_fill_up_is_said_once() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let mut watch = FillWatch::default();
        let paused = mailstore::Progress {
            running: true,
            paused: true,
            ..Default::default()
        };
        // A short pause is not said, a long one once, and its end.
        assert!(watch.look(&paused, at(0), "a page is loading").is_empty());
        assert!(watch.look(&paused, at(60), "a page is loading").is_empty());
        assert_eq!(
            watch.look(&paused, at(130), "a page is loading"),
            ["older mail paused for 130 s (a page is loading)"]
        );
        assert!(watch.look(&paused, at(400), "a page is loading").is_empty());
        let going = mailstore::Progress {
            running: true,
            listed: true,
            ..Default::default()
        };
        assert_eq!(
            watch.look(&going, at(410), ""),
            ["older mail resumed after 410 s paused"]
        );
        // A short pause that ended is never said.
        assert!(watch.look(&paused, at(420), "").is_empty());
        assert!(watch.look(&going, at(430), "").is_empty());
        // A step that runs long: said once, then again only for another step.
        let step = |since| mailstore::Progress {
            step_since: Some(at(since)),
            ..going.clone()
        };
        assert!(watch.look(&step(500), at(560), "").is_empty());
        assert_eq!(
            watch.look(&step(500), at(630), ""),
            ["older mail: a step has run 130 s (listing messages)"]
        );
        assert!(watch.look(&step(500), at(900), "").is_empty());
        assert_eq!(watch.look(&step(1000), at(1200), "").len(), 1);
    }

    #[test]
    fn a_long_fill_says_how_far_it_has_come() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let mut watch = FillWatch::default();
        let listing = |threads| mailstore::Progress {
            running: true,
            threads,
            ..Default::default()
        };
        // Nothing before five minutes; then how far, each five minutes.
        assert!(watch.look(&listing(0), at(0), "").is_empty());
        assert!(watch.look(&listing(500), at(200), "").is_empty());
        assert_eq!(
            watch.look(&listing(500), at(300), ""),
            [
                "older mail: listing conversations (500 threads, 0 messages listed, 0 without their messages)"
            ]
        );
        // Not moved since: said as such.
        assert_eq!(
            watch.look(&listing(500), at(610), ""),
            ["older mail: no headway in 310 s (listing conversations)"]
        );
        // A pause says itself: no headway is not said meanwhile, and the clock starts
        // again after it.
        let paused = mailstore::Progress {
            paused: true,
            ..listing(500)
        };
        assert!(watch.look(&paused, at(700), "").is_empty());
        assert!(watch.look(&listing(500), at(800), "").is_empty());
        assert!(watch.look(&listing(500), at(1000), "").is_empty());
        assert_eq!(watch.look(&listing(500), at(1100), "").len(), 1);
        // Done, or stopped: nothing.
        let done = mailstore::Progress {
            done: true,
            ..listing(900)
        };
        assert!(watch.look(&done, at(2000), "").is_empty());
    }

    #[test]
    fn the_sidebar_counts_conversations_until_there_is_a_total() {
        let fill = |account: &str, progress| (account.to_string(), progress);
        let listing = mailstore::Progress {
            running: true,
            threads: 1200,
            ..Default::default()
        };
        let downloading = mailstore::Progress {
            running: true,
            listed: true,
            messages_listed: true,
            threads: 400,
            with_messages: 100,
            without_messages: 300,
            ..Default::default()
        };
        let done = mailstore::Progress {
            done: true,
            threads: 9000,
            ..downloading.clone()
        };
        assert_eq!(downloading_of(&[fill("a", done.clone())]), None);
        // One listing: no share yet, but how many it has kept.
        assert_eq!(
            downloading_of(&[fill("a", listing.clone()), fill("b", done.clone())]),
            Some(Downloading {
                fraction: None,
                only: Some("a".into()),
                conversations: 1200,
            })
        );
        // Every one listed: the messages' share.
        assert_eq!(
            downloading_of(&[fill("b", downloading.clone())]).and_then(|d| d.fraction),
            Some(0.25)
        );
        // Several, one still listing: no share, every one's conversations together.
        assert_eq!(
            downloading_of(&[fill("a", listing), fill("b", downloading)]),
            Some(Downloading {
                fraction: None,
                only: None,
                conversations: 1600,
            })
        );
    }

    #[test]
    fn a_busy_jmap_read_waits_without_hiding_failed_edits() {
        let busy = anyhow::Error::new(mail::Busy);
        assert!(super::retry_read(&busy));
        assert!(!is_busy(&busy));
        assert!(super::retry_read(&anyhow::Error::new(mail::RateLimited)));
        assert!(!super::retry_read(&anyhow::Error::new(mail::Offline)));
    }

    #[test]
    fn a_rate_limit_is_never_said() {
        assert!(quiet_failure(true));
        // Any other failure: said, as before.
        assert!(!quiet_failure(false));
        assert!(is_busy(&anyhow::Error::new(mail::RateLimited)));
        // The words alone are not the server asking to slow down.
        assert!(!is_busy(&anyhow::anyhow!("too many requests")));
        // Gmail over IMAP, past its bandwidth limit: a limit for Gmail's accounts only
        // (`Nimbra::limited`), so not one for every server.
        let failure = anyhow::anyhow!("No Response: System Error (Failure)").context("checking");
        assert!(super::gmail_limit_said(&failure) && !is_busy(&failure));
        // A connection closed without a TLS goodbye is offline, never a limit.
        let hung_up = anyhow::anyhow!("peer closed connection without sending TLS close_notify")
            .context(mail::Offline);
        assert!(!super::gmail_limit_said(&hung_up) && !is_busy(&hung_up));
    }

    #[test]
    fn a_busy_server_is_said_in_the_language_shown() {
        // An edit or a send that could not get a slot, when it is said.
        assert_eq!(
            error_text(&anyhow::Error::new(mail::Busy)),
            t!("errors-busy").to_string()
        );
    }

    #[test]
    fn a_slow_server_is_not_said_to_be_offline() {
        // A reply that timed out: the engine keeps Offline under it, so it is tried again.
        let slow = anyhow::Error::new(mail::Offline).context(mail::NoAnswer {
            host: "imap.example.com".into(),
        });
        assert_eq!(
            error_text(&slow),
            t!("errors-no-answer", host = "imap.example.com").to_string()
        );
        assert_ne!(error_text(&slow), t!("errors-offline").to_string());
    }

    fn row(id: &str, account: &str, timestamp_ms: i64) -> Mail {
        let mut row = crate::data::Row::from_summary(mail::Summary {
            id: id.into(),
            sender: String::new(),
            sender_address: String::new(),
            brand_domain: None,
            authenticity: mail::Authenticity::Unknown,
            proof: mail::Proof::Unread,
            subject: String::new(),
            snippet: String::new(),
            timestamp_ms,
            received_ms: None,
            arrived_ms: None,
            message_count: 1,
            unread: false,
            starred: false,
            labels: Vec::new(),
            message_labels: Vec::new(),
            senders: Vec::new(),
            message_ids: Vec::new(),
            has_attachments: None,
            has_invite: None,
            people: Vec::new(),
            shapes: Vec::new(),
        });
        row.account = Some(account.into());
        Mail::from(row)
    }

    #[test]
    fn every_accounts_next_pages_merge_newest_first_and_skip_what_is_listed() {
        let mut list = vec![row("a1", "a", 100)];
        let known: HashSet<ThreadKey> = [("a1".to_string(), "a".to_string())].into();
        let mut pages: HashMap<String, String> =
            [("a".into(), "pa".into()), ("b".into(), "pb".into())].into();
        let results = vec![
            (
                "a".to_string(),
                "pa".to_string(),
                Ok((vec![row("a1", "a", 100), row("a2", "a", 50)], None)),
            ),
            (
                "b".to_string(),
                "pb".to_string(),
                Ok((vec![row("b1", "b", 80)], Some("pb2".into()))),
            ),
        ];
        assert!(more_of_every(&mut list, &known, &mut pages, results).is_none());
        let ids: Vec<_> = list.iter().map(|m| m.id.clone().unwrap()).collect();
        assert_eq!(ids, ["a1", "b1", "a2"]);
        assert_eq!(pages.get("a"), None);
        assert_eq!(pages.get("b").map(String::as_str), Some("pb2"));
    }

    fn ids(rows: &[Mail]) -> Vec<&str> {
        rows.iter().filter_map(|mail| mail.id.as_deref()).collect()
    }

    #[test]
    fn rows_a_check_did_not_reach_stay_and_the_list_goes_on_after_them() {
        let listed = [("a", 3), ("b", 2), ("c", 1), ("d", 0)].map(|(id, at)| row(id, "", at));
        let (checked, from) = (kept_token("checked"), kept_token("from"));
        // New mail, and the answer stops at b: c and d stay.
        let mut rows = vec![row("new", "", 50), row("a", "", 3), row("b", "", 2)];
        let next = with_rows_below(&mut rows, Some(checked.clone()), listed.iter(), Some(&from));
        assert_eq!(ids(&rows), ["new", "a", "b", "c", "d"]);
        assert_eq!(next, Some(from.clone()));
        // b is gone, and the answer went past it: it is not put back.
        let mut rows = vec![row("a", "", 3), row("c", "", 1)];
        let next = with_rows_below(&mut rows, Some(checked.clone()), listed.iter(), Some(&from));
        assert_eq!(ids(&rows), ["a", "c", "d"]);
        assert_eq!(next, Some(from.clone()));
        // Nothing below it: the list goes on from the answer.
        let mut rows = listed.to_vec();
        let next = with_rows_below(&mut rows, Some(checked.clone()), listed.iter(), Some(&from));
        assert_eq!((ids(&rows).len(), next), (4, Some(checked)));
    }

    /// A list with rows older than the kept mail (a page past the window) grew by a page at
    /// every check, down to every row kept (core#297).
    #[test]
    fn checks_list_no_deeper_than_they_did_before() {
        let kept: Vec<Mail> = (0..5_000)
            .map(|at| row(&format!("s{at}"), "", 10_000 - at))
            .collect();
        let past = (0..100).map(|at| row(&format!("p{at}"), "", 100 - at));
        let mut listed: Vec<Mail> = kept[..500].iter().cloned().chain(past).collect();
        let from = kept_token("from");
        for _ in 0..5 {
            // A check: the kept mail's newest rows, as deep as `check_depth` says.
            let depth = check_depth(listed.len());
            let mut rows = kept[..depth].to_vec();
            let next = Some(kept_token("next"));
            with_rows_below(&mut rows, next, listed.iter(), Some(&from));
            listed = rows;
        }
        assert_eq!(listed.len(), 600);
        assert_eq!(check_depth(listed.len()), 500);
        assert_eq!(check_depth(3), listing::PAGE);
    }

    #[test]
    fn an_answer_with_the_whole_mailbox_or_from_the_server_stands_alone() {
        let listed = [row("a", "", 3), row("b", "", 2), row("c", "", 1)];
        let from = kept_token("from");
        let mut rows = listed[..2].to_vec();
        let next = with_rows_below(&mut rows, None, listed.iter(), Some(&from));
        assert_eq!((ids(&rows), next), (vec!["a", "b"], None));
        let mut rows = listed[..2].to_vec();
        let server = Some("server".to_string());
        let next = with_rows_below(&mut rows, server.clone(), listed.iter(), Some(&from));
        assert_eq!((ids(&rows), next), (vec!["a", "b"], server));
    }

    #[test]
    fn a_page_no_longer_next_is_left_out() {
        let mut list = Vec::new();
        let mut pages: HashMap<String, String> = [("a".into(), "now".into())].into();
        let results = vec![(
            "a".to_string(),
            "before".to_string(),
            Ok((vec![row("x", "a", 1)], None)),
        )];
        more_of_every(&mut list, &HashSet::new(), &mut pages, results);
        assert!(list.is_empty());
        assert_eq!(pages.get("a").map(String::as_str), Some("now"));
    }

    #[test]
    fn trash_and_spam_stay_out_of_a_search() {
        assert!(hidden_from_search(&["INBOX".into(), "TRASH".into()]));
        assert!(hidden_from_search(&["SPAM".into()]));
        assert!(!hidden_from_search(&["INBOX".into(), "UNREAD".into()]));
        assert!(!hidden_from_search(&[]));
    }

    #[test]
    fn a_shared_mailboxs_mail_is_never_a_search_result() {
        let shared: Vec<String> = vec![mail::SHARED.into(), "S1".into()];
        assert!(!found_by_search(&shared, false));
        assert!(!found_by_search(&shared, true));
        assert!(found_by_search(&["INBOX".into()], false));
        // Trash only when the search looks there.
        assert!(!found_by_search(&["TRASH".into()], false));
        assert!(found_by_search(&["TRASH".into()], true));
    }
}

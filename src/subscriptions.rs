//! Subscriptions: the newsletters and offers the Space's accounts get, one line a sender,
//! with how many were opened. They come from the index of the kept mail
//! (`MailStore::subscriptions`): nothing is asked of a server to show them.
//!
//! The user ticks senders, and the bar at the bottom leaves them together. Each line then
//! says what came of it: Nimbra asks the lists that take it in one click, and what it could
//! not do is left to finish by hand, with the sender's page or an email to send.
//!
//! It opens from a button over the Newsletters category, or from the command bar. The page
//! is drawn over the mailbox shown, which stays as it was, and Esc goes back to it. What the
//! user decided about a sender names who writes to them, so it is kept in an encrypted
//! store. It is no setting, and is not in the settings' backup.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui::{ElementId, Role, ScrollHandle, Stateful};
use nimbra_core::listing::Row;
use nimbra_core::mailstore::{MailStore, Subscription};
use nimbra_core::scam::Senders;
use serde::{Deserialize, Serialize};

use super::reader_keys::AsStop as _;
use super::*;
use crate::store::Store;

const RECORD: &str = "subscriptions";
const DAY: i64 = 24 * 3_600_000;
/// How far back the page looks.
const SINCE: i64 = 365 * DAY;
/// How long a list has to stop writing once left: bulk senders have two days.
const STOPS_WITHIN: i64 = 3 * DAY;
/// How often the kept mail is read again, while the page shows and otherwise.
const READ_AGAIN: Duration = Duration::from_secs(20);
const READ_AGAIN_AWAY: Duration = Duration::from_secs(10 * 60);

/// How many emails of a sender were left unopened before it is offered to be left.
const UNOPENED: usize = 3;

/// How many lists are asked at once: each holds a thread until it answers.
const ASKED_AT_ONCE: usize = 6;

const ROW_H: f32 = 56.;
const BAR_W: f32 = 92.;
/// The question's way out, which takes the keys as it is asked.
const CANCEL: &str = "subscriptions-cancel";
/// How far a row's wash goes past its words.
const ROW_PAD: f32 = 10.;

/// How a list was left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Way {
    /// Nimbra asked the list, which took it.
    OneClick,
    /// On the list's page, as the user said.
    Page,
    /// With an email, as the user said.
    Email,
}

/// Why a list is left by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Why {
    /// It takes no request from Nimbra: only its page, or an email.
    Only,
    /// It said no to Nimbra's request.
    Refused,
    /// It could not be reached.
    Unreached,
    /// It was asked, and Nimbra closed before it answered: it may have said yes.
    Unsure,
    /// It was left, and writes all the same.
    StillWrites,
}

/// What the user decided about a sender.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Choice {
    Kept,
    Left {
        way: Way,
        at_ms: i64,
    },
    /// Its list is being asked. Kept before it is: found again after Nimbra closed, the
    /// answer is not known (`Why::Unsure`), and it is never asked again by itself.
    Asked {
        archive: Vec<String>,
    },
    /// To leave, for the user to finish. `opened`: its page or its email was, and only the
    /// user knows whether they went through with it. `archive`: the conversations to put
    /// away once done, those the user was told of and none that came since.
    ByHand {
        why: Why,
        opened: bool,
        archive: Vec<String>,
    },
}

/// A sender, in the account it writes to.
#[derive(Clone, Debug, Default, PartialEq)]
struct Line {
    account: String,
    sender: Subscription,
}

/// Where a line stands, in the order the page lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stand {
    ByHand,
    ToDecide,
    Kept,
    Left,
}

impl Line {
    fn key(&self) -> String {
        format!("{}\n{}", self.account, self.sender.address)
    }

    fn name(&self) -> String {
        let name = self.sender.name.trim();
        if name.is_empty() {
            self.sender.address.clone()
        } else {
            name.to_string()
        }
    }

    /// None of its messages was opened, for sure.
    fn never_opened(&self) -> bool {
        self.sender.opened == 0 && self.sender.counted == self.sender.emails
    }

    /// None of the last few was opened: what is offered to leave together. Not a sender of
    /// one or two emails, which may have just begun.
    fn unopened(&self) -> bool {
        self.sender.opened == 0 && self.sender.counted >= UNOPENED
    }

    /// How much of it is opened, `None` when none of it was counted.
    fn rate(&self) -> Option<f32> {
        (self.sender.counted > 0).then(|| self.sender.opened as f32 / self.sender.counted as f32)
    }

    /// Left at `at_ms`, and writes all the same.
    fn still_writes(&self, at_ms: i64) -> bool {
        self.sender.latest_ms > at_ms + STOPS_WITHIN
    }

    fn stand(&self, choice: Option<&Choice>) -> Stand {
        match choice {
            None => Stand::ToDecide,
            Some(Choice::Kept) => Stand::Kept,
            Some(Choice::Left { at_ms, .. }) if !self.still_writes(*at_ms) => Stand::Left,
            Some(Choice::Left { .. } | Choice::Asked { .. } | Choice::ByHand { .. }) => {
                Stand::ByHand
            }
        }
    }
}

/// The page's order: what is left to decide first, the least opened at the top.
fn sorted(mut lines: Vec<Line>, choices: &HashMap<String, Choice>) -> Vec<Line> {
    lines.sort_by(|a, b| {
        let stand = |l: &Line| l.stand(choices.get(&l.key()));
        let rate = |l: &Line| l.rate().unwrap_or(2.);
        (stand(a).cmp(&stand(b)))
            .then_with(|| b.never_opened().cmp(&a.never_opened()))
            .then_with(|| rate(a).total_cmp(&rate(b)))
            .then_with(|| b.sender.emails.cmp(&a.sender.emails))
            .then_with(|| a.sender.address.cmp(&b.sender.address))
    });
    lines
}

/// What a read of the kept mail brought.
#[derive(Default)]
struct Found {
    lines: Vec<Line>,
    since: Option<i64>,
}

/// An account the page is about: its kept mail, and its connection, which knows its senders.
type Source = (String, Arc<MailStore>, Option<Arc<mail::Client>>);

/// Whether each list's message (`Subscription::message`) is warned about, for each account, as
/// worked out with these senders.
type Suspects = HashMap<String, (Senders, HashMap<(String, String), bool>)>;

/// Reads the accounts' stores: with `settle`, once the mail kept before the index is in it
/// (long, the first time); otherwise `None` until it is. A sender whose message to leave by has
/// the strong warning is left out, as the reader has no Unsubscribe for it. Blocking.
fn read(
    sources: &[Source],
    from_ms: i64,
    settle: bool,
    suspects: &Mutex<Suspects>,
) -> Option<Found> {
    let mut found = Found::default();
    for (account, db, client) in sources {
        let each = || -> anyhow::Result<Option<(Vec<Subscription>, Option<i64>)>> {
            while !db.lists_settled()? {
                if !settle {
                    return Ok(None);
                }
                if db.settle_lists(2000)? == 0 {
                    break;
                }
            }
            let mut listed = db.subscriptions(from_ms)?;
            let senders = client.as_ref().map(|c| c.senders()).unwrap_or_default();
            // Taken out, not held while the messages are read: the window may want it
            // (`forget_subscriptions`).
            let of_all = || suspects.lock().unwrap_or_else(|e| e.into_inner());
            let before = (of_all().remove(account))
                .filter(|(with, _)| *with == senders)
                .map(|(_, known)| known)
                .unwrap_or_default();
            let mut known = HashMap::new();
            for s in &listed {
                let message = (s.thread.clone(), s.message.clone());
                // One found suspect may only have been away from the store: looked at again.
                let suspect = before.get(&message) != Some(&false)
                    && db.is_list_suspect(&s.thread, &s.message, &senders)?;
                known.insert(message, suspect);
            }
            listed.retain(|s| known.get(&(s.thread.clone(), s.message.clone())) == Some(&false));
            of_all().insert(account.clone(), (senders, known));
            Ok(Some((listed, db.opens_since()?)))
        };
        match each() {
            Ok(Some((senders, since))) => {
                found.lines.extend(senders.into_iter().map(|sender| Line {
                    account: account.clone(),
                    sender,
                }));
                // The latest: true of every account.
                found.since = found.since.max(since);
            }
            Ok(None) => return None,
            Err(error) => eprintln!("nimbra: could not list the subscriptions: {error:#}"),
        }
    }
    Some(found)
}

/// A sender whose list was asked to stop, until it answers.
struct Sent {
    key: String,
    account: String,
    /// The conversations to archive once it says yes.
    archive: Vec<String>,
}

/// What the page is made of, from top to bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Head(Part),
    /// How many are ticked, and the button that ticks those never opened.
    Pick,
    /// A line, by its place in `Subscriptions::lines`, and whether it is the first and the
    /// last of its part.
    Row(Part, usize, bool, bool),
    /// That Nimbra looks whether they stop.
    Watch,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    ByHand,
    Waiting,
    /// Left with the last ones sent.
    Left,
    Still,
    /// Left before.
    Before,
}

/// The square of a box to tick.
fn tick(t: &Theme, on: bool) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(18.))
        .rounded(dp(5.))
        .border_1()
        .border_color(if on { t.violet } else { t.control_edge })
        .when(on, |d| {
            d.bg(t.violet).child(icon("done", 12., gpui::white()))
        })
}

fn toggled(on: bool) -> gpui::Toggled {
    if on {
        gpui::Toggled::True
    } else {
        gpui::Toggled::False
    }
}

/// A box to tick, with its words.
fn tick_box(t: &Theme, id: ElementId, on: bool, words: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(words.clone())
        .aria_toggled(toggled(on))
        .flex()
        .items_center()
        .gap(dp(10.))
        .py(dp(4.))
        .cursor_pointer()
        .child(tick(t, on))
        .child(div().min_w(dp(0.)).text_color(t.text).child(words))
}

/// A smaller button, for a row.
fn small(button: Div) -> Div {
    button.px(dp(10.)).py(dp(4.)).rounded(dp(8.))
}

pub(super) struct Subscriptions {
    open: bool,
    lines: Vec<Line>,
    since: Option<i64>,
    choices: HashMap<String, Choice>,
    /// The choices kept were read: before, none is written over them.
    choices_read: bool,
    store: Option<Arc<Store>>,
    /// When the mail was last read, and whether it is being.
    read_at: Option<Instant>,
    reading: bool,
    /// Bumped with each read: an answer for an older one is dropped.
    serial: u64,
    /// The sender the keys are on (`Line::key`).
    cursor: Option<String>,
    /// The senders ticked (`Line::key`), and whether the bar asks if they are to be left.
    picked: HashSet<String>,
    asking: bool,
    /// Archive their old emails too.
    archive: bool,
    /// The senders whose list was asked, by its link, and the links still to ask.
    sent: HashMap<String, Vec<Sent>>,
    queue: VecDeque<String>,
    /// The senders (`Line::key`) whose list was asked from an email, by its link.
    from_mail: HashMap<String, String>,
    suspects: Arc<Mutex<Suspects>>,
    /// The senders last left together, how many of them were asked, and how many took it.
    last: HashSet<String>,
    asked: usize,
    took: usize,
    /// The conversation the user opened in the reading pane, and the messages already noted
    /// as opened (`note_shown`), by conversation and key.
    reading_now: Option<ThreadKey>,
    noted: RefCell<HashSet<(ThreadKey, String)>>,
    scroll: ScrollHandle,
    /// The page's buttons, for Tab.
    pub(super) stops: reader_keys::Scope,
}

impl Subscriptions {
    pub(super) fn new() -> Self {
        Self {
            open: false,
            lines: Vec::new(),
            since: None,
            choices: HashMap::new(),
            choices_read: false,
            store: None,
            read_at: None,
            reading: false,
            serial: 0,
            cursor: None,
            picked: HashSet::new(),
            asking: false,
            archive: false,
            sent: HashMap::new(),
            queue: VecDeque::new(),
            from_mail: HashMap::new(),
            suspects: Arc::default(),
            last: HashSet::new(),
            asked: 0,
            took: 0,
            reading_now: None,
            noted: RefCell::default(),
            scroll: ScrollHandle::new(),
            stops: Default::default(),
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    fn stand(&self, line: &Line) -> Stand {
        line.stand(self.choices.get(&line.key()))
    }

    /// Its list was asked, and has not answered.
    fn is_waiting(&self, key: &str) -> bool {
        self.sent.values().flatten().any(|s| s.key == key)
            || self.from_mail.values().any(|asked| asked == key)
    }

    fn waiting(&self) -> usize {
        self.sent.values().map(Vec::len).sum()
    }

    /// A line's box can be ticked.
    fn can_pick(&self, line: &Line) -> bool {
        matches!(self.stand(line), Stand::ToDecide | Stand::Kept) && !self.is_waiting(&line.key())
    }

    /// The lines ticked, those that no longer can be left out.
    fn picks(&self) -> Vec<&Line> {
        (self.lines.iter())
            .filter(|l| self.picked.contains(&l.key()) && self.can_pick(l))
            .collect()
    }

    /// None of their last few emails was opened, and nothing is decided about them.
    fn unopened(&self) -> Vec<&Line> {
        (self.lines.iter())
            .filter(|l| l.unopened() && self.stand(l) == Stand::ToDecide && self.can_pick(l))
            .collect()
    }

    fn part(&self, line: &Line) -> Part {
        let key = line.key();
        if self.is_waiting(&key) {
            return Part::Waiting;
        }
        match self.stand(line) {
            Stand::ByHand => Part::ByHand,
            Stand::Left if self.last.contains(&key) => Part::Left,
            Stand::Left => Part::Before,
            Stand::ToDecide | Stand::Kept => Part::Still,
        }
    }

    /// The page, from top to bottom.
    fn items(&self) -> Vec<Item> {
        let parts: Vec<Part> = self.lines.iter().map(|l| self.part(l)).collect();
        let mut items = Vec::new();
        for part in [
            Part::ByHand,
            Part::Waiting,
            Part::Left,
            Part::Still,
            Part::Before,
        ] {
            let rows: Vec<usize> = (0..parts.len()).filter(|i| parts[*i] == part).collect();
            let Some(last) = rows.len().checked_sub(1) else {
                continue;
            };
            // Alone, the senders need no heading.
            if part != Part::Still || !items.is_empty() {
                items.push(Item::Head(part));
            }
            if part == Part::Still {
                items.push(Item::Pick);
            }
            items.extend(
                (rows.iter().enumerate()).map(|(n, i)| Item::Row(part, *i, n == 0, n == last)),
            );
            if part == Part::Left {
                items.push(Item::Watch);
            }
        }
        items
    }

    fn sort(&mut self) {
        self.lines = sorted(std::mem::take(&mut self.lines), &self.choices);
    }
}

/// What a key does to the senders ticked, or to the line lit.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Act {
    Pick,
    Leave,
    Keep,
}

impl Nimbra {
    pub(super) fn subscriptions_open(&self) -> bool {
        self.subscriptions.open
    }

    /// The accounts the page is about: those on in the Space shown, with their stores.
    fn subscription_sources(&self) -> Vec<Source> {
        self.settings
            .space_accounts()
            .filter_map(|a| {
                let client = self.client_for(Some(&a.id));
                Some((a.id.clone(), self.db_of(&a.id)?, client))
            })
            .collect()
    }

    /// The button over Newsletters (`manage_subscriptions`) and the command bar.
    pub(super) fn show_subscriptions(&mut self, cx: &mut Context<Self>) {
        if self.in_empty_space() || (self.compose.is_some() && self.compose_docked()) {
            // The reply being written is beside the conversation it answers.
            return;
        }
        self.leave_sidebar(cx);
        self.subscriptions.open = true;
        self.subscriptions.cursor = None;
        self.reader_idle = true;
        self.show_list(true, cx);
        self.pending_focus = Some(self.focus.clone());
        self.load_subscriptions(true, cx);
        cx.notify();
    }

    /// Back to the mailbox under the page. Whether it was open.
    pub(super) fn close_subscriptions(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.subscriptions.open;
        if open {
            self.leave_subscriptions();
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
        open
    }

    /// Over the Newsletters category's list: the way to the page.
    pub(super) fn manage_subscriptions(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.mailbox.base() != View::Promotions {
            return None;
        }
        let words = t!("subscriptions-manage");
        // As the app's secondary buttons look (`ui::button`), as wide as the list.
        let (edge, lit) = (t.border_strong, t.selected);
        Some(
            div()
                .flex_none()
                .pl(dp(LIST_LEFT))
                .pr(dp(LIST_RIGHT))
                .pt(dp(10.))
                .child(
                    div()
                        .id("manage-subscriptions")
                        .debug_selector(|| "manage-subscriptions".into())
                        .a11y_button(words.clone())
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(dp(8.))
                        .h(dp(34.))
                        .px(dp(14.))
                        .rounded(dp(9.))
                        .border_1()
                        .border_color(edge)
                        .bg(t.hover)
                        .cursor_pointer()
                        .hover(move |d| d.bg(lit))
                        .text_size(dp(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text)
                        .child(icon("news", 16., t.text2))
                        .child(div().min_w(dp(0.)).truncate().child(words))
                        .on_click(cx.listener(|this, _, _, cx| this.show_subscriptions(cx))),
                )
                .into_any_element(),
        )
    }

    /// Esc: out of the question, then of what is ticked, then of the page. Whether the page
    /// had the key.
    pub(super) fn escape_subscriptions(&mut self, cx: &mut Context<Self>) -> bool {
        let page = &mut self.subscriptions;
        if !page.open {
            return false;
        }
        if page.asking {
            page.asking = false;
        } else if !page.picked.is_empty() {
            page.picked.clear();
        } else {
            return self.close_subscriptions(cx);
        }
        cx.notify();
        true
    }

    /// Another place was asked for.
    pub(super) fn leave_subscriptions(&mut self) {
        self.subscriptions.open = false;
        self.subscriptions.asking = false;
    }

    /// The Space or its accounts changed: what was read is not theirs.
    fn subscriptions_are_theirs(&self, sources: &[Source]) -> bool {
        self.subscriptions
            .lines
            .iter()
            .all(|l| sources.iter().any(|(account, ..)| *account == l.account))
    }

    /// Looked at every 20 seconds (`watch_schedule`): reads the kept mail again, for the page,
    /// and now and then without it: a list left from an email is known by its sender.
    pub(super) fn watch_subscriptions(&mut self, cx: &mut Context<Self>) {
        let again = if self.subscriptions.open {
            READ_AGAIN
        } else {
            READ_AGAIN_AWAY
        };
        let due = (self.subscriptions.read_at).is_none_or(|at| at.elapsed() >= again)
            || !self.subscriptions_are_theirs(&self.subscription_sources());
        if due && !self.subscriptions.reading {
            self.load_subscriptions(self.subscriptions.open, cx);
        }
    }

    /// Reads the kept mail in the background; the first time, the choices kept too.
    fn load_subscriptions(&mut self, settle: bool, cx: &mut Context<Self>) {
        if self.is_demo() {
            return self.show_sample_senders(cx);
        }
        let sources = self.subscription_sources();
        if sources.is_empty() {
            return;
        }
        if !self.subscriptions_are_theirs(&sources) {
            self.subscriptions.lines.clear();
        }
        self.subscriptions.serial += 1;
        self.subscriptions.reading = true;
        let serial = self.subscriptions.serial;
        let choices = !self.subscriptions.choices_read && !cfg!(test);
        let from_ms = chrono::Utc::now().timestamp_millis() - SINCE;
        let suspects = self.subscriptions.suspects.clone();
        let read = cx.background_spawn(async move {
            let kept = choices.then(|| {
                let store = Store::open_shared(RECORD).ok().map(Arc::new)?;
                let kept = store.load::<HashMap<String, Choice>>(RECORD);
                Some((store, kept.unwrap_or_default()))
            });
            (kept.flatten(), read(&sources, from_ms, settle, &suspects))
        });
        cx.spawn(async move |this, cx| {
            let (kept, found) = read.await;
            this.update(cx, |this, cx| {
                if let Some((store, mut kept)) = kept
                    && !this.subscriptions.choices_read
                {
                    // Those made while it was read are newer.
                    let made = !this.subscriptions.choices.is_empty();
                    kept.extend(this.subscriptions.choices.drain());
                    this.subscriptions.choices = kept;
                    this.subscriptions.store = Some(store);
                    this.subscriptions.choices_read = true;
                    if made {
                        this.keep_choices();
                    }
                }
                if this.subscriptions.serial != serial {
                    return;
                }
                this.subscriptions.reading = false;
                this.subscriptions.read_at = Some(Instant::now());
                if let Some(found) = found {
                    this.subscriptions.lines = found.lines;
                    this.subscriptions.since = found.since;
                }
                this.subscriptions.sort();
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Writes the choices, those of accounts removed since left out.
    fn keep_choices(&mut self) {
        let accounts = &self.settings.accounts;
        self.subscriptions.choices.retain(|key, _| {
            key.split_once('\n')
                .is_some_and(|(id, _)| accounts.iter().any(|a| a.id == id))
        });
        if let Some(store) = &self.subscriptions.store {
            store.save_soon(RECORD, self.subscriptions.choices.clone());
        }
    }

    /// Takes an account signed out or removed off the page, with what was decided about its
    /// senders. A list of its not asked yet is not.
    pub(super) fn forget_subscriptions(&mut self, account: &str, cx: &mut Context<Self>) {
        let theirs = format!("{account}\n");
        let page = &mut self.subscriptions;
        page.lines.retain(|l| l.account != account);
        page.choices.retain(|key, _| !key.starts_with(&theirs));
        page.picked.retain(|key| !key.starts_with(&theirs));
        page.last.retain(|key| !key.starts_with(&theirs));
        page.from_mail.retain(|_, key| !key.starts_with(&theirs));
        // A read under way still has them.
        page.serial += 1;
        page.reading = false;
        page.read_at = None;
        let waiting = page.waiting();
        for sent in page.sent.values_mut() {
            sent.retain(|s| s.account != account);
        }
        page.asked = page.asked.saturating_sub(waiting - page.waiting());
        page.sent.retain(|_, sent| !sent.is_empty());
        page.queue.retain(|link| page.sent.contains_key(link));
        (page.suspects.lock().unwrap_or_else(|e| e.into_inner())).remove(account);
        if let Some(store) = &page.store {
            store.save_soon(RECORD, page.choices.clone());
        } else if !self.is_demo() && !cfg!(test) {
            // Not read yet: they go from what is kept.
            cx.background_spawn(async move {
                let Ok(store) = Store::open_shared(RECORD).map(Arc::new) else {
                    return;
                };
                if let Some(mut kept) = store.load::<HashMap<String, Choice>>(RECORD) {
                    kept.retain(|key, _| !key.starts_with(&theirs));
                    store.save_soon(RECORD, kept);
                }
            })
            .detach();
        }
        cx.notify();
    }

    fn choose(&mut self, key: String, choice: Option<Choice>, cx: &mut Context<Self>) {
        self.choose_all([(key, choice)], cx);
    }

    fn choose_all(
        &mut self,
        choices: impl IntoIterator<Item = (String, Option<Choice>)>,
        cx: &mut Context<Self>,
    ) {
        for (key, choice) in choices {
            match choice {
                Some(choice) => self.subscriptions.choices.insert(key, choice),
                None => self.subscriptions.choices.remove(&key),
            };
        }
        if !self.is_demo() {
            self.keep_choices();
        }
        self.subscriptions.sort();
        cx.notify();
    }

    fn subscription(&self, key: &str) -> Option<&Line> {
        self.subscriptions.lines.iter().find(|l| l.key() == key)
    }

    /// The user opened the selected conversation: its messages count as opened once the
    /// reading pane shows them (`note_shown`). One it shows by itself does not count.
    pub(super) fn note_opened(&mut self) {
        let thread = self.mails.get(self.selected).map(|m| self.thread_key(m));
        if let Some(thread) = &thread {
            self.note_again(thread);
        }
        self.subscriptions.reading_now = thread;
    }

    /// A conversation is opened anew, in the pane or in a window: noted again, as the mail
    /// may have been cleared since.
    pub(super) fn note_again(&self, thread: &ThreadKey) {
        let mut noted = self.subscriptions.noted.borrow_mut();
        noted.retain(|(of, _)| of != thread);
    }

    /// Whether `mail`, shown in the reading pane, was opened by the user (`note_opened`).
    pub(super) fn opened_in_pane(&self, mail: &Mail) -> bool {
        self.subscriptions.reading_now.as_ref() == Some(&self.thread_key(mail))
    }

    /// Notes the messages of `mail` shown in full, for the opening rates: the latest, and the
    /// earlier ones that are open. Those folded to a line were not opened. Called as it is
    /// drawn, so whichever way they came to show; each is written once.
    pub(super) fn note_shown(&self, mail: &Mail) {
        let (true, Some(id)) = (mail.loaded, &mail.id) else {
            return;
        };
        let earlier = mail.earlier.iter().filter(|e| e.expanded);
        let mut shown = std::iter::once(&mail.header)
            .chain(earlier.map(|e| &e.header))
            .filter(|header| header.unsubscribe.is_some())
            .peekable();
        if shown.peek().is_none() {
            return;
        }
        let thread = self.thread_key(mail);
        let mut noted = self.subscriptions.noted.borrow_mut();
        let new: Vec<_> = shown
            .filter(|h| !noted.contains(&(thread.clone(), h.key.clone())))
            .collect();
        if !new.is_empty()
            && let Some(db) = self.db_of(&thread.1)
        {
            db.note_opened_soon(id, new.iter().copied());
            // The other accounts' copies, shown as this one row, were opened with it.
            for copy in &mail.duplicates {
                if let (Some(id), Some(db)) = (&copy.id, self.db_of(self.account_of(copy))) {
                    db.note_opened_soon(id, new.iter().copied());
                }
            }
            noted.extend(new.iter().map(|h| (thread.clone(), h.key.clone())));
        }
    }

    /// How leaving `sender` goes: a list that refused one click has its page left.
    fn way_out(&self, sender: &Subscription) -> Way {
        let link = &sender.unsubscribe;
        let refused = self.unsubscribing.get(link) == Some(&reading::Leaving::Refused);
        if sender.one_click && !refused {
            Way::OneClick
        } else if link.to_ascii_lowercase().starts_with("https://") {
            Way::Page
        } else {
            Way::Email
        }
    }

    /// The bar's yes: the lists that take it in one click are asked, the others are left to
    /// finish by hand.
    fn leave_picked(&mut self, cx: &mut Context<Self>) {
        let lines: Vec<Line> = self.subscriptions.picks().into_iter().cloned().collect();
        let archive = std::mem::take(&mut self.subscriptions.archive);
        self.subscriptions.asking = false;
        self.subscriptions.picked.clear();
        if self.subscriptions.sent.is_empty() {
            self.subscriptions.last.clear();
            self.subscriptions.asked = 0;
            self.subscriptions.took = 0;
        }
        let mut chosen = Vec::new();
        for line in lines {
            let key = line.key();
            self.subscriptions.last.insert(key.clone());
            let archive = if archive {
                line.sender.in_inbox.clone()
            } else {
                Vec::new()
            };
            let choice = if self.way_out(&line.sender) == Way::OneClick {
                self.send_to(&line, archive, cx)
            } else {
                let refused = line.sender.one_click;
                Choice::ByHand {
                    why: if refused { Why::Refused } else { Why::Only },
                    opened: false,
                    archive,
                }
            };
            chosen.push((key, Some(choice)));
        }
        // Kept before any list is asked.
        self.choose_all(chosen, cx);
        self.subscriptions.scroll.set_offset(gpui::Point::default());
        self.ask_lists(cx);
        cx.notify();
    }

    /// Puts a sender among those whose list is asked (`ask_lists`), unless that link was
    /// taken already. What to keep of it.
    fn send_to(&mut self, line: &Line, archive: Vec<String>, cx: &mut Context<Self>) -> Choice {
        let link = line.sender.unsubscribe.clone();
        self.subscriptions.asked += 1;
        if self.unsubscribing.get(&link) == Some(&reading::Leaving::Left) {
            self.subscriptions.took += 1;
            self.archive_old(&line.account, &line.key(), archive, cx);
            return Choice::Left {
                way: Way::OneClick,
                at_ms: chrono::Utc::now().timestamp_millis(),
            };
        }
        let choice = Choice::Asked {
            archive: archive.clone(),
        };
        let sent = Sent {
            key: line.key(),
            account: line.account.clone(),
            archive,
        };
        // Asked already, for another account or from an email: that answer is its own.
        let asked = self.subscriptions.sent.contains_key(&link)
            || self.unsubscribing.get(&link) == Some(&reading::Leaving::Asked);
        if !asked {
            self.unsubscribing.remove(&link);
            self.subscriptions.queue.push_back(link.clone());
        }
        (self.subscriptions.sent.entry(link).or_default()).push(sent);
        choice
    }

    /// The reader's button on an email from `address`: its line on the page follows the
    /// answer, even one the page has not read yet.
    pub(super) fn leave_from_mail(
        &mut self,
        link: &str,
        (account, address): (&str, &str),
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let key = format!("{account}\n{}", address.trim().to_lowercase());
        if !matches!(
            self.unsubscribing.get(link),
            Some(reading::Leaving::Asked | reading::Leaving::Left)
        ) {
            (self.subscriptions.from_mail).insert(link.to_string(), key);
        }
        self.leave_list(link, host, cx);
    }

    /// Asks the lists waiting for it, a few at a time.
    fn ask_lists(&mut self, cx: &mut Context<Self>) {
        // The sample's lists answer by themselves, and no test asks a real one.
        if self.is_demo() {
            return self.ask_sample_lists(cx);
        }
        if cfg!(test) {
            return;
        }
        while self.subscriptions.sent.len() < self.subscriptions.queue.len() + ASKED_AT_ONCE
            && let Some(link) = self.subscriptions.queue.pop_front()
        {
            self.leave_list(&link, None, cx);
        }
    }

    /// A list answered, asked from here or from the reader's button. Whether it was from
    /// here: its line says it.
    pub(super) fn subscription_answered(
        &mut self,
        link: &str,
        no: Option<Why>,
        cx: &mut Context<Self>,
    ) -> bool {
        let left = Choice::Left {
            way: Way::OneClick,
            at_ms: chrono::Utc::now().timestamp_millis(),
        };
        if let Some(key) = self.subscriptions.from_mail.remove(link)
            && no.is_none()
        {
            self.choose(key, Some(left.clone()), cx);
        }
        let Some(sent) = self.subscriptions.sent.remove(link) else {
            return false;
        };
        // Asked from an email while it waited its turn here: this was its answer.
        self.subscriptions.queue.retain(|waiting| waiting != link);
        for Sent {
            key,
            account,
            archive,
        } in sent
        {
            if let Some(why) = no {
                let by_hand = Choice::ByHand {
                    why,
                    opened: false,
                    archive,
                };
                self.choose(key, Some(by_hand), cx);
            } else {
                self.subscriptions.took += 1;
                self.archive_old(&account, &key, archive, cx);
                self.choose(key, Some(left.clone()), cx);
            }
        }
        self.ask_lists(cx);
        if self.subscriptions.sent.is_empty() && !self.subscriptions.open {
            // The page is not there to say it.
            let (asked, took) = (self.subscriptions.asked, self.subscriptions.took);
            if took >= asked {
                self.say_in(None, t!("subscriptions-left-many", n = took));
            } else {
                self.say_failure_in(None, t!("subscriptions-not-left-many", n = asked - took));
            }
        }
        cx.notify();
        true
    }

    /// What is left to do by hand for a sender, if anything.
    fn by_hand(&self, key: &str) -> Option<(Line, Why, bool, Vec<String>)> {
        if self.subscriptions.is_waiting(key) {
            return None;
        }
        let line = self.subscription(key)?;
        let (why, opened, archive) = match self.subscriptions.choices.get(key)? {
            Choice::ByHand {
                why,
                opened,
                archive,
            } => (*why, *opened, archive.clone()),
            Choice::Asked { archive } => (Why::Unsure, false, archive.clone()),
            Choice::Left { at_ms, .. } if line.still_writes(*at_ms) => {
                (Why::StillWrites, false, Vec::new())
            }
            Choice::Left { .. } | Choice::Kept => return None,
        };
        Some((line.clone(), why, opened, archive))
    }

    /// Nimbra can ask its list again: it may not have heard, and its latest email still
    /// takes one click.
    fn can_ask_again(line: &Line, why: Why) -> bool {
        matches!(why, Why::Unreached | Why::Unsure) && line.sender.one_click
    }

    /// Where leaving a sender goes: the sender's choice, so the row says.
    fn goes_to(way: Way, sender: &Subscription) -> SharedString {
        let site = reading::site_of(&sender.unsubscribe);
        match way {
            Way::OneClick => t!("reading-unsubscribe-asks", host = site),
            Way::Page => t!("reading-unsubscribe-opens", host = site),
            Way::Email => t!("reading-unsubscribe-prepares"),
        }
    }

    /// The way that is left by hand: never one click again.
    fn hand_way(sender: &Subscription) -> Way {
        if (sender.unsubscribe.to_ascii_lowercase()).starts_with("https://") {
            Way::Page
        } else {
            Way::Email
        }
    }

    /// Opens a sender's page in the browser, or prepares the email that leaves it.
    fn open_way_out(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some((line, why, _, archive)) = self.by_hand(key) else {
            return;
        };
        let opened = Choice::ByHand {
            why,
            opened: true,
            archive,
        };
        if self.is_demo() {
            return self.choose(key.to_string(), Some(opened), cx);
        }
        if Self::hand_way(&line.sender) == Way::Email {
            // The message is written over the mailbox, and none is prepared over another.
            if self.compose.is_some() {
                self.notice = Some(t!("app-diagnostics-composing"));
                return cx.notify();
            }
            self.leave_subscriptions();
        }
        self.choose(key.to_string(), Some(opened), cx);
        self.unsubscribe(&line.sender.unsubscribe, Some(line.account), None, cx);
    }

    /// The user went through with it.
    fn done_by_hand(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some((line, _, _, archive)) = self.by_hand(key) else {
            return;
        };
        let left = Choice::Left {
            way: Self::hand_way(&line.sender),
            at_ms: chrono::Utc::now().timestamp_millis(),
        };
        if !self.is_demo() {
            self.archive_old(&line.account, key, archive, cx);
        }
        self.subscriptions.last.insert(key.to_string());
        self.choose(key.to_string(), Some(left), cx);
    }

    /// Asks again a list that could not be reached.
    fn ask_again(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some((line, why, _, archive)) = self.by_hand(key) else {
            return;
        };
        if !Self::can_ask_again(&line, why) {
            return;
        }
        if self.subscriptions.sent.is_empty() {
            self.subscriptions.asked = 0;
            self.subscriptions.took = 0;
        }
        self.subscriptions.last.insert(key.to_string());
        let choice = self.send_to(&line, archive, cx);
        self.choose(key.to_string(), Some(choice), cx);
        self.ask_lists(cx);
        cx.notify();
    }

    /// The bar's Keep: they are no longer offered among those never opened.
    fn keep_picked(&mut self, cx: &mut Context<Self>) {
        let keys: Vec<_> = (self.subscriptions.picks().into_iter())
            .map(Line::key)
            .collect();
        self.subscriptions.asking = false;
        self.subscriptions.picked.clear();
        self.choose_all(keys.into_iter().map(|key| (key, Some(Choice::Kept))), cx);
    }

    fn pick(&mut self, key: &str, cx: &mut Context<Self>) {
        if self
            .subscription(key)
            .is_none_or(|l| !self.subscriptions.can_pick(l))
        {
            return;
        }
        let picked = &mut self.subscriptions.picked;
        if !picked.remove(key) {
            picked.insert(key.to_string());
        }
        // What was asked was about others.
        self.subscriptions.asking = false;
        cx.notify();
    }

    fn pick_unopened(&mut self, cx: &mut Context<Self>) {
        let keys: Vec<_> = (self.subscriptions.unopened().into_iter())
            .map(Line::key)
            .collect();
        self.subscriptions.picked.extend(keys);
        self.subscriptions.asking = false;
        cx.notify();
    }

    /// Puts away the conversations the user was told of, those still in the inbox with
    /// nobody else in them. None when the sender is no longer read (another Space is shown):
    /// who wrote in them since is not known, and they stay in the inbox.
    fn archive_old(
        &mut self,
        account: &str,
        key: &str,
        mut threads: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(line) = (self.subscriptions.lines.iter_mut()).find(|l| l.key() == key) else {
            return;
        };
        threads.retain(|id| line.sender.in_inbox.contains(id));
        line.sender.in_inbox.retain(|id| !threads.contains(id));
        if threads.is_empty() {
            return;
        }
        self.gather(cx, |this, cx| {
            for thread in threads {
                this.archive_in(account, &thread, cx);
            }
        });
    }

    /// Archives a conversation in `account` alone: where the list shows it as one row with
    /// other accounts' copies, those stay in their inboxes, which were not asked about.
    fn archive_in(&mut self, account: &str, thread: &str, cx: &mut Context<Self>) {
        const ARCHIVE: mail::Change = mail::Change::Archive;
        let shown = self.account_id.clone();
        let row = (self.mails.iter())
            .position(|m| m.matches_copy(&shown, account, thread))
            .filter(|row| !self.done[*row] && self.visible().contains(row));
        if let Some(row) = row {
            if self.mails[row].duplicates.is_empty() {
                if self.done_change() == Some(ARCHIVE) {
                    return self.remove_quietly(row, ARCHIVE, cx);
                }
            } else {
                let is = |m: &Mail| {
                    m.id.as_deref() == Some(thread)
                        && m.account.as_deref().unwrap_or(&shown) == account
                };
                let copy = match self.mails[row].duplicates.iter().find(|m| is(m)) {
                    Some(copy) => copy.clone(),
                    None => self.mails[row].raw_primary(),
                };
                self.change_copy(&copy, ARCHIVE, cx);
                self.mails[row].duplicates.retain(|m| !is(m));
                return;
            }
        }
        let Some(client) = self.client_for(Some(account)) else {
            return self.say_failure(t!("system-notification-archive-failed"));
        };
        // The lists kept for a return follow, as with a notification's Archive.
        let is = |m: &Mail| {
            m.id.as_deref() == Some(thread) && m.account.as_deref().unwrap_or(&shown) == account
        };
        let arrived = self.pending.rows_of(account, thread).next().cloned();
        let kept = arrived.or_else(|| self.cache.values().flatten().find(|m| is(m)).cloned());
        match kept {
            Some(mut mail) => {
                mail.account = Some(account.to_string());
                self.change_unlisted(&mail, account, ARCHIVE, cx);
            }
            None => self.sync_thread(
                client,
                account.to_string(),
                thread.to_string(),
                ARCHIVE,
                false,
                cx,
            ),
        }
    }

    /// J and K on the page. Whether it had the keys.
    pub(super) fn step_subscriptions(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        if !self.subscriptions.open {
            return false;
        }
        let page = &self.subscriptions;
        let rows: Vec<(usize, String)> = (page.items().into_iter().enumerate())
            .filter_map(|(at, item)| match item {
                Item::Row(_, i, ..) => Some((at, page.lines[i].key())),
                _ => None,
            })
            .collect();
        if rows.is_empty() {
            return true;
        }
        let at = (page.cursor.as_ref())
            .and_then(|cursor| rows.iter().position(|(_, key)| key == cursor));
        let next = at.map_or(0, |at| keyboard::step(at, delta, rows.len()));
        let (item, key) = rows[next].clone();
        self.subscriptions.cursor = Some(key);
        // The first one with what is over it.
        if next == 0 {
            self.subscriptions.scroll.set_offset(gpui::Point::default());
        } else {
            self.subscriptions.scroll.scroll_to_item(item);
        }
        cx.notify();
        true
    }

    /// A key for the senders ticked, or else for the line lit. Whether the page had the keys.
    pub(super) fn act_on_subscriptions(&mut self, act: Act, cx: &mut Context<Self>) -> bool {
        if !self.subscriptions.open || self.palette || self.pane == Pane::Sidebar {
            return false;
        }
        let picked = !self.subscriptions.picks().is_empty();
        let lit = self.subscriptions.cursor.clone();
        match (act, lit) {
            (Act::Pick, Some(key)) => self.pick(&key, cx),
            // The question: only its button says yes.
            (Act::Leave, _) if picked => {
                self.subscriptions.asking = true;
                cx.notify();
            }
            (Act::Leave, Some(key)) if self.by_hand(&key).is_some() => self.open_way_out(&key, cx),
            (Act::Leave, Some(key)) => {
                self.pick(&key, cx);
                self.subscriptions.asking = !self.subscriptions.picks().is_empty();
            }
            (Act::Keep, _) if picked => self.keep_picked(cx),
            (Act::Keep, Some(key)) => {
                let stand = (self.subscription(&key)).map(|l| self.subscriptions.stand(l));
                match stand {
                    Some(Stand::Kept) => self.choose(key, None, cx),
                    Some(Stand::ToDecide | Stand::ByHand)
                        if !self.subscriptions.is_waiting(&key) =>
                    {
                        self.choose(key, Some(Choice::Kept), cx)
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        true
    }

    /// After a press on one of the page's buttons: most go with it, so the keys they had go
    /// back to the page, on the sender at `key` if it was one's.
    fn pressed(&mut self, key: Option<String>, window: &Window) {
        if self.subscriptions.stops.has_focus(window) {
            if key.is_some() {
                self.subscriptions.cursor = key;
            }
            self.pending_focus = Some(self.focus.clone());
        }
    }

    /// `listening`: a screen reader is on (`Window::is_a11y_active`).
    pub(super) fn subscriptions_view(
        &self,
        t: &Theme,
        listening: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = &self.subscriptions;
        page.stops.begin("subscriptions", &page.scroll);
        let before = self.stops_now.replace(Some(page.stops.clone()));
        let view = self.subscriptions_page(t, listening, cx);
        *self.stops_now.borrow_mut() = before;
        view
    }

    /// A stop for Tab outside of what scrolls: the bars over and under it.
    fn bar_stop(&self, id: &'static str, cx: &App) -> Option<reader_keys::Stop> {
        self.key_stop(id, cx).map(reader_keys::Stop::fixed)
    }

    fn subscriptions_page(&self, t: &Theme, listening: bool, cx: &mut Context<Self>) -> AnyElement {
        let page = &self.subscriptions;
        let width = self.frame.map_or(1200., |f| from_screen(f.size.width))
            - self.sidebar_width(0.)
            - self.ask_room();
        let narrow = width < 680.;
        let side = if narrow { 24. } else { 48. };
        let within = |d: Div| d.w_full().max_w(dp(860. + 2. * side)).px(dp(side));
        let picked: HashSet<String> = page.picks().into_iter().map(Line::key).collect();
        let items = page.items();
        let on = |item: Option<&Item>| match item {
            Some(Item::Row(_, i, ..)) => picked.contains(&page.lines[*i].key()),
            _ => false,
        };
        let drawn = self.rows_drawn(&items, listening);
        let mut shown: Vec<AnyElement> = Vec::new();
        for (at, item) in items.iter().enumerate() {
            if !drawn(at) {
                shown.push(div().flex_none().h(dp(ROW_H + 1.)).into_any_element());
                continue;
            }
            let element = match *item {
                Item::Head(part) => self.part_heading(t, part, &items),
                Item::Pick => self.pick_heading(t, picked.len(), cx),
                Item::Row(Part::ByHand, i, first, last) => {
                    self.hand_row(t, &page.lines[i], (first, last), narrow, cx)
                }
                Item::Row(part, i, first, _) => {
                    let above = at.checked_sub(1).and_then(|at| items.get(at));
                    let near = (on(above), on(Some(item)), on(items.get(at + 1)));
                    self.sender_row(t, &page.lines[i], part, first, near, narrow, cx)
                }
                Item::Watch => meta(t!("subscriptions-watch"), t.text3)
                    .pt(dp(10.))
                    .into_any_element(),
            };
            shown.push(within(div()).flex_none().child(element).into_any_element());
        }
        let none = shown.is_empty();
        div()
            .id("subscriptions")
            .role(Role::Main)
            .aria_label(t!("subscriptions-title"))
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .bg(t.surface)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(dp(8.))
                    .h(dp(crate::ui::top_bar()))
                    // Its glyph over the first letter of what is under it.
                    .pl(dp(side - 7.))
                    .on_mouse_down(MouseButton::Left, drag_or_zoom)
                    .child(
                        icon_button(t, "back")
                            .id("subscriptions-back")
                            .debug_selector(|| "subscriptions-back".into())
                            .reader_stop(self.bar_stop("subscriptions-back", cx), 8., t.violet)
                            .press(t)
                            .role(Role::Button)
                            .labelled_tip(t.dark, t!("reading-back-to-list"), "esc")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_subscriptions(cx);
                            })),
                    )
                    .child(
                        div()
                            .id("subscriptions-title")
                            .role(Role::Heading)
                            .aria_level(1)
                            .aria_label(t!("subscriptions-title"))
                            .child(title_text(&t!("subscriptions-title"), 22., t.text)),
                    ),
            )
            .child(
                div()
                    .id("subscriptions-page")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(dp(0.))
                    .overflow_y_scroll()
                    .track_scroll(&page.scroll)
                    .children(shown)
                    .when(none, |d| {
                        let words = if page.reading || page.read_at.is_none() {
                            t!("subscriptions-reading")
                        } else {
                            t!("subscriptions-none")
                        };
                        d.child(
                            within(div()).child(
                                div()
                                    .id("subscriptions-none")
                                    .role(Role::Status)
                                    .aria_label(words.clone())
                                    .pt(dp(4.))
                                    .text_color(t.text2)
                                    .child(words),
                            ),
                        )
                    })
                    .child(within(div()).flex_none().pt(dp(14.)).pb(dp(32.)).children(
                        page.since.filter(|_| !none).map(|since| {
                            let day = crate::when::millis(since, crate::when::DAY_MONTH_YEAR);
                            meta(t!("subscriptions-counted-since", date = day), t.text3)
                        }),
                    )),
            )
            .children(self.subscriptions_bar(t, cx).map(|bar| {
                div()
                    .flex_none()
                    .border_t_1()
                    .border_color(t.border)
                    .bg(t.raised)
                    .child(within(div()).child(bar))
            }))
            .into_any_element()
    }

    /// Which items are drawn: those in view, a window's height above and below, and those
    /// around the sender the keys are on, which the page may be about to scroll to. The other
    /// senders leave room as tall as their row, so a long list costs what is seen of it.
    /// What is no plain row is always drawn, as its buttons may have the keys; `all` of
    /// it is for a screen reader, which reads past what is in view.
    fn rows_drawn(&self, items: &[Item], all: bool) -> impl Fn(usize) -> bool + use<> {
        let page = &self.subscriptions;
        let tall = self.frame.map_or(1200., |f| from_screen(f.size.height));
        // About where each starts: what is off by a line is far within what is drawn.
        let mut end = 0.;
        let tops: Vec<(f32, bool)> = (items.iter())
            .map(|item| {
                let plain = matches!(item, Item::Row(part, ..) if *part != Part::ByHand);
                let top = end;
                end += if matches!(item, Item::Row(..)) {
                    ROW_H + 1.
                } else {
                    45.
                };
                (top, plain)
            })
            .collect();
        // Rows gone from the end of a scrolled page: as it is about to be clamped.
        let at = (-from_screen(page.scroll.offset().y))
            .min(end - tall)
            .max(0.);
        let lit = page.cursor.as_ref().and_then(|key| {
            let of =
                |item: &Item| matches!(item, Item::Row(_, i, ..) if page.lines[*i].key() == *key);
            Some(tops[items.iter().position(of)?].0)
        });
        move |i| {
            let (top, plain) = tops[i];
            let near = |from: f32| (from - tall..from + 2. * tall).contains(&top);
            all || !plain || near(at) || lit.is_some_and(near)
        }
    }

    fn part_heading(&self, t: &Theme, part: Part, items: &[Item]) -> AnyElement {
        let page = &self.subscriptions;
        let n = (items.iter())
            .filter(|i| matches!(i, Item::Row(p, ..) if *p == part))
            .count();
        let (words, count) = match part {
            Part::ByHand => (
                t!("subscriptions-by-hand"),
                Some(t!("subscriptions-senders", n = n)),
            ),
            Part::Waiting => (t!("subscriptions-waiting"), None),
            Part::Left => {
                // Those of them listed: one can be gone since.
                let sent = (page.lines.iter())
                    .filter(|l| page.last.contains(&l.key()))
                    .count();
                (
                    t!("subscriptions-left"),
                    Some(t!("subscriptions-left-count", left = n, n = sent)),
                )
            }
            Part::Still => (t!("subscriptions-still"), None),
            Part::Before => (t!("subscriptions-left-before"), None),
        };
        div()
            .id(SharedString::from(format!("subscriptions-part {part:?}")))
            .role(Role::Heading)
            .aria_level(2)
            .aria_label(words.clone())
            .flex()
            .items_baseline()
            .gap(dp(8.))
            .pt(dp(18.))
            .pb(dp(6.))
            .child(
                div()
                    .text_size(dp(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .child(words),
            )
            .children(count.map(|count| meta(count, t.text3)))
            .into_any_element()
    }

    /// How many are ticked, and the buttons that tick those never opened, or none.
    fn pick_heading(&self, t: &Theme, picked: usize, cx: &mut Context<Self>) -> AnyElement {
        let page = &self.subscriptions;
        let unopened = page.unopened();
        let all = unopened.iter().all(|l| page.picked.contains(&l.key()));
        let words = if picked > 0 {
            t!("subscriptions-picked", n = picked)
        } else {
            t!("subscriptions-pick")
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(dp(8.))
            .min_h(dp(42.))
            .pb(dp(8.))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(160.))
                    .text_color(t.text2)
                    .child(words),
            )
            .when(picked > 0, |d| {
                let words = t!("subscriptions-pick-none");
                d.child(
                    small(button(t, ButtonKind::Ghost, &words, None))
                        .id("subscriptions-pick-none")
                        .reader_stop(self.key_stop("subscriptions-pick-none", cx), 8., t.violet)
                        .a11y_button(words)
                        .press_soft()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.pressed(None, window);
                            this.subscriptions.picked.clear();
                            this.subscriptions.asking = false;
                            cx.notify();
                        })),
                )
            })
            .when(!all, |d| {
                let words = t!("subscriptions-pick-unopened", n = unopened.len());
                d.child(
                    small(button(t, ButtonKind::Secondary, &words, None))
                        .id("subscriptions-pick-unopened")
                        .debug_selector(|| "subscriptions-pick-unopened".into())
                        .reader_stop(
                            self.key_stop("subscriptions-pick-unopened", cx),
                            8.,
                            t.violet,
                        )
                        .a11y_button(words)
                        .press_soft()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.pressed(None, window);
                            this.pick_unopened(cx)
                        })),
                )
            })
            .into_any_element()
    }

    /// The bar at the bottom: what is ticked, the question before they are left, or how many
    /// lists have answered.
    fn subscriptions_bar(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let page = &self.subscriptions;
        let picks = page.picks();
        let bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(dp(10.))
            .py(dp(12.));
        let strong = |words: SharedString| {
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text)
                .child(words)
        };
        let says = |id: &'static str, words: &SharedString| {
            div()
                .id(id)
                .role(Role::Status)
                .aria_label(words.clone())
                .flex()
                .flex_col()
                .flex_1()
                .min_w(dp(200.))
        };
        let act = |id: &'static str, kind, words: SharedString| {
            button(t, kind, &words, None)
                .id(id)
                .debug_selector(move || id.into())
                .reader_stop(self.bar_stop(id, cx), 9., t.violet)
                .a11y_button(words)
                .press_soft()
        };
        if picks.is_empty() {
            let waiting = page.waiting();
            if waiting == 0 {
                return None;
            }
            let answered = page.asked.saturating_sub(waiting);
            let part = |n: usize| n as f32 / page.asked.max(1) as f32;
            let words = t!("subscriptions-answers", n = answered, all = page.asked);
            return Some(
                bar.child(
                    says("subscriptions-answers", &words)
                        .gap(dp(7.))
                        .child(strong(words))
                        .child(crate::ui::progress_bar(
                            t,
                            "subscriptions-progress",
                            (part(answered.saturating_sub(1)), part(answered)),
                            5.,
                        )),
                )
                .into_any_element(),
            );
        }
        if !page.asking {
            let words = t!("subscriptions-picked-senders", n = picks.len());
            return Some(
                bar.child(says("subscriptions-bar", &words).child(strong(words)))
                    .child(
                        act(
                            "subscriptions-keep",
                            ButtonKind::Ghost,
                            t!("subscriptions-keep"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.pressed(None, window);
                            this.keep_picked(cx)
                        })),
                    )
                    .child(
                        act(
                            "subscriptions-ask",
                            ButtonKind::Primary,
                            t!("reading-unsubscribe"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            // The keys go on to the question, on what does nothing yet.
                            if this.subscriptions.stops.has_focus(window) {
                                let cancel = this.subscriptions.stops.stop(CANCEL, cx);
                                this.pending_focus = Some(cancel.focus);
                            }
                            this.subscriptions.asking = true;
                            cx.notify();
                        })),
                    )
                    .into_any_element(),
            );
        }
        let by_hand = (picks.iter())
            .filter(|l| self.way_out(&l.sender) != Way::OneClick)
            .count();
        let now = picks.len() - by_hand;
        let old: usize = picks.iter().map(|l| l.sender.in_inbox.len()).sum();
        let words = t!("subscriptions-ask", n = picks.len());
        let archive = page.archive;
        Some(
            bar.child(
                says("subscriptions-bar", &words)
                    .gap(dp(2.))
                    .child(strong(words))
                    .when(now > 0, |d| {
                        d.child(meta(t!("subscriptions-ask-now", n = now), t.text2))
                    })
                    .when(by_hand > 0, |d| {
                        d.child(meta(t!("subscriptions-ask-hand", n = by_hand), t.text2))
                    })
                    .when(old > 0, |d| {
                        d.child(
                            tick_box(
                                t,
                                "subscriptions-archive".into(),
                                archive,
                                t!("subscriptions-archive", n = old),
                            )
                            .debug_selector(|| "subscriptions-archive".into())
                            .reader_stop(self.bar_stop("subscriptions-archive", cx), 6., t.violet)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.subscriptions.archive = !this.subscriptions.archive;
                                cx.notify();
                            })),
                        )
                    }),
            )
            .child(
                act(CANCEL, ButtonKind::Ghost, t!("app-cancel")).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.pressed(None, window);
                        this.subscriptions.asking = false;
                        cx.notify();
                    },
                )),
            )
            .child(
                act(
                    "subscriptions-leave",
                    ButtonKind::Primary,
                    t!("reading-unsubscribe"),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.pressed(None, window);
                    this.leave_picked(cx)
                })),
            )
            .into_any_element(),
        )
    }

    fn account_of_line(&self, line: &Line) -> String {
        (self.settings.accounts.iter())
            .find(|a| a.id == line.account)
            .map(|a| a.shown_name().to_string())
            .or_else(|| self.is_demo().then(|| line.account.clone()))
            .unwrap_or_default()
    }

    /// A sender's picture, its name and address, and `under`. Anyone can take a name: the
    /// address tells two senders apart.
    fn sender_words(&self, t: &Theme, line: &Line, under: SharedString) -> Div {
        let name = line.name();
        let address = Some(line.sender.address.clone()).filter(|address| *address != name);
        let face = Mail {
            initials: crate::data::initials(&name).into(),
            tone: crate::data::tone_of(&line.sender.address, &name),
            row: Row {
                sender: name.clone(),
                sender_address: line.sender.address.clone(),
                ..Row::default()
            }
            .into(),
            ..Mail::default()
        };
        div()
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .items_center()
            .gap(dp(12.))
            .child(self.sender_avatar(&face, false, 30.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(dp(0.))
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(dp(8.))
                            .child(
                                div()
                                    .min_w(dp(0.))
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text)
                                    .child(name),
                            )
                            .children(
                                address
                                    .map(|address| meta(address, t.text3).min_w(dp(0.)).truncate()),
                            ),
                    )
                    .child(meta(under, t.text2).truncate()),
            )
    }

    /// A sender with its box to tick, or what its list answered. `near`: whether the row
    /// above, this one and the one under are ticked, which joins them.
    #[allow(clippy::too_many_arguments)]
    fn sender_row(
        &self,
        t: &Theme,
        line: &Line,
        part: Part,
        first: bool,
        (above, on, under_it): (bool, bool, bool),
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (key, name) = (line.key(), line.name());
        let kept = self.subscriptions.stand(line) == Stand::Kept;
        let lit = self.subscriptions.cursor.as_ref() == Some(&key);
        let account = self.account_of_line(line);
        let emails = t!(
            "subscriptions-row",
            n = line.sender.emails,
            account = account
        );
        let opened: SharedString = match line.rate() {
            None => t!("subscriptions-not-counted"),
            Some(_) if line.never_opened() => t!("subscriptions-never"),
            Some(_) => t!(
                "subscriptions-some",
                opened = line.sender.opened,
                n = line.sender.counted
            ),
        };
        let state = match part {
            Part::Waiting => Some((
                t!("subscriptions-sent"),
                crate::ui::spinning(
                    icon("loader-circle", 14., t.text3),
                    Duration::from_millis(900),
                )
                .into_any_element(),
            )),
            Part::Left | Part::Before => {
                let by_us = matches!(
                    self.subscriptions.choices.get(&key),
                    Some(Choice::Left {
                        way: Way::OneClick,
                        ..
                    })
                );
                let words = if by_us {
                    t!("subscriptions-accepted")
                } else {
                    t!("subscriptions-done-by-hand")
                };
                Some((words, icon("done", 14., t.mint).into_any_element()))
            }
            _ => None,
        };
        let pickable = part == Part::Still;
        let goes_to = Self::goes_to(self.way_out(&line.sender), &line.sender);
        let said = crate::a11y::spoken_join([
            name.as_str(),
            &line.sender.address,
            emails.as_ref(),
            state.as_ref().map_or(opened.as_ref(), |(words, _)| words),
        ]);
        let rate = line.rate().unwrap_or(0.);
        let hover = t.hover;
        let clear = gpui::transparent_black();
        let joined = on && above;
        div()
            // Between two rows, but not beside one that is ticked.
            .when(!joined, |d| d.border_t_1())
            .border_color(if first || on || above {
                clear
            } else {
                t.border
            })
            .child(
                div()
                    .id(SharedString::from(format!("subscription {key}")))
                    .flex()
                    .items_center()
                    .gap(dp(12.))
                    // As tall without its line.
                    .h(dp(if joined { ROW_H + 1. } else { ROW_H }))
                    .mx(dp(-ROW_PAD))
                    .px(dp(ROW_PAD - 1.))
                    .border_1()
                    .border_color(if lit { t.focus } else { clear })
                    .when(!joined, |d| d.rounded_t(dp(10.)))
                    .when(!(on && under_it), |d| d.rounded_b(dp(10.)))
                    .when(on, |d| d.bg(t.selected))
                    .aria_label(said)
                    .aria_selected(lit)
                    .map(|d| {
                        if !pickable {
                            return d.role(Role::Group);
                        }
                        let selector = format!("subscription-pick {}", line.sender.address);
                        let key = key.clone();
                        d.role(Role::CheckBox)
                            .debug_selector(move || selector.clone())
                            .aria_toggled(toggled(on))
                            .aria_description(goes_to.clone())
                            .tooltip(tip(t.dark, goes_to, ""))
                            .cursor_pointer()
                            .when(!on, |d| d.hover(move |d| d.bg(hover)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.subscriptions.cursor = None;
                                this.pick(&key, cx)
                            }))
                            .child(tick(t, on))
                    })
                    .child(self.sender_words(t, line, emails))
                    .when(kept, |d| {
                        d.child(meta(t!("subscriptions-kept"), t.text3).flex_none())
                    })
                    .map(|d| match state {
                        Some((words, mark)) => d.child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(dp(6.))
                                .text_color(t.text2)
                                .child(mark)
                                .child(words),
                        ),
                        None if narrow => d.child(meta(opened, t.text2).flex_none()),
                        None => d.child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_none()
                                // Words longer than the bar go to its left, not out of the row.
                                .items_end()
                                .gap(dp(5.))
                                .child(
                                    div()
                                        .w(dp(BAR_W))
                                        .h(dp(5.))
                                        .rounded_full()
                                        .bg(t.selected)
                                        .child(
                                            div()
                                                .h_full()
                                                .w(dp(BAR_W * rate))
                                                .rounded_full()
                                                .bg(if rate >= 0.5 { t.mint } else { t.amber }),
                                        ),
                                )
                                .child(meta(opened, t.text2).min_w(dp(BAR_W)).whitespace_nowrap()),
                        ),
                    }),
            )
            .into_any_element()
    }

    /// A sender to finish by hand: why, and its page or its email.
    fn hand_row(
        &self,
        t: &Theme,
        line: &Line,
        (first, last): (bool, bool),
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (key, name) = (line.key(), line.name());
        let Some((_, why, opened, _)) = self.by_hand(&key) else {
            return div().into_any_element();
        };
        let lit = self.subscriptions.cursor.as_ref() == Some(&key);
        let way = Self::hand_way(&line.sender);
        let under = match (opened, way, why) {
            (true, Way::Email, _) => t!("subscriptions-opened-email"),
            (true, ..) => t!("subscriptions-opened-page"),
            (_, _, Why::Refused) => t!("subscriptions-why-refused"),
            (_, _, Why::Unreached) => t!("subscriptions-why-unreached"),
            (_, _, Why::Unsure) => t!("subscriptions-why-unsure"),
            (_, _, Why::StillWrites) => t!("subscriptions-why-still-writes"),
            (_, Way::Email, Why::Only) => t!("subscriptions-why-email"),
            (_, _, Why::Only) => t!("subscriptions-why-page"),
        };
        // The same sender can write to two accounts.
        let account = self.account_of_line(line);
        let alike = |l: &Line| l.sender.address == line.sender.address;
        let twice = self.subscriptions.lines.iter().filter(|l| alike(l)).count() > 1;
        let under = if twice {
            SharedString::from(format!("{under} · {account}"))
        } else {
            under
        };
        let who = crate::a11y::spoken_join([name.as_str(), &line.sender.address, &account]);
        let act = |id: &'static str, kind, mark: Option<&'static str>, words: SharedString| {
            let selector = format!("{id} {}", line.sender.address);
            let id_of = SharedString::from(format!("{id} {key}"));
            small(button(t, kind, &words, None))
                // The mark goes before the words `button` put in.
                .when_some(mark, |b, mark| {
                    b.flex_row_reverse().child(icon(mark, 14., t.text2))
                })
                .id(id_of.clone())
                .debug_selector(move || selector.clone())
                .reader_stop(self.key_stop(id_of, cx), 8., t.violet)
                .a11y_button(crate::a11y::spoken_join([words.as_ref(), who.as_ref()]))
                .press_soft()
        };
        let open = |kind, mark, words| {
            let key = key.clone();
            let hint = Self::goes_to(way, &line.sender);
            act("subscription-open", kind, mark, words)
                .aria_description(hint.clone())
                .tooltip(tip(t.dark, hint, ""))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pressed(Some(key.clone()), window);
                    this.open_way_out(&key, cx)
                }))
        };
        let words = match (way, opened) {
            (Way::Email, _) => t!("subscriptions-prepare-email"),
            (_, true) => t!("subscriptions-reopen-page"),
            _ => t!("subscriptions-open-page"),
        };
        let actions = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(4.))
            .map(|d| {
                if opened {
                    let key = key.clone();
                    d.child(open(ButtonKind::Ghost, None, words)).child(
                        act(
                            "subscription-done",
                            ButtonKind::Secondary,
                            Some("done"),
                            t!("subscriptions-done"),
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.pressed(Some(key.clone()), window);
                                this.done_by_hand(&key, cx)
                            },
                        )),
                    )
                } else {
                    let again = key.clone();
                    let mark = if way == Way::Email {
                        "mail"
                    } else {
                        "external"
                    };
                    d.when(Self::can_ask_again(line, why), |d| {
                        d.child(
                            act(
                                "subscription-again",
                                ButtonKind::Ghost,
                                None,
                                t!("subscriptions-again"),
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.pressed(Some(again.clone()), window);
                                    this.ask_again(&again, cx)
                                },
                            )),
                        )
                    })
                    .child(open(ButtonKind::Secondary, Some(mark), words))
                }
            })
            .child({
                let key = key.clone();
                let id = SharedString::from(format!("subscription-stay {key}"));
                icon_button(t, "x")
                    .id(id.clone())
                    .reader_stop(self.key_stop(id, cx), 8., t.violet)
                    .press(t)
                    .role(Role::Button)
                    .labelled_tip(
                        t.dark,
                        t!("subscriptions-stay", name = short(&name, 40)),
                        "",
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pressed(Some(key.clone()), window);
                        this.choose(key.clone(), Some(Choice::Kept), cx)
                    }))
            });
        div()
            .id(SharedString::from(format!("subscription {key}")))
            .role(Role::Group)
            .aria_label(crate::a11y::spoken_join([who.as_ref(), under.as_ref()]))
            .aria_selected(lit)
            .flex()
            .gap(dp(8.))
            .map(|d| {
                if narrow {
                    d.flex_col().py(dp(10.))
                } else {
                    d.items_center().h(dp(ROW_H))
                }
            })
            .pl(dp(14.))
            .pr(dp(10.))
            .border_x_1()
            .border_b_1()
            .border_color(t.border_strong)
            .when(first, |d| d.border_t_1().rounded_t(dp(14.)))
            .when(last, |d| d.rounded_b(dp(14.)))
            // Drawn over the card's own edge, so nothing moves.
            .relative()
            .when(lit, |d| {
                d.bg(t.selected).child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(dp(14.))
                        .border_1()
                        .border_color(t.focus),
                )
            })
            .child(if narrow {
                // Its buttons go under it.
                self.sender_words(t, line, under).flex_none()
            } else {
                self.sender_words(t, line, under)
            })
            .child(actions)
            .into_any_element()
    }

    /// The sample's senders: screenshots, and Nimbra without an account.
    fn show_sample_senders(&mut self, cx: &mut Context<Self>) {
        if self.subscriptions.lines.is_empty() {
            self.subscriptions.lines = sample();
            self.subscriptions.since = chrono::NaiveDate::from_ymd_opt(2025, 9, 1)
                .and_then(|day| day.and_hms_opt(12, 0, 0))
                .map(|noon| noon.and_utc().timestamp_millis());
        }
        self.subscriptions.read_at = Some(Instant::now());
        self.subscriptions.sort();
        cx.notify();
    }

    /// Screenshots: `NIMBRA_SCREEN=subscriptions`, `-picked`, `-ask` (the question before
    /// they are left), `-sending`, `-answers` (some to finish by hand) and `-done`.
    pub(super) fn show_sample_subscriptions(&mut self, screen: &str, cx: &mut Context<Self>) {
        let Some(step) = screen.strip_prefix("subscriptions") else {
            return;
        };
        self.show_subscriptions(cx);
        if step.is_empty() {
            return;
        }
        self.pick_unopened(cx);
        if step == "-picked" {
            return;
        }
        self.subscriptions.asking = true;
        self.subscriptions.archive = true;
        if step == "-ask" {
            return;
        }
        self.leave_picked(cx);
        let mut links: Vec<_> = self.subscriptions.sent.keys().cloned().collect();
        links.sort();
        if step == "-sending" {
            links.truncate(1);
        }
        for link in links {
            self.sample_answer(&link, cx);
        }
        if step == "-done" {
            let keys: Vec<_> = self.subscriptions.lines.iter().map(Line::key).collect();
            for key in keys {
                self.done_by_hand(&key, cx);
            }
        }
    }

    /// The sample's lists answer one after another, as real ones do.
    fn ask_sample_lists(&mut self, cx: &mut Context<Self>) {
        // A screenshot has its own answers.
        if std::env::var("NIMBRA_SCREEN").is_ok_and(|s| s.starts_with("subscriptions-")) {
            return;
        }
        let Some(link) = self.subscriptions.queue.pop_front() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(700))
                .await;
            this.update(cx, |this, cx| this.sample_answer(&link, cx))
                .ok();
        })
        .detach();
    }

    /// What a made-up list answers.
    fn sample_answer(&mut self, link: &str, cx: &mut Context<Self>) {
        let no = if link.contains("dailydeals") {
            Some(Why::Refused)
        } else if link.contains("boardgames") {
            Some(Why::Unreached)
        } else {
            None
        };
        self.subscription_answered(link, no, cx);
    }
}

/// Made-up senders, for the sample mail.
fn sample() -> Vec<Line> {
    let line =
        |name: &str, address: &str, account: &str, (emails, counted, opened), one_click| Line {
            account: account.into(),
            sender: Subscription {
                address: address.into(),
                name: name.into(),
                emails,
                counted,
                opened,
                latest_ms: 0,
                unsubscribe: format!(
                    "https://{}/unsubscribe",
                    address.split('@').nth(1).unwrap_or_default()
                ),
                one_click,
                message: String::new(),
                thread: String::new(),
                in_inbox: (0..emails).map(|n| format!("{address}-{n}")).collect(),
            },
        };
    vec![
        line(
            "City Deals",
            "offers@citydeals.example",
            "Personal",
            (48, 48, 0),
            true,
        ),
        line(
            "Daily Deals",
            "hello@dailydeals.example",
            "Personal",
            (36, 36, 0),
            true,
        ),
        line(
            "Weekly Design Digest",
            "hello@designdigest.example",
            "Work",
            (21, 21, 0),
            true,
        ),
        line(
            "Board Games Club",
            "news@boardgames.example",
            "Personal",
            (9, 9, 0),
            true,
        ),
        line(
            "Night Trains",
            "tickets@nighttrains.example",
            "Personal",
            (6, 6, 0),
            false,
        ),
        line(
            "Release Notes Daily",
            "news@releasenotes.example",
            "Work",
            (12, 12, 2),
            true,
        ),
        line(
            "Sunday Bakery",
            "letter@bakery.example",
            "Personal",
            (12, 12, 10),
            true,
        ),
        line(
            "Book Club News",
            "books@bookclub.example",
            "Personal",
            (12, 12, 11),
            true,
        ),
        line(
            "Museum Letter",
            "hello@museum.example",
            "Personal",
            (4, 0, 0),
            true,
        ),
    ]
}

#[cfg(test)]
#[path = "subscriptions_tests.rs"]
mod tests;

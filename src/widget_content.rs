//! What each desktop widget shows (`widgets`), worked out from the app's own numbers and
//! lists: the count is the Dock badge's, and the conversations are the inboxes' as kept on
//! this Mac. Like the badge, they leave out muted accounts and those of a Space kept off it.

use super::*;
use crate::widgets::{Account, Content, Conversation, Kind};
use nimbra_core::mailstore::MailStore;
use nimbra_core::settings::BadgeCount;
use std::sync::mpsc::SyncSender;

/// The most conversations a widget has room for: a large one's.
const CONVERSATIONS: usize = 7;

/// How long the app settles before the widgets are looked at again, so that a burst of
/// changes (a check, a few conversations archived) has them drawn once.
const SETTLE: Duration = Duration::from_secs(1);

/// The link to every account's mail, to one account's inbox with its id after it, and to a
/// conversation there with `?thread=` and the conversation's.
const INBOX_LINK: &str = "nimbra://inbox";

/// How many times (`accounts::OPENING_LOOK`) a widget that asks as Nimbra opens waits for the
/// accounts: 3 seconds, within its own patience.
const LOOKS: usize = 30;

/// The widgets on the desktop: those that asked since Nimbra opened, until macOS says none of
/// the kind is left (`widget_gone`).
#[derive(Default)]
pub(super) struct Widgets {
    /// What each was told last. Nothing yet for one whose first answer is being worked out.
    pub(super) told: HashMap<Kind, Option<Told>>,
    /// How many answers were begun, which orders them.
    begun: u64,
    /// Whether they are being compared with the app (`follow_widgets`), and whether it
    /// changed since the comparison under way read it.
    pub(super) followed: bool,
    changed: bool,
}

pub(super) struct Told {
    begun: u64,
    pub(super) content: Content,
}

impl Widgets {
    /// Keeps `content` as what the widget shows, unless an answer begun later was already
    /// kept: that one says what the app has now.
    pub(super) fn keep(&mut self, kind: Kind, begun: u64, content: Content) -> Content {
        let newer = |told: &&Option<Told>| told.as_ref().is_some_and(|told| told.begun > begun);
        if let Some(Some(told)) = self.told.get(&kind).filter(newer) {
            return told.content.clone();
        }
        let told = Told {
            begun,
            content: content.clone(),
        };
        self.told.insert(kind, Some(told));
        content
    }

    /// Whether the widgets of this kind were last told something else, and before `content`
    /// was begun.
    pub(super) fn outdated(&self, kind: Kind, begun: u64, content: &Content) -> bool {
        matches!(self.told.get(&kind), Some(Some(told)) if told.begun < begun && told.content != *content)
    }
}

/// What a widget shows, with the inboxes still to be read for its conversations.
struct Draft {
    begun: u64,
    content: Content,
    inboxes: Vec<KeptInbox>,
}

/// An account's inbox as kept on this Mac, for reading away from the main thread.
struct KeptInbox {
    account: String,
    color: Option<String>,
    db: Arc<MailStore>,
    store: Arc<crate::store::Store>,
    messages: bool,
}

impl Nimbra {
    /// A widget asks what to show: it is on the desktop, so it is followed from now on.
    /// Asked as Nimbra opens, it is answered once the accounts are open, not with no mail.
    pub(super) fn widget_asked(
        &mut self,
        kind: Kind,
        answer: SyncSender<Content>,
        cx: &mut Context<Self>,
    ) {
        let first = self.widgets.told.is_empty();
        self.widgets.told.entry(kind).or_default();
        // They show the badge's number, so it is kept up even with the badge off.
        if first {
            self.badge_changed(cx);
        }
        cx.spawn(async move |this, cx| {
            for _ in 0..LOOKS {
                if !this.read_with(cx, |this, _| this.accounts_opening())? {
                    break;
                }
                cx.background_executor().timer(accounts::OPENING_LOOK).await;
            }
            let draft = this.update(cx, |this, _| this.widget_draft(kind))?;
            let begun = draft.begun;
            let content = cx.background_spawn(async move { draft.finish() }).await;
            this.update(cx, |this, cx| {
                let outdated = this.widgets.outdated(kind, begun, &content);
                let content = this.widgets.keep(kind, begun, content);
                // It gave up waiting and shows what it did before, or another of its kind
                // does: drawn again.
                if answer.send(content).is_err() || outdated {
                    draw_again(kind, cx);
                }
            })
        })
        .detach();
    }

    /// The last widget of this kind was taken off the desktop.
    pub(super) fn widget_gone(&mut self, kind: Kind) {
        self.widgets.told.remove(&kind);
    }

    /// Whether a widget shows the badge's number, so that it is counted with the badge off.
    pub(super) fn widgets_count(&self) -> bool {
        !self.widgets.told.is_empty()
    }

    /// Something changed in the app: once it settles, the widgets that would now show
    /// something else are drawn again. Nothing while none has asked.
    pub(super) fn follow_widgets(&mut self, cx: &mut Context<Self>) {
        if self.widgets.told.is_empty() {
            return;
        }
        self.widgets.changed = true;
        if std::mem::replace(&mut self.widgets.followed, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(SETTLE).await;
                let Ok(drafts) = this.update(cx, |this, _| {
                    this.widgets.changed = false;
                    let told = this.widgets.told.iter();
                    let kinds: Vec<Kind> = told
                        .filter_map(|(kind, told)| told.is_some().then_some(*kind))
                        .collect();
                    kinds
                        .into_iter()
                        .map(|kind| (kind, this.widget_draft(kind)))
                        .collect::<Vec<_>>()
                }) else {
                    return;
                };
                let now: Vec<(Kind, u64, Content)> = cx
                    .background_spawn(async move {
                        drafts
                            .into_iter()
                            .map(|(kind, draft)| (kind, draft.begun, draft.finish()))
                            .collect()
                    })
                    .await;
                let again = this.update(cx, |this, cx| {
                    for (kind, begun, content) in now {
                        this.widget_compared(kind, begun, content, cx);
                    }
                    this.widgets.followed = this.widgets.changed;
                    this.widgets.changed
                });
                if !again.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    /// What a widget would be told now: when it was told something else, it is drawn again.
    fn widget_compared(&mut self, kind: Kind, begun: u64, content: Content, cx: &mut App) {
        if self.widgets.outdated(kind, begun, &content) {
            self.widgets.keep(kind, begun, content);
            draw_again(kind, cx);
        }
    }

    /// A widget's link: Nimbra in front, on the inbox of the account it names, and with the
    /// conversation it names open, as by a click on its notification. False for any other.
    pub(super) fn open_inbox_link(&mut self, link: &str, cx: &mut Context<Self>) -> bool {
        let Some(rest) = link.strip_prefix(INBOX_LINK) else {
            return false;
        };
        let (rest, query) = rest.split_once('?').unwrap_or((rest, ""));
        let known = rest
            .strip_prefix('/')
            .filter(|id| self.settings.on_accounts().any(|account| account.id == *id));
        let thread = url::form_urlencoded::parse(query.as_bytes())
            .find_map(|(key, thread)| (key == "thread").then(|| thread.into_owned()));
        if let (Some(id), Some(thread)) = (known, &thread) {
            self.open_thread(format!("acct:{id}:{thread}"), cx);
        // A message being written is left alone, as `open_thread` does.
        } else if let Some(id) = known
            && self.compose.is_none()
        {
            if !self.open_sample_thread(id, "more", cx) {
                self.show_space_of(id, cx);
                if self.account_id != id {
                    self.switch_account(id.to_string(), cx);
                }
            }
            // An account comes back on the mailbox it was left on: this is about its inbox.
            self.select_mailbox_now(View::Inbox, cx);
        }
        rest.is_empty() || known.is_some()
    }

    /// The accounts the widgets show: those the badge counts, so none that is signed out.
    fn widget_accounts(&self) -> Vec<&crate::settings::AccountRef> {
        self.settings
            .on_accounts()
            .filter(|account| !system_events::off_badge(&self.settings, &account.id))
            .filter(|account| self.is_demo() || self.client_for(Some(&account.id)).is_some())
            .collect()
    }

    fn widget_draft(&mut self, kind: Kind) -> Draft {
        self.widgets.begun += 1;
        let begun = self.widgets.begun;
        let unread = self.badge_count();
        let accounts = self.widget_accounts();
        let mut content = Content::default();
        let mut inboxes = Vec::new();
        match kind {
            Kind::Unread => {
                content.count = count(unread);
                content.caption = t!("widgets-unread").to_string();
                content.accounts = accounts
                    .iter()
                    .map(|account| self.widget_account(account))
                    .filter(|account| account.unread)
                    .collect();
            }
            Kind::Accounts => {
                content.title = t!("widgets-accounts").to_string();
                content.accounts = accounts
                    .iter()
                    .map(|account| self.widget_account(account))
                    .collect();
            }
            Kind::Inbox => {
                content.title = t!("widgets-inbox").to_string();
                content.empty = t!("list-inbox-zero").to_string();
                content.unread = t!("list-row-unread-a11y").to_string();
                if unread > 0 {
                    content.caption = t!("widgets-unread-count", count = unread).to_string();
                }
                let several = accounts.len() > 1;
                let color = |id: &str| {
                    several
                        .then(|| self.account_color(id))
                        .flatten()
                        .map(String::from)
                };
                if self.is_demo() {
                    content.conversations = self.sample_conversations(&accounts, color);
                } else {
                    inboxes = accounts
                        .iter()
                        .filter_map(|account| self.kept_inbox(&account.id, color(&account.id)))
                        .collect();
                }
            }
        }
        Draft {
            begun,
            content,
            inboxes,
        }
    }

    fn widget_account(&self, account: &crate::settings::AccountRef) -> Account {
        let elsewhere = match self.settings.badge_count {
            BadgeCount::AllFolders => self.unread_elsewhere.get(&account.id).copied(),
            BadgeCount::Inbox => None,
        };
        let unread = self
            .inbox_unread_of(&account.id)
            .saturating_add(elsewhere.unwrap_or(0));
        Account {
            name: account.shown_name().to_string(),
            count: count(unread),
            unread: unread > 0,
            color: self.account_color(&account.id).map(String::from),
            link: inbox_link(&account.id),
        }
    }

    fn kept_inbox(&self, account: &str, color: Option<String>) -> Option<KeptInbox> {
        Some(KeptInbox {
            account: account.to_string(),
            color,
            db: self.db_of(account)?,
            store: self.store_of(account)?,
            messages: self.messages_in(View::Inbox)
                && self
                    .client_for(Some(account))
                    .is_some_and(|client| client.lists_messages()),
        })
    }

    fn sample_conversations(
        &self,
        accounts: &[&crate::settings::AccountRef],
        color: impl Fn(&str) -> Option<String>,
    ) -> Vec<Conversation> {
        let mut rows: Vec<(&str, usize)> = (0..self.mails.len())
            .filter(|&i| self.in_sample_inbox(i) && !self.done[i])
            .map(|i| (self.account_of(&self.mails[i]), i))
            .filter(|(account, _)| {
                accounts.is_empty() || accounts.iter().any(|shown| shown.id == *account)
            })
            .collect();
        rows.sort_by_key(|(_, i)| std::cmp::Reverse(self.mails[*i].timestamp_ms));
        rows.into_iter()
            .take(CONVERSATIONS)
            .map(|(account, i)| {
                let thread = self
                    .sample_with_spaces()
                    .then(|| sample_spaces::sample_thread(i));
                conversation(&self.mails[i], thread.as_deref(), account, color(account))
            })
            .collect()
    }
}

impl Draft {
    /// The content, with the newest conversations of its inboxes. Blocking (disk).
    fn finish(self) -> Content {
        let mut content = self.content;
        let mut rows: Vec<(i64, Conversation)> = Vec::new();
        for inbox in &self.inboxes {
            rows.extend(inbox.newest().iter().map(|mail| {
                (
                    mail.timestamp_ms,
                    conversation(
                        mail,
                        mail.id.as_deref(),
                        &inbox.account,
                        inbox.color.clone(),
                    ),
                )
            }));
        }
        if !self.inboxes.is_empty() {
            rows.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
            content.conversations = rows
                .into_iter()
                .take(CONVERSATIONS)
                .map(|(_, conversation)| conversation)
                .collect();
        }
        content
    }
}

impl KeptInbox {
    /// Its newest conversations, without what the account blocks: past a page of nothing
    /// else, the next one is read. Blocking (disk).
    fn newest(&self) -> Vec<Mail> {
        let mut newest = Vec::new();
        let mut cursor = None;
        while let Ok(page) = self.db.page_of(
            View::Inbox,
            None,
            cursor.as_deref(),
            CONVERSATIONS,
            self.messages,
        ) {
            let mut mails: Vec<Mail> = page
                .rows
                .into_iter()
                .map(|row| kept::kept_mail(row, Some(&self.account)))
                .collect();
            let read = mails.len();
            mailbox::screened(Some(&self.store), View::Inbox, &mut mails);
            newest.append(&mut mails);
            cursor = page.cursor;
            if newest.len() >= CONVERSATIONS || read < CONVERSATIONS || cursor.is_none() {
                break;
            }
        }
        newest
    }
}

fn conversation(
    mail: &Mail,
    thread: Option<&str>,
    account: &str,
    color: Option<String>,
) -> Conversation {
    let mut link = inbox_link(account);
    if let Some(thread) = thread {
        link.push_str("?thread=");
        link.extend(url::form_urlencoded::byte_serialize(thread.as_bytes()));
    }
    Conversation {
        sender: mail.shown_sender(false).to_string(),
        subject: mail.shown_subject().to_string(),
        time: mail.time.to_string(),
        unread: mail.unread,
        color,
        link,
    }
}

/// `widgets::draw_again`, away from the main thread: it talks to macOS.
fn draw_again(kind: Kind, cx: &mut App) {
    cx.background_spawn(async move { crate::widgets::draw_again(kind) })
        .detach();
}

fn inbox_link(account: &str) -> String {
    format!("{INBOX_LINK}/{account}")
}

/// A count as the Dock badge writes it, and "0" for none.
fn count(unread: u32) -> String {
    match unread {
        0 => "0".to_string(),
        unread => crate::system::badge_label(unread),
    }
}

//! The older mail of the group that is open (`open_group.rs`): what of that sender's the
//! mailbox has further down than it is loaded, looked for on the server page by page as the
//! end of the list comes near. What is found joins the group's rows (`Mail::beyond`).

use super::*;
use nimbra_core::grouping::{self, OfSender};
use std::collections::HashSet;

/// How long a page that failed holds the next one back.
const PAUSE: Duration = Duration::from_secs(1);

/// How far an open group's older mail was looked for.
#[derive(Default)]
pub(super) struct Older {
    /// Which opening of a group it is for: an answer to another one is not for it.
    number: u64,
    /// The accounts with more to look for. None: all of the group is here.
    pages: HashMap<String, OlderPage>,
    /// Only unread mail was looked for.
    unread_only: bool,
    /// The conversations listed as the pages were counted. One gone since moved the rest up.
    listed: HashSet<ThreadKey>,
    loading: bool,
    pub(super) offline: bool,
    failures: u32,
}

/// Where an account's next page starts (`None`: from the newest).
#[derive(Default)]
struct OlderPage {
    next: Option<String>,
    /// Not asked for until the list is scrolled: it failed, or five pages had nothing.
    rests: bool,
}

/// A page of what a search found, and where the next one starts.
type Page = (Vec<mail::Summary>, Option<String>);

/// What an account is asked for a page with.
struct AskedOf {
    account: String,
    client: Arc<mail::Client>,
    store: Arc<crate::store::Store>,
    label: Option<(String, String)>,
    own: Vec<String>,
    page: Option<String>,
}

impl Nimbra {
    /// The older mail of `entry` as its group opens: none of it looked for yet.
    pub(super) fn older_of(&mut self, entry: &str) -> Older {
        self.groups_opened += 1;
        let view = self.mailbox;
        let accounts: Vec<String> = if !self.may_have_older(entry) {
            Vec::new()
        } else if view.is_every() {
            let pages = self.all_next.get(&view);
            let every = self.every_accounts(view).into_iter().map(|(id, ..)| id);
            every
                .filter(|id| pages.is_some_and(|pages| pages.contains_key(id)))
                .collect()
        } else {
            vec![self.account_id.clone()]
        };
        Older {
            number: self.groups_opened,
            pages: accounts
                .into_iter()
                .map(|id| (id, OlderPage::default()))
                .collect(),
            unread_only: self.unread_only,
            ..Older::default()
        }
    }

    /// The group may have mail further down than the mailbox is loaded.
    pub(super) fn may_have_older(&self, entry: &str) -> bool {
        self.next_pages.contains_key(&self.mailbox) && !self.whole_groups.contains(entry)
    }

    /// Some of the open group is still to be looked for, now or once the list is scrolled.
    pub(super) fn open_group_grows(&self) -> bool {
        let open = self.open_group.as_ref();
        open.is_some_and(|open| !open.older.pages.is_empty())
    }

    /// The open group's next page is asked for as its end comes near.
    pub(super) fn more_older(&self) -> bool {
        let open = self.open_group.as_ref();
        open.is_some_and(|open| open.older.pages.values().any(|page| !page.rests))
    }

    /// The next page of what the list shows is on its way.
    pub(super) fn loading_page(&self) -> bool {
        match &self.open_group {
            Some(open) => open.older.loading,
            None => self.loading_more,
        }
    }

    /// The list was scrolled on, or Select all asked for the rest: what rested is tried
    /// again.
    pub(super) fn wake_older(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open_group else {
            return;
        };
        let older = &mut open.older;
        if older.loading || !older.pages.values().any(|page| page.rests) {
            return;
        }
        older.offline = false;
        for page in older.pages.values_mut() {
            page.rests = false;
        }
        cx.notify();
    }

    /// A check for mail, back online: what stopped without a connection goes on by itself.
    pub(super) fn older_back_online(&mut self, cx: &mut Context<Self>) {
        let open = self.open_group.as_ref();
        if !self.offline && open.is_some_and(|open| open.older.offline) {
            self.wake_older(cx);
        }
    }

    /// Before each frame: what is looked for follows the list's Unread.
    pub(super) fn tend_older(&mut self) {
        let Some(open) = &self.open_group else {
            return;
        };
        if open.older.unread_only != self.unread_only {
            let entry = open.entry.clone();
            let older = self.older_of(&entry);
            if let Some(open) = &mut self.open_group {
                open.older = older;
            }
        }
    }

    /// The conversations of the open group a search would find now.
    fn listed_in_group(&self) -> HashSet<ThreadKey> {
        let rows = self.shown_rows().into_iter().map(|i| &self.mails[i]);
        rows.filter(|mail| mail.unread || !self.unread_only)
            .map(|mail| self.thread_key(mail))
            .collect()
    }

    /// Looks for the next page of the open group's older mail, in every account with more.
    pub(super) fn load_older(&mut self, cx: &mut Context<Self>) {
        // What is kept on this Mac comes first: drawing it asks again.
        if !self.more_older() || self.loading_page() || self.reading_groups {
            return;
        }
        let view = self.mailbox;
        let listed = self.listed_in_group();
        // Some have left it since the last page, so the rest moved up: from the top again,
        // once the server has them gone.
        let open = self.open_group.as_ref();
        let moved = open.is_some_and(|open| !open.older.listed.is_subset(&listed));
        if moved && self.writes.any() {
            self.pause_older(Duration::from_millis(300), cx);
            return;
        }
        let labels: HashMap<String, Option<String>> = if view.is_every() {
            let every = self.every_accounts(view).into_iter();
            every.map(|(id, _, label)| (id, label)).collect()
        } else {
            let label = self.kept_label(view).flatten();
            HashMap::from([(self.account_id.clone(), label)])
        };
        let name = match view.base() {
            View::Label(index) if view.is_every() => {
                self.every_labels.get(index).map(|label| label.name.clone())
            }
            View::Label(index) => self.labels.get(index).map(|label| label.name.clone()),
            _ => None,
        };
        let Some(open) = &mut self.open_group else {
            return;
        };
        let (entry, older) = (open.entry.clone(), &mut open.older);
        if moved {
            for page in older.pages.values_mut() {
                page.next = None;
            }
        }
        older.listed = listed;
        let (number, unread_only) = (older.number, older.unread_only);
        let due: Vec<(String, Option<String>)> = older
            .pages
            .iter()
            .filter(|(_, page)| !page.rests)
            .map(|(id, page)| (id.clone(), page.next.clone()))
            .collect();
        let mut asked = Vec::new();
        for (account, page) in due {
            let to = self.client_for(Some(&account)).zip(self.store_of(&account));
            let Some((client, store)) = to else {
                // Not connected.
                self.rest_older(&account, true);
                continue;
            };
            let label = labels.get(&account).cloned().flatten();
            asked.push(AskedOf {
                own: self.own_addresses(&account),
                label: label.zip(name.clone()),
                account,
                client,
                store,
                page,
            });
        }
        cx.notify();
        if asked.is_empty() {
            return;
        }
        if let Some(open) = &mut self.open_group {
            open.older.loading = true;
        }
        let generation = self.account_gen;
        let messages = self.messages_in(view);
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor();
            let answers = futures::future::join_all(asked.into_iter().map(|of| {
                let (account, address) = (of.account.clone(), entry.clone());
                let page = within(executor, move || {
                    let sender = OfSender {
                        view: view.base(),
                        label_id: of.label.as_ref().map(|(id, _)| id.as_str()),
                        label_name: of.label.as_ref().map(|(_, name)| name.as_str()),
                        address: &address,
                        own: &of.own,
                        unread_only,
                        messages,
                    };
                    crate::checking::interactive_if(true, || {
                        grouping::sender_page(&*of.client, &of.store, &sender, of.page.as_deref())
                    })
                });
                async move { (account, page.await) }
            }))
            .await;
            this.update(cx, |this, cx| {
                // The group was closed meanwhile, or another account opened.
                let open = this.open_group.as_mut().map(|open| &mut open.older);
                let Some(older) = open.filter(|older| older.number == number) else {
                    return;
                };
                if this.account_gen != generation {
                    return;
                }
                older.loading = false;
                this.older_came(answers, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The accounts' answers for the open group. One that failed hides nothing of the others.
    fn older_came(&mut self, answers: Vec<(String, anyhow::Result<Page>)>, cx: &mut Context<Self>) {
        let view = self.mailbox;
        // Those cleared from the list too: the search may be behind.
        let known: HashSet<ThreadKey> = self
            .mails
            .iter()
            .flat_map(|mail| mail.all_copy_keys(&self.account_id))
            .collect();
        let selecting = self.selecting_all.is_some();
        let mut fresh = Vec::new();
        let mut pause = None;
        for (account, answer) in answers {
            match answer {
                Ok((threads, next)) => {
                    let Some(older) = self.open_group.as_mut().map(|open| &mut open.older) else {
                        return;
                    };
                    older.failures = 0;
                    match next {
                        Some(next) => {
                            let rests = threads.is_empty() && !selecting;
                            let next = Some(next);
                            older
                                .pages
                                .insert(account.clone(), OlderPage { next, rests });
                        }
                        None => {
                            older.pages.remove(&account);
                        }
                    }
                    fresh.extend(threads.into_iter().filter_map(|thread| {
                        let mut mail = Mail::listed(thread, view.base());
                        mail.account = view.is_every().then(|| account.clone());
                        mail.beyond = true;
                        (!known.contains(&self.thread_key(&mail))).then_some(mail)
                    }));
                }
                // A server that asked to slow down is asked again by itself, later.
                Err(error) if kept::retry_read(&error) || self.limited(&account, &error) => {
                    if let Some(open) = &mut self.open_group {
                        open.older.failures += 1;
                        pause = Some(first_sync::busy_wait(open.older.failures));
                    }
                }
                Err(error) => {
                    self.rest_older(&account, error.is::<mail::Offline>());
                    pause = pause.or(Some(PAUSE));
                    self.fail(error, cx);
                }
            }
        }
        if let Some(open) = &mut self.open_group
            && open.older.pages.is_empty()
            && !open.older.unread_only
        {
            self.whole_groups.insert(open.entry.clone());
            self.forget_made_groups();
        }
        if !fresh.is_empty() {
            self.found_mail.extend(fresh);
            self.put_on_screen(self.listed(), false, cx);
        }
        let listed = self.listed_in_group();
        if let Some(open) = &mut self.open_group {
            open.older.listed.extend(listed);
        }
        if selecting {
            self.keep_selecting_all(cx);
        }
        if let Some(wait) = pause {
            self.pause_older(wait, cx);
        }
    }

    /// This account's next page waits for the list to be scrolled.
    fn rest_older(&mut self, account: &str, offline: bool) {
        let Some(open) = &mut self.open_group else {
            return;
        };
        open.older.offline |= offline;
        if let Some(page) = open.older.pages.get_mut(account) {
            page.rests = true;
        }
    }

    /// Asks for nothing more of the open group until `wait` is over.
    fn pause_older(&mut self, wait: Duration, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open_group else {
            return;
        };
        open.older.loading = true;
        let number = open.older.number;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                let open = this.open_group.as_mut().map(|open| &mut open.older);
                if let Some(older) = open.filter(|older| older.number == number) {
                    older.loading = false;
                    cx.notify(); // drawing it asks again
                }
            })
            .ok();
        })
        .detach();
    }

    /// The mail found for the groups, as the list has it now: without what was cleared from
    /// it.
    pub(super) fn found_mail_now(&self) -> Vec<Mail> {
        if self.found_mail.is_empty() {
            return Vec::new();
        }
        let mut shown = HashMap::new();
        for (i, mail) in self.mails.iter().enumerate() {
            for key in mail.all_copy_keys(&self.account_id) {
                shown.insert(key, i);
            }
        }
        let now = |mail: &Mail| {
            let key = self.thread_key(mail);
            let Some(&i) = shown.get(&key) else {
                return Some(mail.clone());
            };
            let copies = (!self.done[i]).then(|| self.mails[i].raw_copies());
            let mut copy = copies?.into_iter().find(|m| self.thread_key(m) == key)?;
            copy.beyond = true;
            Some(copy)
        };
        self.found_mail.iter().filter_map(now).collect()
    }

    /// After a listing: what was found and is no longer there, or is listed by itself now,
    /// is not looked after any more.
    pub(super) fn keep_found_mail(&mut self) {
        if self.found_mail.is_empty() {
            return;
        }
        let beyond: HashSet<ThreadKey> = self
            .mails
            .iter()
            .filter(|mail| mail.beyond)
            .flat_map(|mail| mail.all_copy_keys(&self.account_id))
            .collect();
        let mut found = std::mem::take(&mut self.found_mail);
        found.retain(|mail| beyond.contains(&self.thread_key(mail)));
        self.found_mail = found;
    }

    /// The mailbox was checked: what was found stays only in the group that is open.
    /// So do the `asked` ones, which a group's question counts.
    pub(super) fn forget_found_mail(&mut self, asked: &HashSet<ThreadKey>) {
        let open = self.open_entry().map(str::to_string);
        let mut found = std::mem::take(&mut self.found_mail);
        found.retain(|mail| {
            if asked.contains(&self.thread_key(mail)) {
                return true;
            }
            let own = self.own_addresses(self.account_of(mail));
            open.is_some() && grouping::entry_of(&mail.row, &own) == open
        });
        self.found_mail = found;
        if self
            .whole_groups
            .iter()
            .any(|entry| Some(entry) != open.as_ref())
        {
            self.whole_groups
                .retain(|entry| Some(entry) == open.as_ref());
            self.forget_made_groups();
        }
    }
}

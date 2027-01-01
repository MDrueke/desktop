//! The mail window without a mouse: which pane has the keys, the sidebar's rows in the
//! order the arrows walk them, picking threads with Shift, and the shortcuts sheet.

use std::borrow::Cow;

use crate::mail::View;

/// Where Up, Down, Enter and Escape go.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pane {
    List,
    Sidebar,
}

/// A sidebar row the keyboard can stop on.
#[derive(Clone, PartialEq, Debug)]
pub enum Row {
    Search,
    AllInboxes,
    /// An account's own row (several accounts), by its id.
    Account(String),
    Mailbox(View),
    /// The Subscriptions page, among the mailboxes (`Listed::Subscriptions`).
    Subscriptions,
    /// A smart mailbox, by its id.
    Smart(String),
    /// The Reply later pile, first among the mailboxes while anything is on it.
    ReplyLater,
    /// The Space switcher, between the rows and Settings: ← and → move along its Spaces.
    Spaces,
    Settings,
    /// A section's title ("accounts", "split", "mailbox", "smart", "labels", "tags", "shared",
    /// or an account's `account_section`): Return folds its rows away, or back.
    Section(&'static str),
}

/// What a section lists, in the order dragged (`Sidebar::listed`): its mailboxes or labels,
/// and among the mailboxes the Subscriptions page, which is no mailbox of the engine's.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Listed {
    Mailbox(View),
    Subscriptions,
}

impl From<View> for Listed {
    fn from(view: View) -> Self {
        Listed::Mailbox(view)
    }
}

impl Listed {
    pub fn view(self) -> Option<View> {
        match self {
            Listed::Mailbox(view) => Some(view),
            Listed::Subscriptions => None,
        }
    }

    pub fn row(self) -> Row {
        match self {
            Listed::Mailbox(view) => Row::Mailbox(view),
            Listed::Subscriptions => Row::Subscriptions,
        }
    }

    /// Its name in the settings (`view_name`).
    pub fn name(self) -> Option<&'static str> {
        match self {
            Listed::Mailbox(view) => view_name(view.base()),
            Listed::Subscriptions => Some(SUBSCRIPTIONS),
        }
    }
}

/// The section that lists the labels of the account `id` under All inboxes, by its key: the
/// one its labels' order and folds are kept under when it is shown on its own too. Sections
/// go by `'static` keys: each account's is made once, and kept.
pub fn account_section(id: &str) -> &'static str {
    static MADE: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(known) = (made.iter()).find(|key| key.strip_prefix(ACCOUNT_LABELS) == Some(id)) {
        return known;
    }
    let key: &'static str = format!("{ACCOUNT_LABELS}{id}").leak();
    made.push(key);
    key
}

const ACCOUNT_LABELS: &str = "labels:";

/// The account id an account's labels section is for under All inboxes, if `section` is one.
pub fn section_account(section: &str) -> Option<&str> {
    section.strip_prefix(ACCOUNT_LABELS)
}

/// Whether `section` lists labels: the account shown's, or one's under All inboxes.
pub fn lists_labels(section: &str) -> bool {
    section == "labels" || section.starts_with(ACCOUNT_LABELS)
}

/// An account's labels under All inboxes: a section of their own, its folders and then its
/// tags.
#[derive(Clone, Debug, PartialEq)]
pub struct AccountLabels {
    /// `account_section`.
    pub section: &'static str,
    /// The account is on Proton Mail Bridge (`on_bridge`).
    pub proton: bool,
}

/// What the sidebar draws, as `Nimbra::sidebar` draws it.
pub struct Sidebar<'a> {
    /// The accounts' ids, in the sidebar's order.
    pub accounts: Vec<String>,
    /// The account shown.
    pub shown: &'a str,
    pub mailbox: View,
    pub demo: bool,
    /// Under All inboxes (several accounts): the mailboxes are every account's
    /// (`View::every`), and the labels are every account's, each account's in a section of
    /// its own (`by_account`).
    pub every: bool,
    /// The account has its own servers (IMAP): folders, and none of Gmail's categories or
    /// Important. Under All inboxes: every account has.
    pub folders: bool,
    /// The inbox and its categories, when the account has them (`Nimbra::shown_split`):
    /// Gmail's, or sorted on this device. Under All inboxes, at least its inbox.
    pub split: Vec<View>,
    pub labels: usize,
    /// The labels' ids, by index (`View::Label(i)` is `label_ids[i]`), for their order.
    pub label_ids: Vec<String>,
    /// The labels' names, by index, whole ("Finance/Taxes"), for their tree
    /// (`label_tree`).
    pub label_names: Vec<String>,
    /// Which labels are tags beside the folders (`mail::Label::is_tag`), by index: IMAP
    /// keywords, listed in a Tags section of their own after the folders, or under All
    /// inboxes after them in their account's.
    pub label_tags: Vec<bool>,
    /// Under All inboxes, each account's section, in the accounts' order, and which of them
    /// each label is in, by index. Empty elsewhere.
    pub by_account: Vec<AccountLabels>,
    pub label_sections: Vec<&'static str>,
    /// The folded sections ("accounts", "split", "mailbox", "labels"), and the labels whose
    /// labels under them are folded away (`TreeLabel::fold_key`).
    pub collapsed: &'a [String],
    /// The order dragged into each section, by section key ("split", "mailbox", and
    /// "labels:<account>"): mailbox names (`view_name`) or label ids.
    pub order: &'a std::collections::HashMap<String, Vec<String>>,
    /// Mailboxes hidden from the sidebar, by name.
    pub hidden: &'a [String],
    /// Sections showing their hidden mailboxes for now ("split", "mailbox").
    pub revealing: &'a [&'static str],
    /// Something is scheduled to send (for the account shown, or under All inboxes for
    /// any): Scheduled is listed, under Snoozed.
    pub scheduled: bool,
    /// Mail waits in the Screener (as `scheduled`): it is listed, under the inbox.
    pub screener: bool,
    /// There is an account whose newsletters the Subscriptions page can list.
    pub subscriptions: bool,
    /// That page is open, over `mailbox`: its row is the one lit.
    pub subscriptions_open: bool,
    /// The account shown is on Proton Mail Bridge (`on_bridge`).
    pub proton: bool,
    /// The shared mailbox each label is a folder of, by index (`mail::Label::shared`):
    /// those are listed under Shared (`shared_groups`), never among the labels. Empty
    /// under All inboxes, whose labels are every account's own.
    pub label_shared: Vec<Option<Shared>>,
    /// One Space or more: their switcher is a stop of its own, before Settings.
    pub spaces: bool,
    /// The account shown keeps tags (IMAP keywords): its Tags section shows with none yet,
    /// to make the first. Never under All inboxes.
    pub keeps_tags: bool,
    /// The labels chosen in Settings for Done to file into (`Mailboxes::archive`), by index:
    /// their mail is in Done, so they are not listed among the labels unless open.
    pub archive_labels: Vec<usize>,
    /// The smart mailboxes, by id, and the one open.
    pub smart: Vec<String>,
    pub smart_open: Option<String>,
    /// Something is on the Reply later pile, or it is open.
    pub later: bool,
    pub later_open: bool,
}

/// A label as the sidebar's tree has it (`Sidebar::label_tree`): nested labels ("Finance",
/// "Finance/Taxes") sit under the label they are in, as Gmail shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeLabel {
    pub view: View,
    /// How far in: 0 at the top.
    pub depth: usize,
    /// What its row says: its own part of the name under a label listed above it, else the
    /// whole name.
    pub name: String,
    /// The label at the top of its branch: its colour is that one's.
    pub top: View,
    /// Labels are under it.
    pub parent: bool,
    /// Those labels are folded away.
    pub folded: bool,
    /// Its key among the folded (`Sidebar::collapsed`): each account's own, by its whole
    /// name, or under All inboxes every account's.
    pub fold_key: String,
    /// The fold keys of the labels it is under, the top one first: for a label inside the
    /// inbox (`inbox`), the inbox's first (`Sidebar::inbox_fold_key`).
    pub above: Vec<String>,
    /// Kept inside the inbox on its server ("INBOX/Work"): it sits under the Inbox row
    /// (`Sidebar::inbox_holds`), named without the inbox's part, one level in.
    pub inbox: bool,
    /// One of Proton Mail Bridge's labels ("Labels/Todo", `Sidebar::proton`) or a tag kept
    /// as an IMAP keyword (`Sidebar::label_tags`): it is in a section of its own (Labels or
    /// Tags), after the folders.
    pub tag: bool,
    /// What a shared mailbox's folder is for in it (`Sidebar::shared_groups`): drawn as the
    /// account's own mailbox of that kind (`role_view`), before the mailbox's other folders.
    pub role: Option<Role>,
}

/// A shared mailbox as the sidebar's Shared section has it (`Sidebar::shared_groups`).
#[derive(Clone, Debug, PartialEq)]
pub struct SharedGroup {
    /// Its id (`mail::Shared::group`).
    pub group: String,
    /// Its name, as its row says.
    pub name: String,
    /// Its key among the folded (`Sidebar::collapsed`): its folders fold away under its row.
    pub fold_key: String,
    pub folded: bool,
    /// The open mailbox is one of its folders: its row stays, in a folded section too.
    pub kept: bool,
    /// Its folders, those with a role first (`ROLES`), then the rest as a tree.
    pub rows: Vec<LabelRow>,
}

/// A label of the tree and whether it shows (`Sidebar::label_rows`).
#[derive(Clone, Debug, PartialEq)]
pub struct LabelRow {
    pub label: TreeLabel,
    /// The open label, or one it is under: it always shows, even in a folded section.
    pub kept: bool,
    /// The folded labels it is under that hide it (`fold_key`s); none when it shows.
    pub hidden_by: Vec<String>,
}

/// A label's name inside the inbox, without the inbox's part: "Work/Taxes" for
/// "INBOX/Work/Taxes" (INBOX in any case, as IMAP has it).
pub fn inside_inbox(name: &str) -> Option<&str> {
    let (head, rest) = name.split_once('/')?;
    (head.eq_ignore_ascii_case("INBOX") && !rest.is_empty()).then_some(rest)
}

/// How the labels spell the inbox they are kept inside ("INBOX"), when some are: servers
/// that keep the user's folders in the inbox (Dovecot's and Courier's "INBOX/Work") list
/// them so. None when a label is named INBOX itself: those are inside that label, as any
/// label's are.
pub fn inbox_holder<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let mut holder = None;
    for name in names {
        if name.eq_ignore_ascii_case("INBOX") {
            return None;
        }
        if holder.is_none() && inside_inbox(name).is_some() {
            holder = name.split_once('/').map(|(head, _)| head);
        }
    }
    holder
}

pub use crate::mail::{Proton, Role, Shared};

/// The order a shared mailbox's folders with a role are listed in, as the account's own
/// mailboxes are.
pub const ROLES: [Role; 6] = [
    Role::Inbox,
    Role::Drafts,
    Role::Sent,
    Role::Archive,
    Role::Spam,
    Role::Trash,
];

/// The account's own mailbox a shared mailbox's folder with `role` is drawn as: its icon,
/// and its name. An archive has none of its own: it is All Mail's, named Archive.
pub fn role_view(role: Role) -> View {
    match role {
        Role::Inbox => View::Inbox,
        Role::Drafts => View::Drafts,
        Role::Sent => View::Sent,
        Role::Archive => View::AllMail,
        Role::Spam => View::Spam,
        Role::Trash => View::Trash,
    }
}

/// Whether an account whose labels are `labels` is on Proton Mail Bridge: the engine says
/// which of Bridge's Folders and Labels each label is in (`mail::Label::proton`).
pub fn on_bridge(labels: &[crate::mail::Label]) -> bool {
    labels.iter().any(|label| label.proton.is_some())
}

/// Whether `label` sits beside the message's folder instead of holding it: one of Proton
/// Mail Bridge's labels, or a tag kept as an IMAP keyword (`mail::Label::is_tag`). Adding
/// one never moves the mail.
pub fn is_tag(label: &crate::mail::Label) -> bool {
    label.is_tag() || label.proton == Some(Proton::Labels)
}

/// What an account's labels are kept inside, which their names are shown without
/// (`shown_label`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Holders<'a> {
    /// The inbox, as the labels spell it (`inbox_holder`).
    pub inbox: Option<&'a str>,
    /// Proton Mail Bridge's Folders and Labels (`on_bridge`).
    pub proton: bool,
}

impl<'a> Holders<'a> {
    /// Those of an account whose labels are `labels` (its own: a shared mailbox's are
    /// named inside that mailbox, its top folder "INBOX").
    pub fn of(labels: &'a [crate::mail::Label]) -> Holders<'a> {
        let own = labels.iter().filter(|l| l.shared.is_none() && !l.is_tag());
        Holders {
            inbox: inbox_holder(own.map(|l| l.name.as_str())),
            proton: on_bridge(labels),
        }
    }
}

/// A label's name as shown, `holders` those of the account's labels: one inside the inbox
/// without the inbox's part ("Work" for "INBOX/Work"), as the sidebar has it under the
/// Inbox row; one of Proton Mail Bridge's without Bridge's ("Work" for "Folders/Work"), as
/// the sidebar has it under Folders or Labels. The name the server knows it by stays the
/// whole one.
pub fn shown_label<'a>(name: &'a str, holders: Holders) -> Cow<'a, str> {
    if let Some(rest) = holders.inbox.and(inside_inbox(name)) {
        return label_said(rest);
    }
    label_said(match Proton::part(name) {
        Some((_, rest)) if holders.proton => rest,
        _ => name,
    })
}

/// A label's name in words: the one Nimbra keeps the blocked senders' mail under in the
/// language shown, any other as its owner wrote it. Only for what is drawn or spoken: the
/// server, and everything that compares names, knows it as `blocking::LABEL`.
pub fn label_said(name: &str) -> Cow<'_, str> {
    if name == crate::blocking::LABEL {
        t!("app-view-blocked").to_string().into()
    } else {
        name.into()
    }
}

/// A mailbox's name in the settings (its place in the sidebar, or that it is hidden).
/// Labels go by their ids instead.
pub fn view_name(view: View) -> Option<&'static str> {
    Some(match view {
        View::Inbox => "inbox",
        View::Primary => "primary",
        View::Updates => "updates",
        View::Promotions => "promotions",
        View::Social => "social",
        View::Other => "other",
        View::Priority => "priority",
        View::Starred => "starred",
        View::Important => "important",
        View::Snoozed => "snoozed",
        View::Reminders => "reminders",
        View::Scheduled => "scheduled",
        View::Screener => "screener",
        View::Files => "files",
        View::Drafts => "drafts",
        View::Sent => "sent",
        View::Done => "done",
        View::AllMail => "all-mail",
        View::Spam => "spam",
        View::Trash => "trash",
        View::Every(_) | View::Search | View::Label(_) => return None,
    })
}

/// What the Subscriptions page's row is called among the mailboxes' names (`view_name`).
pub const SUBSCRIPTIONS: &str = "subscriptions";

/// Where Files comes among a section's mailboxes: under Done, else last.
fn files_place(views: &[View]) -> usize {
    views
        .iter()
        .position(|view| view.base() == View::Done)
        .map_or(views.len(), |at| at + 1)
}

/// `defaults` in the order dragged (`order`, by name); any not named keep their default
/// order after those that are.
pub fn arrange<T: Copy + Eq + std::hash::Hash>(
    defaults: &[T],
    order: &[String],
    name: impl Fn(T) -> Option<String>,
) -> Vec<T> {
    // Each name once, to the first of the defaults it names: an order is as long as the
    // section, hundreds of labels, and the sidebar is arranged at every draw.
    let mut named: std::collections::HashMap<String, T> =
        std::collections::HashMap::with_capacity(defaults.len());
    for view in defaults {
        if let Some(name) = name(*view) {
            named.entry(name).or_insert(*view);
        }
    }
    let mut placed: Vec<T> = order
        .iter()
        .filter_map(|wanted| named.get(wanted.as_str()).copied())
        .collect();
    placed.dedup();
    let mut seen: std::collections::HashSet<T> = placed.iter().copied().collect();
    for view in defaults {
        if seen.insert(*view) {
            placed.push(*view);
        }
    }
    placed
}

impl Sidebar<'_> {
    pub fn several(&self) -> bool {
        !self.demo && self.accounts.len() >= 2
    }

    /// Whether the section has a title drawn over its rows, which folds them (and which the
    /// keys stop on, `rows`). The inbox categories' has none while the account has none, or
    /// under All inboxes, while no account has.
    pub fn titled(&self, section: &str) -> bool {
        match section {
            "accounts" => self.several(),
            "split" => self.demo || !self.defaults("split").is_empty(),
            "mailbox" => true,
            // Under All inboxes, each account's labels are a section of their own.
            "labels" => !self.every,
            "smart" => !self.smart.is_empty(),
            "tags" => {
                self.proton() || (!self.every && !self.demo && (self.has_tags() || self.keeps_tags))
            }
            "shared" => !self.demo && !self.shared_groups().is_empty(),
            _ => self.of_account(section).is_some(),
        }
    }

    /// The account's labels that `section` lists under All inboxes, when it is one's.
    fn of_account(&self, section: &str) -> Option<&AccountLabels> {
        self.by_account.iter().find(|a| a.section == section)
    }

    /// The sections that list labels, each account's under All inboxes.
    pub fn label_lists(&self) -> Vec<&'static str> {
        if self.every {
            self.by_account.iter().map(|a| a.section).collect()
        } else {
            vec!["labels"]
        }
    }

    /// The section that lists the label `view`: its account's under All inboxes.
    pub fn label_list_of(&self, view: View) -> &'static str {
        match view.base() {
            View::Label(index) if self.every => {
                self.label_sections.get(index).copied().unwrap_or("labels")
            }
            _ => "labels",
        }
    }

    /// The sections with a title, in the order they are drawn.
    pub fn titles(&self) -> Vec<&'static str> {
        ["accounts", "split", "mailbox", "smart"]
            .into_iter()
            .chain(self.label_lists())
            .chain(["tags", "shared"])
            .filter(|section| self.titled(section))
            .collect()
    }

    /// The section's mailboxes in their default order. Under All inboxes, every account's,
    /// without the inbox: All inboxes is every account's.
    fn defaults(&self, section: &str) -> Vec<View> {
        let views = self.own_defaults(section);
        if !self.every {
            return views;
        }
        views
            .into_iter()
            .filter(|view| *view != View::Inbox)
            .map(View::every)
            .collect()
    }

    fn own_defaults(&self, section: &str) -> Vec<View> {
        let mut views = self.listed_defaults(section);
        if section == "mailbox" && self.scheduled {
            let at = views
                .iter()
                .position(|view| *view == View::Snoozed)
                .map_or(views.len(), |at| at + 1);
            views.insert(at, View::Scheduled);
        }
        if section == "mailbox" && self.screener {
            let at = views
                .iter()
                .position(|view| *view == View::Inbox)
                .map_or(0, |at| at + 1);
            views.insert(at, View::Screener);
        }
        if section == "mailbox" {
            views.insert(files_place(&views), View::Files);
        }
        views
    }

    fn listed_defaults(&self, section: &str) -> Vec<View> {
        match section {
            "split" if self.demo => vec![View::Inbox],
            "split" => self.split.clone(),
            "mailbox" if self.demo => vec![
                View::Starred,
                View::Snoozed,
                View::Reminders,
                View::Drafts,
                View::Sent,
                View::Done,
            ],
            "mailbox" => nimbra_core::listing::mailboxes(self.folders, !self.split.is_empty()),
            // An IMAP account's folders are its labels. The sample's are drawn as they are.
            "labels" if self.demo => Vec::new(),
            _ if lists_labels(section) => (0..self.labels)
                .filter(|index| self.label_list_of(View::Label(*index)) == section)
                .filter(|index| !self.is_shared(*index))
                .filter(|index| {
                    !self.archive_labels.contains(index)
                        || self.mailbox.base() == View::Label(*index)
                })
                .map(View::Label)
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The key the section's order is kept under: labels are each account's own, the same
    /// under All inboxes.
    pub fn order_key(&self, section: &str) -> String {
        if section == "labels" {
            format!("{ACCOUNT_LABELS}{}", self.shown)
        } else {
            section.to_string()
        }
    }

    fn name(&self, view: View) -> Option<String> {
        match view.base() {
            View::Label(index) => self.label_ids.get(index).cloned(),
            view => view_name(view).map(str::to_string),
        }
    }

    /// The section's mailboxes as the sidebar shows them (`listed`).
    pub fn section(&self, section: &'static str) -> Vec<View> {
        (self.listed(section).into_iter())
            .filter_map(Listed::view)
            .collect()
    }

    /// What the section lists: in the order dragged, without what is hidden (unless the
    /// section is showing it). What is open is never hidden, nor the inbox with one account.
    pub fn listed(&self, section: &'static str) -> Vec<Listed> {
        let mut listed = self.arranged(section);
        listed.retain(|row| {
            self.revealing.contains(&section)
                || !self.is_hidden(*row)
                || match *row {
                    Listed::Mailbox(view) => view == self.mailbox,
                    Listed::Subscriptions => self.subscriptions_open,
                }
        });
        listed
    }

    /// All the section has, hidden or not, in its order (Settings lists it).
    pub fn arranged(&self, section: &'static str) -> Vec<Listed> {
        let order = self
            .order
            .get(&self.order_key(section))
            .map(Vec::as_slice)
            .unwrap_or_default();
        let dragged = |name: &str| order.iter().any(|n| n == name);
        let mut defaults: Vec<Listed> = (self.defaults(section).into_iter())
            .map(Listed::Mailbox)
            .collect();
        if section == "mailbox" && self.subscriptions {
            defaults.push(Listed::Subscriptions);
        }
        let mut arranged = arrange(&defaults, order, |row| match row {
            Listed::Mailbox(view) => self.name(view),
            Listed::Subscriptions => row.name().map(str::to_string),
        });
        if lists_labels(section) && !order.is_empty() {
            let views = arranged.iter().filter_map(|row| row.view()).collect();
            arranged = (self.place_new_labels(section, views, order).into_iter())
                .map(Listed::Mailbox)
                .collect();
        }
        let at = |rows: &[Listed], view: View| {
            rows.iter()
                .position(|row| row.view().is_some_and(|v| v.base() == view))
        };
        // Not in an order dragged while it was not listed: under Snoozed, where it comes.
        if !dragged("scheduled")
            && let Some(from) = at(&arranged, View::Scheduled)
        {
            let scheduled = arranged.remove(from);
            let under = at(&arranged, View::Snoozed).map_or(arranged.len().min(from), |at| at + 1);
            arranged.insert(under, scheduled);
        }
        // Nor is the Screener: under the inbox, or first.
        if !dragged("screener")
            && let Some(from) = at(&arranged, View::Screener)
        {
            let screener = arranged.remove(from);
            let under = at(&arranged, View::Inbox).map_or(0, |at| at + 1);
            arranged.insert(under, screener);
        }
        // The same for Files, under Done, else last.
        if !dragged("files")
            && let Some(from) = at(&arranged, View::Files)
        {
            let files = arranged.remove(from);
            let under = at(&arranged, View::Done).map_or(arranged.len(), |at| at + 1);
            arranged.insert(under, files);
        }
        // And for Subscriptions, over Files wherever that is.
        if !dragged(SUBSCRIPTIONS)
            && let Some(from) = arranged.iter().position(|r| *r == Listed::Subscriptions)
        {
            let page = arranged.remove(from);
            let over = at(&arranged, View::Files).unwrap_or(arranged.len());
            arranged.insert(over, page);
        }
        arranged
    }

    /// Labels made since the order was dragged (not named in `order`) go where they come by
    /// name among the labels beside them, instead of after all of them: just under the one
    /// before them by name, or above the first when none is. Those dragged stay where they
    /// were put.
    fn place_new_labels(
        &self,
        section: &'static str,
        arranged: Vec<View>,
        order: &[String],
    ) -> Vec<View> {
        let kept: std::collections::HashSet<&str> = order.iter().map(String::as_str).collect();
        let (mut placed, new): (Vec<View>, Vec<View>) = arranged
            .into_iter()
            .partition(|view| self.name(*view).is_some_and(|n| kept.contains(n.as_str())));
        if new.is_empty() {
            return placed;
        }
        // The labels beside each other: under the same listed label (as `tree` nests
        // them), and tags apart from folders.
        let listed: std::collections::HashMap<String, usize> = (0..self.label_names.len())
            .rev()
            .filter(|index| self.label_list_of(View::Label(*index)) == section)
            .map(|index| (self.label_names[index].clone(), index))
            .collect();
        let beside = |view: View| -> (Option<usize>, bool) {
            let name = self.label_name(view);
            let mut path = name.as_str();
            let mut parent = None;
            while let Some((head, _)) = path.rsplit_once('/') {
                if let Some(&index) = listed.get(head) {
                    parent = Some(index);
                    break;
                }
                path = head;
            }
            (parent, self.is_tag_label(view))
        };
        // By name, as the labels come (`defaults`).
        let rank: std::collections::HashMap<View, usize> = self
            .defaults(section)
            .into_iter()
            .enumerate()
            .map(|(at, view)| (view, at))
            .collect();
        let mut keys: std::collections::HashMap<View, (Option<usize>, bool)> =
            placed.iter().map(|view| (*view, beside(*view))).collect();
        for view in new {
            let key = beside(view);
            let own = rank.get(&view).copied().unwrap_or(usize::MAX);
            let mut before: Option<(usize, usize)> = None;
            let mut first: Option<usize> = None;
            for (at, other) in placed.iter().enumerate() {
                if keys.get(other) != Some(&key) {
                    continue;
                }
                first.get_or_insert(at);
                let theirs = rank.get(other).copied().unwrap_or(usize::MAX);
                if theirs < own && before.is_none_or(|(best, _)| theirs > best) {
                    before = Some((theirs, at));
                }
            }
            let at = match (before, first) {
                (Some((_, at)), _) => at + 1,
                (None, Some(at)) => at,
                (None, None) => placed.len(),
            };
            placed.insert(at, view);
            keys.insert(view, key);
        }
        placed
    }

    /// Whether the mailbox is hidden. The inbox is only while it can be (`inbox_hideable`).
    pub fn is_hidden(&self, row: impl Into<Listed>) -> bool {
        let row = row.into();
        self.can_hide(row) && (row.name()).is_some_and(|name| self.hidden.iter().any(|h| h == name))
    }

    /// Whether the inbox may leave the sidebar: with two accounts or more, each account's
    /// row opens its inbox. With one, the Inbox row is the only way there (besides G I),
    /// so it stays, whatever was saved.
    pub fn inbox_hideable(&self) -> bool {
        self.accounts.len() >= 2
    }

    /// Whether the user can hide this mailbox (or show it again) now.
    pub fn can_hide(&self, row: impl Into<Listed>) -> bool {
        let row = row.into();
        let inbox = row.view().is_some_and(|view| view.base() == View::Inbox);
        row.name().is_some() && (!inbox || self.inbox_hideable())
    }

    /// What the section hides, in its order.
    pub fn hidden_rows(&self, section: &'static str) -> Vec<Listed> {
        let mut rows = self.arranged(section);
        rows.retain(|row| self.is_hidden(*row));
        rows
    }

    /// The section's labels as a tree, in the order dragged: each label under the nearest
    /// label listed whose name its own starts with, then "/" ("Finance/Investing/Bonds"
    /// under "Finance/Investing", or under "Finance" when that one is not listed), and
    /// labels side by side in the order dragged. One whose parent is not listed stays at
    /// the top with its whole name. Labels kept inside the inbox ("INBOX/Work",
    /// `inbox_holder`) come first, under the inbox: one level in, named without its part.
    /// Proton Mail Bridge's (`proton`) are named without Bridge's part, its labels after its
    /// folders. Folded labels' labels are here too (`shown_labels` leaves them out). Under All
    /// inboxes, each account's tree in turn.
    pub fn label_tree(&self) -> Vec<TreeLabel> {
        let trees = self.label_lists().into_iter().map(|section| {
            let views = self.section(section);
            let names: Vec<String> = views.iter().map(|view| self.label_name(*view)).collect();
            self.tree(views, names, &self.order_key(section), true, Vec::new())
        });
        trees.flatten().collect()
    }

    /// A label's whole name.
    fn label_name(&self, view: View) -> String {
        match view.base() {
            View::Label(index) => self.label_names.get(index).cloned().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// `views`, named `names`, as a tree (`label_tree`): their fold keys under `key`, each
    /// under the folds `above` too. The account's own labels (`own`) may be inside the
    /// inbox or Proton Mail Bridge's; a shared mailbox's folders are neither.
    fn tree(
        &self,
        views: Vec<View>,
        names: Vec<String>,
        key: &str,
        own: bool,
        above: Vec<String>,
    ) -> Vec<TreeLabel> {
        let proton = own
            && match self.of_account(key) {
                Some(account) => account.proton,
                None => self.proton(),
            };
        // IMAP tags are flat, beside the folders: never inside one, nor one inside them.
        let imap_tag: Vec<bool> = views
            .iter()
            .map(|view| own && self.is_tag_label(*view))
            .collect();
        let folders = || names.iter().enumerate().filter(|(i, _)| !imap_tag[*i]);
        let holder = own && inbox_holder(folders().map(|(_, name)| name.as_str())).is_some();
        let at: std::collections::HashMap<&str, usize> = folders()
            .rev()
            .map(|(i, name)| (name.as_str(), i))
            .collect();
        // No label is named INBOX when labels are inside the inbox, so the nearest label
        // one is under is never the inbox itself.
        let parent: Vec<Option<usize>> = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                if imap_tag[i] {
                    return None;
                }
                let mut path = name.as_str();
                while let Some((head, _)) = path.rsplit_once('/') {
                    if let Some(&p) = at.get(head).filter(|p| **p != i) {
                        return Some(p);
                    }
                    path = head;
                }
                None
            })
            .collect();
        // Each label's own, in their order, rather than looked for among all of them.
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); views.len()];
        for (c, p) in parent.iter().enumerate() {
            if let Some(p) = p {
                children[*p].push(c);
            }
        }
        let inbox = |i: usize| holder && !imap_tag[i] && inside_inbox(&names[i]).is_some();
        let tag = |i: usize| {
            imap_tag[i] || (proton && matches!(Proton::part(&names[i]), Some((Proton::Labels, _))))
        };
        let mut tree = Vec::with_capacity(views.len());
        // Depth first: each label, then the labels under it; the inbox's first, Proton
        // Mail Bridge's labels and the IMAP tags last.
        let tops = (0..views.len()).filter(|i| parent[*i].is_none());
        let (in_inbox, rest): (Vec<usize>, Vec<usize>) = tops.partition(|i| inbox(*i));
        let (rest, tags): (Vec<usize>, Vec<usize>) = rest.into_iter().partition(|i| !tag(*i));
        let mut stack: Vec<(usize, usize, usize, Vec<String>)> = in_inbox
            .into_iter()
            .map(|i| (i, 1, i, vec![format!("inbox:{key}")]))
            .chain(
                rest.into_iter()
                    .chain(tags)
                    .map(|i| (i, 0, i, above.clone())),
            )
            .collect();
        stack.reverse();
        while let Some((i, depth, top, above)) = stack.pop() {
            let under = std::mem::take(&mut children[i]);
            let fold_key = format!("fold:{key}:{}", names[i]);
            let name = match parent[i] {
                Some(p) => names[i][names[p].len() + 1..].to_string(),
                None if inbox(i) => inside_inbox(&names[i]).unwrap_or_default().to_string(),
                None => match Proton::part(&names[i]) {
                    Some((_, rest)) if proton => rest.to_string(),
                    _ => names[i].clone(),
                },
            };
            tree.push(TreeLabel {
                view: views[i],
                depth,
                name,
                top: views[top],
                parent: !under.is_empty(),
                folded: !under.is_empty() && self.collapsed.contains(&fold_key),
                fold_key: fold_key.clone(),
                above: above.clone(),
                inbox: inbox(i),
                tag: tag(i),
                role: None,
            });
            let mut inside = above;
            inside.push(fold_key);
            stack.extend(
                under
                    .into_iter()
                    .rev()
                    .map(|c| (c, depth + 1, top, inside.clone())),
            );
        }
        tree
    }

    /// Whether the label `view` is a tag (`label_tags`).
    fn is_tag_label(&self, view: View) -> bool {
        match view.base() {
            View::Label(index) => self.label_tags.get(index).copied().unwrap_or(false),
            _ => false,
        }
    }

    /// The account's labels have tags beside its folders, in a section of their own: Proton
    /// Mail Bridge's labels (`proton`), or IMAP keywords (`label_tags`).
    /// Under All inboxes they are in their account's section, never one of their own.
    pub fn has_tags(&self) -> bool {
        self.proton() || (!self.demo && !self.every && self.label_tags.iter().any(|tag| *tag))
    }

    /// The key the inbox's labels in `section` fold away under (`Sidebar::collapsed`): each
    /// account's own.
    pub fn inbox_fold_key(&self, section: &str) -> String {
        format!("inbox:{}", self.order_key(section))
    }

    /// The account's labels are Proton Mail Bridge's (`on_bridge`): its folders are listed
    /// as folders and its labels in a Labels section of their own, each without Bridge's
    /// part of the name. The account shown's: under All inboxes, `by_account` says so of each.
    pub fn proton(&self) -> bool {
        self.proton && !self.every && !self.demo
    }

    /// Whether labels of `section` are kept inside the inbox (`inbox_holder`).
    pub fn inbox_has_labels(&self, section: &str) -> bool {
        let own = (0..self.label_names.len())
            .filter(|index| self.label_list_of(View::Label(*index)) == section)
            .filter(|index| !self.is_shared(*index) && !self.is_tag_label(View::Label(*index)));
        inbox_holder(own.map(|index| self.label_names[index].as_str())).is_some()
    }

    /// Whether the label at `index` is a shared mailbox's folder (`label_shared`).
    fn is_shared(&self, index: usize) -> bool {
        self.label_shared
            .get(index)
            .is_some_and(|shared| shared.is_some())
    }

    /// The shared mailboxes the account can open, by name, each with its folders: those
    /// with a role first, in the order of the account's own (`ROLES`), then the rest as a
    /// tree, by their names inside the mailbox (the engine's). A folder shows as a label's does
    /// (`label_rows`): under a folded mailbox it does not, unless it is open.
    pub fn shared_groups(&self) -> Vec<SharedGroup> {
        let mut groups: Vec<(&Shared, Vec<usize>)> = Vec::new();
        for (index, shared) in self.label_shared.iter().enumerate() {
            let Some(shared) = shared else {
                continue;
            };
            match groups.iter_mut().find(|(g, _)| g.group == shared.group) {
                Some((_, folders)) => folders.push(index),
                None => groups.push((shared, vec![index])),
            }
        }
        groups.sort_by_cached_key(|(shared, _)| (shared.name.to_lowercase(), shared.group.clone()));
        groups
            .into_iter()
            .map(|(shared, folders)| {
                let fold_key = format!("fold:shared:{}", shared.group);
                let role = |index: usize| self.label_shared[index].as_ref().and_then(|s| s.role);
                let name = |index: usize| self.label_names.get(index).cloned().unwrap_or_default();
                let (mut roles, rest): (Vec<usize>, Vec<usize>) = folders
                    .into_iter()
                    .partition(|index| role(*index).is_some());
                roles.sort_by_key(|index| ROLES.iter().position(|r| Some(*r) == role(*index)));
                let mut tree: Vec<TreeLabel> = roles
                    .into_iter()
                    .map(|index| TreeLabel {
                        view: View::Label(index),
                        depth: 0,
                        name: name(index),
                        top: View::Label(index),
                        parent: false,
                        folded: false,
                        fold_key: format!("{fold_key}:{}", name(index)),
                        above: vec![fold_key.clone()],
                        inbox: false,
                        tag: false,
                        role: role(index),
                    })
                    .collect();
                let names = rest.iter().map(|index| name(*index)).collect();
                let views = rest.into_iter().map(View::Label).collect();
                let key = format!("shared:{}", shared.group);
                tree.extend(self.tree(views, names, &key, false, vec![fold_key.clone()]));
                let rows = self.rows_of(tree);
                SharedGroup {
                    group: shared.group.clone(),
                    name: shared.name.clone(),
                    folded: self.collapsed.contains(&fold_key),
                    fold_key,
                    kept: rows.iter().any(|row| row.kept),
                    rows,
                }
            })
            .collect()
    }

    /// Whether the inbox's labels in `section` are folded away.
    pub fn inbox_folded(&self, section: &str) -> bool {
        self.collapsed.contains(&self.inbox_fold_key(section))
    }

    /// The section whose Inbox row the labels inside the inbox sit under, as a label's
    /// sit under it. None when there is no such row: under All inboxes (every account's
    /// inbox is All inboxes), or with the inbox hidden. They head the labels then, under
    /// a row of their own for the inbox that folds them.
    pub fn inbox_holds(&self) -> Option<&'static str> {
        if self.every || !self.inbox_has_labels("labels") {
            return None;
        }
        ["split", "mailbox"]
            .into_iter()
            .find(|section| self.section(section).contains(&View::Inbox))
    }

    /// The tree, each label with whether it shows: one under a folded label does not, but
    /// the open one and the labels it is under always do (in a folded section too).
    pub fn label_rows(&self) -> Vec<LabelRow> {
        self.rows_of(self.label_tree())
    }

    /// `tree` as `label_rows` has it.
    fn rows_of(&self, tree: Vec<TreeLabel>) -> Vec<LabelRow> {
        let open = tree.iter().find(|l| l.view == self.mailbox);
        let chain: Vec<String> = open
            .map(|l| {
                let mut keys = l.above.clone();
                keys.push(l.fold_key.clone());
                keys
            })
            .unwrap_or_default();
        tree.into_iter()
            .map(|label| {
                let kept = chain.contains(&label.fold_key);
                let hidden_by = if kept {
                    Vec::new()
                } else {
                    label
                        .above
                        .iter()
                        .filter(|key| self.collapsed.contains(key))
                        .cloned()
                        .collect()
                };
                LabelRow {
                    label,
                    kept,
                    hidden_by,
                }
            })
            .collect()
    }

    /// The tree's labels on screen (`label_rows`), but in a folded section.
    #[cfg(test)]
    pub fn shown_labels(&self) -> Vec<TreeLabel> {
        self.label_rows()
            .into_iter()
            .filter(|row| row.hidden_by.is_empty())
            .map(|row| row.label)
            .collect()
    }

    /// Top to bottom. A folded section still has the open mailbox, as on screen; the demo's
    /// sample rows, which do nothing, are left out. Labels folded under another are not
    /// there (`shown_labels`); those inside the inbox follow the Inbox row
    /// (`inbox_holds`), or head the labels.
    pub fn rows(&self) -> Vec<Row> {
        let open = |key: &str| !self.collapsed.iter().any(|k| k == key);
        let mut rows = vec![Row::Search];
        if self.several() {
            rows.push(Row::AllInboxes);
            if self.titled("accounts") {
                rows.push(Row::Section("accounts"));
            }
            for id in &self.accounts {
                if open("accounts") || (id == self.shown && !self.mailbox.is_every()) {
                    rows.push(Row::Account(id.clone()));
                }
            }
        }
        // The tree's labels, those folded away left out; in a folded section, the open one
        // and those it is under.
        let shown: Vec<LabelRow> = self
            .label_rows()
            .into_iter()
            .filter(|row| row.hidden_by.is_empty())
            .collect();
        let holds = self.inbox_holds();
        // Under the Inbox row, those inside the inbox; under Labels, the rest (and with no
        // such row, those too); Proton Mail Bridge's labels in a section of their own.
        // Under All inboxes, an account's section has them all.
        let labels = |section: &str, inbox: bool, tag: bool| -> Vec<(View, bool)> {
            shown
                .iter()
                .filter(|row| self.label_list_of(row.label.view) == section)
                .filter(|row| holds.is_none() || row.label.inbox == inbox)
                .filter(|row| self.every || row.label.tag == tag)
                .map(|row| (row.label.view, row.kept))
                .collect()
        };
        let inbox_kept = holds.is_some() && self.inbox_kept();
        let sections = ["split", "mailbox", "smart"].into_iter();
        for key in sections.chain(self.label_lists()).chain(["tags"]) {
            if self.titled(key) {
                rows.push(Row::Section(key));
            }
            let of = |(view, kept)| (Row::Mailbox(view), kept);
            let listed: Vec<(Row, bool)> = if key == "smart" {
                (self.smart.iter())
                    .map(|id| (Row::Smart(id.clone()), self.smart_open.as_ref() == Some(id)))
                    .collect()
            } else if lists_labels(key) {
                labels(key, false, false).into_iter().map(of).collect()
            } else if key == "tags" && self.every {
                Vec::new()
            } else if key == "tags" {
                labels("labels", false, true).into_iter().map(of).collect()
            } else {
                let mut listed = Vec::new();
                if key == "mailbox" && self.later {
                    listed.push((Row::ReplyLater, self.later_open));
                }
                for row in self.listed(key) {
                    let Listed::Mailbox(view) = row else {
                        listed.push((row.row(), self.subscriptions_open));
                        continue;
                    };
                    let kept = view == self.mailbox || (view == View::Inbox && inbox_kept);
                    listed.push(of((view, kept)));
                    if view == View::Inbox && holds == Some(key) {
                        listed.extend(labels("labels", true, false).into_iter().map(of));
                    }
                }
                listed
            };
            rows.extend(
                (listed.into_iter())
                    .filter(|(_, kept)| open(key) || *kept)
                    .map(|(row, _)| row),
            );
        }
        // The shared mailboxes' folders, those folded away left out, as labels'.
        if self.titled("shared") {
            rows.push(Row::Section("shared"));
        }
        for group in self.shared_groups() {
            for row in group.rows {
                if row.hidden_by.is_empty() && (open("shared") || row.kept) {
                    rows.push(Row::Mailbox(row.label.view));
                }
            }
        }
        if self.spaces {
            rows.push(Row::Spaces);
        }
        rows.push(Row::Settings);
        rows
    }

    /// `rows` with nothing folded away or hidden: everywhere the sidebar can go.
    pub fn every_row(self) -> Vec<Row> {
        Sidebar {
            collapsed: &[],
            hidden: &[],
            ..self
        }
        .rows()
    }

    /// The open label is inside the inbox: the Inbox row it is under stays with it, in a
    /// folded section too, as a label's parents do.
    pub fn inbox_kept(&self) -> bool {
        self.label_tree()
            .iter()
            .any(|label| label.inbox && label.view == self.mailbox)
    }

    /// The row of what is open, where the cursor starts.
    pub fn here(&self) -> Row {
        match self.mailbox {
            _ if self.subscriptions_open => Row::Subscriptions,
            _ if self.later_open => Row::ReplyLater,
            view if view.base() == View::Search => match &self.smart_open {
                Some(id) => Row::Smart(id.clone()),
                None => Row::Search,
            },
            View::ALL_INBOXES if !self.several() => Row::Mailbox(View::Inbox),
            View::ALL_INBOXES => Row::AllInboxes,
            view => Row::Mailbox(view),
        }
    }

    /// Where ⌘1 to ⌘9 go: All inboxes and then each account, or with one account its Inbox.
    pub fn numbered(&self) -> Vec<Row> {
        if self.several() {
            std::iter::once(Row::AllInboxes)
                .chain(self.accounts.iter().cloned().map(Row::Account))
                .collect()
        } else {
            vec![Row::Mailbox(View::Inbox)]
        }
    }
}

/// Moves `at` by `delta` within `len` rows, stopping at either end.
pub fn step(at: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (at.min(len - 1) as isize + delta).clamp(0, len as isize - 1) as usize
}

/// Shift with an arrow: the picked rows run from the open one to `end`, which moves by
/// `delta`. Positions are in the list as shown. Returns the new end and what is picked.
pub fn extend(open: usize, end: usize, delta: isize, len: usize) -> (usize, Vec<usize>) {
    let end = step(end, delta, len);
    let open = open.min(len.saturating_sub(1));
    (end, (open.min(end)..=open.max(end)).collect())
}

/// A piece of a shortcut on the sheet: a key cap, a word between caps ("/", "then"), or
/// the keys of an action that can be changed (`shortcuts::TABLE`), as they are now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cap {
    Key(&'static str),
    Word(&'static str),
    /// A word between caps that is translated: its message's key.
    Text(&'static str),
    /// The action's keys, by its id.
    Action(&'static str),
    /// The Go to shortcuts (G, then a letter), together.
    GoTo,
}

const fn k(key: &'static str) -> Cap {
    Cap::Key(key)
}

const fn w(word: &'static str) -> Cap {
    Cap::Word(word)
}

const fn a(id: &'static str) -> Cap {
    Cap::Action(id)
}

/// One row of the shortcuts sheet: the keys, and what they do.
pub type Shortcut = (&'static [Cap], &'static str);

/// What the sheet draws of a row's caps.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Key(String),
    Word(String),
}

/// The Go to actions, in the sheet's order.
const GO_TO: [&str; 7] = [
    "go-inbox",
    "go-starred",
    "go-snoozed",
    "go-scheduled",
    "go-sent",
    "go-drafts",
    "go-all-mail",
];

/// A row's caps as drawn, with the keys in effect now.
pub fn pieces(caps: &[Cap]) -> Vec<Piece> {
    pieces_with(caps, crate::shortcuts::keys)
}

/// A row's caps as drawn, with `keys` giving each action's keys.
pub fn pieces_with(caps: &[Cap], keys: impl Fn(&str) -> Vec<String>) -> Vec<Piece> {
    use crate::shortcuts::{compact, glyph};
    let mut out = Vec::new();
    for cap in caps {
        match cap {
            Cap::Key(key) => out.push(Piece::Key(key.to_string())),
            Cap::Word(word) => out.push(Piece::Word(word.to_string())),
            Cap::Text(key) => out.push(Piece::Word(crate::i18n::lookup(key, None).to_string())),
            Cap::Action(id) => {
                let shown = compact(&keys(id));
                if shown.is_empty() {
                    out.push(Piece::Word(t!("keyboard-no-key").to_string()));
                }
                out.extend(shown.into_iter().map(Piece::Key));
            }
            Cap::GoTo => {
                let firsts: Vec<String> = GO_TO
                    .iter()
                    .filter_map(|id| keys(id).into_iter().next())
                    .collect();
                let steps: Vec<Vec<&str>> = firsts
                    .iter()
                    .map(|key| key.split_whitespace().collect())
                    .collect();
                // G, then I S B L T D A: every one is G and a letter.
                let shared = steps
                    .first()
                    .filter(|first| first.len() == 2)
                    .map(|first| first[0])
                    .filter(|lead| steps.iter().all(|s| s.len() == 2 && s[0] == *lead));
                match shared {
                    Some(lead) if firsts.len() == GO_TO.len() => {
                        out.push(Piece::Key(glyph(lead)));
                        out.push(Piece::Word(t!("keyboard-then").to_string()));
                        out.extend(steps.iter().map(|s| Piece::Key(glyph(s[1]))));
                    }
                    _ if firsts.is_empty() => {
                        out.push(Piece::Word(t!("keyboard-no-key").to_string()))
                    }
                    _ => out.extend(firsts.iter().map(|key| Piece::Key(glyph(key)))),
                }
            }
        }
    }
    out
}

/// Triage's last row: the thread's menu, which is the mouse's, not a key.
const RIGHT_CLICK: Cap = Cap::Text("keyboard-right-click");

/// The shortcuts sheet (?), one tab each. Tab names and what the rows do are message keys,
/// drawn with `i18n::lookup`.
pub const SHORTCUT_TABS: &[(&str, &[Shortcut])] = &[
    (
        "keyboard-tab-move",
        &[
            (&[a("next"), w("/"), a("prev")], "keyboard-next-thread"),
            (&[a("focus-sidebar")], "keyboard-sidebar"),
            (&[a("first"), w("/"), a("last")], "keyboard-first-thread"),
            (&[a("pick-thread")], "keyboard-pick-thread"),
            (
                &[a("pick-up"), w("/"), a("pick-down")],
                "keyboard-pick-more",
            ),
            (&[a("open-in-window")], "keyboard-open-window"),
            (&[a("page-down"), w("/"), a("page-up")], "keyboard-page"),
            (&[Cap::GoTo], "keyboard-go-to"),
            (&[k("⌘1"), w("…"), k("⌘9")], "keyboard-switch-account"),
            (&[a("back"), w("/"), a("forward")], "keyboard-back-forward"),
        ],
    ),
    (
        "keyboard-tab-triage",
        &[
            (&[a("mark-done")], "keyboard-mark-done"),
            (&[a("snooze")], "keyboard-snooze"),
            (&[a("move-to"), w("/"), a("label")], "keyboard-move-to"),
            (
                &[a("toggle-star"), w("/"), a("mark-unread")],
                "keyboard-star",
            ),
            (
                &[a("trash"), w("/"), a("report-spam")],
                "keyboard-trash-spam",
            ),
            (&[a("undo")], "keyboard-undo"),
            (&[a("select-all")], "keyboard-select-all"),
            (
                &[a("focus-search"), w("/"), a("command-palette")],
                "keyboard-search",
            ),
            (&[a("toggle-original")], "keyboard-original"),
            (
                &[a("context-menu"), w("/"), RIGHT_CLICK],
                "keyboard-more-actions",
            ),
        ],
    ),
    (
        "keyboard-tab-write",
        &[
            (&[a("compose")], "keyboard-new-message"),
            (&[a("reply"), w("/"), a("reply-all")], "keyboard-reply"),
            (&[a("forward-message")], "keyboard-forward"),
            // Here, as the Compose tab has its ten rows.
            (&[a("toggle-cc-bcc")], "shortcuts-action-toggle-cc-bcc"),
            (&[a("undo")], "keyboard-undo-send"),
            (&[a("send-scheduled-now")], "keyboard-send-scheduled"),
            (&[a("unread-only")], "keyboard-unread-only"),
            (
                &[a("sidebar-move-up"), w("/"), a("sidebar-move-down")],
                "keyboard-sidebar-order",
            ),
            (
                &[a("sidebar-nest"), w("/"), a("sidebar-unnest")],
                "keyboard-sidebar-nest",
            ),
            // In the open conversation (`reader_keys`); the Move tab has its ten rows.
            (&[k("⇥"), w("/"), k("⇧⇥")], "keyboard-reader-tab"),
        ],
    ),
    (
        "keyboard-tab-compose",
        &[
            (&[a("send")], "keyboard-send"),
            (&[a("send-later")], "keyboard-send-later"),
            (&[a("save-draft")], "keyboard-save-draft"),
            (&[a("attach-files")], "keyboard-attach"),
            (&[a("discard-draft")], "keyboard-discard"),
            (&[k("⇥"), w("/"), k("⇧⇥")], "keyboard-next-field"),
            (&[a("full-compose")], "keyboard-full-compose"),
            (&[a("bold"), a("italic"), a("underline")], "keyboard-format"),
            (&[a("link")], "keyboard-link"),
            (&[a("paste-plain")], "keyboard-paste-plain"),
        ],
    ),
    (
        "keyboard-tab-window",
        &[
            (&[a("toggle-sidebar")], "keyboard-toggle-sidebar"),
            (&[a("toggle-list")], "keyboard-toggle-list"),
            (&[a("reload")], "keyboard-reload"),
            (&[a("toggle-theme")], "keyboard-theme"),
            (&[a("print"), w("/"), a("print-message")], "keyboard-print"),
            (
                &[k("⌘+"), w("/"), k("⌘−"), w("/"), k("⌘0")],
                "keyboard-zoom",
            ),
            (&[a("full-view"), w("/"), k("esc")], "keyboard-full-view"),
            (
                &[a("settings"), w("/"), a("shortcuts")],
                "keyboard-settings",
            ),
            (&[a("close-window"), w("/"), k("⌘Q")], "keyboard-close"),
            (&[a("minimise"), w("/"), a("hide-app")], "keyboard-minimise"),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: usize) -> Vec<String> {
        (0..n)
            .map(|i| {
                if i == 0 {
                    String::new()
                } else {
                    format!("a{i}")
                }
            })
            .collect()
    }

    fn sidebar<'a>(accounts: &[String], collapsed: &'a [String], mailbox: View) -> Sidebar<'a> {
        Sidebar {
            accounts: accounts.to_vec(),
            shown: "",
            mailbox,
            demo: false,
            every: accounts.len() >= 2 && mailbox.is_every(),
            folders: false,
            split: nimbra_core::listing::split_mailboxes(
                nimbra_core::settings::CategoryStyle::Categories,
            ),
            labels: 3,
            label_ids: vec!["L0".into(), "L1".into(), "L2".into()],
            label_names: vec!["Clients".into(), "Finance".into(), "Travel".into()],
            label_tags: Vec::new(),
            // Under All inboxes, all one account's.
            by_account: vec![AccountLabels {
                section: account_section("a1"),
                proton: false,
            }],
            label_sections: vec![account_section("a1"); 64],
            collapsed,
            order: &NO_ORDER,
            hidden: &[],
            revealing: &[],
            scheduled: false,
            screener: false,
            subscriptions: false,
            subscriptions_open: false,
            proton: false,
            label_shared: Vec::new(),
            spaces: false,
            keeps_tags: false,
            archive_labels: Vec::new(),
            smart: Vec::new(),
            smart_open: None,
            later: false,
            later_open: false,
        }
    }

    #[test]
    fn the_label_chosen_for_done_is_not_listed_unless_open() {
        let one = ids(1);
        let labels = |mailbox| {
            Sidebar {
                archive_labels: vec![1],
                ..sidebar(&one, &[], mailbox)
            }
            .section("labels")
        };
        assert_eq!(labels(View::Inbox), [View::Label(0), View::Label(2)]);
        assert_eq!(
            labels(View::Label(1)),
            [View::Label(0), View::Label(1), View::Label(2)]
        );
        // Opened under All inboxes, from its chip or the search panel.
        assert_eq!(
            labels(View::every(View::Label(1))),
            [View::Label(0), View::Label(1), View::Label(2)]
        );
        assert_eq!(labels(View::ALL_INBOXES), [View::Label(0), View::Label(2)]);
    }

    #[test]
    fn labels_under_the_one_chosen_for_done_stay_listed_by_their_whole_names() {
        let two = ids(2);
        let names = ["Google Archive", "Google Archive/2025", "Work"].map(String::from);
        // Done lists the chosen label's mail alone: this row is the way to the others'.
        for mailbox in [View::Inbox, View::ALL_INBOXES] {
            let bar = Sidebar {
                archive_labels: vec![0],
                label_names: names.to_vec(),
                ..sidebar(&two, &[], mailbox)
            };
            let tree = bar.label_tree();
            let shown: Vec<(usize, &str)> =
                tree.iter().map(|l| (l.depth, l.name.as_str())).collect();
            assert_eq!(shown, [(0, "Google Archive/2025"), (0, "Work")]);
        }
    }

    #[test]
    fn subscriptions_is_over_files_until_dragged() {
        let one = ids(1);
        let named = |names: &[&str]| {
            std::collections::HashMap::from([(
                "mailbox".to_string(),
                names.iter().map(|n| n.to_string()).collect::<Vec<_>>(),
            )])
        };
        fn bar<'a>(
            one: &[String],
            order: &'a std::collections::HashMap<String, Vec<String>>,
            hidden: &'a [String],
        ) -> Sidebar<'a> {
            Sidebar {
                subscriptions: true,
                screener: true,
                order,
                hidden,
                ..sidebar(one, &[], View::Drafts)
            }
        }
        let around = |bar: &Sidebar| {
            let rows = bar.rows();
            let at = rows.iter().position(|r| *r == Row::Subscriptions);
            let at = at.expect("listed");
            (rows[at - 1].clone(), rows[at + 1].clone())
        };
        let (done, files) = (Row::Mailbox(View::Done), Row::Mailbox(View::Files));
        let none = named(&[]);
        assert_eq!(
            around(&bar(&one, &none, &[])),
            (done.clone(), files.clone())
        );
        // An order dragged before it was in one: over Files, wherever that was put (here
        // first, under Gatekeeper, as the inbox is among the categories).
        let old = named(&["files", "sent"]);
        assert_eq!(
            around(&bar(&one, &old, &[])),
            (Row::Mailbox(View::Screener), files)
        );
        // Files hidden, it is where that would be.
        let hidden = ["files".to_string()];
        assert_eq!(around(&bar(&one, &none, &hidden)).0, done);
        // Dragged, it stays there.
        let moved = named(&["sent", SUBSCRIPTIONS, "drafts"]);
        assert_eq!(
            around(&bar(&one, &moved, &[])),
            (Row::Mailbox(View::Sent), Row::Mailbox(View::Drafts))
        );
    }

    #[test]
    fn subscriptions_hides_as_a_mailbox_does() {
        let one = ids(1);
        let hidden = [SUBSCRIPTIONS.to_string()];
        let bar = |open: bool| Sidebar {
            subscriptions: true,
            subscriptions_open: open,
            hidden: &hidden,
            ..sidebar(&one, &[], View::Drafts)
        };
        assert!(!bar(false).rows().contains(&Row::Subscriptions));
        assert_eq!(bar(false).hidden_rows("mailbox"), [Listed::Subscriptions]);
        assert!(bar(true).rows().contains(&Row::Subscriptions));
        let revealing = Sidebar {
            revealing: &["mailbox"],
            ..bar(false)
        };
        assert!(revealing.rows().contains(&Row::Subscriptions));
        // Its section folded, it stays while the page is open.
        let folded = ["mailbox".to_string()];
        let folded = |open: bool| Sidebar {
            collapsed: &folded,
            hidden: &[],
            ..bar(open)
        };
        assert!(!folded(false).rows().contains(&Row::Subscriptions));
        assert!(folded(true).rows().contains(&Row::Subscriptions));
    }

    /// One account's labels: nested, one whose parent is not a label, and a plain one.
    const TREE: [&str; 6] = [
        "Finance/Taxes",
        "Book Club",
        "Finance",
        "Finance/Investing/Bonds",
        "Finance/Investing",
        "Travel/2026",
    ];

    fn tree_sidebar<'a>(
        accounts: &[String],
        collapsed: &'a [String],
        order: &'a std::collections::HashMap<String, Vec<String>>,
        mailbox: View,
    ) -> Sidebar<'a> {
        Sidebar {
            labels: TREE.len(),
            label_ids: (0..TREE.len()).map(|i| format!("L{i}")).collect(),
            label_names: TREE.iter().map(|n| n.to_string()).collect(),
            label_tags: Vec::new(),
            order,
            ..sidebar(accounts, collapsed, mailbox)
        }
    }

    fn shown(labels: &[TreeLabel]) -> Vec<(usize, &str)> {
        labels.iter().map(|l| (l.depth, l.name.as_str())).collect()
    }

    #[test]
    fn nested_labels_sit_under_theirs_with_their_own_names() {
        let accounts = ids(1);
        let bar = tree_sidebar(&accounts, &[], &NO_ORDER, View::Inbox);
        let tree = bar.label_tree();
        assert_eq!(
            shown(&tree),
            [
                (0, "Book Club"),
                (0, "Finance"),
                (1, "Taxes"),
                (1, "Investing"),
                (2, "Bonds"),
                // Travel is not a label: the whole name, at the top.
                (0, "Travel/2026"),
            ]
        );
        // In the colour of the top of their branch; only those with labels under them fold.
        assert!(tree[2..5].iter().all(|l| l.top == View::Label(2)));
        let parents: Vec<&str> = tree
            .iter()
            .filter(|l| l.parent)
            .map(|l| l.name.as_str())
            .collect();
        assert_eq!(parents, ["Finance", "Investing"]);
        // Each account's own fold, by the whole name.
        assert_eq!(tree[3].fold_key, "fold:labels::Finance/Investing");
    }

    #[test]
    fn a_folded_label_hides_those_under_it_but_never_the_open_one() {
        let accounts = ids(1);
        let folded = vec!["fold:labels::Finance".to_string()];
        let bar = tree_sidebar(&accounts, &folded, &NO_ORDER, View::Inbox);
        assert_eq!(
            shown(&bar.shown_labels()),
            [(0, "Book Club"), (0, "Finance"), (0, "Travel/2026")]
        );
        assert!(bar.label_tree()[1].folded);
        // The arrows skip them too.
        let rows = bar.rows();
        assert!(rows.contains(&Row::Mailbox(View::Label(2))));
        assert!(!rows.contains(&Row::Mailbox(View::Label(0))));
        assert!(!rows.contains(&Row::Mailbox(View::Label(3))));
        // Bonds open: it shows with the labels it is under, the rest stay folded away.
        let bar = tree_sidebar(&accounts, &folded, &NO_ORDER, View::Label(3));
        assert_eq!(
            shown(&bar.shown_labels()),
            [
                (0, "Book Club"),
                (0, "Finance"),
                (1, "Investing"),
                (2, "Bonds"),
                (0, "Travel/2026"),
            ]
        );
        // A label with nothing under it does not fold.
        let lone = vec!["fold:labels::Book Club".to_string()];
        let bar = tree_sidebar(&accounts, &lone, &NO_ORDER, View::Inbox);
        assert!(!bar.label_tree()[0].folded);
    }

    #[test]
    fn a_folded_section_keeps_the_open_label_with_those_it_is_under() {
        let accounts = ids(1);
        let folded = vec!["labels".to_string()];
        // Bonds open: Finance and Investing stay with it, so it is not left alone.
        let bar = tree_sidebar(&accounts, &folded, &NO_ORDER, View::Label(3));
        let kept: Vec<View> = bar
            .label_rows()
            .into_iter()
            .filter(|row| row.kept)
            .map(|row| row.label.view)
            .collect();
        assert_eq!(kept, [View::Label(2), View::Label(4), View::Label(3)]);
        let rows = bar.rows();
        for view in [View::Label(2), View::Label(4), View::Label(3)] {
            assert!(rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        for view in [View::Label(0), View::Label(1), View::Label(5)] {
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
    }

    #[test]
    fn hundreds_of_labels_in_an_order_dragged_nest_as_few_do() {
        let accounts = ids(1);
        // A hundred labels with two under each, dragged into the opposite order.
        let names: Vec<String> = (0..100)
            .flat_map(|i| [format!("G{i}"), format!("G{i}/a"), format!("G{i}/b")])
            .collect();
        let label_ids: Vec<String> = (0..names.len()).map(|i| format!("L{i}")).collect();
        let order = std::collections::HashMap::from([(
            "labels:".to_string(),
            label_ids.iter().rev().cloned().collect::<Vec<_>>(),
        )]);
        let bar = Sidebar {
            labels: names.len(),
            label_ids,
            label_names: names,
            label_tags: Vec::new(),
            order: &order,
            ..sidebar(&accounts, &[], View::Inbox)
        };
        let tree = bar.label_tree();
        let expected: Vec<(usize, String)> = (0..100)
            .rev()
            .flat_map(|i| [(0, format!("G{i}")), (1, "b".into()), (1, "a".into())])
            .collect();
        let got: Vec<(usize, String)> = tree.iter().map(|l| (l.depth, l.name.clone())).collect();
        assert_eq!(got, expected);
    }

    #[test]
    fn an_order_with_repeats_and_unknown_names_arranges_as_before() {
        // As `arrange` was: each name to the first default it names, repeats side by side
        // dropped, the rest in their default order.
        fn before(
            defaults: &[View],
            order: &[String],
            name: impl Fn(View) -> Option<String>,
        ) -> Vec<View> {
            let mut placed: Vec<View> = order
                .iter()
                .filter_map(|wanted| {
                    defaults
                        .iter()
                        .copied()
                        .find(|view| name(*view).as_deref() == Some(wanted.as_str()))
                })
                .collect();
            placed.dedup();
            for view in defaults {
                if !placed.contains(view) {
                    placed.push(*view);
                }
            }
            placed
        }
        let defaults: Vec<View> = (0..6).map(View::Label).collect();
        // Two labels share a name; one has none.
        let name = |view: View| match view {
            View::Label(5) => None,
            View::Label(4) => Some("L1".to_string()),
            View::Label(i) => Some(format!("L{i}")),
            _ => None,
        };
        let orders: [&[&str]; 4] = [
            &["L3", "L3", "L1", "gone", "L0", "L3"],
            &["L1", "L1", "L2"],
            &[],
            &["gone", "L5", "L2", "L0", "L2"],
        ];
        for order in orders {
            let order: Vec<String> = order.iter().map(|s| s.to_string()).collect();
            assert_eq!(
                arrange(&defaults, &order, name),
                before(&defaults, &order, name),
                "{order:?}"
            );
        }
    }

    #[test]
    fn labels_side_by_side_keep_the_order_dragged() {
        let accounts = ids(1);
        // Investing dragged above Taxes, and Finance above Book Club.
        let order = std::collections::HashMap::from([(
            "labels:".to_string(),
            ["L2", "L4", "L3", "L0", "L1", "L5"]
                .map(String::from)
                .to_vec(),
        )]);
        let bar = tree_sidebar(&accounts, &[], &order, View::Inbox);
        assert_eq!(
            shown(&bar.label_tree()),
            [
                (0, "Finance"),
                (1, "Investing"),
                (2, "Bonds"),
                (1, "Taxes"),
                (0, "Book Club"),
                (0, "Travel/2026"),
            ]
        );
    }

    #[test]
    fn a_label_made_after_a_drag_comes_by_name_among_its_own() {
        let accounts = ids(1);
        // By name, as the engine lists them.
        let names = [
            "Bills",
            "Projects",
            "Projects/Alpha",
            "Projects/Beta",
            "Projects/Charlie",
            "Projects/Echo",
            "Projects/Foxtrot",
            "Work",
        ];
        // Dragged before Charlie was made: Work above Bills, Foxtrot above Echo.
        let order = std::collections::HashMap::from([(
            "labels:".to_string(),
            ["L7", "L0", "L1", "L2", "L3", "L6", "L5"]
                .map(String::from)
                .to_vec(),
        )]);
        let bar = Sidebar {
            labels: names.len(),
            label_ids: (0..names.len()).map(|i| format!("L{i}")).collect(),
            label_names: names.iter().map(|n| n.to_string()).collect(),
            ..tree_sidebar(&accounts, &[], &order, View::Inbox)
        };
        assert_eq!(
            shown(&bar.label_tree()),
            [
                (0, "Work"),
                (0, "Bills"),
                (0, "Projects"),
                (1, "Alpha"),
                (1, "Beta"),
                (1, "Charlie"),
                (1, "Foxtrot"),
                (1, "Echo"),
            ]
        );
        // First by name among its own: above the first of them, wherever that was put.
        let names = names.map(|n| n.replace("Charlie", "Able"));
        let mut names = names.to_vec();
        names.sort();
        let order = std::collections::HashMap::from([(
            "labels:".to_string(),
            ["L7", "L0", "L1", "L4", "L3", "L6", "L5"]
                .map(String::from)
                .to_vec(),
        )]);
        let bar = Sidebar {
            labels: names.len(),
            label_ids: (0..names.len()).map(|i| format!("L{i}")).collect(),
            label_names: names.clone(),
            ..tree_sidebar(&accounts, &[], &order, View::Inbox)
        };
        assert_eq!(
            shown(&bar.label_tree())[3..],
            [
                (1, "Able"),
                (1, "Beta"),
                (1, "Alpha"),
                (1, "Foxtrot"),
                (1, "Echo"),
            ]
        );
    }

    /// An IMAP account whose folders are kept inside the inbox, as Dovecot and Courier
    /// keep them, with a top-level folder by one of their names.
    fn inbox_sidebar<'a>(
        accounts: &[String],
        names: &[&str],
        collapsed: &'a [String],
        mailbox: View,
    ) -> Sidebar<'a> {
        Sidebar {
            folders: true,
            split: Vec::new(),
            labels: names.len(),
            label_ids: (0..names.len()).map(|i| format!("L{i}")).collect(),
            label_names: names.iter().map(|n| n.to_string()).collect(),
            label_tags: Vec::new(),
            ..sidebar(accounts, collapsed, mailbox)
        }
    }

    const IN_INBOX: [&str; 5] = [
        "INBOX/Work",
        "Archive",
        "INBOX/Receipts",
        "Work",
        "INBOX/Work/Clients",
    ];

    #[test]
    fn labels_inside_the_inbox_sit_under_it_by_their_own_names() {
        let accounts = ids(1);
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &[], View::Inbox);
        let tree = bar.label_tree();
        assert_eq!(
            shown(&tree),
            [
                (1, "Work"),
                (2, "Clients"),
                (1, "Receipts"),
                (0, "Archive"),
                // A top-level Work beside the inbox's own: each where it is.
                (0, "Work"),
            ]
        );
        let inbox: Vec<bool> = tree.iter().map(|l| l.inbox).collect();
        assert_eq!(inbox, [true, true, true, false, false]);
        // Each top of the inbox's branches has its own colour, its labels its colour.
        assert_eq!(tree[1].top, View::Label(0));
        assert_eq!(tree[2].top, View::Label(2));
        // Under the inbox's fold, which is the account's own.
        assert_eq!(bar.inbox_fold_key("labels"), "inbox:labels:");
        assert_eq!(tree[1].above, ["inbox:labels:", "fold:labels::INBOX/Work"]);
        assert!(tree[3].above.is_empty());
        // An IMAP account's inbox heads MAILBOX: they are under its row, the rest in Labels.
        assert_eq!(bar.inbox_holds(), Some("mailbox"));
        let rows = bar.rows();
        let at = |view: View| rows.iter().position(|r| *r == Row::Mailbox(view)).unwrap();
        assert_eq!(
            [View::Inbox, View::Label(0), View::Label(4), View::Label(2)].map(at),
            [1, 2, 3, 4].map(|n| at(View::Inbox) + n - 1)
        );
        assert_eq!(at(View::Label(2)) + 1, at(View::Starred));
        assert!(at(View::Label(1)) > at(View::Trash));
        assert!(at(View::Label(3)) > at(View::Trash));
    }

    #[test]
    fn the_inbox_is_inbox_in_any_case_but_a_label_named_inbox_is_a_label() {
        assert_eq!(inside_inbox("Inbox/Work"), Some("Work"));
        assert_eq!(inside_inbox("inbox/a/b"), Some("a/b"));
        assert_eq!(inside_inbox("INBOX/"), None);
        assert_eq!(inside_inbox("INBOXES/Work"), None);
        assert_eq!(inside_inbox("INBOX"), None);
        assert_eq!(inbox_holder(["Archive", "Inbox/Work"]), Some("Inbox"));
        assert_eq!(inbox_holder(["Archive", "Work"]), None);
        let inbox = Holders {
            inbox: Some("Inbox"),
            proton: false,
        };
        assert_eq!(shown_label("Inbox/Work/Sub", inbox), "Work/Sub");
        assert_eq!(shown_label("Archive", inbox), "Archive");
        assert_eq!(shown_label("INBOX/Work", Holders::default()), "INBOX/Work");
        let accounts = ids(1);
        let bar = inbox_sidebar(&accounts, &["inbox/Work", "Archive"], &[], View::Inbox);
        assert_eq!(shown(&bar.label_tree()), [(1, "Work"), (0, "Archive")]);
        // A label named INBOX (a JMAP or Gmail one): those inside it are its own, as any
        // label's are, and nothing is under the Inbox row.
        let names = ["INBOX/Work", "INBOX"];
        assert_eq!(inbox_holder(names), None);
        let bar = inbox_sidebar(&accounts, &names, &[], View::Inbox);
        assert_eq!(shown(&bar.label_tree()), [(0, "INBOX"), (1, "Work")]);
        assert!(bar.label_tree().iter().all(|l| !l.inbox));
        assert_eq!(bar.inbox_holds(), None);
    }

    #[test]
    fn proton_bridge_folders_and_labels_are_named_without_bridges_part() {
        let label = |name: &str, proton| crate::mail::Label {
            proton,
            ..crate::mail::Label::new(name, name)
        };
        let bridge = [
            label("Folders/Work", Some(Proton::Folders)),
            label("Labels/Todo", Some(Proton::Labels)),
        ];
        assert!(on_bridge(&bridge));
        // The names alone do not make it Bridge: the engine says so.
        assert!(!on_bridge(&[label("Folders/Work", None)]));
        let proton = Holders::of(&bridge);
        assert!(proton.proton);
        assert_eq!(shown_label("Folders/Work/Clients", proton), "Work/Clients");
        assert_eq!(shown_label("Labels/Todo", proton), "Todo");
        assert_eq!(shown_label("Archive", proton), "Archive");
        assert_eq!(
            shown_label("Folders/Work", Holders::default()),
            "Folders/Work"
        );
    }

    #[test]
    fn proton_bridge_labels_have_a_section_of_their_own_after_the_folders() {
        let accounts = ids(1);
        let names = [
            "Labels/Todo",
            "Folders/Work",
            "Folders/Work/Clients",
            "Labels/Waiting",
            "Folders/Receipts",
        ];
        let bridge = |folded, mailbox| Sidebar {
            proton: true,
            ..inbox_sidebar(&accounts, &names, folded, mailbox)
        };
        // Not without the engine saying it is Bridge.
        assert!(!inbox_sidebar(&accounts, &names, &[], View::Inbox).proton());
        let bar = bridge(&[], View::Inbox);
        assert!(bar.proton());
        let tree = bar.label_tree();
        assert_eq!(
            shown(&tree),
            [
                (0, "Work"),
                (1, "Clients"),
                (0, "Receipts"),
                (0, "Todo"),
                (0, "Waiting"),
            ]
        );
        let tags: Vec<bool> = tree.iter().map(|l| l.tag).collect();
        assert_eq!(tags, [false, false, false, true, true]);
        // The arrows walk the folders, then the labels.
        let labels: Vec<Row> = bar
            .rows()
            .into_iter()
            .filter(|row| matches!(row, Row::Mailbox(View::Label(_))))
            .collect();
        let at = |i| Row::Mailbox(View::Label(i));
        assert_eq!(labels, [at(1), at(2), at(4), at(0), at(3)]);
        // The Labels section folds on its own, but never away from the open label.
        let folded = vec!["tags".to_string()];
        let bar = bridge(&folded, View::Inbox);
        let rows = bar.rows();
        assert!(rows.contains(&at(1)));
        assert!(!rows.contains(&at(0)) && !rows.contains(&at(3)));
        let bar = bridge(&folded, View::Label(3));
        let rows = bar.rows();
        assert!(rows.contains(&at(3)) && !rows.contains(&at(0)));
        // Under All inboxes, every account's are listed together, by their whole names.
        let accounts = ids(2);
        let bar = Sidebar {
            proton: true,
            ..inbox_sidebar(&accounts, &names, &[], View::ALL_INBOXES)
        };
        assert!(!bar.proton());
        assert!(bar.label_tree().iter().all(|l| !l.tag));
    }

    #[test]
    fn imap_tags_have_a_section_of_their_own_after_the_folders() {
        let accounts = ids(1);
        // Tag "Work" beside folder "Work/Clients": neither is inside the other. Tag "INBOX"
        // does not stop the inbox's folders sitting under it.
        let names = [
            "work",
            "INBOX/Receipts",
            "Work/Clients",
            "Archive",
            "inbox",
            "Travel",
        ];
        let tagged = |folded, mailbox| Sidebar {
            label_tags: vec![true, false, false, false, true, true],
            ..inbox_sidebar(&accounts, &names, folded, mailbox)
        };
        let bar = tagged(&[], View::Inbox);
        assert!(bar.has_tags() && !bar.proton());
        assert!(!inbox_sidebar(&accounts, &names, &[], View::Inbox).has_tags());
        let tree = bar.label_tree();
        assert_eq!(
            shown(&tree),
            [
                (1, "Receipts"),
                (0, "Work/Clients"),
                (0, "Archive"),
                (0, "work"),
                (0, "inbox"),
                (0, "Travel"),
            ]
        );
        let tags: Vec<bool> = tree.iter().map(|l| l.tag).collect();
        assert_eq!(tags, [false, false, false, true, true, true]);
        assert!(tree.iter().all(|l| !l.parent));
        // The arrows walk the inbox's, the folders, then the tags.
        let at = |i| Row::Mailbox(View::Label(i));
        let labels: Vec<Row> = bar
            .rows()
            .into_iter()
            .filter(|row| matches!(row, Row::Mailbox(View::Label(_))))
            .collect();
        assert_eq!(labels, [at(1), at(2), at(3), at(0), at(4), at(5)]);
        // The Tags section folds on its own, but never away from the open tag.
        let folded = vec!["tags".to_string()];
        let rows = tagged(&folded, View::Inbox).rows();
        assert!(rows.contains(&at(2)) && !rows.contains(&at(0)) && !rows.contains(&at(5)));
        let rows = tagged(&folded, View::Label(5)).rows();
        assert!(rows.contains(&at(5)) && !rows.contains(&at(0)));
    }

    #[test]
    fn shared_mailboxes_list_their_folders_under_shared_roles_first() {
        let accounts = ids(1);
        let bob = |role| {
            Some(Shared {
                group: "Other Users/bob".into(),
                name: "bob".into(),
                role,
            })
        };
        let team = |role| {
            Some(Shared {
                group: "shared/team".into(),
                name: "Team".into(),
                role,
            })
        };
        let folders = [
            ("Archive", None),
            // Named inside their mailbox, as the engine names them (IMAP: the mailbox's top
            // folder is "INBOX").
            ("INBOX", bob(Some(Role::Inbox))),
            ("Sent", bob(Some(Role::Sent))),
            ("Projects", bob(None)),
            ("Projects/Q1", bob(None)),
            ("Trash", team(Some(Role::Trash))),
            ("Inbox", team(Some(Role::Inbox))),
            ("Drafts", bob(Some(Role::Drafts))),
        ];
        let names: Vec<&str> = folders.iter().map(|(name, _)| *name).collect();
        let shared = |folded, mailbox| Sidebar {
            label_shared: folders.iter().map(|(_, shared)| shared.clone()).collect(),
            ..inbox_sidebar(&accounts, &names, folded, mailbox)
        };
        let at = |i| Row::Mailbox(View::Label(i));
        let bar = shared(&[], View::Inbox);
        // Never among the account's own.
        assert_eq!(shown(&bar.label_tree()), [(0, "Archive")]);
        // Each mailbox by name, its Inbox, Drafts and Sent first, then its folders as a tree.
        let groups = bar.shared_groups();
        let heads: Vec<(&str, &str)> = groups
            .iter()
            .map(|g| (g.name.as_str(), g.fold_key.as_str()))
            .collect();
        assert_eq!(
            heads,
            [
                ("bob", "fold:shared:Other Users/bob"),
                ("Team", "fold:shared:shared/team"),
            ]
        );
        let folders_of = |group: &SharedGroup| -> Vec<(usize, String, Option<Role>)> {
            group
                .rows
                .iter()
                .map(|row| (row.label.depth, row.label.name.clone(), row.label.role))
                .collect()
        };
        assert_eq!(
            folders_of(&groups[0]),
            [
                (0, "INBOX".to_string(), Some(Role::Inbox)),
                (0, "Drafts".to_string(), Some(Role::Drafts)),
                (0, "Sent".to_string(), Some(Role::Sent)),
                (0, "Projects".to_string(), None),
                (1, "Q1".to_string(), None),
            ]
        );
        assert_eq!(
            folders_of(&groups[1]),
            [
                (0, "Inbox".to_string(), Some(Role::Inbox)),
                (0, "Trash".to_string(), Some(Role::Trash)),
            ]
        );
        // The arrows walk the labels, then each shared mailbox's folders.
        let rows: Vec<Row> = bar
            .rows()
            .into_iter()
            .filter(|row| matches!(row, Row::Mailbox(View::Label(_))))
            .collect();
        assert_eq!(
            rows,
            [at(0), at(1), at(7), at(2), at(3), at(4), at(6), at(5)]
        );
        // A mailbox folds its folders away, a folder those inside it, as labels do.
        let folded = vec!["fold:shared:Other Users/bob".to_string()];
        let rows = shared(&folded, View::Inbox).rows();
        assert!(!rows.contains(&at(1)) && !rows.contains(&at(4)));
        assert!(rows.contains(&at(6)));
        assert!(shared(&folded, View::Inbox).shared_groups()[0].folded);
        let folded = vec!["fold:shared:Other Users/bob:Projects".to_string()];
        let rows = shared(&folded, View::Inbox).rows();
        assert!(rows.contains(&at(3)) && !rows.contains(&at(4)));
        // Never away from the open folder: its mailbox's row stays with it.
        let folded = vec![
            "shared".to_string(),
            "fold:shared:Other Users/bob".to_string(),
        ];
        let bar = shared(&folded, View::Label(2));
        let rows = bar.rows();
        assert!(rows.contains(&at(2)));
        assert!(!rows.contains(&at(1)) && !rows.contains(&at(6)));
        let groups = bar.shared_groups();
        assert!(groups[0].kept && !groups[1].kept);
    }

    #[test]
    fn a_shared_mailboxs_inbox_leaves_the_accounts_own_labels_as_they_are() {
        let team = Shared {
            group: "shared/team".into(),
            name: "Team".into(),
            role: Some(Role::Inbox),
        };
        // An account's own labels are named without the inbox's part, whatever it shares:
        // a shared mailbox's top folder is named "INBOX" too.
        let labels = [
            crate::mail::Label::new("L1", "INBOX/Work"),
            crate::mail::Label {
                shared: Some(team),
                ..crate::mail::Label::new("S1", "INBOX")
            },
        ];
        assert_eq!(shown_label("INBOX/Work", Holders::of(&labels)), "Work");
        assert_eq!(role_view(Role::Archive), View::AllMail);
    }

    #[test]
    fn deeper_labels_inside_the_inbox_nest_as_labels_do() {
        let accounts = ids(1);
        // INBOX/a is not a folder: a/b is the inbox's, by its whole name below it.
        let bar = inbox_sidebar(&accounts, &["INBOX/a/b", "INBOX/a/b/c"], &[], View::Inbox);
        assert_eq!(shown(&bar.label_tree()), [(1, "a/b"), (2, "c")]);
    }

    #[test]
    fn the_inbox_folds_its_labels_away_but_never_the_open_one() {
        let accounts = ids(1);
        let folded = vec!["inbox:labels:".to_string()];
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &folded, View::Inbox);
        assert!(bar.inbox_folded("labels"));
        let rows = bar.rows();
        for view in [View::Label(0), View::Label(2), View::Label(4)] {
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        assert!(rows.contains(&Row::Mailbox(View::Label(1))));
        assert!(rows.contains(&Row::Mailbox(View::Label(3))));
        // Clients open: it shows with Work, under the Inbox row.
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &folded, View::Label(4));
        let rows = bar.rows();
        let inbox = rows
            .iter()
            .position(|r| *r == Row::Mailbox(View::Inbox))
            .unwrap();
        assert_eq!(
            rows[inbox..inbox + 3],
            [
                Row::Mailbox(View::Inbox),
                Row::Mailbox(View::Label(0)),
                Row::Mailbox(View::Label(4)),
            ]
        );
        assert!(!rows.contains(&Row::Mailbox(View::Label(2))));
        // A folded MAILBOX keeps the Inbox row with the open label inside it.
        let folded = vec!["mailbox".to_string()];
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &folded, View::Label(2));
        assert!(bar.inbox_kept());
        let rows = bar.rows();
        assert!(rows.contains(&Row::Mailbox(View::Inbox)));
        assert!(rows.contains(&Row::Mailbox(View::Label(2))));
        assert!(!rows.contains(&Row::Mailbox(View::Label(0))));
        assert!(!rows.contains(&Row::Mailbox(View::Starred)));
    }

    #[test]
    fn with_no_inbox_row_the_inboxs_labels_head_the_labels() {
        let two = ids(2);
        // The inbox hidden: nothing to be under, so they come first in Labels.
        let hidden = ["inbox".to_string()];
        let bar = Sidebar {
            hidden: &hidden,
            ..inbox_sidebar(&two, &IN_INBOX, &[], View::Sent)
        };
        assert_eq!(bar.inbox_holds(), None);
        assert!(bar.inbox_has_labels("labels"));
        let rows = bar.rows();
        let labels: Vec<&Row> = rows
            .iter()
            .filter(|r| matches!(r, Row::Mailbox(View::Label(_))))
            .collect();
        assert_eq!(
            labels,
            [0, 4, 2, 1, 3]
                .map(|i| Row::Mailbox(View::Label(i)))
                .iter()
                .collect::<Vec<_>>()
        );
        // Under All inboxes too, every account's by name, folding under their own key.
        let every = inbox_sidebar(&two, &IN_INBOX, &[], View::ALL_INBOXES);
        assert_eq!(every.inbox_holds(), None);
        assert_eq!(
            every.inbox_fold_key(account_section("a1")),
            "inbox:labels:a1"
        );
        assert_eq!(every.label_tree()[0].name, "Work");
        assert!(every.label_tree()[0].inbox);
    }

    #[test]
    fn all_inboxes_lists_every_accounts_mailboxes() {
        let several = ids(2);
        let all = sidebar(&several, &[], View::ALL_INBOXES);
        let rows = all.rows();
        // The inbox is All inboxes itself; the rest are every account's.
        assert!(!rows.contains(&Row::Mailbox(View::Inbox)));
        assert!(!rows.contains(&Row::Mailbox(View::every(View::Inbox))));
        for view in [View::Trash, View::Sent, View::Important, View::Label(0)] {
            assert!(rows.contains(&Row::Mailbox(View::every(view))), "{view:?}");
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        // Its categories are every account's too.
        for view in [View::Primary, View::Updates, View::Promotions] {
            assert!(rows.contains(&Row::Mailbox(View::every(view))), "{view:?}");
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        assert_eq!(all.here(), Row::AllInboxes);
        // Every account's Trash open: still every account's mailboxes, Trash the one here.
        let trash = sidebar(&several, &[], View::every(View::Trash));
        assert_eq!(trash.here(), Row::Mailbox(View::every(View::Trash)));
        assert!(
            trash
                .rows()
                .contains(&Row::Mailbox(View::every(View::Sent)))
        );
        // One account's own mailbox: its own again.
        let own = sidebar(&several, &[], View::Trash).rows();
        assert!(own.contains(&Row::Mailbox(View::Inbox)));
        assert!(own.contains(&Row::Mailbox(View::Sent)));
        // Hiding a mailbox hides every account's too.
        let hidden = ["sent".to_string()];
        let bar = Sidebar {
            hidden: &hidden,
            ..sidebar(&several, &[], View::ALL_INBOXES)
        };
        assert!(!bar.rows().contains(&Row::Mailbox(View::every(View::Sent))));
    }

    #[test]
    fn an_imap_accounts_folders_are_listed() {
        let one = ids(1);
        let bar = Sidebar {
            folders: true,
            split: Vec::new(),
            ..sidebar(&one, &[], View::Inbox)
        };
        assert_eq!(
            bar.section("labels"),
            [View::Label(0), View::Label(1), View::Label(2)]
        );
        assert!(bar.rows().contains(&Row::Mailbox(View::Label(2))));
    }

    static NO_ORDER: std::sync::LazyLock<std::collections::HashMap<String, Vec<String>>> =
        std::sync::LazyLock::new(Default::default);

    #[test]
    fn mailboxes_follow_the_order_dragged_and_leave_out_the_hidden() {
        let accounts = ids(1);
        let mut order = std::collections::HashMap::new();
        order.insert("mailbox".to_string(), vec!["sent".into(), "starred".into()]);
        order.insert(
            "labels:".to_string(),
            vec!["L2".into(), "L0".into(), "L1".into()],
        );
        let hidden = ["spam".to_string(), "inbox".to_string()];
        let bar = Sidebar {
            order: &order,
            hidden: &hidden,
            ..sidebar(&accounts, &[], View::Inbox)
        };
        let mailbox = bar.section("mailbox");
        assert_eq!(mailbox[..3], [View::Sent, View::Starred, View::Important]);
        assert!(!mailbox.contains(&View::Spam));
        assert_eq!(bar.hidden_rows("mailbox").len(), 1);
        // The inbox is never hidden; labels have their own order.
        assert_eq!(bar.section("split")[0], View::Inbox);
        assert_eq!(
            bar.section("labels"),
            [View::Label(2), View::Label(0), View::Label(1)]
        );
        // Showing the hidden ones, or having one open, brings it back.
        let revealing = Sidebar {
            revealing: &["mailbox"],
            ..bar
        };
        assert!(revealing.section("mailbox").contains(&View::Spam));
        let open = Sidebar {
            mailbox: View::Spam,
            order: &order,
            hidden: &hidden,
            ..sidebar(&accounts, &[], View::Spam)
        };
        assert!(open.section("mailbox").contains(&View::Spam));
    }

    #[test]
    fn the_inbox_hides_only_while_the_accounts_lead_to_it() {
        let hidden = ["inbox".to_string(), "spam".to_string()];
        // One account: the Inbox row is the only way there; it stays.
        let one = ids(1);
        let alone = Sidebar {
            hidden: &hidden,
            ..sidebar(&one, &[], View::Sent)
        };
        assert!(!alone.can_hide(View::Inbox));
        assert!(!alone.is_hidden(View::Inbox));
        assert_eq!(alone.section("split")[0], View::Inbox);
        // Two: each account's row opens its inbox, so it can go.
        let two = ids(2);
        let several = Sidebar {
            hidden: &hidden,
            ..sidebar(&two, &[], View::Sent)
        };
        assert!(several.can_hide(View::Inbox));
        assert!(several.is_hidden(View::Inbox));
        assert!(!several.section("split").contains(&View::Inbox));
        assert_eq!(several.hidden_rows("split"), [View::Inbox.into()]);
        assert_eq!(several.hidden_rows("mailbox"), [View::Spam.into()]);
        // The one open stays, hidden or not.
        let open = Sidebar {
            hidden: &hidden,
            ..sidebar(&two, &[], View::Inbox)
        };
        assert!(open.section("split").contains(&View::Inbox));
    }

    #[test]
    fn one_account_walks_search_mailboxes_labels_and_settings() {
        let accounts = ids(1);
        let rows = sidebar(&accounts, &[], View::Inbox).rows();
        assert_eq!(rows.first(), Some(&Row::Search));
        // Each section's title first, then its rows.
        assert_eq!(rows[1], Row::Section("split"));
        assert_eq!(rows[2], Row::Mailbox(View::Inbox));
        assert!(!rows.contains(&Row::AllInboxes));
        assert!(!rows.contains(&Row::Section("accounts")));
        assert_eq!(rows[rows.len() - 2], Row::Mailbox(View::Label(2)));
        assert_eq!(rows.last(), Some(&Row::Settings));
        // Mailbox has 11 rows: Files under Done.
        assert_eq!(rows.len(), 1 + 1 + 4 + 1 + 11 + 1 + 3 + 1);
    }

    #[test]
    fn a_folded_sections_title_stays_a_stop() {
        let accounts = ids(1);
        let collapsed = ["mailbox".to_string()];
        let rows = sidebar(&accounts, &collapsed, View::Inbox).rows();
        let title = rows.iter().position(|r| *r == Row::Section("mailbox"));
        let labels = rows.iter().position(|r| *r == Row::Section("labels"));
        // Folded: its title, and right after it the next section's.
        assert_eq!(title.map(|at| at + 1), labels);
        // Without inbox categories the section has no title.
        let folders = Sidebar {
            folders: true,
            split: Vec::new(),
            ..sidebar(&accounts, &[], View::Inbox)
        };
        assert!(!folders.rows().contains(&Row::Section("split")));
    }

    #[test]
    fn all_inboxes_lists_every_accounts_categories() {
        let accounts = ids(2);
        let categories = [View::Primary, View::Updates, View::Promotions].map(View::every);
        // On All inboxes, and on one of the categories.
        for mailbox in [View::ALL_INBOXES, categories[0]] {
            let every = sidebar(&accounts, &[], mailbox);
            assert!(every.titled("split"));
            // Without the inbox: All inboxes is every account's.
            assert_eq!(every.section("split"), categories);
            let rows = every.rows();
            let title = rows.iter().position(|r| *r == Row::Section("split"));
            let first = rows.iter().position(|r| *r == Row::Mailbox(categories[0]));
            assert_eq!(title.map(|at| at + 1), first);
        }
        // No account has categories: `shown_split` still has the inbox, and nothing shows.
        let none = Sidebar {
            split: vec![View::Inbox],
            ..sidebar(&accounts, &[], View::ALL_INBOXES)
        };
        assert!(!none.titled("split"));
        assert!(none.section("split").is_empty());
        assert!(!none.rows().contains(&Row::Section("split")));
    }

    #[test]
    fn several_accounts_come_first_after_search() {
        let accounts = ids(3);
        let rows = sidebar(&accounts, &[], View::Inbox).rows();
        assert_eq!(
            rows[1..6],
            [
                Row::AllInboxes,
                Row::Section("accounts"),
                Row::Account(String::new()),
                Row::Account("a1".into()),
                Row::Account("a2".into()),
            ]
        );
    }

    #[test]
    fn a_folded_section_keeps_only_what_is_open() {
        let accounts = ids(3);
        let collapsed = [
            "mailbox".to_string(),
            "accounts".to_string(),
            "labels".into(),
        ];
        let rows = sidebar(&accounts, &collapsed, View::Sent).rows();
        assert!(rows.contains(&Row::Mailbox(View::Sent)));
        assert!(!rows.contains(&Row::Mailbox(View::Starred)));
        assert!(
            !rows
                .iter()
                .any(|r| matches!(r, Row::Mailbox(View::Label(_))))
        );
        // The account shown stays, as on screen; the others fold away.
        assert!(rows.contains(&Row::Account(String::new())));
        assert!(!rows.contains(&Row::Account("a1".into())));
        // In All inboxes no account is shown, so none stays.
        let all = sidebar(&accounts, &collapsed, View::ALL_INBOXES).rows();
        assert!(!all.iter().any(|r| matches!(r, Row::Account(_))));
    }

    #[test]
    fn every_label_is_listed() {
        let accounts = ids(1);
        let mut many = sidebar(&accounts, &[], View::Inbox);
        many.labels = 90;
        let labels = many
            .rows()
            .iter()
            .filter(|r| matches!(r, Row::Mailbox(View::Label(_))))
            .count();
        assert_eq!(labels, 90);
    }

    #[test]
    fn the_demo_has_only_rows_that_open_something() {
        let accounts = ids(3);
        let mut demo = sidebar(&accounts, &[], View::Inbox);
        demo.demo = true;
        let rows = demo.rows();
        assert!(!rows.contains(&Row::AllInboxes));
        assert!(!rows.contains(&Row::Mailbox(View::Primary)));
        assert!(!rows.contains(&Row::Mailbox(View::AllMail)));
        assert!(rows.contains(&Row::Mailbox(View::Done)));
    }

    #[test]
    fn the_cursor_starts_on_what_is_open() {
        let one = ids(1);
        let several = ids(2);
        assert_eq!(
            sidebar(&one, &[], View::Drafts).here(),
            Row::Mailbox(View::Drafts)
        );
        assert_eq!(
            sidebar(&several, &[], View::ALL_INBOXES).here(),
            Row::AllInboxes
        );
        assert_eq!(sidebar(&one, &[], View::Search).here(), Row::Search);
        for (accounts, mailbox) in [(&one, View::Starred), (&several, View::ALL_INBOXES)] {
            let s = sidebar(accounts, &[], mailbox);
            assert!(s.rows().contains(&s.here()));
        }
    }

    #[test]
    fn numbers_go_to_all_inboxes_then_each_account() {
        let several = ids(2);
        assert_eq!(
            sidebar(&several, &[], View::Inbox).numbered(),
            [
                Row::AllInboxes,
                Row::Account(String::new()),
                Row::Account("a1".into())
            ]
        );
        let one = ids(1);
        assert_eq!(
            sidebar(&one, &[], View::Inbox).numbered(),
            [Row::Mailbox(View::Inbox)]
        );
    }

    #[test]
    fn every_tab_has_rows_and_each_row_a_key() {
        let names: Vec<&str> = SHORTCUT_TABS.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            names,
            [
                "keyboard-tab-move",
                "keyboard-tab-triage",
                "keyboard-tab-write",
                "keyboard-tab-compose",
                "keyboard-tab-window"
            ]
        );
        for (name, rows) in SHORTCUT_TABS {
            assert!(!rows.is_empty(), "{name}");
            // The window is as tall as the tallest tab: ten rows at most.
            assert!(rows.len() <= 10, "{name}");
            for (caps, action) in *rows {
                assert!(
                    pieces(caps).iter().any(|p| matches!(p, Piece::Key(_)))
                        || *caps == [RIGHT_CLICK],
                    "{action}"
                );
                for cap in *caps {
                    if let Cap::Action(id) = cap {
                        assert!(crate::shortcuts::find(id).is_some(), "{id}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_sheet_shows_the_keys_in_effect() {
        let defaults = |id: &str| {
            crate::shortcuts::keys_in(&Default::default(), crate::shortcuts::find(id).unwrap())
        };
        let key = |k: &str| Piece::Key(k.into());
        let word = |w: &str| Piece::Word(w.into());
        let cmd_k = if cfg!(target_os = "macos") {
            "⌘K"
        } else {
            "Ctrl+K"
        };
        assert_eq!(pieces_with(&[a("snooze")], defaults), [key("H")]);
        assert_eq!(pieces_with(&[a("command-palette")], defaults), [key(cmd_k)]);
        assert_eq!(
            pieces_with(&[Cap::GoTo], defaults),
            [
                key("G"),
                word("then"),
                key("I"),
                key("S"),
                key("B"),
                key("L"),
                key("T"),
                key("D"),
                key("A")
            ]
        );
        // Changed: Inbox on F1, and Undo with no key at all.
        let changed = |id: &str| match id {
            "go-inbox" => vec!["f1".to_string()],
            "undo" => Vec::new(),
            id => defaults(id),
        };
        assert_eq!(
            pieces_with(&[Cap::GoTo], changed)[..2],
            [key("F1"), key("G S")]
        );
        assert_eq!(pieces_with(&[a("undo")], changed), [word("no key")]);
    }

    #[test]
    fn steps_stop_at_the_ends() {
        assert_eq!(step(0, -1, 5), 0);
        assert_eq!(step(4, 1, 5), 4);
        assert_eq!(step(2, 1, 5), 3);
        // A cursor left past the end (rows went away) comes back in.
        assert_eq!(step(9, 0, 5), 4);
        assert_eq!(step(3, 1, 0), 0);
    }

    #[test]
    fn shift_picks_from_the_open_row_to_the_moving_end() {
        assert_eq!(extend(2, 2, 1, 6), (3, vec![2, 3]));
        assert_eq!(extend(2, 3, 1, 6), (4, vec![2, 3, 4]));
        // Back past the open row, it picks upwards instead.
        assert_eq!(extend(2, 2, -1, 6), (1, vec![1, 2]));
        assert_eq!(extend(2, 3, -1, 6), (2, vec![2]));
        assert_eq!(extend(5, 5, 1, 6), (5, vec![5]));
    }

    #[test]
    fn scheduled_is_listed_under_snoozed_only_while_something_waits() {
        let one = ids(1);
        let bar = sidebar(&one, &[], View::Inbox);
        assert!(!bar.section("mailbox").contains(&View::Scheduled));
        let waiting = Sidebar {
            scheduled: true,
            screener: false,
            subscriptions: false,
            subscriptions_open: false,
            ..sidebar(&one, &[], View::Inbox)
        };
        let views = waiting.section("mailbox");
        let snoozed = views.iter().position(|v| *v == View::Snoozed).unwrap();
        assert_eq!(views[snoozed + 1], View::Scheduled);
        assert!(waiting.rows().contains(&Row::Mailbox(View::Scheduled)));
        // Every account's, under All inboxes.
        let two = ids(2);
        let every = Sidebar {
            scheduled: true,
            screener: false,
            subscriptions: false,
            subscriptions_open: false,
            ..sidebar(&two, &[], View::ALL_INBOXES)
        };
        assert!(
            every
                .section("mailbox")
                .contains(&View::every(View::Scheduled))
        );
    }

    #[test]
    fn scheduled_comes_under_snoozed_in_an_order_dragged_without_it() {
        let one = ids(1);
        let mut order = std::collections::HashMap::new();
        order.insert(
            "mailbox".to_string(),
            vec![
                "sent".to_string(),
                "snoozed".to_string(),
                "starred".to_string(),
            ],
        );
        let bar = Sidebar {
            scheduled: true,
            screener: false,
            subscriptions: false,
            subscriptions_open: false,
            order: &order,
            ..sidebar(&one, &[], View::Inbox)
        };
        let views = bar.section("mailbox");
        assert_eq!(
            &views[..4],
            [View::Sent, View::Snoozed, View::Scheduled, View::Starred]
        );
        // Dragged somewhere itself, it stays there.
        order.insert(
            "mailbox".to_string(),
            vec!["scheduled".to_string(), "sent".to_string()],
        );
        let bar = Sidebar {
            scheduled: true,
            screener: false,
            subscriptions: false,
            subscriptions_open: false,
            order: &order,
            ..sidebar(&one, &[], View::Inbox)
        };
        assert_eq!(bar.section("mailbox")[0], View::Scheduled);
    }

    #[test]
    fn all_inboxes_lists_each_accounts_folders_and_tags_in_its_own_section() {
        let two = ids(2);
        let a0_sec = account_section(&two[0]);
        let a1_sec = account_section(&two[1]);
        let by_account = vec![
            AccountLabels {
                section: a0_sec,
                proton: false,
            },
            AccountLabels {
                section: a1_sec,
                proton: false,
            },
        ];
        let label_ids = vec!["work".into(), "urgent".into(), "personal".into()];
        let label_names = vec!["Work".into(), "Urgent".into(), "Personal".into()];
        let label_tags = vec![false, true, false];
        let label_sections = vec![a0_sec, a0_sec, a1_sec];
        let bar = Sidebar {
            labels: 3,
            label_ids: label_ids.clone(),
            label_names: label_names.clone(),
            label_tags: label_tags.clone(),
            by_account: by_account.clone(),
            label_sections: label_sections.clone(),
            ..sidebar(&two, &[], View::ALL_INBOXES)
        };
        let rows = bar.rows();
        assert!(rows.contains(&Row::Section(a0_sec)));
        assert!(rows.contains(&Row::Section(a1_sec)));
        assert!(!rows.contains(&Row::Section("labels")));
        assert!(rows.contains(&Row::Mailbox(View::every(View::Label(0)))));
        assert!(rows.contains(&Row::Mailbox(View::every(View::Label(1)))));
        assert!(rows.contains(&Row::Mailbox(View::every(View::Label(2)))));

        // Folding the first account's section hides its rows while keeping the second's.
        let collapsed = vec![a0_sec.to_string()];
        let bar = Sidebar {
            labels: 3,
            label_ids,
            label_names,
            label_tags,
            by_account,
            label_sections,
            ..sidebar(&two, &collapsed, View::ALL_INBOXES)
        };
        let rows = bar.rows();
        assert!(rows.contains(&Row::Section(a0_sec)));
        assert!(!rows.contains(&Row::Mailbox(View::every(View::Label(0)))));
        assert!(!rows.contains(&Row::Mailbox(View::every(View::Label(1)))));
        assert!(rows.contains(&Row::Mailbox(View::every(View::Label(2)))));
    }
}

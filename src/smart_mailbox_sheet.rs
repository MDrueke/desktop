//! Smart mailboxes in the window (`smart_mailboxes.rs`): opening one, how many unread each
//! has, and the sheet one is made or changed in.

use super::color_rule_sheet::{RuleSheetNext, RuleSheetPrev, rule_error};
use super::menus::{MENU_MARGIN, account_list};
use super::settings_keys::{Keyed as _, ListChoose, ListDown, ListUp, Stops};
use super::settings_window::{
    ChoiceAnchor, ChoiceAnchorPlace, OptionState, list_field, list_field_width, list_left,
    list_place, list_size, option_row, switch,
};
use super::*;
use crate::smart_mailboxes::{self, About, Condition, Field, How, SmartMailbox, State};
use gpui::ScrollHandle;
use nimbra_core::query::{Flag, Group, Term, What};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

const SHEET_W: f32 = 640.;
/// The widest it gets, in a language whose words for a condition are long.
const SHEET_MOST: f32 = 760.;
const SHEET_PAD: f32 = 16.;
const SHEET_GAP: f32 = 14.;
const SHEET_MARGIN: f32 = 8.;
const FIELD_H: f32 = 30.;
const VALUE_W: f32 = 170.;
/// The least a condition's lists and its value narrow to, in a small window.
const PART_LEAST: f32 = 90.;
/// What a condition's row takes in the sheet beside its lists and value: the sheet's edges,
/// the two buttons and the gaps.
const ROW_CHROME: f32 = 2. * (SHEET_PAD + 1.) + 2. * FIELD_H + 4. * 6.;
/// How long after a change the unread are counted again: once for a burst of them.
const COUNT_AFTER: Duration = Duration::from_millis(400);
/// And how many times what the last count took is left to pass before the next.
const COUNT_REST: u32 = 20;
/// The most unread rows looked at in each of a mailbox's searches: past it, its number is
/// no longer read as one.
const MOST_COUNTED: usize = 1000;

impl Field {
    pub(super) fn name(self) -> SharedString {
        match self {
            Field::Message => t!("smart-field-message"),
            Field::From => t!("smart-field-from"),
            Field::Recipient => t!("smart-field-recipient"),
            Field::Subject => t!("smart-field-subject"),
            Field::Received => t!("smart-field-received"),
            Field::Account => t!("smart-field-account"),
            Field::Flagged => t!("smart-field-flagged"),
            Field::Unflagged => t!("smart-field-unflagged"),
            Field::Read => t!("smart-field-read"),
            Field::Unread => t!("smart-field-unread"),
            Field::InMailbox => t!("smart-field-in-mailbox"),
            Field::NotInMailbox => t!("smart-field-not-in-mailbox"),
            Field::Attachments => t!("smart-field-attachments"),
            Field::AttachmentName => t!("smart-field-attachment-name"),
        }
    }
}

/// What the value chosen for a condition is called: a mailbox every account has goes by its
/// name in the app's language, a label or an account by its own.
pub(super) fn chosen_name(field: Field, value: &str) -> SharedString {
    match value {
        _ if field == Field::Account => value.to_string().into(),
        "Inbox" => t!("app-view-inbox"),
        "Sent" => t!("app-view-sent"),
        "Drafts" => t!("app-view-drafts"),
        "Trash" => t!("app-view-trash"),
        "Spam" => t!("app-view-spam"),
        _ => value.to_string().into(),
    }
}

/// A condition in words, as the sheet has them.
pub(super) fn condition_words(condition: &Condition) -> String {
    let field = condition.field;
    let mut words = vec![field.name().to_string()];
    if !field.hows().is_empty() {
        words.push(condition.how.name().to_string());
    }
    if condition.has_value() {
        words.push(match field.chosen() {
            true => chosen_name(field, &condition.value).into(),
            false => condition.value.clone(),
        });
        if field == Field::Received {
            words.push(t!("smart-days").to_string());
        }
    }
    words.join(" ")
}

/// How wide the sheet is, and the lists of its conditions: as wide as their words, with room
/// left for the value. Past `SHEET_MOST` both lists give way alike, their words cut short.
fn widths((field, how): (f32, f32)) -> (f32, (f32, f32)) {
    let beside = ROW_CHROME + VALUE_W;
    let sheet = (field + how + beside).clamp(SHEET_W, SHEET_MOST);
    let fit = ((sheet - beside) / (field + how)).min(1.);
    (sheet, (field * fit, how * fit))
}

impl How {
    pub(super) fn name(self) -> SharedString {
        match self {
            How::Contains => t!("smart-how-contains"),
            How::ContainsNot => t!("smart-how-contains-not"),
            How::Begins => t!("smart-how-begins"),
            How::Ends => t!("smart-how-ends"),
            How::Is => t!("smart-how-is"),
            How::IsNot => t!("smart-how-is-not"),
            How::Today => t!("smart-how-today"),
            How::Within => t!("smart-how-within"),
            How::NotWithin => t!("smart-how-not-within"),
        }
    }
}

/// What the open smart mailbox said of its rows, by their account then their key.
#[derive(Default)]
pub(super) struct Judged(HashMap<String, HashMap<String, JudgedRow>>);

/// A row as it was judged.
struct JudgedRow {
    timestamp_ms: i64,
    messages: usize,
    loaded: bool,
    /// How many labels its account had: one it is named by may come after it.
    known_labels: usize,
    unread: bool,
    starred: bool,
    labels: Vec<String>,
    taken: bool,
}

impl JudgedRow {
    /// Whether what was said of the row still goes for it as it is now.
    fn stands(&self, mail: &Mail, known_labels: usize) -> bool {
        self.timestamp_ms == mail.timestamp_ms
            && self.messages == mail.message_count
            && self.loaded == mail.loaded
            && self.known_labels == known_labels
            && (self.taken
                || self.unread == mail.unread
                    && self.starred == mail.starred
                    && self.labels == mail.labels)
    }
}

/// The count of the smart mailboxes' unread.
#[derive(Default)]
pub(super) struct Counting {
    /// What there was to count at the last change (`follow_smart_counts`).
    seen: [u64; 7],
    /// Of the count under way, or about to be.
    stop: Option<StopOnDrop>,
    /// Something changed since it began.
    again: bool,
    took: Duration,
}

impl Counting {
    fn under_way(&self) -> bool {
        self.stop.is_some()
    }
}

#[derive(Default)]
struct StopOnDrop(Arc<AtomicBool>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

type Counted = (
    String,
    String,
    Vec<String>,
    Arc<nimbra_core::mailstore::MailStore>,
);

/// How many unread each smart mailbox has in the kept mail of `accounts` (id, address, own
/// addresses, kept mail). Blocking (disk).
fn count_unread(
    mailboxes: &[SmartMailbox],
    accounts: &[Counted],
    labels: &LabelIds,
) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for mailbox in mailboxes {
        let searches = mailbox.searches();
        if searches.is_empty() || !searches.iter().all(nimbra_core::mailstore::can_search) {
            continue;
        }
        let mut unread = HashSet::new();
        let asked = accounts.iter().filter(|(_, email, ..)| mailbox.asks(email));
        for (id, email, own, db) in asked {
            let label = |name: &str| labels.id(Some(id), name);
            for search in &searches {
                let mut search = kept::searchable(search);
                search.groups.push(Group(vec![Term {
                    not: false,
                    what: What::Is(Flag::Unread),
                }]));
                let rows = db.search(&search, MOST_COUNTED, label).unwrap_or_default();
                let taken = rows.into_iter().filter(|row| {
                    let about = About {
                        account: email,
                        own,
                        state: State::of(row),
                        label: &label,
                    };
                    mailbox.takes(row, &about) != Some(false)
                });
                unread.extend(taken.filter_map(|row| Some((id.as_str(), row.id?))));
            }
        }
        counts.insert(mailbox.id.clone(), unread.len());
    }
    counts
}

/// A place the keyboard can be in the sheet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stop {
    Name,
    Match,
    Field(usize),
    How(usize),
    Value(usize),
    Remove(usize),
    Add(usize),
    Trash,
    Sent,
    Cancel,
    Submit,
}

impl Stop {
    fn id(self) -> gpui::ElementId {
        match self {
            Stop::Name => "smart-name".into(),
            Stop::Match => "smart-match".into(),
            Stop::Field(id) => ("smart-field", id).into(),
            Stop::How(id) => ("smart-how", id).into(),
            Stop::Value(id) => ("smart-value", id).into(),
            Stop::Remove(id) => ("smart-remove", id).into(),
            Stop::Add(id) => ("smart-add", id).into(),
            Stop::Trash => "smart-trash".into(),
            Stop::Sent => "smart-sent".into(),
            Stop::Cancel => "smart-cancel".into(),
            Stop::Submit => "smart-submit".into(),
        }
    }
}

/// A condition as it is being set up.
struct Line {
    /// Its own as long as the sheet is open, whichever are removed.
    id: usize,
    field: Field,
    how: How,
    text: Entity<TextInput>,
    chosen: String,
    _events: gpui::Subscription,
}

impl Line {
    fn condition(&self, cx: &App) -> Condition {
        Condition {
            field: self.field,
            how: self.how,
            value: if self.field.chosen() {
                self.chosen.clone()
            } else {
                self.text.read(cx).text().trim().to_string()
            },
        }
    }
}

/// The list open under a field.
struct OpenList {
    of: Stop,
    options: Vec<SharedString>,
    /// What each option of a value is kept as; none for the other lists.
    values: Vec<String>,
    picked: Option<usize>,
    at: usize,
    field: ChoiceAnchorPlace,
    window: (f32, f32),
    focus: FocusHandle,
    scroll: ScrollHandle,
}

pub(super) struct SmartSheet {
    editing: Option<String>,
    name: Entity<TextInput>,
    any: bool,
    lines: Vec<Line>,
    next: usize,
    trash: bool,
    sent: bool,
    /// Drawn over Settings, not over the main window.
    in_settings: bool,
    list: Option<OpenList>,
    places: Rc<RefCell<HashMap<Stop, ChoiceAnchor>>>,
    stops: Stops,
    _name_events: gpui::Subscription,
}

impl SmartSheet {
    fn focus(&self, stop: Stop, cx: &mut App) -> FocusHandle {
        let input = match stop {
            Stop::Name => Some(&self.name),
            Stop::Value(id) => self
                .line(id)
                .filter(|line| !line.field.chosen())
                .map(|line| &line.text),
            _ => None,
        };
        match input {
            Some(input) => input.read(cx).focus_handle(cx),
            None => self.stops.handle(stop.id(), cx),
        }
    }

    fn line(&self, id: usize) -> Option<&Line> {
        self.lines.iter().find(|line| line.id == id)
    }

    /// The mailbox as set up, whether or not it can be kept yet.
    fn mailbox(&self, cx: &App) -> SmartMailbox {
        SmartMailbox {
            id: self.editing.clone().unwrap_or_default(),
            name: self.name.read(cx).text().trim().to_string(),
            any: self.any,
            conditions: self.lines.iter().map(|line| line.condition(cx)).collect(),
            trash: self.trash,
            sent: self.sent,
        }
    }

    /// Whether it can be kept as it is set up.
    fn savable(&self, cx: &App) -> bool {
        let mailbox = self.mailbox(cx);
        mailbox.ready() && mailbox.fits()
    }

    fn order(&self, cx: &App) -> Vec<Stop> {
        let mut order = vec![Stop::Name, Stop::Match];
        for line in &self.lines {
            order.push(Stop::Field(line.id));
            if !line.field.hows().is_empty() {
                order.push(Stop::How(line.id));
            }
            if line.condition(cx).has_value() {
                order.push(Stop::Value(line.id));
            }
            if self.lines.len() > 1 {
                order.push(Stop::Remove(line.id));
            }
            order.push(Stop::Add(line.id));
        }
        order.extend([Stop::Trash, Stop::Sent, Stop::Cancel]);
        if self.savable(cx) {
            order.push(Stop::Submit);
        }
        order
    }
}

impl Nimbra {
    /// The smart mailbox shown: the one opened, while its search is what is listed.
    pub(super) fn smart_shown(&self) -> Option<&SmartMailbox> {
        self.smart_open
            .as_ref()
            .filter(|(_, query)| self.mailbox.base() == View::Search && self.query == *query)
            .map(|(mailbox, _)| mailbox)
    }

    /// Whether the open smart mailbox lists `mail`; true with none open. The sample has no
    /// server that found it first: only what is sure is listed there.
    ///
    /// Asked of every row several times a frame: each is judged once, then again only when it
    /// changes. One listed is judged by its state then, so that reading it under "Message is
    /// unread" leaves it there until the mailbox is opened again.
    pub(super) fn smart_takes(&self, mail: &Mail) -> bool {
        let Some(mailbox) = self.smart_shown() else {
            return true;
        };
        let account = self.account_of(mail);
        let key = message_window::key(mail);
        let labels = self.labels_of(account).len();
        let mut judged = self.smart_judged.borrow_mut();
        let known = judged.0.get(account).and_then(|rows| rows.get(key));
        if let Some(row) = known.filter(|row| row.stands(mail, labels)) {
            return row.taken;
        }
        let listed = known.filter(|row| row.taken).map(|row| State {
            unread: row.unread,
            starred: row.starred,
            labels: &row.labels,
        });
        let state = listed.unwrap_or_else(|| State::of(&mail.row));
        let row = JudgedRow {
            timestamp_ms: mail.timestamp_ms,
            messages: mail.message_count,
            loaded: mail.loaded,
            known_labels: labels,
            unread: state.unread,
            starred: state.starred,
            labels: state.labels.to_vec(),
            taken: self.smart_matches(mailbox, mail, state),
        };
        let taken = row.taken;
        let rows = judged.0.entry(account.to_string()).or_default();
        rows.insert(key.to_string(), row);
        taken
    }

    fn smart_matches(&self, mailbox: &SmartMailbox, mail: &Mail, state: State) -> bool {
        let account = self.account_of(mail);
        let labels = self.labels_of(account);
        let own = self.own_addresses(account);
        let email = self.account_email(account);
        let taken = mailbox.takes(
            &mail.row,
            &About {
                account: &email,
                own: &own,
                state,
                label: &|name| {
                    labels
                        .iter()
                        .find(|l| l.name.eq_ignore_ascii_case(name))
                        .map(|l| l.id.clone())
                },
            },
        );
        if self.is_demo() {
            taken == Some(true)
        } else {
            taken != Some(false)
        }
    }

    /// The address of the account `id`, as a condition on the account names it.
    fn account_email(&self, id: &str) -> String {
        self.account_ref(id)
            .map_or_else(|| self.account.to_string(), |a| a.email.clone())
    }

    /// Lists a smart mailbox: its search, in every account it can take mail of.
    pub(super) fn open_smart(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(mailbox) = smart_mailboxes::all().into_iter().find(|m| m.id == id) {
            self.list_smart(mailbox, false, cx);
        }
    }

    /// Lists only the unread of the smart mailbox shown, or all of it again. All its unread,
    /// not those among the rows listed: they are searched for. False with none shown.
    pub(super) fn list_smart_unread(&mut self, unread: bool, cx: &mut Context<Self>) -> bool {
        let Some(mailbox) = self.smart_shown().filter(|_| !self.is_demo()).cloned() else {
            return false;
        };
        self.list_smart(mailbox, unread, cx);
        true
    }

    fn list_smart(&mut self, mailbox: SmartMailbox, unread: bool, cx: &mut Context<Self>) {
        let mut asked = (self.settings.space_accounts())
            .filter(|account| mailbox.asks(&account.email))
            .map(|account| account.id.clone());
        let one = match (asked.next(), asked.next()) {
            (Some(one), None) => Some(one),
            _ if self.several_accounts() => None,
            _ => Some(self.account_id.clone()),
        };
        drop(asked);
        self.finder_scope = Some(one.map_or(finder::Scope::All, finder::Scope::Account));
        self.search_anywhere = false;
        let mut search = mailbox.search();
        if unread {
            search.push_str(smart_mailboxes::UNREAD);
        }
        self.smart_judged.take();
        // Known first: the sample's list is worked out as the search runs.
        self.smart_open = Some((mailbox, self.asked_for(&search)));
        self.search_unkept(&search, None, cx);
        self.unread_only = unread;
        // All its unread are asked for: with none, Unread stays and says so.
        self.unread_held = None;
        self.unread_idled = None;
        self.unread_in = unread.then(|| (self.account_id.clone(), self.mailbox));
    }

    /// The smart mailboxes were read or changed: the one open is listed again as it now is.
    pub(super) fn smart_changed(&mut self, cx: &mut Context<Self>) {
        self.refresh_smart_counts(cx);
        if let Some(open) = self.smart_shown().cloned() {
            match smart_mailboxes::all().into_iter().find(|m| m.id == open.id) {
                Some(now) if now != open => self.open_smart(&now.id, cx),
                Some(_) => {}
                None => self.clear_search(cx),
            }
        }
        self.notify_sidebar(cx);
        cx.notify();
    }

    /// Counts them again when something they count may have changed. Called at every change of
    /// the window: it only compares a few numbers.
    pub(super) fn follow_smart_counts(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() || !smart_mailboxes::any() {
            return;
        }
        let unread = |counts: &HashMap<String, (u32, u32)>| {
            counts.values().map(|(unread, _)| u64::from(*unread)).sum()
        };
        let inboxes = self.account_unread.values().map(|n| u64::from(*n));
        let others: u64 = self.account_counts.values().map(unread).sum();
        let shown: u64 = unread(&self.counts);
        let labels: usize = self.account_labels.values().map(Vec::len).sum();
        let seen = [
            self.changes_seen(),
            inboxes.sum(),
            others,
            shown,
            (labels + self.labels.len()) as u64,
            self.dbs.len() as u64,
            crate::glide::key_of(self.settings.active_space_id()),
        ];
        if self.smart_counting.seen != seen {
            self.smart_counting.seen = seen;
            self.count_smart(false, cx);
        }
    }

    /// Counts each smart mailbox's unread in the kept mail, now that one was made or changed.
    pub(super) fn refresh_smart_counts(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            self.smart_counts = smart_mailboxes::all()
                .iter()
                .map(|mailbox| {
                    let unread = (self.mails.iter().zip(&self.done))
                        .filter(|(mail, done)| {
                            !**done
                                && mail.unread
                                && self.smart_matches(mailbox, mail, State::of(&mail.row))
                        })
                        .count();
                    (mailbox.id.clone(), unread)
                })
                .collect();
            return;
        }
        self.count_smart(true, cx);
    }

    /// Counts them off the main thread, one count at a time. `changed`: the mailboxes did, so
    /// what is being counted is of no use; otherwise a change of the mail waits for the count
    /// under way, and for a while in proportion to what the last one took: a long sync never
    /// has it counting all along. One the kept mail cannot answer shows no number.
    fn count_smart(&mut self, changed: bool, cx: &mut Context<Self>) {
        if self.smart_counting.under_way() && !changed {
            self.smart_counting.again = true;
            return;
        }
        let mailboxes = smart_mailboxes::all();
        // Dropped, the one before stops where it is.
        let stop = StopOnDrop::default();
        let stopped = stop.0.clone();
        self.smart_counting.stop = Some(stop);
        if mailboxes.is_empty() {
            self.smart_counting = Counting::default();
            self.smart_counts.clear();
            return;
        }
        let wait = COUNT_AFTER.max(if changed {
            Duration::ZERO
        } else {
            self.smart_counting.took * COUNT_REST
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let asked = this.update(cx, |this, _| {
                if stopped.load(Ordering::SeqCst) {
                    return None;
                }
                // What changes from here on is for the next.
                this.smart_counting.again = false;
                let ids = this.settings.space_accounts().map(|a| a.id.clone());
                let accounts: Vec<_> = ids
                    .filter_map(|id| {
                        let db = this.db_of(&id)?;
                        let (email, own) = (this.account_email(&id), this.own_addresses(&id));
                        Some((id, email, own, db))
                    })
                    .collect();
                Some((accounts, this.label_ids()))
            });
            let Ok(Some((accounts, labels))) = asked else {
                return;
            };
            let flag = stopped.clone();
            let (counts, took) = cx
                .background_spawn(async move {
                    let began = std::time::Instant::now();
                    let counts = nimbra_core::quota::unless(&flag, || {
                        count_unread(&mailboxes, &accounts, &labels)
                    });
                    (counts, began.elapsed())
                })
                .await;
            this.update(cx, |this, cx| {
                if stopped.load(Ordering::SeqCst) {
                    return;
                }
                let again = this.smart_counting.again;
                this.smart_counting.stop = None;
                this.smart_counting.took = took;
                if this.smart_counts != counts {
                    this.smart_counts = counts;
                    this.notify_sidebar(cx);
                    cx.notify();
                }
                if again {
                    this.count_smart(false, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The menu of the smart mailbox at place `at`, by a right-click there or a key on it.
    pub(super) fn open_smart_menu(
        &mut self,
        at: usize,
        place: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_at = (from_screen(place.x), from_screen(place.y));
        // A second right-click opens it again, never just closes it.
        self.menu_dismissed = None;
        self.toggle_menu(Menu::Smart(at), window, cx);
    }

    /// Delete, from its menu. No mail goes with it, so nothing is asked.
    pub(super) fn delete_smart(&mut self, id: &str, cx: &mut Context<Self>) {
        smart_mailboxes::change(|list| list.retain(|m| m.id != id));
        self.smart_changed(cx);
    }

    /// The sheet is open in the main window (not in Settings).
    pub(super) fn smart_sheet_here(&self) -> bool {
        self.smart_sheet.as_ref().is_some_and(|s| !s.in_settings)
    }

    /// The sheet is open in Settings.
    pub(super) fn smart_sheet_in_settings(&self) -> bool {
        self.smart_sheet.as_ref().is_some_and(|s| s.in_settings)
    }

    /// What a new smart mailbox starts from: the mail from whoever sent the selected
    /// conversation (or, for one of the user's own, from whom it went to), under their name.
    /// With none selected, a line to fill in.
    fn new_smart(&self) -> SmartMailbox {
        let sender = self.targets().first().and_then(|&row| {
            let address = self.sender_address_at(row)?;
            let mail = &self.mails[row];
            let theirs = mail.sender_address.trim().eq_ignore_ascii_case(&address);
            let name = Some(mail.sender.trim())
                .filter(|name| theirs && !name.is_empty())
                .unwrap_or(&address)
                .to_string();
            Some((name, address))
        });
        let Some((name, address)) = sender else {
            return blank();
        };
        let from = Condition {
            value: address,
            ..Condition::blank(Field::From)
        };
        SmartMailbox {
            name,
            conditions: vec![from],
            ..blank()
        }
    }

    /// The sheet, on the smart mailbox `id` or a new one (`new_smart`).
    pub(super) fn open_smart_sheet(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        let mailbox = (id.and_then(smart_mailboxes::with_id)).unwrap_or_else(|| self.new_smart());
        self.pending_focus = Some(self.show_smart_sheet(mailbox, false, cx));
        self.close_menu_window(cx);
        self.mail_views.hide();
    }

    /// The sheet over Settings, on the smart mailbox `id` or a blank one: what is selected in
    /// the main window is not in sight there. The focus of its name, for that window to take.
    pub(super) fn open_smart_sheet_in_settings(
        &mut self,
        id: Option<String>,
        cx: &mut Context<Self>,
    ) -> FocusHandle {
        let mailbox = id.and_then(smart_mailboxes::with_id).unwrap_or_else(blank);
        // In place of the one in the main window, whose keys go back to the list.
        if self.smart_sheet_here() {
            self.pending_focus = Some(self.focus.clone());
        }
        self.show_smart_sheet(mailbox, true, cx)
    }

    fn show_smart_sheet(
        &mut self,
        mailbox: SmartMailbox,
        in_settings: bool,
        cx: &mut Context<Self>,
    ) -> FocusHandle {
        let t = self.theme();
        let name = cx.new(|cx| {
            let mut input = TextInput::translated(cx, || t!("smart-name-hint"), t.faint, t.violet);
            input.set_label(t!("smart-name"));
            input.fit_text();
            input.set(mailbox.name.clone(), usize::MAX, cx);
            if mailbox.id.is_empty() {
                // A name proposed: typing takes its place.
                input.select_all_text(cx);
            }
            input
        });
        let events = smart_input_events(&name, cx);
        let lines: Vec<_> = mailbox
            .conditions
            .into_iter()
            .enumerate()
            .map(|(n, condition)| self.smart_line(n, condition, cx))
            .collect();
        let sheet = SmartSheet {
            editing: Some(mailbox.id).filter(|id| !id.is_empty()),
            name,
            any: mailbox.any,
            next: lines.len(),
            lines,
            trash: mailbox.trash,
            sent: mailbox.sent,
            in_settings,
            list: None,
            places: Rc::default(),
            stops: Stops::new(),
            _name_events: events,
        };
        let focus = sheet.focus(Stop::Name, cx);
        self.smart_sheet = Some(sheet);
        cx.notify();
        focus
    }

    fn smart_line(&self, id: usize, condition: Condition, cx: &mut Context<Self>) -> Line {
        let t = self.theme();
        let (typed, chosen) = if condition.field.chosen() {
            (String::new(), condition.value)
        } else {
            (condition.value, String::new())
        };
        let text = cx.new(|cx| {
            let mut input = TextInput::translated(cx, || t!("smart-value-hint"), t.faint, t.violet);
            input.set_label(t!("smart-value"));
            input.fit_text();
            input.set(typed, usize::MAX, cx);
            input
        });
        Line {
            id,
            field: condition.field,
            how: condition.how,
            _events: smart_input_events(&text, cx),
            text,
            chosen,
        }
    }

    #[cfg(test)]
    pub(super) fn smart_sheet_mailbox(&self, cx: &App) -> SmartMailbox {
        self.smart_sheet.as_ref().expect("the sheet").mailbox(cx)
    }

    /// Closes the sheet, keeping nothing. Settings gives its own keys back
    /// (`SettingsWindow::follow_smart_sheet`).
    pub(super) fn close_smart_sheet(&mut self, cx: &mut Context<Self>) {
        if self.smart_sheet_here() {
            self.pending_focus = Some(self.focus.clone());
        }
        self.smart_sheet = None;
        cx.notify();
    }

    /// The keys in the sheet again, on its name, in the window it is open in.
    pub(super) fn smart_keys_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.smart_focus(Stop::Name, window, cx);
    }

    fn submit_smart_sheet(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.smart_sheet else {
            return;
        };
        let mut mailbox = sheet.mailbox(cx);
        if !mailbox.ready() || !mailbox.fits() {
            return;
        }
        let new = sheet.editing.is_none();
        let here = !sheet.in_settings;
        if new {
            mailbox.id = smart_mailboxes::new_id();
        }
        let id = mailbox.id.clone();
        self.close_smart_sheet(cx);
        smart_mailboxes::change(|list| match list.iter_mut().find(|m| m.id == mailbox.id) {
            Some(kept) => *kept = mailbox,
            None => list.push(mailbox),
        });
        self.smart_changed(cx);
        if new && here {
            self.open_smart(&id, cx);
        }
    }

    /// Adds a condition like the one with id `after`, under it.
    fn smart_add(&mut self, after: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.smart_sheet else {
            return;
        };
        let id = sheet.next;
        let like = sheet.line(after);
        let blank = Condition {
            how: like.map_or(How::Contains, |line| line.how),
            ..Condition::blank(like.map_or(Field::Recipient, |line| line.field))
        };
        let line = self.smart_line(id, blank, cx);
        if let Some(sheet) = &mut self.smart_sheet {
            sheet.next += 1;
            let at = sheet.lines.iter().position(|l| l.id == after);
            sheet
                .lines
                .insert(at.map_or(sheet.lines.len(), |at| at + 1), line);
        }
        self.smart_focus(Stop::Value(id), window, cx);
    }

    fn smart_remove(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.smart_sheet else {
            return;
        };
        let Some(at) = sheet.lines.iter().position(|line| line.id == id) else {
            return;
        };
        if sheet.lines.len() < 2 {
            return;
        }
        sheet.lines.remove(at);
        let to = sheet.lines[at.min(sheet.lines.len() - 1)].id;
        self.smart_focus(Stop::Field(to), window, cx);
    }

    fn smart_focus(&mut self, to: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.smart_sheet else {
            return;
        };
        // A condition with nothing to type has no such place.
        let to = if sheet.order(cx).contains(&to) {
            to
        } else {
            match to {
                Stop::Value(id) | Stop::How(id) => Stop::Field(id),
                _ => Stop::Name,
            }
        };
        window.focus(&sheet.focus(to, cx), cx);
        sheet.stops.reveal();
        cx.notify();
    }

    fn smart_step(&mut self, from: Stop, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.smart_sheet else {
            return;
        };
        let order = sheet.order(cx);
        let at = order.iter().position(|s| *s == from).unwrap_or(0) as isize;
        let to = order[(at + by).rem_euclid(order.len() as isize) as usize];
        crate::ui::set_keyboard_focus(true);
        self.smart_focus(to, window, cx);
    }

    /// What there is to choose for `field`, as a condition keeps it (`chosen_name`).
    fn smart_choices(&self, field: Field) -> Vec<String> {
        if field == Field::Account {
            let accounts: Vec<_> = (self.settings.accounts.iter())
                .map(|a| a.email.clone())
                .collect();
            return if accounts.is_empty() {
                vec![self.account.to_string()]
            } else {
                accounts
            };
        }
        let mut names: Vec<String> = smart_mailboxes::PLACES.map(String::from).to_vec();
        let accounts = self.settings.accounts.iter().map(|a| a.id.as_str());
        let labels = accounts.map(|id| (id, self.labels_of(id)));
        names.extend(
            nimbra_core::listing::labels_by_name(labels)
                .into_iter()
                .map(|label| label.name),
        );
        names
    }

    fn smart_list_open(&mut self, of: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.smart_sheet else {
            return;
        };
        let line = match of {
            Stop::Field(id) | Stop::How(id) | Stop::Value(id) => sheet.line(id),
            _ => None,
        };
        let mut values = Vec::new();
        let (options, picked): (Vec<SharedString>, _) = match (of, line) {
            (Stop::Match, _) => (
                vec![t!("smart-any"), t!("smart-all")],
                Some(usize::from(!sheet.any)),
            ),
            (Stop::Field(_), Some(line)) => (
                Field::ALL.map(Field::name).to_vec(),
                Field::ALL.iter().position(|f| *f == line.field),
            ),
            (Stop::How(_), Some(line)) => {
                let hows = line.field.hows();
                (
                    hows.iter().map(|how| how.name()).collect(),
                    hows.iter().position(|how| *how == line.how),
                )
            }
            (Stop::Value(_), Some(line)) => {
                values = self.smart_choices(line.field);
                // One that is no longer there is still there to keep.
                if !line.chosen.is_empty() && !values.contains(&line.chosen) {
                    values.insert(0, line.chosen.clone());
                }
                (
                    values
                        .iter()
                        .map(|value| chosen_name(line.field, value))
                        .collect(),
                    values.iter().position(|value| *value == line.chosen),
                )
            }
            _ => return,
        };
        let field = sheet
            .places
            .borrow()
            .get(&of)
            .map(|place| place.get())
            .unwrap_or_default();
        let size = window.viewport_size();
        let list = OpenList {
            of,
            options,
            values,
            picked,
            at: picked.unwrap_or(0),
            field,
            window: (from_screen(size.width), from_screen(size.height)),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        };
        list.scroll.scroll_to_item(list.at);
        window.focus(&list.focus, cx);
        if let Some(sheet) = &mut self.smart_sheet {
            sheet.list = Some(list);
        }
        cx.notify();
    }

    fn smart_list_step(&mut self, by: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        if let Some(list) = self.smart_sheet.as_mut().and_then(|s| s.list.as_mut()) {
            list.at = (list.at.saturating_add_signed(by)).min(list.options.len().saturating_sub(1));
            list.scroll.scroll_to_item(list.at);
            cx.notify();
        }
    }

    fn smart_list_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Stop> {
        let of = self.smart_sheet.as_mut()?.list.take()?.of;
        self.smart_focus(of, window, cx);
        Some(of)
    }

    fn smart_list_choose(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.smart_sheet else {
            return;
        };
        let Some(list) = sheet.list.take() else {
            return;
        };
        let line = match list.of {
            Stop::Field(id) | Stop::How(id) | Stop::Value(id) => {
                sheet.lines.iter_mut().find(|line| line.id == id)
            }
            _ => None,
        };
        match (list.of, line) {
            (Stop::Match, _) => sheet.any = at == 0,
            (Stop::Field(_), Some(line)) => {
                if let Some(field) = Field::ALL.get(at).filter(|f| **f != line.field) {
                    line.field = *field;
                    line.chosen.clear();
                    // The way it matched stays where the new one has it too.
                    if !field.hows().contains(&line.how) {
                        line.how = Condition::blank(*field).how;
                    }
                }
            }
            (Stop::How(_), Some(line)) => {
                if let Some(how) = line.field.hows().get(at) {
                    line.how = *how;
                }
            }
            (Stop::Value(_), Some(line)) => {
                if let Some(value) = list.values.get(at) {
                    line.chosen = value.clone();
                }
            }
            _ => {}
        }
        self.smart_focus(list.of, window, cx);
    }

    /// `el` as the sheet's place `stop`, for Tab.
    fn smart_keys(&self, el: Stateful<Div>, stop: Stop, cx: &Context<Self>) -> Stateful<Div> {
        el.key_context("RuleSheetStop")
            .on_action(cx.listener(move |this, _: &RuleSheetNext, window, cx| {
                this.smart_step(stop, 1, window, cx)
            }))
            .on_action(cx.listener(move |this, _: &RuleSheetPrev, window, cx| {
                this.smart_step(stop, -1, window, cx)
            }))
    }

    fn smart_combo(
        &self,
        t: &Theme,
        sheet: &SmartSheet,
        stop: Stop,
        name: SharedString,
        words: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let chosen = words.is_some();
        let words = words.unwrap_or_else(|| t!("smart-choose"));
        let place = sheet.places.borrow_mut().entry(stop).or_default().clone();
        let shown = div().flex_1().min_w(dp(0.)).truncate().child(words.clone());
        list_field(t, stop.id(), sheet.stops.get(stop.id(), cx), shown, place)
            .aria_label(name)
            .aria_value(words)
            .aria_expanded(sheet.list.as_ref().is_some_and(|list| list.of == stop))
            .map(|d| self.smart_keys(d, stop, cx))
            .text_color(if chosen { t.text } else { t.text3 })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.smart_list_open(stop, window, cx);
            }))
            .into_any_element()
    }

    fn smart_input(
        &self,
        t: &Theme,
        sheet: &SmartSheet,
        stop: Stop,
        input: &Entity<TextInput>,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focus = sheet.focus(stop, cx);
        let radius = if height < 36. { 8. } else { 10. };
        div()
            .capture_action(cx.listener(move |this, _: &crate::input::Tab, window, cx| {
                cx.stop_propagation();
                this.smart_step(stop, 1, window, cx);
            }))
            .capture_action(
                cx.listener(move |this, _: &crate::input::BackTab, window, cx| {
                    cx.stop_propagation();
                    this.smart_step(stop, -1, window, cx);
                }),
            )
            .h(dp(height))
            .flex()
            .flex_none()
            .items_center()
            .px(dp(12.))
            .rounded(dp(radius))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .when(height < 36., |d| d.text_size(dp(12.5)))
            .relative()
            .child(div().w_full().child(input.clone()))
            .child(sheet.stops.reveal_for(&focus, radius, t))
            .into_any_element()
    }

    /// The − or + at a condition's end.
    fn smart_line_button(
        &self,
        t: &Theme,
        sheet: &SmartSheet,
        stop: Stop,
        n: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let remove = matches!(stop, Stop::Remove(_));
        let off = remove && sheet.lines.len() < 2;
        let (glyph, words) = if remove {
            ("minus", t!("smart-remove", n = n))
        } else {
            ("plus", t!("smart-add"))
        };
        crate::ui::icon_button(t, glyph)
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .id(stop.id())
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, words, "")
            .aria_disabled(off)
            .when(off, |d| d.opacity(0.4).cursor_default())
            .map(|d| self.smart_keys(d, stop, cx))
            .stop(sheet.stops.get(stop.id(), cx), t)
            .press(t)
            .on_click(cx.listener(move |this, _, window, cx| match stop {
                Stop::Remove(id) => this.smart_remove(id, window, cx),
                Stop::Add(id) => this.smart_add(id, window, cx),
                _ => {}
            }))
            .into_any_element()
    }

    fn smart_line_view(
        &self,
        t: &Theme,
        sheet: &SmartSheet,
        (n, line): (usize, &Line),
        (field_w, how_w): (f32, f32),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = line.id;
        let condition = line.condition(cx);
        let field = self.smart_combo(
            t,
            sheet,
            Stop::Field(id),
            t!("smart-field"),
            Some(line.field.name()),
            cx,
        );
        let how = (!line.field.hows().is_empty()).then(|| {
            let how = self.smart_combo(
                t,
                sheet,
                Stop::How(id),
                t!("smart-how"),
                Some(line.how.name()),
                cx,
            );
            div().w(dp(how_w)).min_w(dp(PART_LEAST)).child(how)
        });
        let value = condition.has_value().then(|| {
            if line.field.chosen() {
                let chosen =
                    (!line.chosen.is_empty()).then(|| chosen_name(line.field, &line.chosen));
                self.smart_combo(t, sheet, Stop::Value(id), t!("smart-value"), chosen, cx)
            } else {
                self.smart_input(t, sheet, Stop::Value(id), &line.text, FIELD_H, cx)
            }
        });
        let days = line.field == Field::Received && condition.has_value();
        div()
            .id(("smart-condition", id))
            .role(gpui::Role::Group)
            .aria_label(t!("smart-condition-a11y", n = n))
            .w_full()
            .flex()
            .items_center()
            .gap(dp(6.))
            .child(div().w(dp(field_w)).min_w(dp(PART_LEAST)).child(field))
            .children(how)
            .child(
                div()
                    .flex_1()
                    .min_w(dp(if value.is_some() { PART_LEAST } else { 0. }))
                    .flex()
                    .items_center()
                    .gap(dp(8.))
                    .child(div().flex_1().min_w(dp(0.)).children(value))
                    .when(days, |d| d.child(meta(t!("smart-days"), t.text2))),
            )
            .child(self.smart_line_button(t, sheet, Stop::Remove(id), n, cx))
            .child(self.smart_line_button(t, sheet, Stop::Add(id), n, cx))
            .into_any_element()
    }

    /// A switch and its words, one thing to press.
    fn smart_switch(
        &self,
        t: &Theme,
        sheet: &SmartSheet,
        stop: Stop,
        words: SharedString,
        on: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(dp(12.))
            .child(div().text_size(dp(13.)).child(words.clone()))
            .child(
                switch(t, stop.id(), on)
                    .aria_label(words)
                    .map(|d| self.smart_keys(d, stop, cx))
                    .stop(sheet.stops.get(stop.id(), cx).pill(), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(sheet) = &mut this.smart_sheet {
                            match stop {
                                Stop::Trash => sheet.trash = !sheet.trash,
                                _ => sheet.sent = !sheet.sent,
                            }
                        }
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    pub(super) fn smart_sheet_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(sheet) = &self.smart_sheet else {
            return div().into_any_element();
        };
        let title = if sheet.editing.is_some() {
            t!("smart-title-edit")
        } else {
            t!("smart-title-new")
        };
        let mailbox = sheet.mailbox(cx);
        let fits = mailbox.fits();
        let unsavable = !(mailbox.ready() && fits);
        let too_long =
            (!fits).then(|| rule_error("smart-too-long", t!("smart-too-long"), t).flex_none());
        let wide = |words: Vec<SharedString>| list_field_width(&words, cx);
        let (sheet_w, columns) = widths((
            wide(Field::ALL.map(Field::name).to_vec()),
            wide(
                (Field::ALL.iter().flat_map(|field| field.hows()))
                    .map(|how| how.name())
                    .collect(),
            ),
        ));
        let any = if sheet.any {
            t!("smart-any")
        } else {
            t!("smart-all")
        };
        let match_w = wide(vec![t!("smart-any"), t!("smart-all")]);
        let combo = self.smart_combo(t, sheet, Stop::Match, t!("smart-match"), Some(any), cx);
        let matching = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(dp(8.))
            .text_size(dp(13.))
            .child(t!("smart-match-before"))
            .child(div().w(dp(match_w)).child(combo))
            .child(t!("smart-match-after"));
        let lines: Vec<_> = (sheet.lines.iter().enumerate())
            .map(|(n, line)| self.smart_line_view(t, sheet, (n + 1, line), columns, cx))
            .collect();
        let cancel = button(t, ButtonKind::Ghost, &t!("app-cancel"), None)
            .id(Stop::Cancel.id())
            .a11y_button(t!("app-cancel"))
            .map(|d| self.smart_keys(d, Stop::Cancel, cx))
            .stop(sheet.stops.get(Stop::Cancel.id(), cx).round(9.), t)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| this.close_smart_sheet(cx)))
            .into_any_element();
        let submit = button(t, ButtonKind::Primary, &t!("smart-save"), Some("↵"))
            .id(Stop::Submit.id())
            .a11y_button(t!("smart-save"))
            .map(|d| self.smart_keys(d, Stop::Submit, cx))
            .stop(sheet.stops.get(Stop::Submit.id(), cx).round(9.), t)
            .press_soft()
            .when(unsavable, |d| d.opacity(0.4).cursor_default())
            .aria_disabled(unsavable)
            .on_click(cx.listener(|this, _, _, cx| this.submit_smart_sheet(cx)))
            .into_any_element();
        let part = |el: AnyElement| div().flex_none().child(el);
        let parts = div()
            .id("smart-sheet-parts")
            .flex()
            .flex_col()
            .gap(dp(SHEET_GAP))
            .p(dp(SHEET_PAD))
            .min_h(dp(0.))
            .overflow_y_scroll()
            .track_scroll(&sheet.stops.scroll)
            .child(part(title_text(&title, 15., t.text).into_any_element()))
            .child(part(self.smart_input(
                t,
                sheet,
                Stop::Name,
                &sheet.name,
                36.,
                cx,
            )))
            .child(matching.flex_none())
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .gap(dp(8.))
                    .children(lines),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .gap(dp(10.))
                    .child(self.smart_switch(
                        t,
                        sheet,
                        Stop::Trash,
                        t!("smart-include-trash"),
                        sheet.trash,
                        cx,
                    ))
                    .child(self.smart_switch(
                        t,
                        sheet,
                        Stop::Sent,
                        t!("smart-include-sent"),
                        sheet.sent,
                        cx,
                    )),
            )
            .children(too_long)
            .child(crate::ui::dialog_buttons(None, [cancel, submit]).flex_none());
        let panel = div()
            .id("smart-sheet")
            .debug_selector(|| "smart-sheet".into())
            .role(gpui::Role::Dialog)
            .aria_label(title)
            .w(dp(sheet_w))
            .max_w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .rounded(dp(14.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.5 } else { 0.16 }),
                14.,
                36.,
                -6.,
            )])
            .own_press()
            .child(parts);
        div()
            .id("smart-sheet-outside")
            .absolute()
            .inset_0()
            .bg(t.scrim)
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(dp(SHEET_MARGIN))
            .child(panel)
            .children(self.smart_list_view(t, sheet, cx))
            .into_any_element()
    }

    /// The open list, over the sheet: a click beside it closes only the list.
    fn smart_list_view(
        &self,
        t: &Theme,
        sheet: &SmartSheet,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let list = sheet.list.as_ref()?;
        let name = match list.of {
            Stop::Match => t!("smart-match"),
            Stop::Field(_) => t!("smart-field"),
            Stop::How(_) => t!("smart-how"),
            _ => t!("smart-value"),
        };
        let (left, bottom, width, height) = list.field;
        let count = list.options.len();
        let names = list.options.iter().map(|words| words.as_ref());
        let (width, tall) = list_size(names, count, width, cx);
        let width = width.min(list.window.0 - 2. * SHEET_MARGIN);
        let (top, tall) = list_place((bottom - height, bottom), tall, (0., list.window.1));
        let left = list_left(left, width, (0., list.window.0));
        let marked = crate::ui::keyboard_focus().then_some(list.at);
        let options: Vec<_> = (list.options.iter().enumerate())
            .map(|(i, words)| {
                let state = OptionState {
                    picked: list.picked == Some(i),
                    at: i == list.at,
                    marked: marked == Some(i),
                };
                let shown = div().flex_1().min_w(dp(0.)).truncate().child(words.clone());
                option_row(
                    t,
                    ("smart-option", i),
                    words.clone(),
                    state,
                    [shown.into_any_element()],
                )
                .aria_position_in_set(i + 1)
                .aria_size_of_set(count)
                .own_press()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.smart_list_choose(i, window, cx);
                }))
            })
            .collect();
        let at = list.at;
        let card = account_list(t, &list.scroll, options)
            .id("smart-list")
            .role(gpui::Role::ListBox)
            .aria_label(name)
            .key_context("SettingsList RuleSheetStop")
            .track_focus(&list.focus)
            .on_action(cx.listener(|this, _: &ListUp, _, cx| this.smart_list_step(-1, cx)))
            .on_action(cx.listener(|this, _: &ListDown, _, cx| this.smart_list_step(1, cx)))
            .on_action(cx.listener(move |this, _: &ListChoose, window, cx| {
                this.smart_list_choose(at, window, cx)
            }))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                this.smart_list_close(window, cx);
            }))
            .on_action(cx.listener(|this, _: &RuleSheetNext, window, cx| {
                if let Some(of) = this.smart_list_close(window, cx) {
                    this.smart_step(of, 1, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &RuleSheetPrev, window, cx| {
                if let Some(of) = this.smart_list_close(window, cx) {
                    this.smart_step(of, -1, window, cx);
                }
            }));
        Some(
            div()
                .id("smart-list-outside")
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        cx.stop_propagation();
                        this.smart_list_close(window, cx);
                    }),
                )
                .child(
                    gpui::anchored()
                        .position(gpui::point(
                            to_screen(left - MENU_MARGIN),
                            to_screen(top - MENU_MARGIN),
                        ))
                        .child(
                            div()
                                .w(dp(width + 2. * MENU_MARGIN))
                                .h(dp(tall + 2. * MENU_MARGIN))
                                .child(card),
                        ),
                )
                .into_any_element(),
        )
    }
}

/// One to fill in.
fn blank() -> SmartMailbox {
    SmartMailbox {
        id: String::new(),
        name: String::new(),
        any: false,
        conditions: vec![Condition::blank(Field::Recipient)],
        trash: false,
        sent: false,
    }
}

/// Return saves, and what is typed may be what was missing to.
fn smart_input_events(input: &Entity<TextInput>, cx: &mut Context<Nimbra>) -> gpui::Subscription {
    cx.subscribe(input, |this, _, event: &InputEvent, cx| match event {
        InputEvent::Enter => this.submit_smart_sheet(cx),
        InputEvent::Changed => cx.notify(),
        _ => {}
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_condition_leaves_room_for_its_value_however_long_its_words() {
        for words in [(120., 90.), (200., 146.), (240., 200.), (420., 380.)] {
            let (sheet, (field, how)) = widths(words);
            assert!((SHEET_W..=SHEET_MOST).contains(&sheet));
            assert!(sheet - ROW_CHROME - field - how >= VALUE_W - 0.01);
        }
        assert_eq!(widths((200., 146.)), (SHEET_W, (200., 146.)));
    }
}

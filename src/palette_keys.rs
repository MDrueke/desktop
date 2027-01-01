//! A key of the user's own for a row of the command palette. ⌘↵ on the lit row waits for
//! the key to be typed, as Settings › Shortcuts does, and gives it to the row: a command's is
//! the one Settings has, and any other row (a mailbox, a label, an account, a Space) keeps
//! its own beside them in `shortcuts.json` (`shortcuts::ROW`).
//!
//! A quick action's is the one on its page in Settings, kept with it (`quick_actions`).
//!
//! A built-in mailbox is known by its name, not by whose it is: its key goes to every
//! account's under All inboxes, and to the shown account's elsewhere, as G then S does. A
//! label is known by its account and label id (a shared mailbox's folder by its shared group
//! and label id), so two accounts' labels by one name keep their own keys.

use gpui::{AnyWindowHandle, KeyBinding, Keystroke, Subscription, Task};

use super::palette::{PaletteMode, PaletteRow, PaletteRun};
use super::settings_window::{names_line, quick_with};
use super::*;
use crate::quick_actions;
use crate::shortcuts::{self, Overrides, ROW, Taken};

gpui::actions!(nimbra, [ChangeKey]);

/// Does what the palette's row with this id does (`Nimbra::row_id`).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = nimbra, no_json)]
pub struct RunPaletteRow(pub String);

/// The bar's key context.
pub(super) const PALETTE: &str = "Palette";

/// What the id of a quick action's row starts with, before the action's own.
const QUICK: &str = "quick-action:";

pub fn palette_key_bindings() -> Vec<KeyBinding> {
    vec![shortcuts::fixed(
        "secondary-enter",
        ChangeKey,
        Some(PALETTE),
    )]
}

/// The mailboxes only their row's key opens, by the name in its id (`keyboard::view_name`).
const NAMED: [View; 13] = [
    View::Primary,
    View::Updates,
    View::Promotions,
    View::Social,
    View::Priority,
    View::Other,
    View::Important,
    View::Reminders,
    View::Screener,
    View::Files,
    View::Done,
    View::Spam,
    View::Trash,
];

/// A key being typed for the row `id`.
pub(super) struct Record {
    id: String,
    /// The step typed so far of a two-step key (G, then I).
    first: Option<String>,
    /// Takes `first` alone as the key when no second step comes.
    wait: Option<Task<()>>,
    /// The key typed that others have: whether to take it from them.
    ask: Option<Ask>,
    /// Why the key typed last cannot be one.
    refused: Option<SharedString>,
    /// Every key comes here first while one is typed, so ⌘R or E is taken, not done.
    _keys: Subscription,
}

/// A key that others have, asked about before it moves.
#[derive(Clone, PartialEq)]
pub(super) struct Ask {
    key: String,
    /// Who has it, by id.
    from: Vec<String>,
    pub(super) question: SharedString,
}

/// The row id of `account`'s `label`: its own, as All inboxes lists two by one name apart. A
/// shared mailbox's folder is the same one in each account that has the mailbox.
fn label_id(account: &str, label: &mail::Label) -> String {
    match &label.shared {
        Some(shared) => format!("{ROW}shared:{}:{}", shared.group, label.id),
        None => format!("{ROW}label:{account}:{}", label.id),
    }
}

impl Nimbra {
    /// The id a row's key is kept by: the table's for what has an action there. `None` for
    /// a row that is not the same thing each time (a search, a notice's button).
    fn row_id(&self, run: &PaletteRun) -> Option<String> {
        let row = |name: &str| Some(format!("{ROW}{name}"));
        match run {
            PaletteRun::Command(id) => Some(id.to_string()),
            PaletteRun::MoveMode => Some("move-to".into()),
            PaletteRun::Labels => Some("label".into()),
            PaletteRun::ViewSource => row("view-source"),
            PaletteRun::CopySource => row("copy-source"),
            PaletteRun::NewSpace => row("new-space"),
            PaletteRun::NewSmart => row("new-smart"),
            PaletteRun::GoSpace(id) => row(&format!("space:{id}")),
            PaletteRun::Quick(id) => Some(format!("{QUICK}{id}")),
            PaletteRun::Go(SidebarRow::AllInboxes) => row("all-inboxes"),
            PaletteRun::Go(SidebarRow::ReplyLater) => row("reply-later"),
            PaletteRun::Go(SidebarRow::Smart(id)) => row(&format!("smart:{id}")),
            PaletteRun::Go(SidebarRow::Account(id)) => row(&format!("account:{id}")),
            PaletteRun::Go(SidebarRow::Mailbox(view)) => match view.base() {
                View::Inbox => Some("go-inbox".into()),
                View::Starred => Some("go-starred".into()),
                View::Snoozed => Some("go-snoozed".into()),
                View::Scheduled => Some("go-scheduled".into()),
                View::Sent => Some("go-sent".into()),
                View::Drafts => Some("go-drafts".into()),
                View::AllMail => Some("go-all-mail".into()),
                View::Label(index) if view.is_every() => {
                    let (account, label) = self.every_label(index)?;
                    Some(label_id(account, label))
                }
                View::Label(index) => Some(label_id(&self.account_id, self.labels.get(index)?)),
                base => row(crate::keyboard::view_name(base)?),
            },
            PaletteRun::Go(_)
            | PaletteRun::AnswerQuestion
            | PaletteRun::DeliverSample
            | PaletteRun::Move(_)
            | PaletteRun::MoveAcross(_)
            | PaletteRun::NewLabel
            | PaletteRun::LabelAction(_)
            | PaletteRun::Search(_)
            | PaletteRun::Notice(_) => None,
        }
    }

    /// Every label known, the shown account's first, each with its account.
    fn labels_with_accounts(&self) -> impl Iterator<Item = (&str, &mail::Label)> {
        let own = self.labels.iter().map(|l| (self.account_id.as_str(), l));
        let others = self.account_labels.iter();
        let others = others.filter(|(account, _)| **account != self.account_id);
        own.chain(others.flat_map(|(account, labels)| labels.iter().map(|l| (account.as_str(), l))))
    }

    /// The lit row's id, when it can have a key.
    pub(super) fn lit_row_id(&self) -> Option<String> {
        self.row_id(&self.palette_rows.get(self.palette_sel)?.run)
    }

    /// What the question about a key calls who has it: an action, or a row of the palette.
    pub(crate) fn shortcut_name(&self, id: &str) -> SharedString {
        if let Some(shortcut) = shortcuts::find(id) {
            return shortcut.name();
        }
        let name = id.strip_prefix(ROW).unwrap_or(id);
        if let Some(view) = NAMED
            .into_iter()
            .find(|view| crate::keyboard::view_name(*view) == Some(name))
        {
            return self.title(view);
        }
        match name.split_once(':') {
            None if name == "all-inboxes" => t!("palette-all-inboxes"),
            None if name == "reply-later" => t!("reply-later-title"),
            None if name == "view-source" => t!("palette-view-source"),
            None if name == "copy-source" => t!("palette-copy-source"),
            None if name == "new-space" => t!("spaces-new"),
            None if name == "new-smart" => t!("smart-new"),
            Some(("smart", id)) => crate::smart_mailboxes::all()
                .into_iter()
                .find(|mailbox| mailbox.id == id)
                .map_or_else(
                    || t!("shortcuts-fixed-other"),
                    |mailbox| mailbox.name.into(),
                ),
            Some(("account", id)) => match self.email_of(id).filter(|email| !email.is_empty()) {
                Some(email) => email.into(),
                None => t!("shortcuts-fixed-other"),
            },
            Some(("space", id)) => match self.settings.spaces.iter().find(|s| s.id == id) {
                Some(space) => t!("palette-go-to-space", name = space.name.as_str()),
                None => t!("shortcuts-fixed-other"),
            },
            // A shared mailbox's folder of whichever account has it, as `label_title` has the
            // shown one's. A label by a name another account has too, with whose it is.
            Some(("label" | "shared", _)) => {
                let Some((account, label)) = (self.labels_with_accounts())
                    .find(|(account, label)| label_id(account, label) == id)
                else {
                    return t!("app-view-label");
                };
                if let Some(shared) = &label.shared {
                    let folder = self.shared_folder_name(label);
                    return folder.map_or_else(
                        || t!("app-view-label"),
                        |folder| format!("{}/{folder}", shared.name).into(),
                    );
                }
                let shown = self.label_shown(account, &label.name);
                let same = self.labels_with_accounts().any(|(other, l)| {
                    other != account
                        && l.shared.is_none()
                        && self.label_shown(other, &l.name).to_lowercase() == shown.to_lowercase()
                });
                match self.email_of(account).filter(|_| same) {
                    Some(email) => format!("{shown}, {email}").into(),
                    None => shown.to_string().into(),
                }
            }
            _ => t!("shortcuts-fixed-other"),
        }
    }

    /// Shows each row that is no command the key it has now.
    pub(super) fn show_given_keys(&self, rows: &mut [PaletteRow]) {
        let now = shortcuts::current();
        for row in rows {
            let command = matches!(
                row.run,
                PaletteRun::Command(_) | PaletteRun::MoveMode | PaletteRun::Labels
            );
            let Some(id) = (!command).then(|| self.row_id(&row.run)).flatten() else {
                continue;
            };
            let keys = match shortcuts::find(&id) {
                Some(shortcut) => shortcuts::keys_in(&now, shortcut),
                None => now.get(&id).cloned().unwrap_or_default(),
            };
            if let Some(key) = shortcuts::compact(&keys).into_iter().next() {
                row.key = key.into();
            }
        }
    }

    // -------------------------------------------------------------- its key pressed

    /// A row's key: does what the row would, were the palette open here.
    pub(super) fn run_row_by_key(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.window_covered() || matches!(self.status, Status::SignedOut | Status::SigningIn) {
            return;
        }
        // An account that is on: its Space first, when another is shown. It has no row to be
        // found by when it is alone there.
        let account = id
            .strip_prefix(ROW)
            .and_then(|name| name.strip_prefix("account:"))
            .filter(|id| self.settings.on_accounts().any(|a| a.id == *id))
            .filter(|_| !self.is_demo());
        if let Some(account) = account {
            self.show_space_of(account, cx);
            self.leave_sidebar(cx);
            self.go_to_row(SidebarRow::Account(account.to_string()), cx);
            return;
        }
        if let Some(run) = self.row_with_id(id) {
            self.leave_sidebar(cx);
            self.run_row(run, "", cx);
            return;
        }
        // A shared mailbox's folder is not listed under All inboxes or on another account:
        // find it among the active Space's accounts (preferring the shown one).
        if id
            .strip_prefix(ROW)
            .is_some_and(|name| name.starts_with("shared:"))
            && !self.is_demo()
            && let Some((account, index)) = self.shared_label_in_space(id)
        {
            self.leave_sidebar(cx);
            if account != self.account_id {
                self.switch_account(account.clone(), cx);
                if self.account_id != account {
                    return;
                }
            }
            let index = self
                .labels
                .get(index)
                .is_some_and(|label| label_id(&self.account_id, label) == id)
                .then_some(index)
                .or_else(|| {
                    self.labels
                        .iter()
                        .position(|label| label_id(&self.account_id, label) == id)
                });
            if let Some(index) = index {
                self.select_mailbox(View::Label(index), cx);
            }
        }
    }

    /// A shared mailbox folder in the active Space with palette row id `id`, preferring the
    /// shown account so switching accounts is avoided when it already has the folder.
    fn shared_label_in_space(&self, id: &str) -> Option<(String, usize)> {
        let find_in = |account: &str| {
            let index = self
                .labels_of(account)
                .iter()
                .position(|label| label_id(account, label) == id)?;
            Some((account.to_string(), index))
        };
        if self
            .settings
            .space_accounts()
            .any(|a| a.id == self.account_id)
            && let Some(found) = find_in(&self.account_id)
        {
            return Some(found);
        }
        self.settings
            .space_accounts()
            .filter(|a| a.id != self.account_id)
            .find_map(|a| find_in(&a.id))
    }

    /// The row with this id here, folded away or hidden in the sidebar too. An inbox category,
    /// Important or a label the shown account does not have is opened under All inboxes.
    fn row_with_id(&self, id: &str) -> Option<PaletteRun> {
        let is = |run: &PaletteRun| self.row_id(run).as_deref() == Some(id);
        let mailbox = |view| PaletteRun::Go(SidebarRow::Mailbox(view));
        let sidebar = self.sidebar_now();
        let several = sidebar.several();
        if let Some(run) = sidebar.every_row().into_iter().map(PaletteRun::Go).find(is) {
            return Some(run);
        }
        // With one account All inboxes is its Inbox, as for ⌘1.
        if !several && is(&PaletteRun::Go(SidebarRow::AllInboxes)) {
            return Some(mailbox(View::Inbox));
        }
        let spaces = self.settings.spaces.iter().filter(|_| self.spaces_shown());
        let mut others: Vec<PaletteRun> = spaces
            .map(|space| PaletteRun::GoSpace(space.id.clone()))
            .chain([PaletteRun::NewSmart])
            .collect();
        if !self.is_demo() {
            others.push(PaletteRun::NewSpace);
        }
        let open = self.group_cursor.is_none()
            && !self.aimless()
            && !self.targets().is_empty()
            && !self.in_scheduled();
        if open && self.can_view_source() {
            others.extend([PaletteRun::ViewSource, PaletteRun::CopySource]);
        }
        if several {
            let labels = (0..self.every_labels.len()).map(View::Label);
            // Gmail's own, which an account with its own servers doesn't have.
            let mut accounts = self.settings.space_accounts();
            let important = accounts.any(|a| a.kind() == AccountKind::Gmail);
            let every = (self.split_of(true).into_iter())
                .chain(important.then_some(View::Important))
                .chain(labels);
            others.extend(every.map(|view| mailbox(View::every(view))));
        }
        others.into_iter().find(is)
    }

    /// The palette with its commands, as ⌘K opens it (Settings › Shortcuts has a button).
    pub(super) fn show_commands(&mut self, cx: &mut Context<Self>) {
        if !self.palette || self.palette_mode != PaletteMode::Commands {
            self.close_palette(cx);
            self.open_palette(PaletteMode::Commands, cx);
        }
    }

    // -------------------------------------------------------------- typing one

    /// ⌘↵: waits for a key for the lit row.
    pub(super) fn start_record(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Move to lists places, which have no keys.
        if !self.palette || self.palette_mode != PaletteMode::Commands {
            return;
        }
        // Listed again first: a label's row goes by its place among the labels, which may have
        // moved since. Nothing is waited for when another row comes to light.
        let lit = |this: &Self| {
            let row = this.palette_rows.get(this.palette_sel)?;
            Some((row.label.clone(), row.hint.clone()))
        };
        let was = lit(self);
        self.end_record(cx);
        let Some(id) = self.lit_row_id().filter(|_| lit(self) == was) else {
            return;
        };
        let (this, main) = (cx.entity().downgrade(), window.window_handle());
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != main {
                return;
            }
            let took = this.update(cx, |this, cx| {
                // Clicked back into the field: what is typed there is text again. ↵ only ends
                // this, as it was asked whether to replace a key, not to run the row.
                let field = this.palette_input.read(cx).focus_handle(cx);
                if this.pending_focus.is_none() && field.is_focused(window) {
                    this.end_record(cx);
                    return event.keystroke.key == "enter";
                }
                this.record_key(&event.keystroke, main, cx)
            });
            if took.unwrap_or(false) {
                cx.stop_propagation();
            }
        });
        self.palette_record = Some(Record {
            id,
            first: None,
            wait: None,
            ask: None,
            refused: None,
            _keys: keys,
        });
        // Out of the field, so an input method doesn't take the key for text.
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    /// A key pressed while one is typed. Whether it was taken: not once the palette went.
    fn record_key(
        &mut self,
        keystroke: &Keystroke,
        main: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.palette {
            self.palette_record = None;
        }
        let Some(record) = &mut self.palette_record else {
            return false;
        };
        cx.notify();
        let m = keystroke.modifiers;
        let plain = !m.platform && !m.control && !m.alt && !m.function;
        let bare = plain && !m.shift;
        let key = keystroke.key.as_str();
        if bare && key == "escape" {
            self.end_record(cx);
            return true;
        }
        if let Some(asked) = record.ask.clone() {
            if bare && keystroke.key == "enter" {
                let id = record.id.clone();
                // Looked at again: another may have it since it was asked (Settings is its own
                // window), which is asked about in turn.
                self.commit_key(asked.key.clone(), cx);
                let record = self.palette_record.as_ref();
                if record.is_some_and(|r| r.ask.as_ref() == Some(&asked)) {
                    self.give_key(&id, asked.key, cx);
                }
                if self.palette && self.palette_record.is_none() {
                    self.ignore_held_return(main, cx);
                }
            }
            return true;
        }
        // ↵ runs what is lit: no key for a row, nor is ⌘↵ held on an answer to a question.
        if bare && key == "enter" {
            return true;
        }
        if bare && key == "backspace" && record.can_remove() {
            let id = record.id.clone();
            match id.strip_prefix(QUICK) {
                Some(quick) => self.keep_quick_key(quick, None, cx),
                None => self.keep_keys(shortcuts::clear(&shortcuts::current(), &id), cx),
            }
            return true;
        }
        // A modifier alone is no key yet, and ⌘↵ held repeats itself.
        let Some(step) = shortcuts::normalize(&keystroke.unparse(shortcuts::OS))
            .filter(|step| Some(step) != shortcuts::normalize("cmd-enter").as_ref())
        else {
            return true;
        };
        record.refused = None;
        record.wait = None;
        match record.first.take() {
            // G, then I: the second step of a two-step key.
            Some(first) if plain => self.commit_key(format!("{first} {step}"), cx),
            // A plain letter may start a two-step key: it waits a moment for a second.
            None if plain => {
                record.first = Some(step.clone());
                record.wait = Some(cx.spawn(async move |this, cx| {
                    let moment = std::time::Duration::from_millis(800);
                    cx.background_executor().timer(moment).await;
                    this.update(cx, |this, cx| this.commit_key(step, cx)).ok();
                }));
            }
            _ => self.commit_key(step, cx),
        }
        true
    }

    /// Keeps ↵ from the palette until it is let go (`palette`'s key-up): held, it repeats, and
    /// would run the lit row.
    fn ignore_held_return(&mut self, main: AnyWindowHandle, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        self.palette_answered = Some(cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != main {
                return;
            }
            let held = this.update(cx, |this, _| {
                let stroke = &event.keystroke;
                if !this.palette || stroke.key != "enter" || stroke.modifiers.modified() {
                    this.palette_answered = None;
                }
                this.palette_answered.is_some()
            });
            if held.unwrap_or(false) {
                cx.stop_propagation();
            }
        }));
    }

    /// The key typed: given at once, asked about when others have it, or refused.
    fn commit_key(&mut self, key: String, cx: &mut Context<Self>) {
        // The palette went while a second step was waited for (the search panel opened over
        // it, or another account): no key, and the keyboard stays where it is.
        if !self.palette {
            self.palette_record = None;
            return;
        }
        let Some(id) = self.palette_record.as_ref().map(|r| r.id.clone()) else {
            return;
        };
        if let Some(shortcut) = shortcuts::given(&id)
            && !shortcuts::fits(shortcut, &key)
        {
            if let Some(record) = &mut self.palette_record {
                record.first = None;
                (record.ask, record.refused) = (None, Some(t!("settings-shortcuts-needs-chord")));
            }
            cx.notify();
            return;
        }
        let now = shortcuts::current();
        let quick = id.strip_prefix(QUICK);
        let taken = match quick {
            Some(_) => shortcuts::taken_in_mail(&now, &key, &crate::fixed_in_mail()),
            None => shortcuts::taken(&now, &id, &key, &crate::fixed_for(&id)),
        };
        let (mut ask, mut refused) = (None, None);
        if let Taken::Fixed(name) = taken {
            refused = Some(t!(
                "settings-shortcuts-fixed",
                key = shortcuts::glyph(&key),
                name = name
            ));
        } else {
            let mut from = match taken {
                Taken::Used(others) => others,
                _ => Vec::new(),
            };
            let mut names: Vec<SharedString> =
                from.iter().map(|other| self.shortcut_name(other)).collect();
            let actions = match quick {
                Some(quick) => quick_actions::with_key(&key, quick),
                None => quick_with(&id, std::slice::from_ref(&key)),
            };
            for action in actions {
                from.push(format!("{QUICK}{}", action.id));
                names.push(action.name.into());
            }
            if names.is_empty() {
                self.give_key(&id, key, cx);
                return;
            }
            let question = t!(
                "settings-shortcuts-replace-question",
                key = shortcuts::glyph(&key),
                names = names_line(&names)
            );
            ask = Some(Ask {
                key,
                from,
                question,
            });
        }
        if let Some(record) = &mut self.palette_record {
            record.first = None;
            (record.ask, record.refused) = (ask, refused);
        }
        cx.notify();
    }

    /// Gives the row `id` this key, taken from whatever has it.
    fn give_key(&mut self, id: &str, key: String, cx: &mut Context<Self>) {
        if let Some(quick) = id.strip_prefix(QUICK) {
            self.keep_quick_key(quick, Some(key), cx);
            return;
        }
        if !quick_with(id, std::slice::from_ref(&key)).is_empty() {
            let actions = quick_actions::current();
            self.keep_quick_actions(quick_actions::without_key(actions, &key, ""), cx);
        }
        self.keep_keys(shortcuts::replace(&shortcuts::current(), id, &key), cx);
    }

    /// Gives the quick action `id` this key, taken from whatever has it, or none.
    fn keep_quick_key(&mut self, id: &str, key: Option<String>, cx: &mut Context<Self>) {
        let mut next = shortcuts::current();
        let mut actions = quick_actions::current();
        // Deleted in Settings meanwhile: nothing loses its key for it.
        if actions.iter().any(|action| action.id == id) {
            if let Some(key) = &key {
                next = shortcuts::give_up(&next, key);
                actions = quick_actions::without_key(actions, key, id);
            }
            for action in actions.iter_mut().filter(|action| action.id == id) {
                action.key = key.clone();
            }
            self.keep_quick_actions(actions, cx);
        }
        self.keep_keys(next, cx);
    }

    /// Keeps the quick actions so. `keep_keys` binds them.
    fn keep_quick_actions(&self, actions: Vec<quick_actions::QuickAction>, cx: &mut Context<Self>) {
        quick_actions::set_current(actions);
        cx.background_spawn(async { quick_actions::save() })
            .detach();
    }

    /// Puts `next` in effect, kept on this Mac, and lists the rows with their keys now.
    fn keep_keys(&mut self, next: Overrides, cx: &mut Context<Self>) {
        shortcuts::set_current(next);
        cx.background_spawn(async { shortcuts::save() }).detach();
        crate::apply_shortcuts(cx);
        cx.refresh_windows();
        self.end_record(cx);
    }

    /// Back to the palette as it was, the same row lit.
    fn end_record(&mut self, cx: &mut Context<Self>) {
        self.palette_record = None;
        let lit = self.palette_rows.get(self.palette_sel).cloned();
        let query = self.palette_input.read(cx).text();
        self.palette_rows = self.command_rows(&query);
        self.palette_sel = lit
            .and_then(|lit| self.palette_rows.iter().position(|row| row.run == lit.run))
            .unwrap_or(0);
        self.pending_focus = Some(self.palette_input.read(cx).focus_handle(cx));
        cx.notify();
    }

    // -------------------------------------------------------------- drawn

    /// In place of the lit row's key while one is typed: the step typed so far, or that one
    /// is waited for.
    pub(super) fn record_cap(&self, t: &Theme) -> Option<AnyElement> {
        let record = self.palette_record.as_ref()?;
        let typed = record
            .ask
            .as_ref()
            .map(|ask| &ask.key)
            .or(record.first.as_ref())
            .map(|key| shortcuts::glyph(key));
        let said: SharedString = match &typed {
            Some(key) => key.clone().into(),
            None => t!("settings-shortcuts-type"),
        };
        let cap = div()
            .id("palette-record")
            .debug_selector(|| "palette-record".into())
            .role(gpui::Role::Status)
            .aria_live(gpui::Live::Polite)
            .aria_label(said.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(3.))
            .min_h(dp(26.))
            .px(dp(8.))
            .rounded(dp(8.))
            .border_1()
            .border_color(t.violet)
            .bg(t.hover);
        Some(
            match typed {
                Some(key) => cap.children(key.split(' ').map(|k| kbd(t, k))),
                None => cap.child(meta(said, t.text)),
            }
            .into_any_element(),
        )
    }

    /// Over the footer while a key is typed: whether to take it from who has it, or why it
    /// cannot be one.
    pub(super) fn record_note(&self, t: &Theme) -> Option<AnyElement> {
        let record = self.palette_record.as_ref()?;
        let (said, color) = match (&record.ask, &record.refused) {
            (Some(ask), _) => (ask.question.clone(), t.text),
            (None, Some(why)) => (why.clone(), t.error),
            (None, None) => return None,
        };
        Some(
            div()
                .id("palette-record-note")
                .role(gpui::Role::Alert)
                .aria_live(gpui::Live::Assertive)
                .aria_label(said.clone())
                .px(dp(20.))
                .py(dp(10.))
                .border_t_1()
                .border_color(t.border)
                .bg(t.selected)
                .text_color(color)
                .child(said)
                .into_any_element(),
        )
    }

    /// The footer's keys while one is typed.
    pub(super) fn record_hints(&self) -> Option<Vec<([&'static str; 1], SharedString)>> {
        let record = self.palette_record.as_ref()?;
        let mut hints = Vec::new();
        if record.ask.is_some() {
            hints.push((["↵"], t!("settings-shortcuts-replace")));
        } else if record.can_remove() {
            hints.push((["⌫"], t!("palette-hint-remove")));
        }
        hints.push((["esc"], t!("settings-cancel")));
        Some(hints)
    }
}

impl Record {
    /// A row's own key can go, and a quick action's. An action of the table goes back to its keys in Settings,
    /// where ⌫ is a key like any other (Trash's).
    fn can_remove(&self) -> bool {
        match self.id.strip_prefix(QUICK) {
            Some(quick) => quick_actions::find(quick).is_some_and(|action| action.key.is_some()),
            None => self.id.starts_with(ROW) && !shortcuts::keys(&self.id).is_empty(),
        }
    }
}

#[cfg(test)]
#[path = "palette_keys_tests.rs"]
mod window_tests;

//! The command palette (⌘K) and Move to (V): one bar over the window. Typed words find a
//! command (each row shows its key, so the bar teaches them), a mailbox or label to open,
//! or the place to move the open conversation to; the last row searches mail for them.

use gpui::{HighlightStyle, StyledText};

use super::*;

/// What the bar lists.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PaletteMode {
    /// Commands, then mailboxes and labels to open, then a search of mail.
    Commands,
    /// The places the open or picked conversations can move to, in their own account.
    Move,
    /// The folders of one other account (`palette_into`), to move them to: after a drop
    /// on that account's row in the sidebar.
    Into,
}

/// What a row does when it is picked.
#[derive(Clone, PartialEq, Debug)]
pub(super) enum PaletteRun {
    /// The action of the shortcut with this id (`shortcuts::TABLE`), as its key would.
    Command(&'static str),
    /// Move to…: the bar lists the places instead.
    MoveMode,
    /// Label…: the toolbar's menu of labels.
    Labels,
    /// Opens the raw RFC 5322 `.eml` viewer for the open message.
    ViewSource,
    /// Copies the open message's raw RFC 5322 `.eml` to the clipboard.
    CopySource,
    /// Opens a mailbox, a label or an account, as its sidebar row does.
    Go(SidebarRow),
    /// Shows a Space, by id, as its button in the switcher does.
    GoSpace(String),
    /// Runs the quick action with this id on the open or picked conversations.
    Quick(String),
    /// New Space (`space_sheet.rs`).
    NewSpace,
    NewSmart,
    /// Gives an assistant's question the keyboard (`send_window`).
    AnswerQuestion,
    /// The sample's next new mail, now (`sample_spaces.rs`): only in the sample with Spaces.
    DeliverSample,
    Move(MoveTarget),
    /// Move into a folder of another account, or put a copy there (`move_across.rs`).
    MoveAcross(super::move_across::Across),
    /// Move into a label made for it (the New label sheet).
    NewLabel,
    /// Edit or delete the open label, as its menu in the sidebar does.
    LabelAction(super::keyboard_menus::SideAction),
    /// Searches mail for the words.
    Search(String),
    /// The button of the notice showing (Sign in again, View): the keyboard's way to it
    /// (`notices`).
    Notice(NoticeAction),
}

/// A row of the bar.
#[derive(Clone, Debug)]
pub(super) struct PaletteRow {
    /// The heading of the group it starts (only the first row of a group has one).
    pub head: Option<SharedString>,
    pub icon: &'static str,
    pub label: String,
    /// How much of the label is the path to it, drawn dimmed ("Clients/" of
    /// "Clients/Acme").
    pub path: usize,
    /// The byte offsets of the label's characters the typed words matched, drawn lit.
    pub lit: Vec<usize>,
    /// Said at its right, dimmed: where it is, or why.
    pub hint: String,
    /// The key that runs it now, as shown ("E", "G I", "⇧⌘L"), or empty.
    pub key: SharedString,
    pub run: PaletteRun,
}

/// The palette's commands, in the order the bar lists them: those for the open
/// conversation (`true`) first. Each is a shortcut's id, so its name and key are the
/// ones Settings › Shortcuts has.
const COMMANDS: &[(&str, &str, bool)] = &[
    ("mark-done", "done", true),
    ("snooze", "clock", true),
    ("reply-later", "reply", true),
    ("move-to", "folder-input", true),
    ("label", "tag", true),
    ("reply", "reply", true),
    ("reply-all", "reply-all", true),
    ("reply-with", "file-text", true),
    ("forward-message", "forward", true),
    ("toggle-star", "star", true),
    ("mark-unread", "mail", true),
    ("trash", "trash", true),
    ("report-spam", "ban", true),
    ("toggle-original", "eye", true),
    ("find-in-message", "search", true),
    ("ai-summarize", "sparkles", true),
    ("ai-translate", "languages", true),
    ("ai-translate-to", "languages", true),
    ("subscriptions", "news", false),
    ("ai-ask", "wand-sparkles", false),
    ("open-in-window", "detach", true),
    ("print", "printer", true),
    ("person", "user", true),
    ("find-from", "search", true),
    ("find-with", "users", true),
    ("find-subject", "file-text", true),
    ("copy-sender", "copy", true),
    ("color-mail", "palette", true),
    ("reader-images", "image", true),
    // The menu a right-click on the open conversation's row opens, at the row.
    ("context-menu", "list", true),
    ("compose", "draft", false),
    ("undo", "back", false),
    ("unread-only", "mail-dot", false),
    ("focus-search", "search", false),
    ("reload", "reload", false),
    ("toggle-sidebar", "sidebar", false),
    ("toggle-list", "list", false),
    ("toggle-theme", "moon", false),
    ("shortcuts", "zap", false),
    ("settings", "settings", false),
];

/// How many places moved to lately come first in Move to.
const RECENT_MOVES: usize = 3;

/// The space around the rows, kept above the first and under the last as the list scrolls
/// (`finder::reveal_row`): the search panel's.
const PALETTE_PAD: f32 = super::finder::FINDER_PAD;

/// The height of a row of the bar.
const PALETTE_ROW: f32 = 36.;

/// How well `query` matches `text`: its characters in order, case aside, from wherever in
/// the text they match best ("personal" is the name in "Go to Space Personal", not the "p"
/// of "Space" and what follows). `None` when they are not all there; else a score (higher
/// is better: runs of characters, the starts of words and an early first match count) and
/// the byte offsets of the characters matched.
pub(super) fn fuzzy(query: &str, text: &str) -> Option<(i32, Vec<usize>)> {
    let wanted: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    let Some(first) = wanted.first() else {
        return Some((0, Vec::new()));
    };
    let mut best: Option<(i32, Vec<usize>)> = None;
    for (start, ch) in text.chars().enumerate() {
        if !ch.to_lowercase().eq(std::iter::once(*first)) {
            continue;
        }
        // Not all there from here: nor from any place after it.
        let Some(found) = fuzzy_from(&wanted, text, start) else {
            break;
        };
        // As good from two places: the first.
        if best.as_ref().is_none_or(|(score, _)| found.0 > *score) {
            best = Some(found);
        }
    }
    best
}

/// `fuzzy` with the first character matched at the character `start` of `text`, and each
/// after it as early as it can be.
fn fuzzy_from(wanted: &[char], text: &str, start: usize) -> Option<(i32, Vec<usize>)> {
    let mut lit = Vec::with_capacity(wanted.len());
    let mut score = -(start.min(20) as i32);
    let mut previous: Option<char> = None;
    let mut last_lit: Option<usize> = None;
    for (index, (at, ch)) in text.char_indices().enumerate() {
        let Some(next) = wanted.get(lit.len()) else {
            break;
        };
        if index >= start && ch.to_lowercase().eq(std::iter::once(*next)) {
            score += 1;
            if previous.is_none_or(|p| !p.is_alphanumeric()) {
                score += 8;
            }
            if last_lit.is_some_and(|last| last + 1 == index) {
                score += 5;
            }
            lit.push(at);
            last_lit = Some(index);
        }
        previous = Some(ch);
    }
    (lit.len() == wanted.len()).then_some((score, lit))
}

/// `rows` that match `query`, best first (a stable sort: equal ones keep their order),
/// each with the characters it matched.
fn ranked(rows: Vec<PaletteRow>, query: &str) -> Vec<PaletteRow> {
    if query.trim().is_empty() {
        return rows;
    }
    let mut found: Vec<(i32, PaletteRow)> = rows
        .into_iter()
        .filter_map(|mut row| {
            let (score, lit) = fuzzy(query, &row.label)?;
            row.lit = lit;
            Some((score, row))
        })
        .collect();
    found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    found.into_iter().map(|(_, row)| row).collect()
}

/// The key that moves to the recent place at `index` at once: 1 to 3, typed first in Move
/// to. None when a place's name has that digit ("2026"): typed, it starts finding the
/// place instead.
fn quick_key(index: usize, places: &[PaletteRow]) -> SharedString {
    let key = (index + 1).to_string();
    if places.iter().any(|place| place.label.contains(&key)) {
        SharedString::default()
    } else {
        key.into()
    }
}

/// Puts `head` on the first of `rows`, and none on the others.
fn headed(mut rows: Vec<PaletteRow>, head: SharedString) -> Vec<PaletteRow> {
    for (index, row) in rows.iter_mut().enumerate() {
        row.head = (index == 0).then(|| head.clone());
    }
    rows
}

/// The icon a mailbox has in the sidebar.
pub(super) fn view_icon(view: View) -> &'static str {
    match view.base() {
        View::Primary | View::Updates | View::Promotions | View::Priority | View::Other => {
            super::sidebar::category_icon(view)
        }
        View::Reminders => "bell",
        View::Social => "news",
        View::Starred => crate::flags::icon("star"),
        View::Important => "pulse",
        View::Snoozed => "clock",
        View::Scheduled => "clock-arrow-up",
        View::Screener => "hat-glasses",
        View::Drafts => "draft",
        View::Sent => "send",
        View::Done => "done",
        View::Files => "clip",
        View::AllMail => "archive",
        View::Spam => "ban",
        View::Trash => "trash",
        View::Label(_) => "tag",
        _ => "inbox",
    }
}

/// The name a new folder or label starts with: what was typed to find where to move the
/// mail, unless that was the row's own words (`label`, "New folder…").
fn name_typed<'a>(label: &str, typed: &'a str) -> &'a str {
    let typed = typed.trim();
    let own = format!(" {}", label.to_lowercase()).contains(&format!(" {}", typed.to_lowercase()));
    if own { "" } else { typed }
}

impl Nimbra {
    /// ⌘K: the bar with its commands, or (V) with the places to move to. Again, or Esc,
    /// closes it.
    pub(super) fn open_palette(&mut self, mode: PaletteMode, cx: &mut Context<Self>) {
        if self.compose.is_some()
            || self.modal_open()
            || matches!(self.status, Status::SignedOut | Status::SigningIn)
        {
            return;
        }
        // Move to is for conversations: none open, nothing to move.
        if mode != PaletteMode::Commands && (self.targets().is_empty() || self.in_scheduled()) {
            return;
        }
        if self.finder_open {
            self.close_finder(cx);
        }
        self.menu = None;
        self.leave_sidebar(cx);
        self.palette = true;
        self.palette_record = None;
        self.palette_answered = None;
        self.palette_for = Some(self.meant_for(&self.targets()));
        self.palette_copy = false;
        self.set_palette_mode(mode, cx);
        self.pending_focus = Some(self.palette_input.read(cx).focus_handle(cx));
        cx.notify();
    }

    pub(super) fn close_palette(&mut self, cx: &mut Context<Self>) {
        if self.palette {
            self.palette = false;
            self.palette_record = None;
            self.palette_answered = None;
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
    }

    /// What its field says while it is empty.
    fn palette_placeholder(&self) -> SharedString {
        // How many are moving, now that the footer is the search panel's.
        match (self.palette_mode, self.targets().len()) {
            (PaletteMode::Commands, _) => t!("palette-placeholder"),
            (PaletteMode::Move, n) if self.palette_copy => {
                t!("palette-across-copy-placeholder", n = n)
            }
            (PaletteMode::Move, n) => t!("palette-move-placeholder", n = n),
            (PaletteMode::Into, _) => {
                let into = self.palette_into.as_deref().unwrap_or_default();
                let account = self.email_of(into).unwrap_or_default();
                t!(
                    "palette-across-into-placeholder",
                    account = account.as_str()
                )
            }
        }
    }

    /// The same rows in the language now shown, with the same one lit.
    pub(super) fn palette_language_changed(&mut self, cx: &mut Context<Self>) {
        let placeholder = self.palette_placeholder();
        self.palette_input
            .update(cx, |input, cx| input.set_placeholder(&placeholder, cx));
        // The words typed can find other rows now: no key is being typed for one.
        if self.palette_record.take().is_some() {
            self.pending_focus = Some(self.palette_input.read(cx).focus_handle(cx));
        }
        let lit = self.palette_sel;
        self.palette_changed(cx);
        self.light_palette_row(lit);
    }

    /// Lights the row `lit`, or the last when there are fewer.
    pub(super) fn light_palette_row(&mut self, lit: usize) {
        self.palette_sel = lit.min(self.palette_rows.len().saturating_sub(1));
        super::finder::reveal_row(&self.palette_scroll, self.palette_sel, PALETTE_PAD);
    }

    /// Lists another kind of row, from an empty field.
    fn set_palette_mode(&mut self, mode: PaletteMode, cx: &mut Context<Self>) {
        if mode != PaletteMode::Into {
            self.palette_into = None;
        }
        if mode == PaletteMode::Commands {
            self.palette_copy = false;
        }
        self.palette_mode = mode;
        // Move to clicked while a key was typed for a row: the words go in the field again.
        if self.palette_record.take().is_some() {
            self.pending_focus = Some(self.palette_input.read(cx).focus_handle(cx));
        }
        let placeholder = self.palette_placeholder();
        self.palette_input.update(cx, |input, cx| {
            input.set(String::new(), 0, cx);
            input.set_placeholder(&placeholder, cx);
        });
        self.palette_changed(cx);
    }

    /// The words changed: the rows are found again, and the first is lit.
    pub(super) fn palette_changed(&mut self, cx: &mut Context<Self>) {
        // Pasted while a key was typed: it was for the row lit before.
        self.palette_record = None;
        let query = self.palette_input.read(cx).text();
        // 1 to 3 typed first in Move to: the place moved to lately with that key.
        if self.palette_mode == PaletteMode::Move
            && let Some(index) = self
                .palette_rows
                .iter()
                .position(|row| !row.key.is_empty() && row.key.as_ref() == query)
        {
            self.palette_sel = index;
            self.run_palette(cx);
            return;
        }
        self.palette_rows = match self.palette_mode {
            PaletteMode::Commands => self.command_rows(&query),
            PaletteMode::Move if self.palette_copy => self.across_rows(query.trim(), true, None),
            PaletteMode::Move => self.move_rows(&query),
            PaletteMode::Into => {
                let into = self.palette_into.clone();
                self.across_rows(query.trim(), self.palette_copy, into.as_deref())
            }
        };
        self.palette_sel = 0;
        super::finder::reveal_row(&self.palette_scroll, 0, PALETTE_PAD);
        cx.notify();
    }

    /// Backspace in an empty field: from Move to, back to the commands; from one
    /// account's folders, back to Move to.
    pub(super) fn palette_back(&mut self, cx: &mut Context<Self>) {
        match self.palette_mode {
            PaletteMode::Move => self.set_palette_mode(PaletteMode::Commands, cx),
            PaletteMode::Into => self.set_palette_mode(PaletteMode::Move, cx),
            PaletteMode::Commands => {}
        }
    }

    pub(super) fn palette_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        let rows = self.palette_rows.len();
        if rows == 0 {
            return;
        }
        self.palette_sel = (self.palette_sel as isize + delta).rem_euclid(rows as isize) as usize;
        super::finder::reveal_row(&self.palette_scroll, self.palette_sel, PALETTE_PAD);
        cx.notify();
    }

    /// The open conversation's message is one a server has the source of.
    pub(super) fn can_view_source(&self) -> bool {
        !self.is_demo()
            && self.mailbox.base() != View::Drafts
            && self
                .mails
                .get(self.selected)
                .is_some_and(|m| !m.header.key.is_empty())
    }

    /// The commands, mailboxes and labels `query` finds, and a search of mail for it. With
    /// nothing typed, where to go is what the sidebar shows; words find what is folded away
    /// or hidden there too.
    pub(super) fn command_rows(&self, query: &str) -> Vec<PaletteRow> {
        let words = query.trim();
        // As in the menu bar, not with a conversation only first in line, none open or lit,
        // nor with a lit group's row, which is no conversation's.
        let open = self.group_cursor.is_none()
            && !self.aimless()
            && !self.targets().is_empty()
            && !self.in_scheduled();
        let folders = self.targets_in_folders();
        let ai_on = crate::ai::settings::load().ready();
        let row = |icon: &'static str, label: String, key: SharedString, run| PaletteRow {
            head: None,
            icon,
            label,
            path: 0,
            lit: Vec::new(),
            hint: String::new(),
            key,
            run,
        };
        let (mut this, app): (Vec<_>, Vec<_>) = COMMANDS
            .iter()
            .filter(|(_, _, conversation)| open || !conversation)
            // Where the mail is in folders, a label would only move it, as Move to does.
            .filter(|(id, _, _)| !(folders && *id == "label"))
            // For mail received, not for a draft.
            .filter(|(id, _, _)| {
                !(self.in_drafts()
                    && matches!(
                        *id,
                        "mark-done"
                            | "snooze"
                            | "reply-later"
                            | "mark-unread"
                            | "report-spam"
                            | "unread-only"
                    ))
            })
            // Only with someone or a subject to go by.
            .filter(|(id, _, _)| {
                let related = match *id {
                    "find-from" => super::finder::Related::From,
                    "find-with" => super::finder::Related::With,
                    "find-subject" => super::finder::Related::Subject,
                    "copy-sender" | "person" => {
                        return self.sender_address_at(self.selected).is_some();
                    }
                    // For one conversation, not several picked.
                    "color-mail" => {
                        return self
                            .one_target()
                            .is_some_and(|row| self.can_color_mail(row));
                    }
                    _ => return true,
                };
                self.related_query_at(self.selected, related).is_some()
            })
            // Writing help only while it's on: off, none of it shows.
            .filter(|(id, _, _)| !id.starts_with("ai-") || ai_on)
            // Images in the reader: only where the reader is what is shown.
            .filter(|(id, _, _)| *id != "reader-images" || !self.original_on())
            .filter_map(|&(id, icon, conversation)| {
                let (name, run) = match id {
                    "move-to" => (t!("palette-move-to"), PaletteRun::MoveMode),
                    "label" => {
                        let tags = self.targets_keep_tags();
                        (super::menus::label_menu_words(tags), PaletteRun::Labels)
                    }
                    "snooze" => (t!("palette-snooze"), PaletteRun::Command(id)),
                    // Says what it will do, by the setting it changes.
                    "reader-images" if self.settings.reader_images => {
                        (t!("palette-hide-images"), PaletteRun::Command(id))
                    }
                    "reader-images" => (t!("palette-show-images"), PaletteRun::Command(id)),
                    _ => (crate::shortcuts::find(id)?.name(), PaletteRun::Command(id)),
                };
                let key = crate::shortcuts::label(id);
                let icon = crate::flags::icon(icon);
                Some((conversation, row(icon, name.to_string(), key, run)))
            })
            .partition(|(conversation, _)| *conversation);
        if open && self.can_view_source() {
            let at = this
                .iter()
                .position(|(_, r)| matches!(r.run, PaletteRun::Command("toggle-original")))
                .map_or(this.len(), |i| i + 1);
            this.insert(
                at,
                (
                    true,
                    row(
                        "file-code",
                        t!("palette-view-source").to_string(),
                        SharedString::default(),
                        PaletteRun::ViewSource,
                    ),
                ),
            );
            this.insert(
                at + 1,
                (
                    true,
                    row(
                        "copy",
                        t!("palette-copy-source").to_string(),
                        SharedString::default(),
                        PaletteRun::CopySource,
                    ),
                ),
            );
        }
        // New Space, among the app's commands.
        let mut app = app;
        // The open label's Edit and Delete, as its menu in the sidebar has them.
        if let Some(menu) = self.open_label_menu() {
            use super::keyboard_menus::SideAction;
            let t = self.theme();
            let hint = self.title(self.mailbox).to_string();
            for action in [SideAction::Edit, SideAction::Delete] {
                let (icon, words, _) = self.side_item(menu, action, &t);
                // "Edit…" alone would not say what it edits.
                let words = match action {
                    SideAction::Edit if self.is_folder_view(self.mailbox) => {
                        t!("labels-edit-folder")
                    }
                    SideAction::Edit if self.is_tag_view(self.mailbox) => t!("labels-edit-tag"),
                    SideAction::Edit => t!("labels-edit-label"),
                    _ => words,
                };
                app.push((
                    false,
                    PaletteRow {
                        hint: hint.clone(),
                        ..row(
                            icon,
                            words.to_string(),
                            SharedString::default(),
                            PaletteRun::LabelAction(action),
                        )
                    },
                ));
            }
        }
        app.push((
            false,
            row(
                "plus",
                t!("smart-new").to_string(),
                SharedString::default(),
                PaletteRun::NewSmart,
            ),
        ));
        if !self.is_demo() {
            app.push((
                false,
                row(
                    "plus",
                    t!("spaces-new").to_string(),
                    SharedString::default(),
                    PaletteRun::NewSpace,
                ),
            ));
        }
        // The sample with Spaces: its next new mail without waiting for it.
        if self.sample_with_spaces() {
            app.push((
                false,
                row(
                    "inbox",
                    t!("palette-deliver-sample").to_string(),
                    SharedString::default(),
                    PaletteRun::DeliverSample,
                ),
            ));
        }
        let strip = |rows: Vec<(bool, PaletteRow)>| rows.into_iter().map(|(_, r)| r).collect();
        let mut go = Vec::new();
        // The other Spaces, with their keys, first among where to go.
        if self.spaces_shown() {
            let shown = self.settings.active_space_id();
            for (i, space) in self.settings.spaces.iter().enumerate() {
                if space.id == shown {
                    continue;
                }
                go.push(row(
                    "layers",
                    t!("palette-go-to-space", name = space.name.as_str()).to_string(),
                    super::spaces::space_key_label(i),
                    PaletteRun::GoSpace(space.id.clone()),
                ));
            }
        }
        let own = self.label_holders();
        let sidebar = self.sidebar_now();
        let places = if words.is_empty() {
            sidebar.rows()
        } else {
            sidebar.every_row()
        };
        for sidebar_row in places {
            let (icon, label, hint) = match &sidebar_row {
                SidebarRow::AllInboxes => (
                    "inbox",
                    t!("palette-all-inboxes").to_string(),
                    String::new(),
                ),
                SidebarRow::Smart(id) => {
                    let mut all = crate::smart_mailboxes::all().into_iter();
                    let Some(mailbox) = all.find(|m| m.id == *id) else {
                        continue;
                    };
                    ("funnel", mailbox.name, String::new())
                }
                SidebarRow::ReplyLater => {
                    ("reply", t!("reply-later-title").to_string(), String::new())
                }
                SidebarRow::Account(id) => (
                    "users",
                    self.account_address(id),
                    t!("palette-account").to_string(),
                ),
                SidebarRow::Mailbox(view) => {
                    let title = match view.base() {
                        View::Label(_) => self.label_title(*view, own),
                        _ => self.title(*view),
                    };
                    let hint = match view.base() {
                        // Whose it is.
                        View::Label(index) => {
                            let of = self.every_labels.get(index).filter(|_| view.is_every());
                            let of = of.and_then(|l| l.ids.first());
                            self.account_address(of.map_or(&self.account_id, |(id, _)| id))
                        }
                        _ => String::new(),
                    };
                    let icon = match (view.base(), self.shared_role(*view)) {
                        // A shared mailbox's Inbox, Sent and the like, as the account's own.
                        (_, Some(role)) => view_icon(crate::keyboard::role_view(role)),
                        (View::Label(_), None) if self.is_folder_view(*view) => "folder",
                        _ => view_icon(*view),
                    };
                    (icon, title.to_string(), hint)
                }
                // Subscriptions has a command of its own.
                SidebarRow::Search
                | SidebarRow::Subscriptions
                | SidebarRow::Spaces
                | SidebarRow::Settings
                | SidebarRow::Section(_) => continue,
            };
            let mut go_row = row(
                icon,
                label,
                SharedString::default(),
                PaletteRun::Go(sidebar_row),
            );
            // A label's whole name has the labels it is in: those are its path.
            if let PaletteRun::Go(SidebarRow::Mailbox(View::Label(_))) = go_row.run {
                go_row.path = go_row.label.rfind('/').map_or(0, |at| at + 1);
            }
            go_row.hint = hint;
            go.push(go_row);
        }
        let mut rows = Vec::new();
        // The notice's button, first while the notice shows (`notices`).
        let notice = self.shown_notice_action().map(|(text, action)| PaletteRow {
            hint: short(&text, 48).to_string(),
            ..row(
                "bell",
                action.label().to_string(),
                SharedString::default(),
                PaletteRun::Notice(action),
            )
        });
        // Before it, an assistant's question that waits.
        let question = self.question_waits().then(|| {
            row(
                "bell",
                t!("app-assistant-answer").to_string(),
                SharedString::default(),
                PaletteRun::AnswerQuestion,
            )
        });
        let notice = question.into_iter().chain(notice);
        let quick: Vec<PaletteRow> = match open && self.quick_ready() {
            true => crate::quick_actions::current(),
            false => Vec::new(),
        }
        .into_iter()
        .map(|action| PaletteRow {
            hint: short(&action.steps_line(), 48).to_string(),
            ..row(
                "zap",
                action.name.clone(),
                crate::quick_actions::key_of(&action)
                    .map(|key| crate::shortcuts::glyph(&key).into())
                    .unwrap_or_default(),
                PaletteRun::Quick(action.id),
            )
        })
        .collect();
        if words.is_empty() {
            rows.extend(notice);
            rows.extend(headed(strip(this), t!("palette-head-conversation")));
            rows.extend(headed(quick, t!("settings-quick-actions")));
            rows.extend(headed(strip(app), t!("palette-head-commands")));
            rows.extend(headed(go, t!("palette-head-go-to")));
        } else {
            let mut commands: Vec<PaletteRow> = notice.collect();
            commands.extend(quick);
            commands.extend(strip(this));
            commands.extend(strip(app));
            rows.extend(headed(ranked(commands, words), t!("palette-head-commands")));
            rows.extend(headed(ranked(go, words), t!("palette-head-go-to")));
            let search = row(
                "search",
                t!("palette-search-mail", words = words).to_string(),
                SharedString::default(),
                PaletteRun::Search(words.to_string()),
            );
            rows.extend(headed(vec![search], t!("palette-head-mail")));
        }
        self.show_given_keys(&mut rows);
        rows
    }

    /// The places the open or picked conversations can move to: those moved to lately
    /// first, then their account's labels (or folders), the inbox and Spam where they
    /// are not already, and a new one. Then the other accounts' folders (`across_rows`),
    /// last: a name typed for a new folder never takes mail to another account's.
    fn move_rows(&self, query: &str) -> Vec<PaletteRow> {
        let account = self.targets_account();
        // Only those of the shared mailbox they are in, or the account's own (`in_scope`),
        // a shared mailbox's Inbox and Spam as the Inbox and Spam below.
        let mut labels: Vec<mail::Label> = account
            .as_deref()
            .map(|a| self.target_labels(a))
            .unwrap_or_default();
        // Not for a shared mailbox's mail (`offers_new_label`).
        let new_label = super::labels::offers_new_label(&labels);
        // Where they all are: the shared mailbox, or the account.
        let address = match (labels.iter().find_map(|l| l.shared.as_ref()), &account) {
            (Some(shared), _) => shared.name.clone(),
            (None, Some(a)) => self.account_address(a),
            (None, None) => String::new(),
        };
        labels.retain(|l| !super::labels::moved_to_as_built_in(l));
        let here = account.as_deref().and_then(|a| self.open_label(a));
        let holders = account
            .as_deref()
            .map(|a| crate::keyboard::Holders::of(self.labels_of(a)))
            .unwrap_or_default();
        let by_id: HashMap<&str, &mail::Label> =
            labels.iter().rev().map(|l| (l.id.as_str(), l)).collect();
        let place = |target: MoveTarget| -> Option<PaletteRow> {
            let (icon, label) = match &target {
                MoveTarget::Inbox => ("inbox", t!("palette-inbox").to_string()),
                MoveTarget::Spam => ("ban", t!("palette-spam").to_string()),
                MoveTarget::Label(id) => {
                    let label = *by_id.get(id.as_str())?;
                    let shown = crate::keyboard::shown_label(&label.name, holders);
                    let icon = if crate::keyboard::is_tag(label) {
                        "tag"
                    } else {
                        "folder"
                    };
                    (icon, shown.to_string())
                }
            };
            let path = match &target {
                MoveTarget::Label(_) => label.rfind('/').map_or(0, |at| at + 1),
                _ => 0,
            };
            Some(PaletteRow {
                head: None,
                icon,
                label,
                path,
                lit: Vec::new(),
                hint: String::new(),
                key: SharedString::default(),
                run: PaletteRun::Move(target),
            })
        };
        let everywhere: Vec<MoveTarget> = self
            .move_choices(&labels)
            .into_iter()
            .filter(|target| !matches!(target, MoveTarget::Label(id) if Some(id.as_str()) == here))
            .collect();
        let words = query.trim();
        let mut rows = Vec::new();
        if words.is_empty() {
            let all: Vec<PaletteRow> = everywhere.iter().cloned().filter_map(place).collect();
            let recent: Vec<PaletteRow> = self
                .recent_moves
                .iter()
                .filter_map(|(a, id)| {
                    let target = MoveTarget::Label(id.clone());
                    (Some(a) == account.as_ref() && everywhere.contains(&target))
                        .then(|| place(target))
                        .flatten()
                })
                .take(RECENT_MOVES)
                .enumerate()
                .map(|(index, mut row)| {
                    row.key = quick_key(index, &all);
                    row
                })
                .collect();
            rows.extend(headed(recent, t!("palette-head-recent")));
            let head = if address.is_empty() {
                t!("palette-head-move-to")
            } else {
                t!("palette-head-everywhere")
            };
            let mut all = headed(all, head);
            if let Some(first) = all.first_mut()
                && !address.is_empty()
            {
                first.hint = address.clone();
            }
            rows.extend(all);
        } else {
            let all: Vec<PaletteRow> = everywhere.iter().cloned().filter_map(place).collect();
            rows.extend(headed(ranked(all, words), t!("palette-head-move-to")));
        }
        if let Some(account) = account.filter(|_| !self.is_demo() && new_label) {
            let folders = self.has_folders(&account);
            rows.push(PaletteRow {
                head: None,
                icon: if folders { "folder" } else { "tag" },
                label: if folders {
                    t!("palette-new-folder").to_string()
                } else {
                    t!("palette-new-label").to_string()
                },
                path: 0,
                lit: Vec::new(),
                hint: String::new(),
                key: SharedString::default(),
                run: PaletteRun::NewLabel,
            });
        }
        // Then the other accounts' folders, each account's under its address.
        rows.extend(self.across_rows(words, false, None));
        rows
    }

    /// The other accounts' folders the open or picked conversations can go to
    /// (`across_places`), each account's under its address, those `words` find; `copy` for
    /// rows that put a copy there and leave the conversation where it is; with `only`,
    /// that account's alone.
    fn across_rows(&self, words: &str, copy: bool, only: Option<&str>) -> Vec<PaletteRow> {
        let mut rows = Vec::new();
        for (address, places) in self.across_places() {
            if only.is_some_and(|only| places.iter().any(|place| place.account != only)) {
                continue;
            }
            let across: Vec<PaletteRow> = places
                .into_iter()
                .map(|place| PaletteRow {
                    head: None,
                    icon: if place.label == "INBOX" {
                        "inbox"
                    } else {
                        "folder"
                    },
                    path: place.name.rfind('/').map_or(0, |at| at + 1),
                    label: place.name.clone(),
                    lit: Vec::new(),
                    hint: String::new(),
                    key: SharedString::default(),
                    run: PaletteRun::MoveAcross(super::move_across::Across { copy, ..place }),
                })
                .collect();
            rows.extend(headed(ranked(across, words), address.into()));
        }
        rows
    }

    /// Move to or Copy to, the two at the top of the bar, the one clicked: with Copy to
    /// only the other accounts' folders are listed, and the one picked gets a copy.
    pub(super) fn set_palette_copy(&mut self, copy: bool, cx: &mut Context<Self>) {
        if self.palette_mode == PaletteMode::Commands || self.palette_copy == copy {
            return;
        }
        self.palette_copy = copy;
        let placeholder = self.palette_placeholder();
        self.palette_input
            .update(cx, |input, cx| input.set_placeholder(&placeholder, cx));
        self.palette_changed(cx);
        self.pending_focus = Some(self.palette_input.read(cx).focus_handle(cx));
        cx.notify();
    }

    /// Tab in the bar: in Move to, where another account can take the conversations, the
    /// other of Move to and Copy to (`set_palette_copy`); else the next row, or with
    /// `back` the one before.
    pub(super) fn palette_tab(&mut self, back: bool, cx: &mut Context<Self>) {
        if self.palette_mode != PaletteMode::Commands && !self.across_places().is_empty() {
            self.set_palette_copy(!self.palette_copy, cx);
        } else {
            self.palette_step(if back { -1 } else { 1 }, cx);
        }
    }

    /// Whether `account` can take the open or picked conversations (`across_places`).
    pub(super) fn takes_across(&self, account: &str) -> bool {
        self.across_places()
            .iter()
            .any(|(_, places)| places.iter().any(|place| place.account == account))
    }

    /// The bar with the folders of `account` alone, to move the open or picked
    /// conversations of another account there. Whether that account can take them.
    pub(super) fn open_palette_into(&mut self, account: &str, cx: &mut Context<Self>) -> bool {
        if !self.takes_across(account) {
            return false;
        }
        self.open_palette(PaletteMode::Move, cx);
        if self.palette {
            self.palette_into = Some(account.to_string());
            self.set_palette_mode(PaletteMode::Into, cx);
        }
        self.palette
    }

    /// An account's address, as the sidebar shows it.
    fn account_address(&self, id: &str) -> String {
        self.email_of(id).unwrap_or_else(|| id.to_string())
    }

    /// Runs the lit row.
    pub(super) fn run_palette(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.palette_rows.get(self.palette_sel).cloned() else {
            return;
        };
        if row.run == PaletteRun::MoveMode {
            if !self.targets().is_empty() {
                self.set_palette_mode(PaletteMode::Move, cx);
            }
            return;
        }
        let typed = self.palette_input.read(cx).text();
        self.close_palette(cx);
        // Whatever the bar was opened for may have moved or gone while it was open.
        let meant = self.palette_for.take();
        let for_threads = matches!(
            row.run,
            PaletteRun::Move(_)
                | PaletteRun::MoveAcross(_)
                | PaletteRun::NewLabel
                | PaletteRun::Labels
                | PaletteRun::Quick(_)
        );
        if for_threads && meant.is_some() && !self.still_meant(&meant, cx) {
            return;
        }
        let name = name_typed(&row.label, &typed);
        self.run_row(row.run, name, cx);
    }

    /// Does what a row does, the bar closed. `name`: what a new label starts with.
    pub(super) fn run_row(&mut self, run: PaletteRun, name: &str, cx: &mut Context<Self>) {
        match run {
            PaletteRun::Command(id) => {
                let Some(shortcut) = crate::shortcuts::find(id) else {
                    return;
                };
                let action = (shortcut.action)();
                // Once the keyboard is back on the mail: the action goes where its key would.
                self.palette_after = Some(Box::new(move |_, window, cx| {
                    window.dispatch_action(action, cx)
                }));
            }
            PaletteRun::Labels => {
                self.palette_after = Some(Box::new(|this, window, cx| {
                    this.toggle_menu(Menu::Labels, window, cx)
                }));
            }
            PaletteRun::LabelAction(action) => self.run_open_label_action(action, cx),
            PaletteRun::ViewSource => self.view_message_source(0, None, cx),
            PaletteRun::CopySource => self.copy_message_source(0, cx),
            PaletteRun::Go(sidebar_row) => self.go_to_row(sidebar_row, cx),
            PaletteRun::GoSpace(id) => self.switch_space(&id, cx),
            PaletteRun::NewSpace => self.open_space_sheet(None, cx),
            PaletteRun::NewSmart => self.open_smart_sheet(None, cx),
            PaletteRun::AnswerQuestion => self.answer_question(cx),
            PaletteRun::DeliverSample => {
                self.deliver_sample_mail(cx);
            }
            PaletteRun::Move(target) => {
                if let (MoveTarget::Label(id), Some(account)) = (&target, self.targets_account()) {
                    self.recent_moves
                        .retain(|(a, l)| !(a == &account && l == id));
                    self.recent_moves.insert(0, (account, id.clone()));
                    self.recent_moves.truncate(12);
                }
                self.move_selected(target, cx)
            }
            PaletteRun::MoveAcross(to) => self.move_across(to, cx),
            PaletteRun::NewLabel => self.open_new_label(true, name, cx),
            PaletteRun::Search(words) => {
                self.focus_search(cx);
                self.search_for(&words, None, cx);
            }
            PaletteRun::Notice(action) => self.notice_acted(action, cx),
            PaletteRun::Quick(id) => self.run_quick_action(&id, cx),
            PaletteRun::MoveMode => {}
        }
        cx.notify();
    }

    /// The bar's row `i`, but for the heading over the one that starts a group.
    fn palette_line(&self, t: &Theme, i: usize, cx: &Context<Self>) -> Option<AnyElement> {
        let row = self.palette_rows.get(i)?;
        let field = self.palette_input.read(cx).focus_handle(cx);
        let listening = crate::a11y::listening();
        let active = i == self.palette_sel;
        let hover = t.hover;
        let lit_color = t.violet;
        let lit = row
            .lit
            .iter()
            .map(|&at| {
                let end = at + row.label[at..].chars().next().map_or(1, char::len_utf8);
                let style = HighlightStyle {
                    color: Some(lit_color),
                    ..Default::default()
                };
                (at..end, style)
            })
            .collect();
        let highlights = split_path(row.path, lit, t.text3);
        let label = StyledText::new(row.label.clone()).with_highlights(highlights);
        // For a screen reader: its name (the group it starts and its hint said
        // after), where it is, its key, and whether it is lit: said as focused while
        // the field beside the rows has the keyboard (a combobox).
        let line = div()
            .id(("palette-row", i))
            .debug_selector(move || format!("palette-row-{i}"))
            .role(gpui::Role::ListBoxOption)
            .aria_label(row.label.clone())
            .when(listening, |d| {
                // Another account's folder says whose it is: the first by its heading.
                let account = match &row.run {
                    PaletteRun::MoveAcross(to) if row.head.is_none() => {
                        self.account_address(&to.account)
                    }
                    _ => String::new(),
                };
                let said = crate::a11y::spoken_join(
                    row.head
                        .iter()
                        .map(|h| h.as_ref())
                        .chain([row.hint.as_str(), account.as_str()]),
                );
                d.when(!said.is_empty(), |d| d.aria_description(said))
                    .when(!row.key.is_empty(), |d| {
                        d.aria_keyshortcuts(crate::shortcuts::shown(&row.key))
                    })
            })
            .aria_selected(active)
            .aria_position_in_set(i + 1)
            .aria_size_of_set(self.palette_rows.len())
            .when(active, |d| d.aria_active_descendant_of(&field))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(10.))
            .px(dp(12.))
            .h(dp(PALETTE_ROW))
            .rounded(dp(10.))
            .cursor_pointer()
            .when(active, |d| d.bg(t.selected))
            .when(active && crate::ui::keyboard_focus(), |d| {
                d.relative().child(crate::ui::focus_edge(t, 10.))
            })
            .when(!active, |d| d.hover(move |s| s.bg(hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.palette_sel = i;
                this.run_palette(cx)
            }))
            .child(icon(row.icon, 16., if active { t.text } else { t.text2 }))
            .child(
                // Gives way to the row's key, and to the one being typed.
                div()
                    .min_w_0()
                    .max_w(dp(380.))
                    .truncate()
                    .when(active, |d| d.font_weight(FontWeight::MEDIUM))
                    .child(label),
            )
            .child(div().flex_1())
            .when(!row.hint.is_empty(), |d| {
                d.child(
                    div()
                        .flex_none()
                        .max_w(dp(200.))
                        .truncate()
                        .child(meta(row.hint.clone(), t.text3)),
                )
            })
            .map(|d| match self.record_cap(t).filter(|_| active) {
                Some(typing) => d.child(typing),
                None if row.key.is_empty() => d,
                None => d.child(
                    div()
                        .flex()
                        .flex_none()
                        .gap(dp(3.))
                        .children(row.key.split(' ').map(|k| kbd(t, k))),
                ),
            });
        Some(line.into_any_element())
    }

    pub(super) fn palette(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let listening = crate::a11y::listening();
        let rows = self
            .palette_rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| {
                // Only those in view are made, and the lit one.
                let line = if i == self.palette_sel {
                    self.palette_line(t, i, cx)?
                } else {
                    let (t, nimbra) = (*t, cx.entity());
                    crate::ui::row_in_view(PALETTE_ROW, move |_, cx| {
                        nimbra.update(cx, |this, cx| this.palette_line(&t, i, cx))
                    })
                };
                let Some(head) = &row.head else {
                    return Some(line);
                };
                let head = div()
                    .pl(dp(12.))
                    // The first heading sits on the list's own space; the others keep a gap
                    // from the row above.
                    .pt(dp(if i == 0 { 4. } else { 10. }))
                    .pb(dp(4.))
                    .child(overline(crate::i18n::upper(head), t.text3));
                let headed = div().flex().flex_col().child(head).child(line);
                Some(headed.into_any_element())
            })
            .collect::<Vec<_>>();
        let empty = self.palette_rows.is_empty();
        let panel_w = self.panel_width();
        let moving = self.palette_mode != PaletteMode::Commands;
        let enter = match self.palette_rows.get(self.palette_sel).map(|r| &r.run) {
            Some(PaletteRun::MoveAcross(to)) if to.copy => t!("palette-across-enter-copy"),
            Some(PaletteRun::Move(_) | PaletteRun::MoveAcross(_)) => t!("palette-enter-move"),
            Some(PaletteRun::Go(_) | PaletteRun::GoSpace(_)) => t!("palette-enter-open"),
            Some(PaletteRun::Search(_)) => t!("palette-enter-search"),
            _ => t!("palette-enter-run"),
        };

        // Move to and, where another account can take them, Copy to: the one lit is what
        // picking a folder does, the other a click away.
        let (copy, can_copy) = (
            self.palette_copy,
            // Still shown lit once nothing can take a copy any more (an account gone).
            moving && (self.palette_copy || !self.across_places().is_empty()),
        );
        let chip = |id: &'static str, label: SharedString, on: bool| {
            div()
                .id(id)
                .role(gpui::Role::Button)
                .aria_label(label.clone())
                .aria_selected(on)
                .flex_none()
                .px(dp(8.))
                .py(dp(3.))
                .rounded(dp(6.))
                .font_weight(FontWeight::MEDIUM)
                .when(on, |d| {
                    d.bg(Hsla {
                        a: 0.16,
                        ..t.violet
                    })
                    .text_color(t.violet)
                })
                .when(!on, |d| {
                    d.text_color(t.text3)
                        .cursor_pointer()
                        .hover(|s| s.text_color(t.text))
                })
                .child(label)
        };
        let move_chip = chip("palette-move-chip", t!("palette-move-to-badge"), !copy).on_click(
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.set_palette_copy(false, cx)
            }),
        );
        let copy_chip = chip("palette-copy-chip", t!("palette-across-copy-badge"), copy).on_click(
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.set_palette_copy(true, cx)
            }),
        );

        div()
            .id("scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .pt(dp(super::finder::PANEL_TOP))
            .bg(t.scrim)
            .occlude()
            .on_click(cx.listener(|this, _, _, cx| this.close_palette(cx)))
            .child(
                super::finder::panel(t, panel_w)
                    .id("palette")
                    .capture_key_up(cx.listener(|this, _, _, _| this.palette_answered = None))
                    .key_context(super::palette_keys::PALETTE)
                    .on_action(cx.listener(
                        |this, _: &super::palette_keys::ChangeKey, window, cx| {
                            this.start_record(window, cx)
                        },
                    ))
                    .role(gpui::Role::Dialog)
                    .aria_label(if moving {
                        t!("palette-move-to-badge")
                    } else {
                        t!("palette-a11y")
                    })
                    .on_click(|_, _, cx| cx.stop_propagation())
                    // The field as the search panel's: its size, space and icon.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(12.))
                            .pl(dp(20.))
                            .pr(dp(16.))
                            .py(dp(16.))
                            .border_b_1()
                            .border_color(t.border)
                            .child(icon(
                                if moving { "folder-input" } else { "search" },
                                18.,
                                t.text3,
                            ))
                            .when(moving, |d| {
                                d.child(move_chip).when(can_copy, |d| d.child(copy_chip))
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .text_size(dp(17.))
                                    .child(self.palette_input.clone()),
                            ),
                    )
                    // How many rows the words found, said as they change.
                    .child(
                        div()
                            .id("palette-count")
                            .absolute()
                            .size_0()
                            .role(gpui::Role::Status)
                            .aria_live(gpui::Live::Polite)
                            .when(listening, |d| {
                                d.aria_label(if empty {
                                    t!("palette-no-matches")
                                } else {
                                    t!("palette-count-a11y", n = self.palette_rows.len())
                                })
                            }),
                    )
                    .child(
                        div()
                            .id("palette-rows")
                            .role(gpui::Role::ListBox)
                            .aria_label(t!("palette-results-a11y"))
                            .flex()
                            .flex_col()
                            .max_h(dp(self.panel_rows_height(0.)))
                            .overflow_y_scroll()
                            .track_scroll(&self.palette_scroll)
                            .p(dp(PALETTE_PAD))
                            .when(empty, |d| {
                                d.child(div().px(dp(10.)).py(dp(12.)).text_color(t.text3).child(
                                    if moving && self.palette_input.read(cx).text().is_empty() {
                                        t!("palette-nowhere")
                                    } else {
                                        t!("palette-no-matches")
                                    },
                                ))
                            })
                            .children(rows),
                    )
                    .children(self.record_note(t))
                    .child({
                        let change_key = crate::shortcuts::glyph("cmd-enter");
                        let change_keys = [change_key.as_str()];
                        let change = t!("palette-hint-shortcut");
                        let (navigate, commands, close) = (
                            t!("palette-hint-navigate"),
                            t!("palette-hint-commands"),
                            t!("palette-hint-close"),
                        );
                        let mut hints: Vec<(&[&str], &str)> =
                            vec![(&["↑", "↓"], &navigate), (&["↵"], &enter)];
                        let other = match copy {
                            true => t!("palette-move-to-badge"),
                            false => t!("palette-across-copy-badge"),
                        };
                        if can_copy {
                            hints.push((&["⇥"], &other));
                        }
                        let move_to = t!("palette-move-to-badge");
                        match self.palette_mode {
                            PaletteMode::Commands => {}
                            PaletteMode::Move => hints.push((&["⌫"], &commands)),
                            PaletteMode::Into => hints.push((&["⌫"], &move_to)),
                        }
                        if self.lit_row_id().is_some() {
                            hints.push((&change_keys, &change));
                        }
                        hints.push((&["esc"], &close));
                        match self.record_hints() {
                            Some(typing) => {
                                let typing: Vec<(&[&str], &str)> =
                                    typing.iter().map(|(k, l)| (&k[..], l.as_ref())).collect();
                                super::finder::panel_footer(t, panel_w, &typing, cx)
                            }
                            None => super::finder::panel_footer(t, panel_w, &hints, cx),
                        }
                    }),
            )
    }
}

/// The lit characters' highlights with the dimmed path (`0..path`) around them, in order,
/// as GPUI wants its highlights: sorted and not overlapping.
fn split_path(
    path: usize,
    mut lit: Vec<(std::ops::Range<usize>, HighlightStyle)>,
    dim: Hsla,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    lit.sort_by_key(|(range, _)| range.start);
    let dimmed = HighlightStyle {
        color: Some(dim),
        ..Default::default()
    };
    let mut out = Vec::new();
    let mut at = 0;
    for (range, style) in lit {
        if at < path && at < range.start {
            out.push((at..range.start.min(path), dimmed));
        }
        at = range.end;
        out.push((range, style));
    }
    if at < path {
        out.push((at..path, dimmed));
    }
    out
}

#[cfg(test)]
#[path = "palette_tests.rs"]
mod window_tests;

#[cfg(test)]
mod tests {
    use super::{PaletteRow, PaletteRun, fuzzy, name_typed, quick_key, split_path};

    fn place(name: &str) -> PaletteRow {
        PaletteRow {
            head: None,
            icon: "folder",
            label: name.to_string(),
            path: 0,
            lit: Vec::new(),
            hint: String::new(),
            key: Default::default(),
            run: PaletteRun::MoveMode,
        }
    }

    #[test]
    fn a_new_folder_starts_with_the_name_typed_but_not_with_its_rows_words() {
        assert_eq!(name_typed("New folder…", " Bills "), "Bills");
        assert_eq!(name_typed("New folder…", "old"), "old");
        for own in ["", "new", "New folder", "folder", "New folder…"] {
            assert_eq!(name_typed("New folder…", own), "", "{own}");
        }
    }

    #[test]
    fn a_recent_place_is_one_key_away_unless_a_name_has_that_digit() {
        let plain = [place("Inbox"), place("Clients/Acme"), place("Travel")];
        let keys: Vec<_> = (0..3).map(|i| quick_key(i, &plain)).collect();
        assert_eq!(keys, ["1", "2", "3"]);
        // Typing "2026" finds the folder: 2 is not a jump there, 1 and 3 still are.
        let years = [place("Inbox"), place("2026"), place("Travel")];
        let keys: Vec<_> = (0..3).map(|i| quick_key(i, &years)).collect();
        assert_eq!(keys, ["1", "", "3"]);
    }

    #[test]
    fn the_typed_letters_are_found_in_order_whatever_their_case() {
        let (_, lit) = fuzzy("mov", "Move to inbox").unwrap();
        assert_eq!(lit, vec![0, 1, 2]);
        assert!(fuzzy("acm", "Clients/Acme").is_some());
        assert!(fuzzy("xyz", "Move to inbox").is_none());
        assert!(fuzzy("vom", "Move").is_none());
    }

    #[test]
    fn a_match_at_the_start_of_words_ranks_above_one_inside_them() {
        let start = fuzzy("mt", "Move to").unwrap().0;
        let inside = fuzzy("mt", "Formatting").unwrap().0;
        assert!(start > inside);
        let early = fuzzy("in", "Inbox").unwrap().0;
        let late = fuzzy("in", "Move to inbox").unwrap().0;
        assert!(early > late);
    }

    #[test]
    fn a_name_is_matched_where_it_is_not_from_a_letter_before_it() {
        let (_, lit) = fuzzy("personal", "Go to Space Personal").unwrap();
        assert_eq!(lit, (12..20).collect::<Vec<_>>());
        // No better further on: the first.
        assert_eq!(fuzzy("a", "xa xa").unwrap().1, vec![1]);
        // Byte offsets, past letters of more than one.
        assert_eq!(fuzzy("b", "éb").unwrap().1, vec![2]);
    }

    #[test]
    fn spaces_typed_are_not_looked_for() {
        assert!(fuzzy("move to", "Move to trash").is_some());
        assert_eq!(fuzzy("  ", "Anything"), Some((0, Vec::new())));
    }

    #[test]
    fn a_dimmed_path_is_cut_around_the_lit_letters() {
        let lit = gpui::HighlightStyle {
            color: Some(gpui::red()),
            ..Default::default()
        };
        let dim = gpui::blue();
        // "Clients/Acme": the path is 8 bytes, "l" (1) and "A" (8) are lit.
        let out = split_path(8, vec![(1..2, lit), (8..9, lit)], dim);
        let ranges: Vec<_> = out.iter().map(|(r, _)| r.clone()).collect();
        assert_eq!(ranges, vec![0..1, 1..2, 2..8, 8..9]);
    }
}

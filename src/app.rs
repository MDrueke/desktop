use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Context, Div, Entity, FocusHandle,
    Focusable as _, FontStyle, FontWeight, HighlightStyle, Hsla, MouseButton, SharedString,
    Stateful, StyledText, Transformation, Window, actions, div, ease_out_quint, percentage,
    prelude::*, px, relative,
};

use crate::a11y::Accessible as _;
use crate::arrival::{Arrival, drop_for};
use crate::checking::{Asked, Checks, within, within_unless};
use crate::data::{Mail, inbox};
use crate::gmail;
use crate::input::{InputEvent, TextInput};
use crate::keyboard::{self, LabelRow, Listed, Pane, Row as SidebarRow};
use crate::leaving::{self, End, Leaving, SavedAs, Steps, Underway};
use crate::mail::{self, View};
use crate::rich::{self, Block, Kind};
use crate::scheduled::{self, Scheduled, SendReport};
use crate::sending::{Job, QueuedMail, Stage};
use crate::settings::AliasSource;
use crate::theme::{Theme, Tone, c, fade, gradient};
use crate::toast::{self, Toast};
use crate::ui::{
    Attached, ButtonKind, OnPress, OwnPress, Press, attachment_pill, avatar, button, dp,
    from_screen, icon, icon_button, icon_button_moved, icon_button_nudged, kbd, meta, mono,
    overline, pill, shadow, tip, to_screen, zoom,
};
use crate::webview::HtmlView;
use nimbra_core::accounts::Kind as AccountKind;

#[path = "message_window.rs"]
mod message_window;
use message_window::MessageWindow;

#[path = "raw_source.rs"]
mod raw_source;

#[path = "skeleton.rs"]
mod skeleton;

#[path = "selection.rs"]
mod selection;
use selection::ReaderSelection;
pub(crate) use selection::word_at;

#[path = "add_account.rs"]
mod add_account;
use add_account::AccountSheet;
pub(crate) use add_account::link_bindings as account_link_bindings;

#[path = "settings_keys.rs"]
mod settings_keys;
pub(crate) use keyboard_menus::focus_ring;
pub(crate) use settings_keys::bindings as settings_key_bindings;
pub(crate) use settings_keys::paint_ring;

// The open conversation from the keyboard: Tab, Shift-Tab, Return and Esc in the reader.
#[path = "reader_keys.rs"]
pub(crate) mod reader_keys;
pub(crate) use reader_keys::bindings as reader_key_bindings;

#[path = "empty_space.rs"]
mod empty_space;
#[path = "settings_window.rs"]
mod settings_window;
use settings_window::SettingsWindow;

#[path = "certificates.rs"]
mod certificates;
#[path = "openpgp_keys.rs"]
mod openpgp_keys;
use openpgp_keys::WantedKeys;
#[path = "composer.rs"]
mod composer;
#[path = "composer_fold.rs"]
mod composer_fold;
pub(crate) use composer::pill_bindings as compose_pill_bindings;
use composer::*;
pub(crate) use labels::sheet_bindings as label_sheet_bindings;

#[path = "local_drafts.rs"]
mod local_drafts;
#[path = "outgoing.rs"]
mod outgoing;

#[path = "attachment_picks.rs"]
mod attachment_picks;
#[path = "attachments_out.rs"]
mod attachments_out;
#[path = "date_folds.rs"]
mod date_folds;
#[path = "file_pictures.rs"]
mod file_pictures;
#[path = "files_view.rs"]
mod files_view;
#[path = "icon_motion.rs"]
mod icon_motion;
use icon_motion::{Act, Motion, with_motion};
#[path = "layout_presets.rs"]
mod layout_presets;
#[path = "new_senders.rs"]
mod new_senders;
#[path = "scheduled_view.rs"]
mod scheduled_view;
#[path = "screener.rs"]
mod screener;
#[path = "send_window.rs"]
pub(crate) mod send_window;
#[cfg(test)]
#[path = "send_window_tests.rs"]
mod send_window_tests;
use outgoing::Unreached;
use scheduled_view::{SCHEDULED_LABEL, scheduled_row};

#[path = "field_menu.rs"]
pub(crate) mod field_menu;
#[path = "menus.rs"]
mod menus;
use menus::*;

#[path = "accounts.rs"]
mod accounts;

#[path = "apple_contacts.rs"]
mod apple_contacts;

#[path = "mailbox.rs"]
mod mailbox;
// Listening for new mail on several accounts' servers at once.
#[path = "server_waits.rs"]
mod server_waits;

#[path = "kept.rs"]
mod kept;
// Links to an email (`nimbra://message/…`): opening one from another app, and Copy Nimbra link.
#[path = "message_links.rs"]
mod message_links;
// What the Mac's desktop widgets show (`widgets`).
#[cfg(target_os = "macos")]
#[path = "widget_content.rs"]
mod widget_content;
// `.eml` files opened from the file manager, and messages attached to others, each in a
// window of its own (`eml_files`).
#[path = "opened_emails.rs"]
mod opened_emails;
// The last account's mail, read at launch while the window is made.
#[path = "prefetch.rs"]
mod prefetch;
pub(crate) use prefetch::start as prefetch;
// A rate limit before anything loaded, and a new account's first download.
#[path = "first_sync.rs"]
mod first_sync;
// Accounts whose servers have stopped answering, and when that is said.
#[path = "reached.rs"]
mod reached;
// Settings › Diagnostics: a report to copy or send to support.
#[path = "diagnostics.rs"]
mod diagnostics;
// Labels and folders dragged among the sidebar's.
#[path = "drag_labels.rs"]
mod drag_labels;
// Right-click menus and dragging in the sidebar, from the keyboard.
#[path = "image_menu.rs"]
pub(crate) mod image_menu;
#[path = "keyboard_menus.rs"]
pub(crate) mod keyboard_menus;
// Conversations dragged from the list onto the sidebar.
#[path = "drag_threads.rs"]
mod drag_threads;

#[path = "attachment_flags.rs"]
mod attachment_flags;
use attachment_flags::FilesAsked;

#[path = "find_bar.rs"]
mod find_bar;
#[path = "finder.rs"]
mod finder;
#[cfg(target_os = "linux")]
pub(crate) use find_bar::finds as find_ranges;
pub(crate) use finder::found_ranges as finder_ranges;
use finder::*;

#[path = "labels.rs"]
mod labels;
use labels::*;

// The newsletter question (`crate::news`).
#[path = "news_sheet.rs"]
mod news_sheet;
use news_sheet::NewsSheet;

#[path = "threads.rs"]
mod threads;
use threads::*;

// What signing out of an account would lose.
#[path = "unsent.rs"]
mod unsent;

// The action queue: the list header's pill and Actions (`Menu::Queue`).
#[path = "queue.rs"]
mod queue;

#[path = "sidebar.rs"]
mod sidebar;
#[path = "sidebar_docks.rs"]
mod sidebar_docks;
use sidebar::*;

#[path = "list.rs"]
mod list;
use list::*;

#[path = "note_card.rs"]
mod note_card;
#[path = "reply_later_run.rs"]
mod reply_later_run;

#[path = "person_card.rs"]
mod person_card;
#[path = "person_line.rs"]
mod person_line;
#[path = "scam_card.rs"]
mod scam_card;

// The tints colour rules give the list's rows, and the sheet a rule is made in.
#[path = "color_rule_sheet.rs"]
mod color_rule_sheet;
pub(crate) use color_rule_sheet::rule_sheet_bindings;
#[path = "assistant_settings.rs"]
mod assistant_settings;
#[path = "assistant_setup.rs"]
mod assistant_setup;
#[path = "assistant_suggest.rs"]
mod assistant_suggest;
#[cfg(test)]
#[path = "reply_later_tests.rs"]
mod reply_later_tests;
#[path = "row_tints.rs"]
mod row_tints;
#[path = "smart_mailbox_sheet.rs"]
mod smart_mailbox_sheet;
#[cfg(test)]
#[path = "smart_mailbox_tests.rs"]
mod smart_mailbox_tests;

// Spaces: groups of accounts, and switching between them (`spaces.rs`).
#[path = "space_menu.rs"]
mod space_menu;
#[path = "space_sheet.rs"]
mod space_sheet;
pub(crate) use space_sheet::sheet_bindings as space_sheet_bindings;
#[path = "space_swipe.rs"]
mod space_swipe;
#[path = "spaces.rs"]
pub(crate) mod spaces;
pub use spaces::GoSpace;
// The sample mail with Spaces: each account's own inbox, and mail arriving over time.
#[path = "sample_spaces.rs"]
mod sample_spaces;
// The inbox with senders grouped: one row for all of a sender's conversations.
#[path = "group_actions.rs"]
mod group_actions;
use group_actions::GroupAsk;
#[path = "group_older.rs"]
mod group_older;
#[path = "group_row.rs"]
mod group_row;
#[path = "grouped_list.rs"]
mod grouped_list;
#[path = "open_group.rs"]
mod open_group;

// Two-finger swipes on the list's rows (`swipe.rs` decides, this draws and runs them).
#[cfg(test)]
#[path = "a11y_tests.rs"]
pub(crate) mod a11y_tests;
#[cfg(test)]
#[path = "account_switch_tests.rs"]
mod account_switch_tests;
#[cfg(test)]
#[path = "app_tests.rs"]
mod app_tests;
#[cfg(test)]
#[path = "attachment_picks_tests.rs"]
mod attachment_picks_tests;
#[cfg(test)]
#[path = "bulk_tests.rs"]
mod bulk_tests;
#[cfg(test)]
#[path = "certificates_tests.rs"]
mod certificates_tests;
#[cfg(test)]
#[path = "color_rules_tests.rs"]
mod color_rules_tests;
#[cfg(test)]
#[path = "conversation_draft_tests.rs"]
mod conversation_draft_tests;
#[cfg(test)]
#[path = "date_folds_tests.rs"]
mod date_folds_tests;
#[cfg(test)]
#[path = "draft_once_tests.rs"]
mod draft_once_tests;
#[cfg(test)]
#[path = "draft_probe_tests.rs"]
mod draft_probe_tests;
#[cfg(test)]
#[path = "files_view_tests.rs"]
mod files_view_tests;
#[cfg(test)]
#[path = "find_bar_tests.rs"]
mod find_bar_tests;
#[cfg(test)]
#[path = "first_sync_tests.rs"]
mod first_sync_tests;
#[cfg(test)]
#[path = "flow_tests.rs"]
pub(crate) mod flow_tests;
#[cfg(test)]
#[path = "forgot_tests.rs"]
mod forgot_tests;
#[cfg(test)]
#[path = "group_actions_tests.rs"]
mod group_actions_tests;
#[cfg(test)]
#[path = "kept_rows_tests.rs"]
mod kept_rows_tests;
#[cfg(test)]
#[path = "layout_presets_tests.rs"]
mod layout_presets_tests;
#[cfg(test)]
#[path = "local_drafts_tests.rs"]
mod local_drafts_tests;
#[cfg(test)]
#[path = "mail_safety_tests.rs"]
mod mail_safety_tests;
#[cfg(test)]
#[path = "move_across_tests.rs"]
mod move_across_tests;
#[cfg(test)]
#[path = "no_network_tests.rs"]
mod no_network_tests;
#[cfg(test)]
#[path = "open_group_tests.rs"]
mod open_group_tests;
#[cfg(test)]
#[path = "openpgp_keys_tests.rs"]
mod openpgp_keys_tests;
#[cfg(test)]
#[path = "pane_below_tests.rs"]
mod pane_below_tests;
#[cfg(test)]
#[path = "person_card_tests.rs"]
mod person_card_tests;
#[cfg(test)]
#[path = "place_tests.rs"]
mod place_tests;
#[cfg(test)]
#[path = "pull_tests.rs"]
mod pull_tests;
#[cfg(test)]
#[path = "question_tests.rs"]
mod question_tests;
#[cfg(test)]
#[path = "quick_save_tests.rs"]
mod quick_save_tests;
#[cfg(test)]
#[path = "quick_tests.rs"]
mod quick_tests;
#[cfg(test)]
#[path = "reached_tests.rs"]
mod reached_tests;
#[cfg(test)]
#[path = "reader_keys_tests.rs"]
mod reader_keys_tests;
#[cfg(test)]
#[path = "sample_spaces_tests.rs"]
mod sample_spaces_tests;
#[cfg(test)]
#[path = "scam_inbox_tests.rs"]
mod scam_inbox_tests;
#[cfg(test)]
#[path = "screener_tests.rs"]
mod screener_tests;
#[cfg(test)]
#[path = "send_later_tests.rs"]
mod send_later_tests;
#[cfg(test)]
#[path = "sender_groups_tests.rs"]
mod sender_groups_tests;
#[cfg(test)]
#[path = "spaces_tests.rs"]
mod spaces_tests;
#[path = "swiping.rs"]
mod swiping;
#[cfg(test)]
#[path = "templates_tests.rs"]
mod templates_tests;
#[cfg(all(test, target_os = "macos"))]
#[path = "widget_content_tests.rs"]
mod widget_content_tests;

#[path = "desk.rs"]
mod desk;

// Writing help in the reader: the summary and translation card (`crate::ai`).
#[path = "ai_compose.rs"]
mod ai_compose;
// Writing help's Fix grammar, in the message itself.
#[path = "proofread.rs"]
mod proofread;
// The composer's templates: saved messages to start from.
#[path = "ai_ui.rs"]
mod ai_ui;
#[path = "ask_panel.rs"]
mod ask_panel;
#[path = "reading.rs"]
pub(crate) mod reading;
#[path = "subscriptions.rs"]
mod subscriptions;
#[path = "template_variables.rs"]
mod template_variables;
#[path = "templates.rs"]
mod templates;
pub(crate) use reading::file_size;
use reading::*;

#[path = "palette.rs"]
mod palette;
#[path = "palette_keys.rs"]
mod palette_keys;
pub use palette_keys::{RunPaletteRow, palette_key_bindings};

// The sidebar, the list and the reading pane, each a view of its own (`panes.rs`).
#[path = "panes.rs"]
mod panes;

#[path = "move_across.rs"]
mod move_across;
#[path = "pictures.rs"]
mod pictures;
#[path = "quick_run.rs"]
mod quick_run;
#[path = "quick_save.rs"]
mod quick_save;
#[path = "row_people.rs"]
mod row_people;

#[path = "settings_file.rs"]
mod settings_file;
#[path = "shortcuts_sheet.rs"]
mod shortcuts_sheet;
use shortcuts_sheet::ShortcutsSheet;
#[path = "snooze_menu.rs"]
mod snooze_menu;
#[path = "suggest_popup.rs"]
mod suggest_popup;
use snooze_menu::SnoozeMenu;

#[path = "system_events.rs"]
mod system_events;
pub use system_events::{
    ActualSize, DockDrafts, DockInbox, DockSent, DockSnoozed, DockStarred, TextBigger, TextDefault,
    TextSmaller, UseDarkAppearance, UseLightAppearance, UseSystemAppearance, ZoomIn, ZoomOut,
    install as install_system_actions,
};
// The mail text size: the Aa button's popover, ⌘+ and ⌘-.
#[path = "text_size.rs"]
mod text_size;

actions!(
    nimbra,
    [
        Next,
        Prev,
        MarkDone,
        Undo,
        TogglePalette,
        OpenSnooze,
        MoveTo,
        /// L: the tag button's menu of labels.
        AddLabel,
        /// N: the open conversation's note, to write or change (`note_card.rs`).
        AddNote,
        /// On the Reply later pile, or off it (`reply_later_run.rs`).
        ReplyLater,
        ReplyWith,
        Dismiss,
        Confirm,
        ToggleTheme,
        ToggleSidebar,
        ToggleList,
        ToggleStar,
        MarkUnread,
        Trash,
        ReportSpam,
        /// Searches for mail from the thread's sender (`finder::Related::From`).
        FindFromSender,
        /// Searches for all mail with the thread's sender, both ways.
        FindWithSender,
        /// Searches for mail with the thread's subject.
        FindSameSubject,
        /// Copies the address of the thread's sender (`finder::related_person`).
        CopySenderAddress,
        /// A colour rule for mail like the thread (`color_rule_sheet.rs`).
        ColorMail,
        /// The card of the person the thread is with (`person_card.rs`).
        ShowPerson,
        Compose,
        Reply,
        ReplyAll,
        ForwardMessage,
        SendMail,
        SaveDraft,
        ToggleFullCompose,
        AttachFiles,
        /// Shows the message's Cc and Bcc fields, with the keyboard in Cc, or hides them.
        ToggleCcBcc,
        /// The search panel's Trash and Spam switch (`finder.rs`).
        SearchAnywhere,
        SendLaterMenu,
        ToggleOriginal,
        /// The bar that finds words in the open conversation (`find_bar`), and going from
        /// one found to the next.
        FindInMessage,
        FindNext,
        FindPrev,
        /// A summary of the open conversation from the user's own model (`ai_ui`).
        AiSummarize,
        /// The newest message in the app's language (`ai_ui`).
        AiTranslateMessage,
        /// The newest message in a language picked from a list (`ai_ui`).
        AiTranslateTo,
        /// The newsletters the user gets (`subscriptions`).
        ShowSubscriptions,
        /// The panel beside the mail where the user asks about it (`ask_panel`).
        AiAsk,
        /// Writing help's menu in the composer (`ai_compose`).
        AiCompose,
        /// Turns images in the reader off, or on again (`Settings::reader_images`).
        ToggleReaderImages,
        FocusSearch,
        HideWindow,
        Back,
        Forward,
        Reload,
        OpenSettings,
        SelectAllThreads,
        /// The open conversation, every message (⌘P).
        Print,
        /// The message being read (⇧⌘P).
        PrintMessage,
        HideApp,
        /// Nimbra › About Nimbra.
        AboutNimbra,
        /// Nimbra › Check for Updates…
        CheckForUpdates,
        /// Help › Report a Problem…: a new issue on GitHub.
        ReportProblem,
        /// Help › Release Notes: this version's, on the website.
        ReleaseNotes,
        /// Help › Diagnostics…: Settings › Diagnostics.
        Diagnostics,
        HideOthers,
        ShowAll,
        Minimize,
        // Menu-bar twins of actions whose shortcut is a bare key (E, R, S…). A menu item
        // takes its action's shortcut as a system key equivalent, which would fire while
        // typing; these have no shortcut of their own.
        MenuReply,
        MenuReplyAll,
        MenuForwardMessage,
        /// Message › Forward as Attachment (no shortcut).
        MenuForwardAsAttachment,
        /// Message › View Source (.eml) (no shortcut).
        MenuViewSource,
        MenuMarkDone,
        MenuMarkUnread,
        MenuStar,
        MenuTrash,
        MenuReportSpam,
        MenuSnooze,
        MenuMoveTo,
        MenuCommandPalette,
        MenuUndo,
        MenuToggleOriginal,
        MenuToggleSidebar,
        MenuSearch,
        MenuFindInMessage,
        MenuShortcuts,
        // Twins of actions whose keys can be changed, for when none of their keys works
        // anywhere in the app (see `shortcut_item` in main.rs).
        MenuCompose,
        MenuReload,
        MenuToggleList,
        MenuToggleTheme,
        Quit,
        // The keyboard (see `keyboard.rs`).
        FocusSidebar,
        OpenSidebarRow,
        First,
        Last,
        PickThread,
        PickDown,
        PickUp,
        OpenInWindow,
        PageDown,
        PageUp,
        ToggleShortcuts,
        GoInbox,
        GoStarred,
        GoSnoozed,
        GoSent,
        GoDrafts,
        GoAllMail,
        GoScheduled,
        SendScheduledNow,
        /// The next Space in the switcher, round from the last to the first (`spaces.rs`).
        NextSpace,
        /// The Space before.
        PrevSpace
    ]
);

/// Work a palette row leaves for once the keyboard is back on the mail (`palette_after`).
type PaletteAfter = Box<dyn FnOnce(&mut Nimbra, &mut Window, &mut Context<Nimbra>)>;

/// ⌘1 to ⌘9: All inboxes, then each account (`keyboard::Sidebar::numbered`).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = nimbra, no_json)]
pub struct GoNumber(pub usize);

/// What a notice's button beside Dismiss does.
#[derive(Clone, PartialEq, Debug)]
pub enum NoticeAction {
    /// Opens Scheduled (a Send later notice).
    ViewScheduled,
    /// Signs in to this Microsoft account again, asking to send through Microsoft
    /// (`smtp::TurnedOff`: its organization turned SMTP off).
    SignInToSend(String),
    /// Opens this IMAP account's Sent in Settings › Accounts › Mailbox behaviors: it has no
    /// Sent folder, so the copies of what it sends wait on this device until one is chosen.
    ChooseSent(String),
    /// Brings back a conversation's note just deleted.
    RestoreNote(ThreadKey, crate::notes::Note),
    /// Checks for mail again (accounts whose servers did not answer).
    CheckAgain,
    /// Signs in again to this account, which is not the one shown.
    SignInAgain(String),
}

impl NoticeAction {
    /// The button's word.
    pub fn label(&self) -> SharedString {
        match self {
            NoticeAction::ViewScheduled => t!("app-notice-view"),
            NoticeAction::SignInToSend(_) | NoticeAction::SignInAgain(_) => {
                t!("settings-account-sign-in-again")
            }
            NoticeAction::CheckAgain => t!("app-status-try-again"),
            NoticeAction::ChooseSent(_) => t!("sending-choose-sent"),
            NoticeAction::RestoreNote(..) => t!("actions-menu-undo"),
        }
    }
}

/// Where the app is in connecting to a mailbox.
#[derive(Clone, PartialEq)]
enum Status {
    /// Built-in sample data, no network.
    Demo,
    SignedOut,
    SigningIn,
    Loading,
    Ready,
    Failed(SharedString),
}

/// Something that needs a yes before it happens.
#[derive(Clone)]
enum Ask {
    /// Delete these threads for good, by (thread id, account).
    DeleteForever(Vec<(String, String)>),
    /// Mark a group's conversations done, move them to Trash, or delete them for good
    /// (`group_actions.rs`).
    DoneGroup(GroupAsk),
    TrashGroup(GroupAsk),
    DeleteGroupForever(GroupAsk),
    /// Ask Google for permanent deletion, then do what was asked (the account shown's).
    GrantFullAccess(Granted),
    /// Empty Trash or Spam for good, in these accounts (every account's under All inboxes).
    EmptyBin(mail::Bin, Vec<String>),
    /// Delete a label (it, and its name as shown). Kept whole, as it was when asked: the
    /// sheet says what happens to its mail, also once the labels are listed anew.
    DeleteLabel(mail::Label, String),
    /// Delete a label of every account's (under All inboxes) from the accounts picked:
    /// its name, and by account the label there and whether it is picked.
    DeleteEveryLabel(String, Vec<(String, mail::Label, bool)>),
    /// Let an assistant (named) use Nimbra (`mcp`): the server waits for the answer. Closing
    /// the sheet any other way drops it, which the server takes as a no for now.
    AllowAssistant(String, Answer<bool>),
    /// Send a draft an assistant wrote (`mcp`), shown whole: only this yes sends it.
    SendForAssistant(Arc<AssistantSend>),
    /// Make or delete a filter an assistant asks for (`mcp`), shown whole: only this yes
    /// does it.
    FilterForAssistant(Arc<AssistantFilter>),
    /// An assistant asks to set up a smart mailbox or change a setting (`assistant_setup.rs`).
    SetupForAssistant(Arc<assistant_setup::AssistantSetup>),
    /// An assistant wants to suggest changes to a draft the user wrote
    /// (`assistant_suggest.rs`).
    SuggestForAssistant(Arc<assistant_suggest::AssistantSuggest>),
    /// Delete a Space, by id: its accounts move to the first Space left (`spaces.rs`).
    DeleteSpace(String),
}

/// An assistant's name as people know it: MCP clients name themselves in lower case
/// (`claude-ai`, `cursor`), so the known ones get their product's name and the rest a
/// capital for each word.
pub(crate) fn assistant_name(client: &str) -> String {
    match client.trim().to_ascii_lowercase().as_str() {
        "claude" | "claude-ai" => "Claude".into(),
        "claude-code" => "Claude Code".into(),
        "cursor" | "cursor-vscode" => "Cursor".into(),
        "vscode" | "visual-studio-code" => "VS Code".into(),
        _ => client
            .split(['-', '_', ' '])
            .filter(|word| !word.is_empty())
            .map(|word| {
                let mut chars = word.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// A filter an assistant asks to make or delete, as the sheet shows it.
pub(crate) struct AssistantFilter {
    pub(crate) client: String,
    pub(crate) email: String,
    pub(crate) filter: nimbra_core::filters::Filter,
    pub(crate) delete: bool,
    pub(crate) labels: Vec<mail::Label>,
    /// When the assistant stops waiting: a yes after it does nothing.
    pub(crate) until: std::time::Instant,
    pub(crate) answer: Answer<bool>,
}

/// A draft an assistant asks to send, as the sheet shows it.
pub(crate) struct AssistantSend {
    pub(crate) client: String,
    pub(crate) account: String,
    pub(crate) email: String,
    pub(crate) draft: mail::Draft,
    /// What the draft in Drafts said when it was asked about (`mcp::says`).
    pub(crate) was: crate::mcp::Said,
    /// It says more than what is in Drafts (`mcp::SendAsked`).
    pub(crate) edited: bool,
    /// The question is whether to delete it.
    pub(crate) delete: bool,
    /// Recipients the account has never written with: worth a second look.
    pub(crate) unknown: Vec<String>,
    /// When the assistant stops waiting: a yes after it does nothing.
    pub(crate) until: std::time::Instant,
    pub(crate) answer: Answer<Result<String, String>>,
    /// Hears what became of it once its Undo delay is over.
    pub(crate) ended: Answer<crate::mcp::SendEnded>,
}

/// An assistant's message the user said yes to, while Undo can still stop it.
struct AssistantHeld {
    serial: u64,
    /// Its draft, and whether it says more than that has (`AssistantSend::edited`).
    draft_id: String,
    edited: bool,
    /// Where its question was, when that had a window of its own: its Undo is there.
    place: Option<send_window::Place>,
    /// What there was to undo here as it began to wait (`Nimbra::undo_mark`): anything since
    /// is newer, and Undo here is for that.
    mark: threads::UndoMark,
    ended: Answer<crate::mcp::SendEnded>,
}

impl AssistantSend {
    fn wanted(&self) -> bool {
        self.answer.wanted(self.until)
    }

    /// Whether the user has never written to `address`.
    fn is_unknown(&self, address: &str) -> bool {
        self.unknown.iter().any(|u| u.eq_ignore_ascii_case(address))
    }
}

/// What the user pressed in the emails shown in an assistant's conversation, as the small
/// window asks about it (`mcp::choices`).
pub(crate) struct AssistantChoice {
    pub(crate) choice: crate::mcp::choices::Choice,
    pub(crate) account: String,
    pub(crate) emails: Vec<String>,
    pub(crate) people: Vec<(String, String)>,
    /// To accept someone whose mail looks like a scam: why it does.
    pub(crate) warning: Option<crate::mcp::choices::ChoiceWarning>,
    /// When the card stops waiting: a yes after it does nothing.
    pub(crate) until: std::time::Instant,
    pub(crate) answer: Answer<Result<(), String>>,
}

/// An answer the assistants' server waits for, kept with a sheet that may be copied.
pub(crate) struct Answer<T>(Arc<std::sync::Mutex<Option<futures::channel::oneshot::Sender<T>>>>);

impl<T> Clone for Answer<T> {
    fn clone(&self) -> Self {
        Answer(self.0.clone())
    }
}

impl<T> Answer<T> {
    pub(crate) fn new(sender: futures::channel::oneshot::Sender<T>) -> Self {
        Answer(Arc::new(std::sync::Mutex::new(Some(sender))))
    }

    /// Whether someone still waits for it: not answered, not given up on, and before `until`.
    fn wanted(&self, until: std::time::Instant) -> bool {
        let sender = self.0.lock();
        let sender = sender.unwrap_or_else(std::sync::PoisonError::into_inner);
        std::time::Instant::now() < until && sender.as_ref().is_some_and(|s| !s.is_canceled())
    }

    /// Ready once who asked waits no more. It doesn't keep the answer: dropped, it is a no.
    fn given_up(&self) -> impl std::future::Future<Output = ()> + use<T> {
        let answer = Arc::downgrade(&self.0);
        futures::future::poll_fn(move |cx| {
            let Some(answer) = answer.upgrade() else {
                return std::task::Poll::Ready(());
            };
            let mut sender = answer
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            sender
                .as_mut()
                .map_or(std::task::Poll::Ready(()), |s| s.poll_canceled(cx))
        })
    }

    pub(crate) fn give(&self, yes: T) {
        let sender = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(sender) = sender {
            let _ = sender.send(yes);
        }
    }
}

/// What a permanent deletion waits for once Google has given Nimbra full mail access.
#[derive(Clone)]
enum Granted {
    /// Delete these threads for good, by (thread id, account).
    Delete(Vec<(String, String)>),
    /// Empty Trash or Spam in the account shown.
    Empty(mail::Bin),
}

// Changes and messages made while offline, sent once the server can be reached again.
pub(crate) use crate::outbox::Outbox;

/// What Google answered about an account's photo.
#[derive(Clone, Copy, PartialEq)]
enum PhotoAnswer {
    Theirs,
    Unchecked,
    None,
    NotAllowed,
}

/// How long a sent or discarded message can still be taken back.
const UNDO_DELAY: Duration = Duration::from_secs(6);

/// How small the Settings window goes.
const SETTINGS_MIN_SIZE: (f32, f32) = (720., 480.);

/// The longest quitting waits for what is on its way to Gmail. That is on disk as well.
const QUIT_WAIT: Duration = Duration::from_secs(30);
/// How long quitting waits for changes to threads still on their way, which are on disk
/// already: a moment, so that one about to land isn't made again at the next launch.
const CHANGES_WAIT: Duration = Duration::from_secs(2);
const KEYCHAIN_WAIT: Duration = Duration::from_secs(8);

// The same, in the language shown. The consts above stay for callers elsewhere until they
// move to these.
pub(crate) fn keychain_refused() -> SharedString {
    t!("app-keychain-refused")
}

pub(crate) fn keychain_waiting() -> SharedString {
    t!("app-keychain-waiting")
}

/// What to say when the keychain failed because the system's keyring never started (on
/// Linux: `secret_store::Unavailable`), rather than refused: there is nothing to allow,
/// one has to be installed or started. `None` for any other failure.
pub(crate) fn keyring_unavailable(error: &anyhow::Error) -> Option<SharedString> {
    nimbra_core::secret_store::unavailable(error).then(|| t!("app-keyring-unavailable"))
}

pub(crate) fn store_unavailable() -> SharedString {
    t!("app-store-unavailable")
}

/// What an engine error says to people: the engine's own errors in the language shown, the
/// rest (what a server said, anything else) as they are. Only an error whose own message
/// is the one shown is put in other words, so what a server said on top of it stays.
pub(crate) fn error_text(error: &anyhow::Error) -> String {
    use nimbra_core::{gmail, microsoft, quota, settings, smtp};
    fn own<T: std::fmt::Display + std::fmt::Debug + Send + Sync + 'static>(
        error: &anyhow::Error,
    ) -> Option<&T> {
        error
            .downcast_ref::<T>()
            .filter(|own| own.to_string() == error.to_string())
    }
    let text = if own::<mail::MayHaveArrived>(error).is_some() {
        t!("errors-may-have-arrived")
    } else if own::<mail::TooLarge>(error).is_some() {
        t!("errors-too-large")
    } else if let Some(needs) = own::<mail::NeedsAppPassword>(error) {
        let provider = match needs.0 {
            mail::AppPasswordProvider::Apple => "apple",
            _ => "other",
        };
        t!(
            "errors-needs-app-password",
            provider = provider,
            name = needs.0.name()
        )
    } else if let Some(slow) = own::<mail::NoAnswer>(error) {
        t!("errors-no-answer", host = slow.host.as_str())
    } else if own::<mail::Offline>(error).is_some() {
        t!("errors-offline")
    } else if own::<mail::SignedOut>(error).is_some() {
        t!("errors-signed-out")
    } else if own::<mail::RateLimited>(error).is_some() {
        t!("errors-rate-limited")
    } else if own::<mail::Busy>(error).is_some() {
        t!("errors-busy")
    } else if own::<mail::OtherMailbox>(error).is_some() {
        t!("errors-other-mailbox")
    } else if own::<mail::NoMessageId>(error).is_some() {
        t!("errors-no-message-id")
    } else if own::<mail::NotKept>(error).is_some() {
        t!("errors-not-kept")
    } else if own::<mail::AllMailHidden>(error).is_some() {
        t!("errors-all-mail-hidden")
    } else if let Some(unavailable) = own::<nimbra_core::delegated::Unavailable>(error) {
        t!(
            "errors-shared-mailbox-unavailable",
            address = unavailable.address.as_str()
        )
    } else if let Some(refused) = own::<settings::SharedMailboxRefused>(error) {
        shared_mailbox_refused(*refused)
    } else if own::<mail::DraftGone>(error).is_some() {
        t!("errors-draft-gone")
    } else if own::<smtp::AuthFailed>(error).is_some() {
        t!("errors-auth-failed")
    } else if own::<smtp::TurnedOff>(error).is_some() {
        t!("errors-smtp-turned-off")
    } else if own::<gmail::NeedsFullAccess>(error).is_some() {
        t!("errors-needs-full-access")
    } else if own::<microsoft::NeedsConsent>(error).is_some() {
        t!("errors-needs-consent")
    } else if let Some(refused) = own::<settings::AliasRefused>(error) {
        match refused {
            settings::AliasRefused::NotAnAddress => t!("errors-alias-not-an-address"),
            settings::AliasRefused::OwnAddress => t!("errors-alias-own-address"),
            settings::AliasRefused::AlreadyThere => t!("errors-alias-already-there"),
        }
    } else if own::<quota::Held>(error).is_some() {
        t!("errors-held")
    } else {
        return error.to_string();
    };
    text.to_string()
}
/// Why a shared mailbox was not added (`SharedMailboxRefused`'s own words are English).
pub(crate) fn shared_mailbox_refused(
    refused: nimbra_core::settings::SharedMailboxRefused,
) -> SharedString {
    use nimbra_core::settings::SharedMailboxRefused;
    match refused {
        SharedMailboxRefused::NotAnAddress => t!("errors-shared-mailbox-not-an-address"),
        SharedMailboxRefused::OwnAddress => t!("errors-shared-mailbox-own-address"),
        SharedMailboxRefused::AlreadyThere => t!("errors-shared-mailbox-already-there"),
        SharedMailboxRefused::NotMicrosoft => t!("errors-shared-mailbox-not-microsoft"),
        SharedMailboxRefused::TooMany => t!(
            "errors-shared-mailbox-too-many",
            most = nimbra_core::settings::MOST_SHARED_MAILBOXES
        ),
        SharedMailboxRefused::NoId => t!("errors-shared-mailbox-no-id"),
    }
}

/// The account and sidebar state saved alongside the mailboxes (the engine's record).
type Saved = nimbra_core::listing::Meta;

/// The store record a mailbox is saved under: listing messages one by one (`messages`,
/// conversations off in Settings), its own, beside its conversations'.
fn record(view: View, messages: bool) -> String {
    record_of(view, None, messages)
}

/// `record`, of a label too (by its id).
pub(crate) fn record_of(view: View, label_id: Option<&str>, messages: bool) -> String {
    let record = nimbra_core::listing::record(view, label_id);
    if messages {
        format!("messages-{record}")
    } else {
        record
    }
}

/// Whether `view` can list messages one by one: Snoozed, Reminders and Scheduled are lists
/// of conversations whatever Settings say.
pub(crate) fn can_list_messages(view: View) -> bool {
    !matches!(
        view.base(),
        View::Snoozed | View::Reminders | View::Scheduled | View::Screener
    )
}

/// A thread, wherever it is in a list: its key and its account.
type ThreadKey = (String, String);

/// Another account's copy changed alongside a cleared row, as it was, so Undo restores it.
#[derive(Clone)]
pub(super) struct RemovedDuplicate {
    pub(super) account: String,
    pub(super) mail: Mail,
    pub(super) change: mail::Change,
}

/// What a menu or panel that acts on threads was opened for: the mailbox and the threads.
#[derive(Clone)]
struct MeantFor {
    mailbox: View,
    threads: Vec<ThreadKey>,
    /// They are a group's, opened from its row (`group_actions.rs`).
    group: bool,
}

/// The message a reply or forward is about.
struct Source {
    subject: String,
    sender: String,
    header: crate::data::Header,
    body: Vec<Block>,
    /// Its own HTML, which a forward carries as it was.
    html: Option<String>,
    reply_to: Option<mail::ReplyTo>,
    /// For sample data, which has no real headers.
    fallback_to: Option<String>,
    fallback_all: Vec<String>,
    /// The account the message is in (All inboxes): the reply goes out from it.
    account: Option<String>,
    /// The conversation it is in, marked done once the answer is sent when Settings says
    /// so (`done_after_answer`).
    thread: Option<String>,
    /// Its place in the conversation, counted from the oldest: a reply docked there is
    /// written under it (`Nimbra::reply_place`).
    nth: usize,
    /// Its message is here to quote (`Row::loaded`).
    loaded: bool,
}

/// Which message a `Source` is, whatever mail it is (sample mail has no Message-ID): its
/// conversation, its provider's id, its Message-ID and its date.
pub(super) type MessageKey = (Option<String>, String, String, i64);

impl Source {
    /// Which message it is.
    fn key(&self) -> MessageKey {
        (
            self.thread.clone(),
            self.header.key.clone(),
            self.header.message_id.clone(),
            self.header.date_ms,
        )
    }

    /// The latest message of a thread.
    fn latest(mail: &Mail) -> Self {
        Source {
            subject: mail.subject.to_string(),
            sender: mail.sender.to_string(),
            header: mail.header.clone(),
            body: mail.body.to_vec(),
            html: mail.html.as_deref().map(str::to_string),
            reply_to: mail.reply.as_ref().map(|(_, reply)| reply.clone()),
            fallback_to: mail.reply.as_ref().map(|(address, _)| address.clone()),
            fallback_all: mail.reply_all.clone(),
            account: mail.account.clone(),
            thread: mail.id.clone(),
            nth: mail.earlier.len(),
            loaded: mail.loaded,
        }
    }

    /// The earlier message at `k` in a thread (`Mail::earlier`, newest first).
    fn earlier(mail: &Mail, k: usize) -> Option<Self> {
        let earlier = mail.earlier.get(k)?;
        let reply_to = mail
            .id
            .clone()
            .filter(|_| !earlier.header.message_id.is_empty())
            .map(|thread_id| mail::ReplyTo {
                thread_id,
                message_id: earlier.header.message_id.clone(),
                references: earlier.header.references.clone(),
            });
        Some(Source {
            subject: mail.subject.to_string(),
            sender: earlier.sender.to_string(),
            header: earlier.header.clone(),
            body: earlier.blocks.clone(),
            html: earlier.html.as_deref().map(str::to_string),
            reply_to,
            fallback_to: None,
            fallback_all: Vec::new(),
            account: mail.account.clone(),
            thread: mail.id.clone(),
            nth: mail.earlier.len() - 1 - k,
            loaded: mail.loaded,
        })
    }
}

/// All the text of a message an assistant wants to send, as it goes out: with what the draft
/// keeps apart as a quote, which is told only by how a line starts and so can be anything
/// the assistant wrote. Blank lines in a row are one: many of them would leave what is under
/// them out of sight, with nothing to say the text goes on. A line of only characters no one
/// sees is blank too.
fn assistant_send_text(draft: &mail::Draft) -> String {
    let mut text = String::new();
    let mut blank = false;
    for line in mail::Outgoing::from(draft).body.lines() {
        if crate::mcp::text::clean(line).trim().is_empty() {
            blank = !text.is_empty();
            continue;
        }
        if !text.is_empty() {
            text.push_str(if blank { "\n\n" } else { "\n" });
        }
        text.push_str(line);
        blank = false;
    }
    text
}

/// The filter an assistant asks about, as the sheet shows it: its search and what it does,
/// under the headings Settings has for them.
fn assistant_filter_details(t: &Theme, asked: &AssistantFilter) -> impl IntoElement {
    let part = |label: SharedString, value: String| {
        div()
            .flex()
            .flex_col()
            .gap(dp(2.))
            .child(div().text_color(t.text3).child(label))
            .child(div().text_color(t.text).whitespace_normal().child(value))
    };
    div()
        .id("assistant-filter")
        .flex()
        .flex_col()
        .gap(dp(10.))
        .p(dp(12.))
        .max_h(dp(260.))
        .overflow_y_scroll()
        .rounded(dp(10.))
        .bg(t.surface)
        .border_1()
        .border_color(t.border)
        .text_size(dp(13.))
        .child(part(
            t!("settings-filter-matches"),
            asked.filter.query.clone(),
        ))
        .child(part(
            t!("settings-filter-do"),
            settings_window::does_line(&asked.filter, &asked.labels).0,
        ))
}

/// The subject, text and file names of an assistant's message as its question shows them,
/// without the characters no one sees: those could make them read as something else.
fn shown_of(send: &AssistantSend) -> (String, String, Vec<String>) {
    use crate::mcp::text::{clean, clean_to_edit};
    let draft = &send.draft;
    let files = draft.attachments.iter().map(|a| clean(&a.name)).collect();
    let text = clean_to_edit(&assistant_send_text(draft));
    (clean_to_edit(&draft.subject), text, files)
}

/// The message an assistant wants to send, as the sheet shows it: who it goes to (anyone
/// the account has never written with marked), the subject, all of its text and its files.
fn assistant_send_details(t: &Theme, send: &AssistantSend) -> impl IntoElement {
    let draft = &send.draft;
    let row = |label: SharedString, value: String| {
        div()
            .flex()
            .gap(dp(8.))
            .py(dp(8.))
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .w(dp(56.))
                    .flex_none()
                    .text_color(t.text3)
                    .child(label),
            )
            .child(div().flex_1().min_w_0().text_color(t.text).child(value))
    };
    let people = |list: &str| -> Vec<AnyElement> {
        send_window::people(list)
            .into_iter()
            .map(|(name, address)| {
                let unknown = send.is_unknown(&address);
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(dp(6.))
                    .when(!name.is_empty(), |d| {
                        d.child(div().max_w_full().child(name))
                    })
                    .child(div().max_w_full().child(address))
                    .when(unknown, |d| {
                        d.child(div().text_color(t.rose).child(t!("app-assistant-send-new")))
                    })
                    .into_any_element()
            })
            .collect()
    };
    let field = |label: SharedString, list: &str| {
        div()
            .flex()
            .gap(dp(8.))
            .py(dp(8.))
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .w(dp(56.))
                    .flex_none()
                    .text_color(t.text3)
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .children(people(list)),
            )
    };
    let from = draft
        .from
        .as_ref()
        .map(|p| p.address.clone())
        .unwrap_or_else(|| send.email.clone());
    let (subject, text, files) = shown_of(send);
    div()
        .flex()
        .flex_col()
        .px(dp(12.))
        .pt(dp(4.))
        .pb(dp(12.))
        .rounded(dp(10.))
        .bg(t.surface)
        .border_1()
        .border_color(t.border)
        .text_size(dp(13.))
        .child(row(t!("app-assistant-send-from"), from))
        .child(field(t!("app-assistant-send-to"), &draft.to))
        .when(!draft.cc.trim().is_empty(), |d| {
            d.child(field(t!("app-assistant-send-cc"), &draft.cc))
        })
        .when(!draft.bcc.trim().is_empty(), |d| {
            d.child(field(t!("app-assistant-send-bcc"), &draft.bcc))
        })
        .child(row(t!("app-assistant-send-subject"), subject))
        .when(!files.is_empty(), |d| {
            d.child(row(t!("app-assistant-send-files"), files.join(", ")))
        })
        .child(
            div()
                .id("assistant-send-text")
                .max_h(dp(220.))
                .overflow_y_scroll()
                .pt(dp(10.))
                .text_color(t.text)
                .whitespace_normal()
                .child(text),
        )
}

/// Dragging the top strip moves the window; a double click zooms it, as macOS expects.
/// Not on Linux, where the window has the desktop's title bar (X11 starts a move on the
/// press itself, so a click on a button in the strip would leave the window moving), except
/// on a Wayland desktop that draws none (GNOME): there the app's frame moves it once the
/// pointer has gone a little way (`csd`).
pub(crate) fn drag_or_zoom(event: &gpui::MouseDownEvent, window: &mut Window, _: &mut App) {
    crate::ui::TITLE_PRESS_TAKEN.set(true);
    if crate::csd::title_press(event, window) || cfg!(target_os = "linux") {
        return;
    }
    if event.click_count == 2 {
        window.titlebar_double_click();
    } else {
        window.start_window_move();
    }
}

pub struct Nimbra {
    focus: FocusHandle,
    status: Status,
    /// Which mailbox the list is showing.
    mailbox: View,
    /// The last listing of each mailbox this session, with downloaded thread contents.
    /// Switching back shows it at once while a refresh runs in the background.
    /// Backed by the encrypted store on disk (see `persist`).
    cache: HashMap<View, Vec<Mail>>,
    /// The Inbox kept on this Mac is empty. Until the store is open this goes by the saved
    /// file's size, which is enough to open on Inbox Zero instead of the skeleton.
    inbox_saved_empty: bool,
    /// The Inbox's rows as last saved to the shown account's store (`persist`): its store,
    /// a print of the record and its rows (`mailbox::rows_print`), and when. A check that
    /// changed none of them does not write them again, for `ROWS_SAVED_FOR`. Dropped when
    /// the record is written or cleared elsewhere, or the store is let go.
    inbox_rows_saved: Option<mailbox::RowsSaved>,
    /// The last All inboxes listing had every account's whole Inbox: each was reached and
    /// none had a second page. Only then does empty mean Inbox Zero there.
    all_inboxes_whole: bool,
    /// All inboxes is being listed for the first time, and every account's Inbox was empty
    /// when last saved: what to draw until it is listed.
    all_inboxes_saved_empty: bool,
    /// Every account was reached by the last All inboxes listing.
    all_inboxes_reached: bool,
    /// Each account's next page in every account's mailboxes (All inboxes is one), by
    /// mailbox and then account.
    all_next: HashMap<View, HashMap<String, String>>,
    /// The accounts the last listing of each of every account's mailboxes reached: with no
    /// next page, theirs is listed whole there, and counted from it (`count_listed`).
    every_reached: HashMap<View, HashSet<String>>,
    /// Every account's labels, one per name: what every account's `View::Label(i)` is.
    every_labels: Vec<nimbra_core::listing::NamedLabel>,
    /// The other accounts' labels, as their stores last kept them (`read_labels`) or as listed
    /// while they were shown, for their threads in every account's mailboxes (`labels_of`).
    account_labels: HashMap<String, Vec<mail::Label>>,
    /// Accounts whose Mailboxes were just changed, with the connection they had then (its
    /// address): until a new one has listed its folders, which folder does each job is not
    /// known, and Settings does not say a picked one is gone (`set_mailbox`).
    mailboxes_settling: HashMap<String, usize>,
    /// The accounts whose `account_labels` are a whole list (listed while shown, or after a
    /// rename), not only labels made this session: their store's older copy adds nothing.
    labels_whole: HashSet<String>,
    /// Whether `labels` is the shown account's whole list, read from its store or listed this
    /// session: what leaving it hands over to `account_labels`, even empty.
    labels_listed: bool,
    /// Where the window was when Nimbra last closed (`place.rs`), until it is opened again
    /// there once the account's store is open, or another mailbox is chosen first.
    restore_place: Option<crate::place::Place>,
    /// Where the window is, as last saved.
    place_saved: Option<crate::place::Place>,
    /// Where each Space not shown was left, by Space id: where switching to it goes back to
    /// (`spaces.rs`). Kept in `place.json` with the window's own place.
    space_places: HashMap<String, crate::place::Place>,
    /// Each Space's lists of every account's mailboxes while another is shown, by Space id.
    space_lists: HashMap<String, spaces::SpaceLists>,
    /// The sample mail shows Spaces (`NIMBRA_SPACES`, for screenshots of them).
    sample_spaces: bool,
    /// Where each sample Space not shown was left, by Space id (`spaces::SampleSpace`).
    sample_spaces_left: HashMap<String, spaces::SampleSpace>,
    /// The sample's mail arriving over time, with its Spaces only (`sample_spaces.rs`).
    sample_arrivals: Option<sample_spaces::Arrivals>,
    /// The rows on screen are the Space left's, after a switch, until a mailbox is entered:
    /// an every-view is then never kept as this Space's (`remember_mailbox`).
    space_rows_stale: bool,
    /// The Space Settings › Spaces opens on (the switcher's menu, a new Space).
    settings_space: Option<String>,
    /// New Space or Edit Space, open over the window (`space_sheet.rs`).
    space_sheet: Option<space_sheet::SpaceSheet>,
    /// A colour rule being made or edited (`color_rule_sheet.rs`).
    rule_sheet: Option<color_rule_sheet::RuleSheet>,
    /// A smart mailbox being made or edited (`smart_mailbox_sheet.rs`).
    smart_sheet: Option<smart_mailbox_sheet::SmartSheet>,
    /// The smart mailbox last opened, and the search it was opened with (`smart_shown`).
    smart_open: Option<(crate::smart_mailboxes::SmartMailbox, String)>,
    /// The Reply later pile, as this window lists and answers it (`reply_later_run.rs`).
    later: reply_later_run::Later,
    /// What it said of each row listed, asked again each time the list is worked out.
    smart_judged: std::cell::RefCell<smart_mailbox_sheet::Judged>,
    /// How many unread each has, by id, and the count of them under way.
    smart_counts: HashMap<String, usize>,
    smart_counting: smart_mailbox_sheet::Counting,
    /// A Space's right-click menu, open over the window (`space_menu.rs`).
    space_menu: Option<space_menu::SpaceMenu>,
    /// Home's right-click menu, in the switcher before there are Spaces (`space_menu.rs`).
    home_menu: Option<space_menu::HomeMenu>,
    /// The Spaces' pages over the sidebar, swiped with two fingers (`space_swipe.rs`).
    space_pager: crate::space_pager::Pager,
    /// Where each Space not shown had its sidebar scrolled, by Space id.
    space_scrolls: HashMap<String, gpui::ScrollHandle>,
    /// The switcher's items, scrolled sideways when there are more than fit.
    space_band_scroll: crate::side_scroll::SideScroll,
    /// The sidebars of the Spaces beside the one shown, made when a swipe starts, by id.
    space_pages: HashMap<String, space_swipe::PageScope>,
    /// The sidebar being drawn is another Space's page (`space_swipe::swap_scope`).
    sidebar_preview: bool,
    /// The keyboard's cursor in the switcher, while the sidebar's is on it: a Space's
    /// place, or the count of them for New Space.
    space_cursor: usize,
    /// Debug builds: how long switching and swiping take to draw.
    swipe_perf: space_swipe::SwipePerf,
    /// The other accounts' sidebar counts by label id, as the last listing of every
    /// account's mailboxes found them (the account shown has `counts`).
    account_counts: HashMap<String, HashMap<String, (u32, u32)>>,
    /// The mailboxes that threads were cleared from since they were last listed whole from
    /// the top: their page tokens may be off.
    shifted: HashSet<View>,
    /// The connected accounts' stores that are not the shown one's: what All inboxes does
    /// to their mail is kept in them.
    other_stores: HashMap<String, Arc<crate::store::Store>>,
    /// Each signed-in account's mail kept on this Mac (`kept.rs`), by account id, once
    /// its database is open (the shown account's too).
    dbs: HashMap<String, Arc<nimbra_core::mailstore::MailStore>>,
    /// The background fill of each account's older mail, while it runs.
    fills: HashMap<String, nimbra_core::mailstore::Backfill>,
    /// The accounts whose fill is being started in the background (`tend_fills`).
    fills_starting: HashSet<String>,
    /// A mailbox was checked this session, or could not be: the fills may start.
    fill_ready: bool,
    /// The sidebar and Settings are redrawn now and then while a fill is under way
    /// (`watch_fills`).
    watching_fills: bool,
    /// Each download bar's last two marks, `(from, to)`, moved on each tick so the bar
    /// glides between them (`glide_bars`): the sidebar's under `None`, an account's under its
    /// id.
    bars: HashMap<Option<String>, (f32, f32)>,
    /// The download just finished: the sidebar says so a moment (`false`), then folds the
    /// note away (`true`).
    downloaded: Option<bool>,
    /// What each fill showed at the last redraw (`watch_fills`): it is redrawn only when
    /// that moved.
    fills_drawn: Vec<(String, nimbra_core::mailstore::Progress)>,
    /// Hands back what a fill that finished, or waits, took (`Nimbra::settle_fills`).
    fills_settling: Option<gpui::Task<()>>,
    /// What the redraw tick watches of each fill, to say in the log what holds it up.
    fill_watch: HashMap<String, kept::FillWatch>,
    /// A pretend fill's progress, shown as a real one's (`NIMBRA_SCREEN=downloading`).
    sample_fill: Option<nimbra_core::mailstore::Progress>,
    /// Page loads in a row that failed (`page_failed`), tried again quietly at first.
    page_failures: u32,
    /// Background checks in a row the server asked to slow down (`check_failed`).
    check_failures: u32,
    /// Which accounts have stopped answering (`reached`).
    reached: reached::Reached,
    /// The accounts not shown that have changes waiting for a connection.
    away_waiting: HashSet<String>,
    /// What waits in their offline queues, as Actions lists it and the Offline pill counts
    /// it: read again from each store after every change to it (`refresh_away`). Only
    /// shown: what is sent is decided by the store itself (`catch_up_away`).
    away_queue: HashMap<String, queue::Waiting>,
    /// Why what waits for an account could not go out, as last heard (`heard_why`): what
    /// the pill says. None until a try has failed, as right after launch.
    unreached: HashMap<String, Unreached>,
    /// Whether each account's saved Inbox is empty, as last saved here.
    inboxes_saved_empty: HashMap<String, bool>,
    /// Reads of the keychain on their way for the account shown.
    keychain: Underway,
    /// One of them is taking long enough to say so.
    keychain_slow: bool,
    /// Inbox Zero coming up, on a launch that opens on it.
    arrival: Option<Arrival>,
    /// The night over Inbox Zero once it has come up, where a star falls now and then.
    sky: Option<crate::sky::Sky>,
    /// Waits for the next falling star.
    sky_timer: Option<gpui::Task<()>>,
    /// The sun or the moon rising over Inbox Zero, from when it last came up.
    rise: Option<crate::daylight::Rise>,
    /// The clock the pointer on the sun or the moon brings up.
    clock_hover: Option<crate::daylight::ClockHover>,
    /// Waits for the clock's next second.
    clock_tick: Option<gpui::Task<()>>,
    /// Which of the sun and the moon Inbox Zero shows, and the one turning into the other
    /// where it set.
    body_shown: Option<crate::daylight::Body>,
    turn: Option<crate::daylight::Turn>,
    /// Wakes Inbox Zero at six, when the other takes over.
    turn_timer: Option<gpui::Task<()>>,
    /// When today ends, by the wall clock, and the timer that wakes the list then.
    day_ends: Option<std::time::SystemTime>,
    day_timer: Option<gpui::Task<()>>,
    /// What deciding whether the Inbox emptied went by last time (see `zero_inputs`).
    zero_seen: Option<ZeroInputs>,
    /// Rows asked whether they have files attached (`attachment_flags`).
    files_asked: HashSet<FilesAsked>,
    /// Accounts with a run of rows being asked about (`attachment_flags`): one at a time.
    files_asking: HashSet<String>,
    /// The message whose full header (all recipients, date) is expanded: thread id and
    /// message index (0 is the latest).
    details: Option<(String, usize)>,
    /// Earlier messages opening or folding, by thread and place (`reading::Fold`).
    folds: std::cell::RefCell<HashMap<(ThreadKey, usize), reading::Fold>>,
    /// Drafts fetched ahead as their rows are opened in Drafts (`prefetch_draft`), so
    /// Edit draft opens the composer at once, and when each came (`now_ms`).
    drafts_ready: HashMap<ThreadKey, (mail::Draft, i64)>,
    /// Drafts being fetched now, so a row opened again or Edit draft never fetches twice.
    drafts_fetching: std::collections::HashSet<ThreadKey>,
    /// Those of them asked for before a draft was saved here: the answer may be from before
    /// it, and is not used.
    drafts_outdated: std::collections::HashSet<ThreadKey>,
    /// Edit draft was pressed while its draft was still on its way: opened when it is here
    /// (`true`: in a window of its own), in place of the message being written in the main
    /// window as it was pressed, by its serial.
    draft_wanted: Option<(ThreadKey, bool, Option<u64>)>,
    /// Closed composers whose new drafts show in Drafts as made-up rows (`show_in_drafts`)
    /// until Drafts is listed again, by row id: Edit draft on such a row brings its
    /// composer back, as Gmail does not know the row's id.
    closed_drafts: Vec<(String, Composer)>,
    /// The closed drafts kept on this computer that their server has not taken yet.
    local_drafts: Vec<local_drafts::LocalDraft>,
    /// Those being saved at this moment, and whether each was deleted meanwhile.
    local_asked: Vec<(Arc<Job>, bool)>,
    /// The open ones are saved again on a timer (`retry_local_later`).
    local_retrying: bool,
    /// The message the last one opened here took the place of, while Undo can bring it
    /// back (`replace_compose`).
    replaced: Option<composer::Replaced>,
    /// Rows of discarded drafts, hidden through every listing (`install`) until a listing
    /// after their delete (`true` once it went through) no longer has them.
    hidden_drafts: HashMap<ThreadKey, bool>,
    /// Conversations (by thread) whose draft was sent here: rows kept from before it went
    /// (another mailbox's, for a return) show no Draft tag for `ON_ITS_WAY_FOR`, or until a
    /// new one is saved there.
    sent_drafts: HashSet<ThreadKey>,
    /// Rows deleted in Drafts whose drafts are deleted for good once Undo is over
    /// (`discard_listed`); Undo takes them out.
    discarding: HashSet<ThreadKey>,
    /// Drafts saved here this session, by the row (thread id, account) Drafts lists each in
    /// now: their draft ids, which stay the same across saves, so their rows are opened by
    /// id (`prefetch_draft`) rather than looked for in Drafts by a thread just changed.
    saved_drafts: HashMap<ThreadKey, String>,
    /// The draft ids of the drafts read or saved here this session, by the message each is
    /// (its key or Message-ID) and the account: with several in a conversation, the one
    /// pressed is opened, not whichever its thread is answered with (`prefetch_draft`).
    known_drafts: HashMap<(String, String), String>,
    /// Rows a change here took out of the lists kept for a return (`reflect`), for Undo
    /// to put back, by (thread id, account).
    pruned: crate::pending::Pruned,
    /// The height of an open earlier message as last laid out, by thread and place.
    fold_heights: reading::FoldHeights,
    /// What the reader works out of each message's text, kept between redraws.
    text_cuts: reading::TextCuts,
    /// A folded message's line, as last laid out: where one opens from and folds to.
    fold_line: std::rc::Rc<std::cell::Cell<f32>>,
    /// A message opening or folding, for the emails under it (`reading::FoldLead`).
    fold_lead: reading::FoldLead,
    /// Earlier messages opened or folded in a message window whose thread the app has no
    /// copy of (`MessageWindow::current`), by thread and place.
    opened_elsewhere: HashMap<(ThreadKey, usize), bool>,
    /// Conversations whose middle messages were shown (`reading::hidden`), by thread.
    revealed: std::collections::HashSet<ThreadKey>,
    /// Messages whose attachments over their text all show (`reading::message_files`), by
    /// thread and the message's row base.
    all_files: std::collections::HashSet<(ThreadKey, usize)>,
    /// Attachments picked to drag or save together, by conversation.
    picked_attachments: HashMap<ThreadKey, Vec<attachment_picks::PickedAttachments>>,
    /// The conversation open in the reader, put back as it first shows once another is
    /// (`first_look`).
    opened: Option<ThreadKey>,
    /// The display the main window is on (`popup::display_of`).
    display: Option<gpui::DisplayId>,
    /// Changes to other mailboxes than the one on screen, until they list them (`pending`).
    pending: crate::pending::Pending,
    /// The formatted message editor (a web view), made the first time it is needed.
    editor: Option<std::rc::Rc<crate::editor::EditorView>>,
    /// No editor on this system: composers use the plain line fields.
    editor_failed: bool,
    /// The S/MIME certificate of each account that has one on this device
    /// (`load_certificates`).
    certificates: std::collections::HashMap<String, crate::smime::Certificate>,
    /// OpenPGP: each account's own key on this device, people's public keys, and the
    /// standard picked for accounts with both (`openpgp_keys`).
    openpgp: openpgp_keys::OpenPgp,
    /// The editor's page has loaded.
    editor_ready: bool,
    /// The editor page has drawn content since it was made: until then it stays hidden
    /// (its blank first frames would flash over the composer).
    editor_painted: bool,
    /// Which composer the editor shows.
    editor_shown: Option<u64>,
    /// The colours and layout last given to the editor.
    editor_theme: Option<EditorLook>,
    /// GPUI's keyboard focus while typing in the editor (its "Editor" key context).
    editor_focus: FocusHandle,
    /// "Save this draft?" over the composer: holds the keyboard while it shows (Esc
    /// cancels, Return saves), since the editor steps aside for it.
    ask_focus: FocusHandle,
    /// The field that had the keyboard when "Save this draft?" was asked, which Cancel
    /// gives it back to.
    ask_return: Option<FocusHandle>,
    /// The editor had the keyboard at the last frame.
    editor_keys: bool,
    /// A sheet or dialog was open over the main window at the last frame (`modal_open`).
    modal_shown: bool,
    /// What had the keyboard when it opened, which it gets back when it closes.
    modal_return: Option<FocusHandle>,
    settings: crate::settings::Settings,
    /// What was copied last from a message's details, and when (shows "Copied").
    copied: Option<(String, std::time::Instant)>,
    /// The details' copy buttons, opening (hovered) or closing, and since when, by key.
    copy_hover: HashMap<String, (bool, std::time::Instant)>,
    /// The details' chips' widths, and the room their lines have, as last laid out (design
    /// points), by key: the lines are broken from them (`reading::chip_lines`).
    chip_sizes: std::rc::Rc<std::cell::RefCell<HashMap<String, f32>>>,
    /// Closing a composer with something in it: asking whether to save it as a draft.
    compose_ask: bool,
    /// When that question opened (a stray Esc right after it must not cancel it).
    compose_ask_at: Option<std::time::Instant>,
    /// The composer is in a window of its own (detached), so it always fills it.
    compose_detached: bool,
    /// Where a composer in a window of its own goes back to: the message window it came
    /// from, or the main window (None).
    compose_home: Option<gpui::AnyWindowHandle>,
    /// The window showing the composer when it is not the main one (a message window it
    /// was started from, or a window of its own).
    compose_host: Option<gpui::AnyWindowHandle>,
    /// The window the editor web view was made in (it is native, so it lives in one window).
    editor_window: Option<gpui::AnyWindowHandle>,
    /// Where the editor was last placed in its window (its top left), for a menu opened
    /// from inside it.
    editor_origin: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    /// And its size there, for a drop to tell whether it is on the message.
    editor_size: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    /// What each item of the open signature menu does, in order.
    signature_choices: Vec<SignatureChoice>,
    /// What each item of the Templates menu does, as it opened (`templates.rs`).
    template_choices: Vec<templates::TemplateChoice>,
    /// The composer's From menu's choices, as it opened (`menus::from_choices`).
    from_choices: Vec<menus::FromChoice>,
    /// Connections to the signed-in accounts that are not the one shown (by account id).
    others: HashMap<String, Arc<mail::Client>>,
    /// The waits on their servers, and the shown one's, for a change.
    server_waits: server_waits::ServerWaits,
    /// How each account not shown was left (`accounts::LeftView`), by account id: switching
    /// back to it shows that at once.
    left_views: HashMap<String, accounts::LeftView>,
    /// When the account shown was switched to, until its list is drawn (logged).
    switch_began: Option<std::time::Instant>,
    /// Unread inbox conversations per account (for All inboxes and the Accounts list).
    account_unread: HashMap<String, u32>,
    /// When the app opened (`accounts_opening`).
    #[cfg(target_os = "macos")]
    launched: std::time::Instant,
    /// The desktop widgets that asked, and what each shows (`widget_content`).
    #[cfg(target_os = "macos")]
    widgets: widget_content::Widgets,
    /// Unread conversations in each account's own folders and labels and not in its inbox
    /// (`listing::unread_elsewhere`), the shown one's too: kept only while the Dock badge
    /// counts every folder (`wants_elsewhere`).
    unread_elsewhere: HashMap<String, u32>,
    /// What was last kept of each account's counts in its store (`Nimbra::keep_tally`),
    /// so the same is not written again.
    tallies_kept: HashMap<String, crate::tally::Kept>,
    /// Conversations open in windows of their own.
    message_windows: Vec<gpui::WindowHandle<MessageWindow>>,
    /// The message window used last, while it is the last of Nimbra's windows used (the
    /// main window's own use clears it): where "the email I have open" is (`on_screen`).
    front: Option<gpui::AnyWindowHandle>,
    /// Archive or Mark as Read from a notification for an account not connected yet (the
    /// banner launched Nimbra): carried out once it is.
    pending_notes: Vec<(
        std::time::Instant,
        String,
        String,
        crate::integration::NoteAction,
    )>,
    /// The Settings window, while it is open.
    settings_window: Option<gpui::WindowHandle<SettingsWindow>>,
    /// Composers that are closed but still saving, waiting to send, or discarded.
    parked: Vec<(Parked, Composer)>,
    /// The timer that finishes each parked composer, by serial (`finish_parked_later`).
    parked_due: std::collections::HashMap<u64, u64>,
    /// The last timer's number, counting up.
    parked_timer: u64,
    /// Draft saves still running for messages sent without waiting for them, by serial.
    late_saves: std::collections::HashMap<u64, outgoing::LateSave>,
    composer_serial: u64,
    /// Messages to send later, from this Mac.
    scheduled: Vec<Scheduled>,
    /// Scheduled drafts being sent right now.
    sending_scheduled: HashSet<(String, String)>,
    /// Those the server refused, and when: told once, and tried again after `REFUSED_AGAIN`.
    refused_scheduled: HashMap<(String, String), std::time::Instant>,
    /// The other accounts' send-later lists, as last read, by the account keeping each.
    scheduled_away: HashMap<String, Vec<Scheduled>>,
    /// The drafts of the scheduled messages, by (account, draft id), for Scheduled's rows.
    scheduled_drafts: HashMap<(String, String), mail::Draft>,
    /// Drafts being fetched for that, or that could not be (not asked again).
    scheduled_fetching: HashSet<(String, String)>,
    /// What Scheduled was last drawn from (`scheduled_changed`).
    waiting_shown: Vec<(String, String, i64)>,
    /// A schedule just cancelled, by the account keeping it: what Undo puts back.
    undo_unscheduled: Option<(String, Scheduled)>,
    /// Each account's Screener, as last read (`read_screeners`), by account id.
    screeners: HashMap<String, nimbra_core::screener::Gate>,
    /// Counts the looks at them, so an older one never lands over a newer.
    screeners_asked: u64,
    /// What was done here to mail that waits in one, by account and thread id.
    screened_changes: HashMap<(String, String), screener::Done>,
    /// The Screener's answer Z takes back.
    undo_answered: Option<screener::Answered>,
    /// The sender put in an inbox category last, that Z puts back (`put_sender_in`).
    undo_category: Option<menus::CategoryPut>,
    /// The scheduled message Change time's menu is open for: (account, draft id).
    rescheduling: Option<(String, String)>,
    schedule_watch: bool,
    /// The account shown: "" for the first one, else its id (see `mail::is_account_id`).
    account_id: String,
    /// Bumped on every account switch, so answers for the previous account are dropped.
    account_gen: u64,
    /// Gmail could not be reached the last time we tried.
    offline: bool,
    /// What is waiting to go out once Gmail can be reached.
    outbox: Outbox,
    /// The offline retry loop is running.
    retrying: bool,
    /// Which reconnect loop is the current one; any older one stops.
    retry_gen: u64,
    /// The accounts whose offline queue is being sent right now.
    catching_up: HashSet<String>,
    /// Each account's catch-ups that stopped while its server answered: what waits first is
    /// set aside after a few (`outbox::Stuck`).
    stuck: HashMap<String, crate::outbox::Stuck>,
    /// What the debug log last said about each account's catch-up, said again only when
    /// it changes.
    catch_up_said: HashMap<String, String>,
    /// When each IMAP account last filed the copies in Sent it kept (`file_kept_copies`).
    copies_tried: HashMap<String, std::time::Instant>,
    /// The accounts filing them right now.
    filing_copies: HashSet<String>,
    /// The accounts whose Sent folder was just chosen in Settings: they file their kept
    /// copies as soon as their new connection reads the choice (`file_copies_chosen`).
    sent_chosen: HashSet<String>,
    /// Those of `sends` that could not leave this Mac and wait for the connection.
    queue: Vec<Arc<Job>>,
    /// This computer has no network, as the system says: what goes out waits at once, not
    /// after a kept connection has timed out.
    no_network: bool,
    /// Messages between Send and Gmail having them, of every account.
    sends: Vec<Arc<Job>>,
    /// An assistant's message (`mcp`) while Undo can still stop it.
    assistant_held: Option<AssistantHeld>,
    assistant_serial: u64,
    /// A yes to an assistant's message, while its draft is read to see it hasn't changed.
    assistant_checking: bool,
    /// When the sheet last opened for an assistant's question (`ask_in_sheet`).
    assistant_asked: std::time::Instant,
    /// The window asking about an assistant's message, or the pill counting down to its
    /// going (`send_window`).
    assistant_window: Option<gpui::WindowHandle<send_window::SendWindow>>,
    /// The assistants connected now (`mcp`), by name, once per connection.
    pub(super) assistants_connected: Vec<String>,
    /// The drafts of the user's that assistants may suggest changes to, until Nimbra quits.
    suggest_allowed: HashSet<assistant_suggest::Allowed>,
    /// Not sent, and neither Drafts nor this Mac has them: quitting would lose them.
    stranded: Vec<Arc<Job>>,
    /// The offline changes of accounts switched away from that had no store to keep them.
    homeless: HashMap<String, Vec<(String, crate::outbox::Action)>>,
    /// Changes to threads, until they are settled.
    steps: Steps,
    /// Actions on selections, for the list header's pill and Actions (`queue.rs`).
    jobs: queue::Jobs,
    /// Bumped whenever `jobs` changes, so Actions, if open, is drawn again.
    queue_gen: u64,
    /// Requests about one thread each go out a few at a time, each account's in a line of
    /// its own (`turns.rs`).
    turns: crate::turns::Lines,
    /// While an action on a selection is made: the changes it would start one by one,
    /// started together after (`start_steps`).
    gathering: Option<Vec<mailbox::Gathered>>,
    /// While an action on a selection is made: what its changes do to the lists kept for a
    /// return, done in one pass over each after (`gather`).
    reflecting: Option<Vec<crate::pending::Changed>>,
    /// While a label is put on a selection: the threads `label_row` would send one by one,
    /// sent together after (`label_picked`).
    labelling: Option<Vec<(Arc<mail::Client>, String, String)>>,
    /// The last notice about mail that was or was not kept or sent: a list arriving does
    /// not take it away, as it does a stale error.
    must_show: Option<SharedString>,
    /// Draft saves on their way: quitting needs their ids before it sends or saves.
    saves: Underway,
    /// Whatever else is changing something in Gmail, for quitting to wait for.
    writes: Underway,
    /// Changes to threads on their way (`start_steps`). Quitting writes them down before
    /// it waits (the offline queue sends them at the next launch, and one made twice does
    /// no harm), so it gives them only `CHANGES_WAIT`, not `QUIT_WAIT`.
    changing: Underway,
    /// The open thread was just marked unread by the user: it stays unread until another
    /// thread is opened, even if its text is clicked.
    kept_unread: Option<String>,
    /// The thread opened before its content was here: marked read once it is
    /// (`load_body`), so the server still says which of its messages are unread.
    read_on_load: Option<ThreadKey>,
    /// A reply or forward asked for before its message was here (`awaits_text`).
    answer_on_load: Option<composer::AnswerOnLoad>,
    /// The template the answer about to open starts with (`templates::reply_with`).
    answer_with: Option<String>,
    /// Attachments being downloaded (by message and attachment id, `reading::attachment_key`:
    /// another message has attachments of the same ids), with what for, and the ones just
    /// saved. Shown on the attachment itself, not as a message at the bottom (which would
    /// hide the email's web view while it shows).
    attachment_busy: HashMap<(String, String), reading::Fetch>,
    attachment_saved: HashMap<(String, String), std::time::Instant>,
    /// The mailing lists asked to take the user off this session (`leave_list`), by their
    /// unsubscribe link.
    unsubscribing: HashMap<String, reading::Leaving>,
    /// Where each attachment saved this session went (by message and attachment id), so Show
    /// in Folder shows that file again rather than saving another copy.
    attachment_files: HashMap<(String, String), std::path::PathBuf>,
    /// Attachments downloaded for a drag this session, from the moment it started
    /// (`attachments_out::drags_out`), by message and attachment id.
    drag_downloads: HashMap<(String, String), std::sync::Arc<attachments_out::Download>>,
    /// The attachments being dragged, for a drop past the window's edge (`render` hears it).
    dragging_files: Option<attachments_out::DraggedFile>,
    /// The events of each calendar invitation read this session (`invite.rs`), by message
    /// and attachment id: `None` while it is fetched, or when it could not be.
    invites: HashMap<(String, String), Option<Vec<crate::invite::Event>>>,
    /// Where saved attachments go (Settings › General, `saving.rs`).
    save_to: crate::saving::SaveTo,
    /// What the attached files look like, in their cards.
    file_pictures: file_pictures::FilePictures,
    /// The settings as a file someone edits, once they asked for it.
    settings_file: settings_file::SettingsFile,
    /// The message window at the bottom (floats above the email, which is a native view)
    /// and the message it shows.
    notice_window: Option<menus::Floating<NoticeToast>>,
    /// A newer Nimbra, downloaded and checked, waiting to replace this one (`update.rs`).
    update_ready: Option<String>,
    /// Linux: a newer Nimbra the system can install, once asked to (`update_linux.rs`).
    update_available: Option<String>,
    /// Quitting to restart into it: the new version opens once it is in place.
    restart_for_update: bool,
    /// This run is the first of a new version: the sidebar links to its release notes
    /// until dismissed.
    just_updated: Option<String>,
    /// The first load was refused for now (a rate limit) or took too long: quiet tries so
    /// far, when the first and the last of them were, and whether the last took too long
    /// (`first_sync.rs`).
    busy_tries: u32,
    busy_since: Option<(std::time::Instant, std::time::Instant)>,
    busy_slow: bool,
    /// Accounts a limit holds back, by id: limits hit in a row, and when the next check
    /// is (`first_sync::cool_down`).
    cooldowns: HashMap<String, (u32, std::time::Instant)>,
    /// The card's countdown is ticking (`first_sync::count_down`): one loop for every
    /// account's cooldown.
    counting_down: bool,
    /// An account just added whose mail is coming down for the first time: the sidebar
    /// says so until it is done or dismissed.
    first_sync: Option<String>,
    /// The open mailbox is empty with more of it unfetched: tries so far, and one waiting.
    unlisted_tries: u32,
    unlisted_waiting: bool,
    /// A check for a new version is running (from the menu, Settings or the timer).
    update_checking: bool,
    /// How far the new version has got while it downloads and is checked (`update.rs`).
    update_progress: Option<crate::update::Progress>,
    /// The window showing `update_progress`, and where it was placed (`UpdatePlace`).
    update_window: Option<menus::Floating<UpdatePill>>,
    update_window_for: Option<UpdatePlace>,
    /// What the last check found, for Settings › About.
    update_status: Option<SharedString>,
    /// The address suggestions' window, where it was put, and for how many rows.
    /// The address suggestions' window, where it was put, its rows and its display.
    suggest_window: Option<suggest_popup::Shown>,
    /// The accounts whose first look for people to suggest runs (`contacts.rs`).
    contacts_scans: HashSet<String>,
    notice_shown: Option<SharedString>,
    /// The button the notice with this text offers; any other notice has none.
    notice_action: Option<(SharedString, NoticeAction)>,
    notice_gen: usize,
    /// The failures said (`say_failure`) and not put away yet: each stays until it is, and a
    /// screen reader is told it at once (`menus::notices`).
    failures: Vec<menus::Failure>,
    /// Those showing under a newer notice (`standing_failures`), each with its text.
    standing: Vec<(SharedString, menus::Floating<NoticeToast>)>,
    standing_shown: Vec<SharedString>,
    /// The time the main window's notice, the one over a message window, and the Undo
    /// pill have left on screen (`menus::notices`).
    notice_clock: menus::NoticeClock,
    window_notice_clock: menus::NoticeClock,
    undo_clock: menus::NoticeClock,
    /// What the Undo pill says, said from the main window when the pill is a pop-up of its
    /// own (`undo_echo`); `None` for an action's, whose progress changes all the time.
    undo_said: Option<SharedString>,
    /// A notice about something done in a message window, shown over that window rather
    /// than the main one, which it may cover (`say_in`, `sync_window_notice`); the one
    /// showing, and its pop-up.
    window_notice: Option<(gpui::AnyWindowHandle, SharedString)>,
    window_notice_shown: Option<(gpui::AnyWindowHandle, SharedString)>,
    window_notice_popup: Option<menus::Floating<NoticeToast>>,
    window_notice_gen: usize,
    /// The search panel (opened with / or ⌘F): its field, the results so far (from the mail
    /// on this Mac, then Gmail's), the highlighted row (0 is "All results"), and whether
    /// Gmail is still being asked.
    finder_open: bool,
    /// The Files view's filter and rows (`files_view.rs`).
    files: files_view::Files,
    finder: Entity<TextInput>,
    _finder_events: gpui::Subscription,
    finder_hits: Vec<Hit>,
    /// The people offered above the conversations (`finder::people_for`).
    finder_people: Vec<finder::Person>,
    /// The folders and labels offered for an `in:` being typed (`finder::completions`).
    finder_places: Vec<finder::Within>,
    /// While a search word is being typed (`from:`, `in:`...): the word picking a person or
    /// a place finishes, in place of searching.
    finder_complete: Option<String>,
    /// Where the panel's search looks unless what is typed says (`in:`): the folder or
    /// label the window is in, as a chip before the field (`finder::place_here`).
    finder_place: Option<finder::Within>,
    /// How many results the search listed has in all (`finder::count_search`), for its query.
    search_total: Option<(String, (usize, bool))>,
    /// The search the servers are asked for even though the kept mail could answer it
    /// (`search_kept_only`): it filled a page.
    server_search: Option<String>,
    /// The accounts whose servers have answered every account's search, for its check
    /// (`Checks::start`): the kept mail's hits of the others stay on screen until they do
    /// (`listing::earlier_rows_stay`).
    search_heard: Option<(u64, HashSet<String>)>,
    /// What the kept mail on this Mac found for a search, for its check
    /// (`search_kept_first`): put in with the servers' answers (`with_found_here`), as it
    /// matches what they may not (any case and accent, words by their start).
    search_found_here: Option<(u64, Vec<Mail>)>,
    /// The kept mail is still being looked through for a search, by its check
    /// (`search_kept_first`), and why no server answered it meanwhile (`load_failed`).
    search_here: Option<(u64, Option<SharedString>)>,
    /// The words of the search listed, lit in its rows (`finder::found_words`).
    search_words: Vec<String>,
    /// The mail on this Mac, ready to search, while the search panel is open.
    finder_index: Option<Arc<[finder::Searchable]>>,
    finder_sel: usize,
    finder_gen: u64,
    /// Set once something else is searched for: the search of the kept mail under way stops
    /// (`kept_hits`).
    finder_stop: Arc<AtomicBool>,
    /// What the panel's search is still waiting for (the server's answers show the
    /// loading line).
    finder_coming: finder::Coming,
    /// The last search's results, still on screen while this one gathers its own, so
    /// typing does not empty the panel between letters (`finder::holds`).
    finder_held: Option<finder::Held>,
    /// What the panel's search is for: the text typed, trimmed.
    finder_query: String,
    /// Results whose messages were asked for, for their previews (`fill_hits`).
    finder_filled: HashSet<ThreadKey>,
    /// The search looks in Trash and Spam too (the panel's "Trash and Spam" switch): the
    /// accounts are asked with `in:anywhere` (`finder::sent_query`). Off again once the
    /// search is cleared.
    search_anywhere: bool,
    /// The search has more results than the panel shows: it ends in "See all results".
    finder_more: bool,
    /// How many results the search has, added up from the accounts that said, and whether
    /// that is exact (false when any account could only estimate).
    finder_count: Option<(usize, bool)>,
    /// The accounts the search panel is set to search, when picked there; otherwise where
    /// the window is decides (`search_scope_here`).
    finder_scope: Option<Scope>,
    /// The accounts the search on screen looks in.
    search_scope: Scope,
    /// Counts All/Unread switches, to slide the highlight (0: never switched, no slide).
    filter_gen: usize,
    filter_switched: Option<std::time::Instant>,
    /// The icons moving for the last action.
    icon_moves: icon_motion::Moves,
    /// Sidebar sections folding or unfolding right now: when it started, and a number per
    /// fold (for its animation).
    folding: HashMap<&'static str, (std::time::Instant, usize)>,
    /// The list's date groups folded away (`date_folds.rs`).
    date_folds: date_folds::DateFolds,
    /// The label rows the sidebar last drew, and those that came in since (`see_labels`).
    labels_seen: std::cell::RefCell<sidebar::LabelsSeen>,
    /// The tints the colour rules give the list's rows, remembered between frames.
    row_tints: std::cell::RefCell<row_tints::RowTints>,
    /// The same for labels folding the labels under them away and back, by fold key
    /// (`keyboard::TreeLabel::fold_key`).
    label_folding: HashMap<String, (std::time::Instant, usize)>,
    fold_gen: usize,
    /// The time between frames while something animates (measured: 60 Hz, 120 Hz…), and
    /// when the last frame was drawn.
    frame_interval: std::cell::Cell<f32>,
    /// The sidebar's footer's height as last laid out, for a docked reply's footer to meet
    /// it in one line.
    sidebar_foot: std::rc::Rc<std::cell::Cell<f32>>,
    last_frame: Option<std::time::Instant>,
    /// When the sidebar last started opening or closing (to keep the email still meanwhile).
    sidebar_toggled: Option<std::time::Instant>,
    /// The hidden sidebar, floating in from the window's edge (see `autohide`).
    peek: crate::autohide::Peek,
    /// The floating panel's left edge when it was docked: it slides to its place from there.
    docked_from: Option<f32>,
    /// The pointer is being watched for the hidden sidebar.
    watching_edge: bool,
    /// Full view: the sidebar and list were hidden by a double-click (or Return); this is
    /// whether each was open before, to put them back.
    focus_restore: Option<(bool, bool)>,
    /// The line over the list while mail is checked (`ui::LoadingLine`).
    checking_line: crate::ui::LoadingLine,
    /// When a loading line next changes on its own (`ui::redraw_at`).
    line_timer: Option<(std::time::Instant, gpui::Task<()>)>,
    /// The light on the Inbox zero horizon while an empty inbox is checked: only for a check
    /// that takes a while, so switching accounts never flashes it.
    zero_line: crate::ui::LoadingLine,
    /// The line under the reader's toolbar while its message loads.
    reader_line: crate::ui::LoadingLine,
    /// The line under the search panel's accounts while the server search runs.
    finder_line: crate::ui::LoadingLine,
    /// The number shown on the Dock icon.
    badge: Option<u32>,
    /// A page waiting to be printed (it is loaded into the print view first).
    print_pending: Option<String>,
    /// The print job last asked for, and the one whose page is still loading.
    print_job: u64,
    print_waiting: Option<u64>,
    /// What the print view says: a page has loaded, or its answer to `print::READY`.
    print_events: futures::channel::mpsc::UnboundedSender<PrintEvent>,
    /// Nimbra opens at login (read when Settings opens).
    login_item: bool,
    /// Rows picked with ⌘-click, Shift-click or ⌘A, for actions on several threads.
    picked: std::collections::BTreeSet<usize>,
    /// Select all with more of the mailbox still to load (`list::keep_selecting_all`): the
    /// mailbox, and how many were picked last, so a pick made meanwhile ends it.
    selecting_all: Option<(View, usize)>,
    /// How many rows each entry of the undo history covers (one, or a whole batch).
    history_groups: Vec<usize>,
    /// Threads snoozed or waiting for a reply, kept on this Mac.
    snoozed: Vec<Snooze>,
    /// The other signed-in accounts' snoozes (each with its account), for Snoozed,
    /// Reminders and the rows' chips. Read from their stores (`read_snoozed_elsewhere`).
    snoozed_elsewhere: Vec<Snooze>,
    /// Each other account's own snoozed list as its store has it, and how often it was
    /// changed here (a read from before a change is not taken).
    snoozed_away: HashMap<String, (u64, Vec<Snooze>)>,
    /// The shown account's offline queue is being read from its store, and how many of its
    /// changes were made by a catch-up since that was asked for.
    outbox_pending: Option<usize>,
    /// Counts changes put in other accounts' queues, so that a catch-up that found its
    /// queue empty does not forget one put there since.
    away_queued: u64,
    /// A mailbox clicked whose stored list is still being read (`mailbox::Opening`).
    opening: Option<mailbox::Opening>,
    /// Snoozed threads being brought back right now, by (thread id, account).
    waking: HashSet<ThreadKey>,
    /// Snoozes whose wake failed (offline, the server refusing): how often, and when to
    /// try again (`threads::wake_backoff`), by (thread id, account).
    wake_failures: HashMap<ThreadKey, (u32, std::time::Instant)>,
    /// Threads snoozed from a mailbox that keeps listing them (All Mail, Starred, a label,
    /// search results): what Undo puts back, as `Z` would for a row taken out.
    undo_in_place: Option<Vec<threads::InPlace>>,
    /// The last change Undo could take back when the list went to another mailbox, by
    /// thread (`keep_undo_away`).
    undo_away: Vec<threads::Away>,
    /// What the last quick action changed, for Undo (`quick_run`).
    undo_quick: Option<quick_run::UndoQuick>,
    /// The same for those before it whose rows Undo can still bring back.
    quick_behind: Vec<quick_run::UndoQuick>,
    /// Those still being sent that Undo no longer reaches (another mailbox is open by now):
    /// what the server refuses, or a cancel, is taken back from here.
    quick_going: Vec<quick_run::UndoQuick>,
    /// Conversations a quick action is saving the attachments of (`quick_save`).
    quick_saving: HashSet<ThreadKey>,
    /// The conversations being moved into another account (`move_across.rs`): asked again
    /// meanwhile, they are left to the run before.
    moving_across: HashSet<ThreadKey>,
    /// Conversations a quick action could not put in their folder, and why: they do not
    /// leave the inbox (`start_steps`).
    unfiled: HashMap<ThreadKey, anyhow::Error>,
    /// A message deleted alone from its conversation (its own ⋯), for Undo: the thread
    /// and the message's key.
    undo_message: Option<(ThreadKey, String)>,
    /// A draft discarded from its conversation (its own ⋯), for Undo (`discard_message`).
    undo_discard: Option<ThreadKey>,
    /// The drafts discarded from their conversations, by conversation: not shown there again
    /// when it is read before they are gone, and put back if they could not be deleted.
    discarded: HashMap<ThreadKey, threads::Discarded>,
    /// A label dropped in another (`drag_labels`): where Undo puts it back.
    undo_nested: Option<drag_labels::Nested>,
    /// The label being dragged in the sidebar, for its rows to show where it would go.
    dragged_label: Option<View>,
    /// The accounts of the conversations dragged now, for the labels under All inboxes that
    /// take them (only read while something is dragged).
    dragged_from: Option<Vec<String>>,
    /// The row that label is held over the middle of, and since when (`drag_labels`).
    nest_holding: drag_labels::Holding,
    /// Where each mailbox's next page starts, when Gmail has more.
    next_pages: HashMap<View, String>,
    /// Mailboxes whose next page could not be loaded: not asked again until a refresh.
    more_failed: HashSet<View>,
    /// Threads whose content could not be loaded.
    body_failed: HashSet<ThreadKey>,
    /// Why, for those of them where that is said in the message's place (`load_body`).
    body_why: HashMap<ThreadKey, mailbox::BodyFailure>,
    /// The open conversation as it was, while it is read again (`Nimbra::install`): only
    /// for the reader to draw (`with_held`). Its row has no content until that is read.
    held: Option<Mail>,
    loading_more: bool,
    /// The accounts whose mail that page is of: their fills wait (`pause_fills`).
    loading_from: Vec<String>,
    /// Threads moved out of the inbox to a label, so Undo can take the label off again.
    /// By thread and account: two accounts can know one message by the same thread id.
    moved: HashMap<ThreadKey, String>,
    /// Threads moved to a label some of their messages were in already (`moved`), with the
    /// rows of the messages the move put there: Undo and Cancel take the label off those
    /// alone. `None` until the server has said which. Not here when it could not: then off
    /// the whole thread.
    moved_part: HashMap<ThreadKey, Option<Vec<String>>>,
    /// Threads whose move to a label is being undone, with that label and the messages it
    /// comes off (`moved_part`; `None` for all): it does on the server once they are back
    /// in the inbox (`Nimbra::unlabel_undone`).
    unlabelling: HashMap<ThreadKey, (String, Option<Vec<String>>)>,
    /// Threads moved out of a label to the inbox, with that label and the sender it
    /// unblocked (once known), so Undo puts the label back and blocks them again.
    left_label: HashMap<ThreadKey, (String, Option<String>)>,
    /// Threads moved out of the open folder into another, on a server that keeps each
    /// message in one (`move_selected`), with that folder, so Undo moves them back there.
    left_folder: HashMap<ThreadKey, String>,
    /// Those of them whose move is still on its way: undone meanwhile, they go back once
    /// it is done (`leave_label`).
    leaving: HashSet<ThreadKey>,
    /// A question waiting for a yes (delete forever, delete a label).
    confirm: Option<Ask>,
    raw_source: Option<raw_source::RawSource>,
    raw_source_seq: u64,
    /// Writing help's cards for the open conversation (`ai_ui`): one for the whole of it and
    /// one for each message asked about from its own ⋯, each until it is closed.
    ai_cards: Vec<ai_ui::AiCard>,
    subscriptions: subscriptions::Subscriptions,
    /// The panel beside the mail where the user asks about it.
    ask: ask_panel::Ask,
    /// What the items of writing help's open menu do, as it showed them (`ai_compose`).
    ai_choices: Vec<ai_compose::AiChoice>,
    /// The window writing help's menu last opened in, for its next page.
    ai_menu_window: Option<gpui::AnyWindowHandle>,
    /// The sparkles button placed the menu (`menu_at`); ⌘J places it over the message.
    ai_menu_from_button: bool,
    /// What was typed in the list of languages' search, for its "Translate to" row.
    ai_typed: String,
    /// What the label sheet is for.
    label_sheet: LabelSheet,
    /// The New label sheet's name field, while it is open.
    new_label: Option<Entity<TextInput>>,
    /// The newsletter question, while it is open (`news_sheet.rs`).
    news: Option<NewsSheet>,
    /// How many launches there have been and whether it has asked (`crate::news`).
    news_prefs: crate::news::NewsPrefs,
    /// The label the sheet's label goes inside (its whole name), or none at the top.
    label_parent: Option<String>,
    /// The sheet's list of labels to nest it under is open.
    label_picking: bool,
    /// The New label sheet makes a folder where one account has them, though it keeps tags
    /// too (`open_new_label_for`).
    label_folder: bool,
    /// The label sheet's controls' focus handles, for its keys (`labels::SheetStop`).
    label_stops: labels::SheetStops,
    /// The colour picked in the label sheet (`#rrggbb`, `label_colors::PALETTE`), or none
    /// for the automatic one.
    label_color: Option<String>,
    /// Where a label made from All inboxes' sidebar goes, picked in the sheet: every
    /// account, or one; none elsewhere (the account shown, or the threads' own).
    label_account: Option<LabelAccounts>,
    _new_label_subscription: Option<gpui::Subscription>,
    /// The notes being written, one in each window at most (`note_card.rs`).
    note_edits: Vec<note_card::NoteEdit>,
    /// What each item of the open Move to menu does.
    move_targets: Vec<MoveTarget>,
    /// Move to's last rows, one for each other account that can take the conversations
    /// (`move_across.rs`), and the index of the first.
    move_accounts: (usize, Vec<String>),
    /// The quick actions their menu lists, by id (`Menu::Quick`).
    menu_quick: Vec<String>,
    /// A thread to open once it appears in the list (from a clicked notification or a
    /// search result).
    open_when_listed: Option<mailbox::Wanted>,
    /// The search result that was clicked, until the servers' results it belongs to are
    /// listed: the kept mail's answer before theirs leaves it waiting.
    search_opened: Option<Mail>,
    /// A background fetch of thread contents is running.
    prefetching: bool,
    /// The encrypted on-disk mail store, once opened (real mail only).
    store: Option<Arc<crate::store::Store>>,
    /// Per account id: where the new-mail check last read its change feed from. Kept across
    /// account switches so switching accounts never opens a notification blind window; an
    /// account is absent only until its first baseline look, or after clearing/signing out.
    notify_feeds: HashMap<String, String>,
    /// Per mailbox (by store record name): the change-feed point its listing is current
    /// to, so a refresh only fetches what changed since.
    synced_to: HashMap<String, String>,
    /// Sidebar counts per label id: (unread threads still in the inbox, total threads for Drafts).
    counts: HashMap<String, (u32, u32)>,
    /// The user's own Gmail labels, shown in the sidebar.
    labels: Vec<mail::Label>,
    /// The check for mail that is running, and what it is for (see `fetching`).
    checks: Checks,
    /// The search field in the sidebar, and the query the results are for.
    search: Entity<TextInput>,
    query: String,
    _search_events: gpui::Subscription,
    /// Where a row's right-click menu opens (window coordinates), and what its items do.
    menu_at: (f32, f32),
    row_actions: Vec<RowAction>,
    /// How wide each message's header row, and the line under its name, was when last
    /// drawn, by window, thread and message: what they show is fitted to it (`header_fit`).
    address_room: std::rc::Rc<std::cell::RefCell<HashMap<String, f32>>>,
    /// Sidebar sections showing their hidden mailboxes for now.
    revealing: Vec<&'static str>,
    /// What each item of the open ⋯ menu does, in order.
    more_actions: Vec<menus::MoreAction>,
    /// What a message's own ⋯ menu offered, in order, when it opened (`message_menu`).
    message_actions: Vec<menus::MessageAction>,
    /// The answers that message's header has no room for: first in that menu.
    message_answers: Vec<ComposeKind>,
    /// The message (by its place in the reader) the next writing help card is about, when
    /// asked from its own ⋯; `None` for the whole conversation (`open_ai_card`).
    ai_message: Option<usize>,
    /// The window the ⋯ menu (or a row's) was last opened in (the main one or a message's
    /// own).
    more_from: Option<gpui::AnyWindowHandle>,
    /// Whether the message window ⋯ opened in shows the email's own design.
    pub(super) more_original: Option<bool>,
    /// The next Labels or Move to opens beside a row's menu (its card's left and right, and
    /// the row's top), as its submenu (`row_sub`).
    sub_at: Option<(f32, f32, f32)>,
    /// That submenu, open, and whether it has the keyboard (opened by a click or a key).
    sub_window: Option<(menus::Menu, gpui::WindowHandle<menus::MenuPopup>)>,
    sub_keys: bool,
    /// Where it is, in the row menu's window (left, top, width, height).
    sub_box: (f32, f32, f32, f32),
    /// The open Labels or Move to is a row menu's: its threads become the open or picked
    /// ones once one is chosen.
    row_picker: bool,
    /// Where the row's menu is (left, top, width).
    row_box: (f32, f32, f32),
    /// What `targets` gives for now, in place of the open or picked rows.
    targets_for: Option<Vec<usize>>,
    /// Label's last tick, over once the server has it, and what the one being made waits
    /// for (`tick_label`): on and off again must reach the server in that order.
    ticked: Option<mailbox::Over>,
    tick_after: Option<mailbox::Over>,
    /// The open label a move takes its conversations out of as it labels them
    /// (`move_selected`), while it does.
    move_out_of: Option<String>,
    /// What the open menu, the snooze panel and the label sheet were opened for. A refresh
    /// can move or remove rows under each, so they check before acting (see `still_meant`).
    menu_for: Option<MeantFor>,
    /// The message (its key) a message's own menu was opened for: a message that comes
    /// while it is open moves the others (`menu_message_at`).
    menu_message: Option<String>,
    /// The account (its id) the sidebar's account menu was opened for (`Menu::Account`).
    menu_account: String,
    palette_for: Option<MeantFor>,
    label_for: Option<MeantFor>,
    /// Those threads go into it rather than only taking it (made from Move to).
    label_moves: bool,
    /// The label sheet makes a tag (an IMAP keyword, `Provider::create_tag`), not a folder:
    /// from the Tags section, or Label on an account that keeps tags (`sheet_tag`).
    label_tag: bool,
    /// The Add account sheet (an address that is not Gmail), when it is open.
    account_sheet: Option<AccountSheet>,
    /// A filter to make, as Filter messages like this or Create filter asked (account, search):
    /// Settings › Filters opens its page with it.
    pending_filter: Option<(String, String)>,
    conversion_pending: bool,
    /// Text selected in the reader.
    reader_selection: Option<ReaderSelection>,
    /// That selection being dragged, and whether its frames are running, which scroll the
    /// conversation at its edges (`selection::scroll_at_edge`).
    reader_drag: (crate::edge_scroll::TextDrag, bool),
    /// The reader's text blocks as last drawn, to find the one under the pointer while
    /// selecting.
    reader_layouts: std::rc::Rc<std::cell::RefCell<Vec<(usize, gpui::TextLayout)>>>,
    /// The link under the pointer in a reader: where, the text block it is in, and where it
    /// goes (`link_peek`).
    link_peek: Option<(selection::Place, usize, String)>,
    /// The labels the open menu lists, as it lists them.
    menu_labels: Vec<mail::Label>,
    /// The All-inboxes label a `Menu::EveryLabel` opened on, kept by account+id across
    /// background label refreshes.
    menu_every_label: Option<nimbra_core::listing::NamedLabel>,
    /// When Gmail was last asked for the label list, and for which connection
    /// (`account_gen`): labels are made and renamed in other places too.
    labels_asked: Option<(std::time::Instant, u64)>,
    /// When each account not shown was last asked for its labels (`refresh_labels_of`).
    others_labels_asked: HashMap<String, std::time::Instant>,
    /// When Gmail was last asked for each account's "Send mail as" addresses (by account
    /// id), to keep its aliases in step (`refresh_send_as`).
    send_as_asked: HashMap<String, std::time::Instant>,
    /// The "Undo" pill shown after a thread is removed, in a window of its own so it
    /// floats above the email's web view; `undo_gen` restarts its timer.
    undo_window: Option<menus::Floating<UndoToast>>,
    /// The pill in `undo_window` is that message's being sent (its composer's serial):
    /// it turns into "Sent" once that one is.
    undo_sending: Option<u64>,
    /// The pill in `undo_window` is that discarded message's (its composer's serial).
    undo_discarded: Option<u64>,
    /// Replies shown in their conversations from Send until listed there (`OnItsWay`).
    on_its_way: Vec<outgoing::OnItsWay>,
    /// The replies whose own copy took their place in their conversation, newest last: the
    /// Message-ID each showed with, and its copy's (`MailViews::take_over`).
    sent_copies: Vec<(String, String)>,
    /// The open draft's row in Drafts, standing in for its draft (`composer::stands_in`),
    /// moved to its new thread or replaced by the server's copy, oldest first: the key its
    /// email showed under, and the one it shows under now (`MailViews::hand_over`, at the
    /// reader's next frame).
    stood_in: Vec<(String, String)>,
    undo_gen: usize,
    /// The pill in `undo_window` was offered by the command being handled and follows no
    /// action yet: an action that command begins shows in it (`toast_job`).
    undo_free: bool,
    /// The main window's frame, kept from the last draw, to place pop-ups without a window.
    frame: Option<gpui::Bounds<gpui::Pixels>>,
    /// Each message window's frame and display, kept as it is drawn and moved, for the
    /// notices of what is done there.
    window_frames:
        HashMap<gpui::AnyWindowHandle, (gpui::Bounds<gpui::Pixels>, Option<gpui::DisplayId>)>,
    /// The toolbar menu's own window, while it is open.
    menu_window: Option<gpui::WindowHandle<MenuPopup>>,
    /// The menu drawn in the window that opened it on Linux (the main one or a message
    /// window), where (design points), and that window, in place of `menu_window`
    /// (`menus::NOTICES_IN_WINDOW`).
    menu_inline: Option<(
        gpui::Entity<MenuPopup>,
        menus::Bounds4,
        gpui::AnyWindowHandle,
    )>,
    /// The menu beside a row's menu drawn in the same window as it (`row_sub`): Move to
    /// or Label, as `sub_window` is where menus are windows of their own.
    sub_inline: Option<(
        menus::Menu,
        gpui::Entity<MenuPopup>,
        menus::Bounds4,
        gpui::AnyWindowHandle,
    )>,
    /// Where the keyboard goes back to when that menu goes (its search took it).
    menu_focus_back: Option<FocusHandle>,
    /// The Aa button's popover (`text_size.rs`), while it is open, and the message whose
    /// button opened it.
    text_size_window: Option<gpui::WindowHandle<text_size::TextSizePopup>>,
    text_size_for: Option<usize>,
    /// When the popover last closed itself, so the click on its button that closed it does
    /// not open it again.
    text_size_dismissed: Option<std::time::Instant>,
    /// Where each message's Aa button is drawn.
    text_size_anchors: text_size::Anchors,
    /// The Snooze menu, while it is open (`snooze_menu.rs`).
    snooze_window: Option<gpui::WindowHandle<SnoozeMenu>>,
    /// Waits for the menu's old window to close before it opens anew (`reopen_snooze_window`).
    snooze_reopen: Option<gpui::Subscription>,
    /// Where the reader's Snooze button's menu drops from (its bottom-left), as last drawn.
    snooze_anchor: std::rc::Rc<std::cell::Cell<Option<gpui::Point<gpui::Pixels>>>>,
    /// The open Snooze menu's "Only if nobody replies" switch (off in each new menu, kept
    /// while it goes between its list and its calendar).
    snooze_alert: bool,
    /// The time a day picked in the Snooze menu's calendar comes back at (hour, minute).
    snooze_time: (u32, u32),
    /// The day last picked in the snooze calendar, while the menu is open.
    snooze_day: Option<chrono::NaiveDate>,
    /// Where the keyboard was in the Snooze menu's calendar as it changed (its month or its
    /// hours open the menu again), if a key had moved it there.
    snooze_keys: Option<snooze_menu::Stop>,
    /// NIMBRA_SCREEN=snooze opens the Snooze menu once the window is drawn, and
    /// snooze-time its calendar with the hours open (screenshots).
    snooze_on_start: Option<bool>,
    /// NIMBRA_SCREEN=send-later (false) or send-later-date (true): Send later's menu, or its
    /// calendar, over a new message (screenshots).
    send_later_on_start: Option<bool>,
    /// NIMBRA_SCREEN=shortcuts opens the shortcuts sheet once the window is drawn.
    shortcuts_on_start: bool,
    /// NIMBRA_SCREEN=more: the reading pane's ⋯ menu opens once the window is up.
    more_on_start: bool,
    /// NIMBRA_SCREEN=grouped-open: the first group opens once the window
    /// is drawn.
    grouped_on_start: Option<open_group::OnStart>,
    /// NIMBRA_SCREEN=quick-actions or quick-actions-bulk: their menu, the same.
    quick_on_start: bool,
    /// NIMBRA_SCREEN=person: the card of the open message's sender is open at launch.
    person_on_start: bool,
    /// NIMBRA_SCREEN=queue or queue-offline: Actions opens once the window is up.
    queue_on_start: bool,
    /// NIMBRA_SCREEN=queue-toast: the move's Undo pill, not Actions (screenshots).
    queue_toast_on_start: bool,
    /// The open toolbar menu, if any.
    menu: Option<Menu>,
    /// The menu a click outside just closed, and when. Lets a click on the menu's own
    /// button close it instead of closing and instantly reopening it.
    menu_dismissed: Option<(Menu, std::time::Instant)>,
    /// The person's card asked for last (`Menu::Person`), the count naming each, and the
    /// file picked in it, which the reader brings into view (`show_file`), with the search it
    /// was opened in.
    person_card: Option<person_card::PersonCard>,
    person_serial: u64,
    /// The sender a row's menu or the toolbar's ⋯ can put in a category
    /// (`Menu::RowCategory`), as it opened.
    row_category: Option<(menus::Sender, Arc<mail::Client>)>,
    /// Where someone's mail is to go, picked on their card or in a menu and still to be made
    /// (`sort_sender`), and whether one is being made.
    person_sorts: Vec<(
        String,
        Arc<mail::Client>,
        Option<nimbra_core::sorting::Category>,
    )>,
    person_sorting: bool,
    person_file: Option<(String, mail::Attachment)>,
    /// How many conversations there are with the senders shown (`person_line`).
    person_counts: std::rc::Rc<std::cell::RefCell<person_line::Counts>>,
    /// The sample mail's Brief is open (its Summarize).
    brief_shown: bool,
    /// The reader a right-click opened the Copy menu in, and its window.
    copy_from: Option<(selection::Place, gpui::AnyWindowHandle)>,
    /// The picture whose menu is open in the reader (`open_image_menu`).
    image_menu: Option<image_menu::MailImage>,
    /// What a right-click in an email offers (`open_email_menu`), while its menu is open.
    #[cfg(target_os = "linux")]
    email_menu: Option<crate::webview::menu::EmailMenu>,
    /// Where the composer's From button is, in its window: left and bottom, for its menu.
    from_anchor: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    /// Where the Label, Move to and ⋯ buttons are in each window (left, bottom, right), as
    /// last drawn, so their menus open under them wherever the toolbar puts them.
    menu_anchors: menus::Anchors,
    /// What the scam checks found in the conversations read (`scam_card`).
    scam: std::cell::RefCell<scam_card::Cache>,
    /// The kept messages of the conversations New senders shows, for the scam checks
    /// (`new_senders`), with when and how many times they were asked for: None while read,
    /// or when none are kept.
    sender_mail: std::cell::RefCell<new_senders::Held>,
    /// "Show original": the message's own HTML in a web view instead of the native reader.
    original: bool,
    /// The conversation `original` was turned on for, to show a search's words only its
    /// quoted history has (`open_found`); it goes off again when another opens.
    original_for_found: Option<ThreadKey>,
    /// Remote images allowed in the web view for the open thread. On by default; the
    /// strip above the message can block them.
    original_images: bool,
    /// The conversation whose images the reader shows or hides against Settings
    /// (`Settings::reader_images`), by its strip's button: by `original_thread`, and
    /// whether they are shown.
    reader_images_in: Option<(String, bool)>,
    /// The open thread's emails in their own formatting, one web view per open message.
    mail_views: crate::mail_views::MailViews,
    /// The hidden web view that print jobs are laid out in, always light.
    print_view: Option<HtmlView>,
    /// The thread the original view last showed, and whether a message of it could be changed
    /// on the way (`reading::changeable`): another starts with its own images setting.
    html_shown: Option<(String, bool)>,
    /// The messages whose quoted history is shown ("•••"), by key (`message_key`).
    history_shown: HashSet<String>,
    /// The messages shown light in the dark theme (a message's ⋯, "View in light mode"),
    /// by key (`message_key`).
    light_shown: HashSet<String>,
    /// The long plain-text messages shown whole ("Show the whole message"), by key
    /// (`message_key`); the others show their first `reading::SHOWN_CHARS`.
    whole_shown: HashSet<String>,
    /// The message being written, if the composer is open: the one of the desk in use
    /// (`desk.rs`), the window it belongs to being `desk_at`.
    compose: Option<Composer>,
    /// The window the desk in use belongs to (`None`: the main window).
    desk_at: Option<gpui::AnyWindowHandle>,
    /// The window of those with a desk that has the keyboard, whose desk is in use
    /// whenever no other is for a moment.
    desk_focus: Option<gpui::AnyWindowHandle>,
    /// The other windows' desks.
    desks: Vec<desk::Desk>,
    /// What watches each window with a desk becoming the active one.
    desk_watch: Vec<(Option<gpui::AnyWindowHandle>, gpui::Subscription)>,
    /// How many `on_desk` calls are under way, one inside another.
    desk_depth: u32,
    /// Focus to hand over on the next frame (set where no window is at hand).
    pending_focus: Option<FocusHandle>,
    /// The list's Unread filter.
    unread_only: bool,
    /// The open thread, unread when Unread listed it: read since, it stays listed until it
    /// is left. No other read thread is, wherever the selection falls, but for `read_here`.
    unread_held: Option<ThreadKey>,
    /// The threads read under Unread since it was picked, still listed there
    /// (`ListLook::keep_read`).
    read_here: HashMap<String, HashSet<String>>,
    /// The mailbox Unread stays on in once nothing is unread: it was picked there with
    /// nothing unread, or has listed some. In another it goes back to All (`settle_unread`).
    unread_in: Option<(String, View)>,
    /// What `reader_idle` and `list_cursor` were before an empty Unread left nothing open.
    unread_idled: Option<(bool, bool)>,
    /// The thread open before switching to Unread, and the one Unread opened in its place
    /// (`None`: none, nothing unread): back in All, the first is open again unless another
    /// was opened meanwhile.
    unread_return: Option<(ThreadKey, Option<ThreadKey>)>,
    /// What took each cleared thread out of the list, so undo can reverse it.
    removed_by: HashMap<ThreadKey, mail::Change>,
    /// What each thread's last Trash, Spam, Restore or Not spam moved its account's Drafts
    /// count by, after the count's floor at zero (`recount`), so that Undo moves it back by
    /// as much (`recount_back`).
    drafted: HashMap<ThreadKey, i32>,
    /// Secondary copies changed alongside a cleared primary row, so one Undo restores all.
    removed_duplicates: HashMap<ThreadKey, Vec<RemovedDuplicate>>,
    /// Extra unread copies collapsed in the current (or cached) All inboxes listing.
    duplicate_unread_overlap: u32,
    /// The emails notified about lately, so another account's copy is not told again.
    notified_ids: crate::dedup::Deduplicator,
    config: Option<gmail::Config>,
    /// Microsoft's sign-in (Outlook.com, Microsoft 365), when it is set up on this Mac.
    microsoft: Option<crate::microsoft::Config>,
    connection: Option<Arc<mail::Client>>,
    /// Shown in the sidebar footer.
    account: SharedString,
    me_initials: SharedString,
    /// The account's Google profile photo, shown in place of the initial.
    photos: HashMap<String, Arc<gpui::Image>>,
    /// Sender pictures, in place of initials (`pictures`).
    pictures: pictures::Pictures,
    /// What Google answered about each account's photo, once it has.
    photo_answers: HashMap<String, PhotoAnswer>,
    /// The accounts whose photo was asked for this session.
    photos_asked: HashSet<String>,
    /// Apple Contacts (`apple_contacts`), and the watch on it while it may be read.
    apple: apple_contacts::AppleContacts,
    apple_watch: Option<crate::system_contacts::ChangeWatch>,
    /// Coming to the front checks Apple Contacts' access (set up with the first frame).
    _activation: Option<gpui::Subscription>,
    /// Keeps `frame` and `display` current as the window moves (set up with the first
    /// frame): a move alone draws nothing, and the notices are placed by them.
    _placement: Option<gpui::Subscription>,
    /// The sidebar, the list and the reading pane, drawn as views of their own so that a
    /// scroll in one draws only that one (`panes.rs`). Made with the first frame.
    panes: Option<panes::Panes>,
    /// The accounts with a picture the user chose (Settings › Accounts, the × on a chosen
    /// picture removes it).
    chosen_photos: HashSet<String>,
    /// Why the picture last chosen for an account (its id) was not taken, shown under it in
    /// Settings › Accounts.
    picture_error: Option<(String, SharedString)>,
    /// The accounts whose company site is being asked for its icon (`use_site_icon`), each
    /// with what its request watches: taken out, what the site answers is not kept.
    asking_site_icon: HashMap<String, Arc<()>>,
    /// What an action on an account (its id) in Settings › Accounts goes on to do elsewhere.
    account_hint: Option<(String, SharedString)>,
    /// A short message shown at the bottom of the window (errors, hints).
    notice: Option<SharedString>,
    mails: Vec<Mail>,
    done: Vec<bool>,
    history: Vec<usize>,
    selected: usize,
    /// The command palette (⌘K) or Move to (V) is open (`palette.rs`).
    palette: bool,
    palette_sel: usize,
    palette_mode: palette::PaletteMode,
    /// The account whose folders the bar lists alone (`PaletteMode::Into`): the one
    /// conversations of another account were dropped on.
    palette_into: Option<String>,
    /// Copy to is lit in the bar instead of Move to: the folder picked gets a copy, and
    /// only other accounts' folders are listed.
    palette_copy: bool,
    palette_input: Entity<TextInput>,
    _palette_events: gpui::Subscription,
    /// What the bar lists for the words in it.
    palette_rows: Vec<palette::PaletteRow>,
    palette_scroll: gpui::ScrollHandle,
    /// What a row picked runs once the keyboard is back on the mail (an action, a menu).
    palette_after: Option<PaletteAfter>,
    /// The key being typed for the palette's lit row (`palette_keys.rs`).
    palette_record: Option<palette_keys::Record>,
    /// While ↵, pressed to answer a question about a key, is still down: its repeats run nothing.
    palette_answered: Option<gpui::Subscription>,
    /// The labels moved to lately, newest first, by (account, label id).
    recent_moves: Vec<(String, String)>,
    dark: bool,
    sidebar_open: bool,
    /// Which pane Up, Down, Enter and Escape act in.
    pane: Pane,
    /// The sidebar row the keyboard is on (in `keyboard::Sidebar::rows`).
    sidebar_cursor: usize,
    /// The sidebar was hidden and came in for the keyboard: it goes again when left.
    sidebar_for_keys: bool,
    /// What the window is too narrow for (`list::Narrow`), as of the last frame.
    narrow: Narrow,
    /// The window grew too narrow for the docked sidebar and sent it away: it docks again
    /// once there is room.
    sidebar_narrowed: bool,
    /// The far end of a Shift-arrow pick (a thread's index).
    pick_end: Option<usize>,
    /// No split: the list lights the row under the keyboard's cursor (`selected`) only once
    /// the keyboard has moved to it; until then no row is lit and nothing is acted on.
    list_cursor: bool,
    /// Beside the reader: no thread opened since the mailbox showed. The reader shows
    /// `idle_pane` instead, and nothing of the top thread is fetched or drawn: its remote
    /// images would tell its sender it was read. Opening one (`open_selected`) ends it.
    reader_idle: bool,
    /// The next frame scrolls the list to the open thread (or the pick's end), or the
    /// sidebar to its cursor: set when the keyboard moves them.
    reveal_row: std::rc::Rc<std::cell::Cell<bool>>,
    reveal_cursor: std::rc::Rc<std::cell::Cell<bool>>,
    /// The row lit for Space (`space_start`) has been scrolled into view since it lit: the
    /// list goes to it once, when it lights, not each time it moves on.
    space_revealed: std::cell::Cell<bool>,
    /// The shortcuts window (?), while it is open.
    shortcuts_window: Option<gpui::WindowHandle<ShortcutsSheet>>,
    /// What the conversation is scrolled to, for Space.
    reader_scroll: gpui::ScrollHandle,
    /// The open conversation's stops for the keyboard: Tab from the list (`reader_keys`).
    reader_stops: reader_keys::Scope,
    /// The stops of the conversation being drawn: the reading pane's or a message window's.
    stops_now: std::cell::RefCell<Option<reader_keys::Scope>>,
    /// The bar that finds words in the open conversation, while it is open, and what it
    /// tells of.
    find: Option<(Entity<find_bar::FindBar>, gpui::Subscription)>,
    /// What is looked for in the conversation being drawn, set as `stops_now` is.
    finding: std::cell::RefCell<Option<std::rc::Rc<find_bar::Finding>>>,
    /// Gives the keys back to the window when the stop that had them goes with its
    /// conversation (`reader_keys`).
    _stop_lost: Option<gpui::Subscription>,
    /// Whether it is scrolling, for its emails (`mail_views::Scrolled`).
    reader_scrolled: crate::mail_views::Scrolled,
    /// The conversation `reader_scroll` is scrolled in: another one opens at its top
    /// (`reader_follow`).
    reader_scrolled_for: Option<ThreadKey>,
    /// A search opened the conversation: the reader scrolls to the first word it found, once
    /// it is drawn (`reading::found_mark`).
    found_scroll: std::rc::Rc<std::cell::Cell<bool>>,
    /// A reply was just docked under the open conversation (`reading::ToLatest`).
    reader_to_latest: reading::ToLatest,
    /// The message list: shown or hidden, its width, and an in-progress resize
    /// (mouse x at the start, width at the start).
    list_open: bool,
    /// No split: the mouse's back button left the open conversation for the list, so its
    /// forward button opens it again (`mouse_forward`).
    list_by_back: bool,
    list_width: f32,
    /// No split and row density (`list_look.rs`).
    look: crate::list_look::ListLook,
    /// The group whose row the keys are on, by its entry (`SenderGroup::entry`): nothing of it is
    /// open, and no conversation is aimed at.
    group_cursor: Option<String>,
    /// The group whose conversations are the list now (`open_group.rs`).
    open_group: Option<open_group::OpenGroup>,
    /// A click just put another list under the pointer: a double-click's second half does
    /// nothing to it.
    list_swapped: bool,
    /// The groups' conversations in the mail kept on this Mac, by mailbox, and what they
    /// were read for (`grouped_list.rs`).
    group_mail: HashMap<View, Vec<Mail>>,
    group_mail_for: Option<grouped_list::ReadFor>,
    /// The kept mail may have more or fewer of them by now; and one reading at a time.
    groups_due: bool,
    /// Older mail was downloaded since, and when it was last read for that (`look_at_fills`).
    groups_behind: bool,
    groups_filled: Option<std::time::Instant>,
    reading_groups: bool,
    /// What the server found of the groups' older mail (`group_older.rs`), and the groups it
    /// has no more of, until the mailbox is checked again.
    found_mail: Vec<Mail>,
    whole_groups: std::collections::HashSet<String>,
    groups_opened: u64,
    kept_groups: std::cell::RefCell<grouped_list::KeptGroups>,
    frame_rows: std::cell::RefCell<Option<grouped_list::FrameRows>>,
    /// The last page added to the list was read whole from the mail kept here: the next
    /// ones are asked for further ahead (`page_near`).
    pages_here: bool,
    /// Where the composer opens, as last left (`composer_place.rs`).
    composer_place: crate::composer_place::ComposerPlace,
    /// The swipes' actions (Settings › General), and the row being swiped (`swiping.rs`).
    swipes: crate::swipe::Swipes,
    /// The desktop's own sidebar preferences (`sidebar_prefs`).
    pub(super) sidebar_prefs: crate::sidebar_prefs::SidebarPrefs,
    swiping: swiping::Swiping,
    list_grab: Option<(f32, f32)>,
    /// Dragging the sidebar's right edge: where the pointer started, and the width then.
    sidebar_grab: Option<(f32, f32)>,
    /// When the list was last shown or hidden, to animate it and restart the animation.
    list_toggled: Option<std::time::Instant>,
    list_gen: usize,
    /// Pull to refresh: the list's scroll position, how far it has been pulled past the
    /// top, and whether the current trackpad gesture started at the top.
    list_scroll: gpui::ScrollHandle,
    sidebar_scroll: gpui::ScrollHandle,
    /// Where the sidebar's section titles are, for those docked (`sidebar_docks`).
    sidebar_tops: sidebar_docks::Tops,
    /// The sidebar on its way to a section whose docked title was clicked.
    sidebar_glide: Option<sidebar_docks::Glide>,
    /// Something dragged near the sidebar's top or bottom edge scrolls it
    /// (`sidebar::EdgeScroll`).
    sidebar_edge: Option<sidebar::EdgeScroll>,
    /// When each mailbox was last checked, by its record.
    checked: HashMap<String, Asked>,
    /// When the sidebar's counts were last fetched (131 units, with 8 labels).
    counted: Option<Asked>,
    /// How often the change feeds have brought something.
    feed_changes: u64,
    /// When each account's sidebar counts were last changed here: older answers are dropped.
    tally: crate::tally::Tally,
    /// The open mailbox has to be brought up to date from the shown account's change feed,
    /// and that has not been done yet: it was busy loading (and asked for again meanwhile:
    /// `refresh`), a message was being written, or the account was only just opened. Kept
    /// until it is done, so no new mail is left out.
    sync_owed: bool,
    /// A `keep_up` is due shortly, for the other accounts' answers that come in about
    /// together: All inboxes is listed once for them, not once for each.
    keep_up_due: bool,
    /// The mailboxes whose next page is known, or known not to exist.
    paged: HashSet<View>,
    /// The kept mailboxes checked against the server since they were opened this session
    /// or last reloaded (`mailstore::relist_kept`).
    relisted: HashSet<View>,
    /// The search panel's results, kept scrolled to the highlighted one.
    finder_scroll: gpui::ScrollHandle,
    /// The search panel's row of accounts, scrolled sideways when they do not fit, a press
    /// on it that may drag it, and whether the last press did (then letting go picks nothing).
    finder_scope_scroll: gpui::ScrollHandle,
    /// A row of account pills being dragged sideways (Search's, the label sheet's), by its
    /// id; and whether the last press dragged it, which then picks nothing.
    pill_drag: Option<(&'static str, crate::drag_scroll::DragScroll)>,
    pill_dragged: bool,
    /// The label sheet's row of accounts, scrolled sideways.
    label_account_scroll: gpui::ScrollHandle,
    pull: f32,
    pull_armed: bool,
    /// When a pull was let go: the momentum the trackpad sends after it is the pull's,
    /// never a scroll of the list (until the next gesture, or `PULL_COAST` at most).
    pull_coast: Option<std::time::Instant>,
    /// The indicator settling after release: (from height, to height). `pull_gen` restarts it.
    pull_anim: Option<(f32, f32, std::time::Instant)>,
    pull_gen: usize,
    /// The indicator is held open while the refresh it started is running.
    pull_hold: bool,
    /// The strip is closing after a finished check: it says "Done" on the way up.
    pull_done: bool,
    /// Bumped on every toggle / reload so the matching animation replays.
    reload_gen: usize,
    /// Remote images the user asked to load, by URL. Nothing is fetched before that.
    images: HashMap<String, Arc<gpui::Image>>,
    image_requests: HashSet<String>,
    /// Remote images whose fetch failed: not asked for again until a conversation is
    /// opened (`images_on_open`).
    image_failed: HashSet<String>,
    /// Threads visited before / after the current one, for the back and forward buttons.
    back: Vec<usize>,
    forward: Vec<usize>,
}

impl Nimbra {
    /// Lets go of what lives in the main window before it closes to the tray (Linux, where
    /// a window cannot be hidden, `tray`): a menu, a docked composer (saved to Drafts, as
    /// its close button does) and the web views. They are made again when the window is
    /// opened again around this app; the mail, the accounts and their checks go on.
    #[cfg(target_os = "linux")]
    pub(crate) fn leave_window(&mut self, cx: &mut Context<Self>) {
        self.close_menu_window(cx);
        if self.compose.is_some() {
            self.close_compose(cx);
        }
        self.mail_views.clear();
        self.editor = None;
        self.editor_ready = false;
        self.editor_shown = None;
    }
}

impl Nimbra {
    pub fn new(cx: &mut Context<Self>) -> Self {
        scam_card::start_learning(cx);
        // NIMBRA_SCREEN=palette|zero and NIMBRA_THEME=light open the sample data in a given
        // state, which is handy for screenshots. NIMBRA_DEMO=1 forces the sample data.
        let screen = std::env::var("NIMBRA_SCREEN").unwrap_or_default();
        let sample = !screen.is_empty() || std::env::var_os("NIMBRA_DEMO").is_some();
        // Tests never sign in: `oauth.env` in the home folder must not take them out of the
        // sample.
        let config = if sample || cfg!(test) {
            None
        } else {
            gmail::Config::load()
        };
        // Sample copies show both sign-in buttons, as a release build does: Microsoft's own
        // setting when it is there, otherwise a placeholder (signing in with it fails).
        // Tests never read it either: whether a test sees Microsoft's sign-in must not hang
        // on the machine's `oauth.env` or environment (`app_tests::as_microsoft` sets it up).
        let installed = if cfg!(test) {
            None
        } else {
            crate::microsoft::Config::load()
        };
        let microsoft = installed.or_else(|| {
            sample
                .then(|| crate::microsoft::Config::new(crate::microsoft::Config::PLACEHOLDER))
                .flatten()
        });
        let (mail_views, mail_events) = crate::mail_views::MailViews::new();
        let (print_events, print_incoming) = futures::channel::mpsc::unbounded();
        let (wake_pictures, pictures_noted) = futures::channel::mpsc::unbounded();
        let mut settings = crate::settings::load();
        // A switch to JMAP that a quit or crash cut short: the account it left behind goes.
        if !sample {
            add_account::finish_interrupted_switch(&settings);
            // Signature pictures taken out or changed in an earlier run.
            settings.forget_unused_pictures();
        }
        crate::ui::apply_interface_size(settings.interface_zoom);
        #[cfg(target_os = "linux")]
        crate::webview::linux::choose(settings.html_renderer);
        crate::usage::opened(settings.usage_counts);
        crate::data::note_picked_tones(&settings);
        // Screenshots show the sample account with signatures of its own.
        if !screen.is_empty() && settings.accounts.is_empty() && settings.signatures.is_empty() {
            sample_signatures(&mut settings);
        }
        // NIMBRA_SPACES=1: the sample's accounts in Spaces, for screenshots of the switcher.
        let sample_spaces = sample && std::env::var_os("NIMBRA_SPACES").is_some();
        if sample_spaces {
            spaces::sample_spaces(&mut settings);
            // NIMBRA_SCREEN=space-many: nine Spaces more, for the switcher's scrolling row.
            if screen == "space-many" {
                let first = t!("spaces-first-name");
                for n in 0..9 {
                    let icon = spaces::ICONS[(n + 4) % spaces::ICONS.len()];
                    let color = nimbra_core::label_colors::PALETTE[n % 10].1;
                    settings.add_space(
                        &first,
                        &t!("spaces-new-name", n = n + 4),
                        Some(icon.into()),
                        Some(color.to_string()),
                    );
                }
            }
            // NIMBRA_SPACE=<n>: the sample's Space at place n shown (screenshots).
            let shown = std::env::var("NIMBRA_SPACE").ok();
            if let Some(id) = shown
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|n| settings.spaces.get(n.checked_sub(1)?))
                .map(|s| s.id.clone())
            {
                settings.switch_space(&id);
            }
            // NIMBRA_SCREEN=space-empty: a fourth Space, with no account yet, shown.
            if screen == "space-empty" {
                let first = t!("spaces-first-name");
                let n = settings.spaces.len() + 1;
                let id = settings.add_space(
                    &first,
                    &t!("spaces-new-name", n = n),
                    Some("heart".into()),
                    Some(nimbra_core::label_colors::PALETTE[8].1.to_string()),
                );
                settings.switch_space(&id);
            }
        }
        // Without Google's sign-in set up, an account with its own servers still opens: the
        // sample mail is only for when there is nothing else to show.
        let demo = sample
            || (config.is_none()
                && !settings
                    .on_accounts()
                    .any(|a| a.kind() != AccountKind::Gmail));
        // With its Spaces, each sample account has an inbox of its own.
        let mails = match (demo, sample_spaces) {
            (true, true) => crate::data::sample_accounts::inboxes(),
            (true, false) if screen.contains("grouped") => crate::data::sample_groups::inbox(),
            (true, false) => inbox(),
            (false, _) => Vec::new(),
        };
        // Sample data never asks the network or the real store for pictures.
        let picture_lookup: Arc<dyn pictures::Lookup> = if demo {
            Arc::new(pictures::Sample(
                std::env::var_os("NIMBRA_PICTURES").map(std::path::PathBuf::from),
            ))
        } else {
            Arc::new(pictures::Kept::default())
        };
        let zero = screen == "zero";
        let search = cx.new(|cx| {
            TextInput::translated(
                cx,
                || t!("app-search-placeholder"),
                Theme::dark().text3,
                Theme::dark().violet,
            )
        });
        let search_events = cx.subscribe(&search, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Enter => this.run_search(cx),
            // Down or Tab hands the keyboard back to the list.
            InputEvent::Down | InputEvent::Tab => {
                this.pending_focus = Some(this.focus.clone());
                cx.notify();
            }
            _ => {}
        });
        let finder = cx.new(|cx| {
            TextInput::translated(
                cx,
                || t!("app-finder-placeholder"),
                Theme::dark().text3,
                Theme::dark().violet,
            )
        });
        let finder_events = cx.subscribe(&finder, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Changed => this.finder_changed(cx),
            InputEvent::Tab if this.several_accounts() => this.step_scope(1, cx),
            InputEvent::BackTab if this.several_accounts() => this.step_scope(-1, cx),
            InputEvent::Down | InputEvent::Tab => this.finder_step(1, cx),
            InputEvent::Up => this.finder_step(-1, cx),
            InputEvent::Enter => this.finder_open_selected(cx),
            InputEvent::BackspaceAtStart => this.drop_place(cx),
            _ => {}
        });
        let palette_input = cx.new(|cx| {
            TextInput::translated(
                cx,
                || t!("app-palette-placeholder"),
                Theme::dark().text3,
                Theme::dark().violet,
            )
        });
        let palette_events =
            cx.subscribe(
                &palette_input,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Changed => this.palette_changed(cx),
                    InputEvent::Down => this.palette_step(1, cx),
                    InputEvent::Up => this.palette_step(-1, cx),
                    InputEvent::Tab => this.palette_tab(false, cx),
                    InputEvent::BackTab => this.palette_tab(true, cx),
                    InputEvent::Enter => this.run_palette(cx),
                    InputEvent::BackspaceAtStart => this.palette_back(cx),
                    InputEvent::Blur => {}
                },
            );
        // As it was left. NIMBRA_SIDEBAR=closed or open overrides that (screenshots).
        let sidebar_open = match std::env::var("NIMBRA_SIDEBAR").as_deref() {
            Ok("closed") => false,
            Ok("open") => true,
            _ => !settings.sidebar_auto_hide,
        };
        // As it was last dragged to; NIMBRA_LIST_WIDTH=<px> overrides it (screenshots).
        let list_width = std::env::var("NIMBRA_LIST_WIDTH")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(settings.list_width)
            .clamp(LIST_MIN, LIST_MAX);
        let mut this = Self {
            inbox_saved_empty: false,
            inbox_rows_saved: None,
            all_inboxes_whole: false,
            all_inboxes_saved_empty: false,
            all_inboxes_reached: false,
            all_next: HashMap::new(),
            every_reached: HashMap::new(),
            shifted: HashSet::new(),
            other_stores: HashMap::new(),
            dbs: HashMap::new(),
            fills: HashMap::new(),
            fills_starting: HashSet::new(),
            fill_ready: false,
            watching_fills: false,
            bars: HashMap::new(),
            downloaded: None,
            fills_drawn: Vec::new(),
            fills_settling: None,
            fill_watch: HashMap::new(),
            sample_fill: None,
            page_failures: 0,
            check_failures: 0,
            reached: reached::Reached::default(),
            away_waiting: HashSet::new(),
            away_queue: HashMap::new(),
            unreached: HashMap::new(),
            inboxes_saved_empty: HashMap::new(),
            keychain: Underway::default(),
            keychain_slow: false,
            arrival: None,
            sky: None,
            sky_timer: None,
            rise: None,
            clock_hover: None,
            clock_tick: None,
            body_shown: None,
            turn: None,
            turn_timer: None,
            zero_seen: None,
            files_asked: HashSet::new(),
            files_asking: HashSet::new(),
            day_ends: None,
            day_timer: None,
            finder_open: false,
            files: Default::default(),
            finder,
            _finder_events: finder_events,
            finder_hits: Vec::new(),
            finder_people: Vec::new(),
            finder_places: Vec::new(),
            finder_complete: None,
            finder_place: None,
            search_total: None,
            server_search: None,
            search_heard: None,
            search_found_here: None,
            search_here: None,
            search_words: Vec::new(),
            finder_index: None,
            finder_sel: 0,
            finder_gen: 0,
            finder_stop: Arc::default(),
            finder_coming: finder::Coming::default(),
            finder_held: None,
            finder_query: String::new(),
            finder_filled: HashSet::new(),
            search_anywhere: false,
            finder_more: false,
            finder_count: None,
            finder_scope: None,
            search_scope: Scope::All,
            search,
            query: String::new(),
            _search_events: search_events,
            focus: cx.focus_handle(),
            status: if demo {
                Status::Demo
            } else {
                Status::SignedOut
            },
            // NIMBRA_MAILBOX=sent (or starred, snoozed, scheduled, drafts, done, all, important, spam, trash,
            // or an inbox category: primary, updates, promotions, social, priority, other) opens that mailbox first.
            mailbox: match std::env::var("NIMBRA_MAILBOX").as_deref() {
                Ok("starred") => View::Starred,
                Ok("snoozed") => View::Snoozed,
                Ok("reminders") => View::Reminders,
                Ok("drafts") => View::Drafts,
                Ok("sent") => View::Sent,
                Ok("done") => View::Done,
                Ok("all") => View::AllMail,
                Ok("important") => View::Important,
                Ok("spam") => View::Spam,
                Ok("trash") => View::Trash,
                Ok("scheduled") => View::Scheduled,
                Ok("primary") => View::Primary,
                Ok("updates") => View::Updates,
                Ok("promotions") => View::Promotions,
                Ok("social") => View::Social,
                Ok("priority") => View::Priority,
                Ok("other") => View::Other,
                _ => View::Inbox,
            },
            cache: HashMap::new(),
            prefetching: false,
            open_when_listed: None,
            search_opened: None,
            account_id: String::new(),
            account_gen: 0,
            offline: false,
            outbox: Outbox::default(),
            retrying: false,
            retry_gen: 0,
            catching_up: HashSet::new(),
            stuck: HashMap::new(),
            catch_up_said: HashMap::new(),
            copies_tried: HashMap::new(),
            filing_copies: HashSet::new(),
            sent_chosen: HashSet::new(),
            queue: Vec::new(),
            no_network: false,
            sends: Vec::new(),
            assistant_held: None,
            assistant_checking: false,
            assistant_asked: std::time::Instant::now(),
            assistant_window: None,
            assistant_serial: 0,
            assistants_connected: Vec::new(),
            suggest_allowed: HashSet::new(),
            stranded: Vec::new(),
            homeless: HashMap::new(),
            steps: Steps::default(),
            jobs: queue::Jobs::default(),
            queue_gen: 0,
            turns: crate::turns::Lines::default(),
            gathering: None,
            reflecting: None,
            labelling: None,
            must_show: None,
            saves: Underway::default(),
            writes: Underway::default(),
            changing: Underway::default(),
            kept_unread: None,
            read_on_load: None,
            answer_on_load: None,
            answer_with: None,
            attachment_busy: HashMap::new(),
            attachment_saved: HashMap::new(),
            unsubscribing: HashMap::new(),
            attachment_files: HashMap::new(),
            drag_downloads: HashMap::new(),
            dragging_files: None,
            invites: HashMap::new(),
            save_to: crate::saving::load(),
            file_pictures: Default::default(),
            settings_file: Default::default(),
            notice_window: None,
            suggest_window: None,
            contacts_scans: HashSet::new(),
            update_ready: crate::update::staged(),
            update_available: None,
            restart_for_update: false,
            just_updated: None,
            busy_tries: 0,
            busy_since: None,
            busy_slow: false,
            cooldowns: HashMap::new(),
            counting_down: false,
            first_sync: None,
            unlisted_tries: 0,
            unlisted_waiting: false,
            update_checking: false,
            update_progress: None,
            update_window: None,
            update_window_for: None,
            update_status: None,
            notice_shown: None,
            notice_action: None,
            notice_gen: 0,
            failures: Vec::new(),
            standing: Vec::new(),
            standing_shown: Vec::new(),
            notice_clock: Default::default(),
            window_notice_clock: Default::default(),
            undo_clock: Default::default(),
            undo_said: None,
            window_notice: None,
            window_notice_shown: None,
            window_notice_popup: None,
            window_notice_gen: 0,
            focus_restore: None,
            sidebar_toggled: None,
            peek: crate::autohide::Peek::new(),
            docked_from: None,
            watching_edge: false,
            frame_interval: std::cell::Cell::new(1. / 60.),
            sidebar_foot: Default::default(),
            last_frame: None,
            folding: HashMap::new(),
            date_folds: Default::default(),
            labels_seen: Default::default(),
            row_tints: Default::default(),
            label_folding: HashMap::new(),
            filter_gen: 0,
            filter_switched: None,
            icon_moves: Default::default(),
            fold_gen: 0,
            checking_line: Default::default(),
            line_timer: None,
            zero_line: crate::ui::LoadingLine::patient(Duration::from_millis(700)),
            reader_line: Default::default(),
            finder_line: Default::default(),
            badge: None,
            print_pending: None,
            print_job: 0,
            print_waiting: None,
            print_events,
            login_item: false,
            picked: Default::default(),
            selecting_all: None,
            history_groups: Vec::new(),
            snoozed: Vec::new(),
            snoozed_elsewhere: Vec::new(),
            snoozed_away: HashMap::new(),
            outbox_pending: None,
            away_queued: 0,
            opening: None,
            waking: HashSet::new(),
            wake_failures: HashMap::new(),
            undo_in_place: None,
            undo_away: Vec::new(),
            undo_quick: None,
            quick_behind: Vec::new(),
            quick_going: Vec::new(),
            quick_saving: HashSet::new(),
            moving_across: HashSet::new(),
            unfiled: HashMap::new(),
            undo_message: None,
            undo_discard: None,
            discarded: HashMap::new(),
            undo_nested: None,
            dragged_label: None,
            dragged_from: None,
            nest_holding: Default::default(),
            next_pages: HashMap::new(),
            more_failed: HashSet::new(),
            body_failed: HashSet::new(),
            body_why: HashMap::new(),
            held: None,
            loading_more: false,
            loading_from: Vec::new(),
            moved: HashMap::new(),
            moved_part: HashMap::new(),
            unlabelling: HashMap::new(),
            left_label: HashMap::new(),
            left_folder: HashMap::new(),
            leaving: HashSet::new(),
            confirm: None,
            raw_source: None,
            raw_source_seq: 0,
            ai_cards: Vec::new(),
            subscriptions: subscriptions::Subscriptions::new(),
            ask: ask_panel::Ask::default(),
            ai_choices: Vec::new(),
            ai_menu_window: None,
            ai_menu_from_button: false,
            ai_typed: String::new(),
            label_sheet: LabelSheet::New { apply: true },
            new_label: None,
            news: None,
            news_prefs: crate::news::NewsPrefs::default(),
            label_parent: None,
            label_color: None,
            label_picking: false,
            label_folder: false,
            label_stops: Default::default(),
            label_account: None,
            _new_label_subscription: None,
            note_edits: Vec::new(),
            move_targets: Vec::new(),
            move_accounts: (0, Vec::new()),
            menu_quick: Vec::new(),
            editor: None,
            editor_failed: false,
            certificates: Default::default(),
            openpgp: Default::default(),
            editor_ready: false,
            editor_painted: false,
            editor_shown: None,
            editor_theme: None,
            editor_focus: cx.focus_handle(),
            ask_focus: cx.focus_handle(),
            editor_keys: false,
            settings,
            settings_window: None,
            message_windows: Vec::new(),
            front: None,
            pending_notes: Vec::new(),
            others: HashMap::new(),
            server_waits: Default::default(),
            left_views: HashMap::new(),
            switch_began: None,
            account_unread: HashMap::new(),
            #[cfg(target_os = "macos")]
            launched: std::time::Instant::now(),
            #[cfg(target_os = "macos")]
            widgets: Default::default(),
            unread_elsewhere: HashMap::new(),
            tallies_kept: HashMap::new(),
            every_labels: Vec::new(),
            account_labels: HashMap::new(),
            mailboxes_settling: HashMap::new(),
            labels_whole: HashSet::new(),
            labels_listed: false,
            restore_place: crate::place::load(),
            place_saved: None,
            space_places: HashMap::new(),
            space_lists: HashMap::new(),
            sample_spaces,
            sample_spaces_left: HashMap::new(),
            sample_arrivals: None,
            space_rows_stale: false,
            settings_space: None,
            space_sheet: None,
            rule_sheet: None,
            smart_sheet: None,
            smart_open: None,
            later: Default::default(),
            smart_counts: HashMap::new(),
            smart_judged: Default::default(),
            smart_counting: Default::default(),
            space_menu: None,
            home_menu: None,
            space_pager: Default::default(),
            space_scrolls: HashMap::new(),
            space_band_scroll: Default::default(),
            space_pages: HashMap::new(),
            sidebar_preview: false,
            space_cursor: 0,
            swipe_perf: Default::default(),
            account_counts: HashMap::new(),
            compose_host: None,
            desk_at: None,
            desk_focus: None,
            desks: Vec::new(),
            desk_watch: Vec::new(),
            desk_depth: 0,
            compose_detached: false,
            compose_home: None,
            compose_ask: false,
            compose_ask_at: None,
            ask_return: None,
            modal_shown: false,
            modal_return: None,
            editor_window: None,
            editor_origin: Default::default(),
            editor_size: Default::default(),
            signature_choices: Vec::new(),
            template_choices: Vec::new(),
            from_choices: Vec::new(),
            copied: None,
            copy_hover: HashMap::new(),
            chip_sizes: Default::default(),
            parked: Vec::new(),
            parked_due: Default::default(),
            late_saves: Default::default(),
            parked_timer: 0,
            composer_serial: 0,
            scheduled: Vec::new(),
            sending_scheduled: HashSet::new(),
            refused_scheduled: HashMap::new(),
            scheduled_away: HashMap::new(),
            scheduled_drafts: HashMap::new(),
            scheduled_fetching: HashSet::new(),
            waiting_shown: Vec::new(),
            undo_unscheduled: None,
            screeners: HashMap::new(),
            screeners_asked: 0,
            screened_changes: HashMap::new(),
            undo_answered: None,
            undo_category: None,
            row_category: None,
            rescheduling: None,
            schedule_watch: false,
            details: None,
            folds: Default::default(),
            drafts_ready: HashMap::new(),
            drafts_fetching: Default::default(),
            drafts_outdated: Default::default(),
            draft_wanted: None,
            closed_drafts: Vec::new(),
            local_drafts: Vec::new(),
            local_asked: Vec::new(),
            local_retrying: false,
            replaced: None,
            hidden_drafts: HashMap::new(),
            sent_drafts: HashSet::new(),
            discarding: HashSet::new(),
            saved_drafts: HashMap::new(),
            known_drafts: HashMap::new(),
            pruned: HashMap::new(),
            fold_heights: Default::default(),
            text_cuts: Default::default(),
            fold_line: std::rc::Rc::new(std::cell::Cell::new(Self::folded_line_height(
                crate::list_look::load().density,
            ))),
            fold_lead: Default::default(),
            opened_elsewhere: HashMap::new(),
            revealed: Default::default(),
            all_files: Default::default(),
            picked_attachments: Default::default(),
            opened: None,
            display: None,
            pending: Default::default(),
            store: None,
            notify_feeds: HashMap::new(),
            synced_to: HashMap::new(),
            counts: HashMap::new(),
            labels: Vec::new(),
            checks: Checks::default(),
            menu_at: (0., 0.),
            row_actions: Vec::new(),
            more_actions: Vec::new(),
            message_actions: Vec::new(),
            message_answers: Vec::new(),
            ai_message: None,
            more_from: None,
            more_original: None,
            sub_at: None,
            sub_window: None,
            sub_keys: false,
            sub_box: (0., 0., 0., 0.),
            row_picker: false,
            row_box: (0., 0., 0.),
            targets_for: None,
            ticked: None,
            tick_after: None,
            move_out_of: None,
            revealing: Vec::new(),
            address_room: Default::default(),
            menu_for: None,
            menu_message: None,
            menu_account: String::new(),
            palette_for: None,
            label_for: None,
            label_moves: false,
            label_tag: false,
            menu_labels: Vec::new(),
            menu_every_label: None,
            labels_asked: None,
            others_labels_asked: HashMap::new(),
            send_as_asked: HashMap::new(),
            account_sheet: None,
            pending_filter: None,
            conversion_pending: false,
            reader_selection: None,
            reader_drag: Default::default(),
            reader_layouts: Default::default(),
            link_peek: None,
            menu_window: None,
            menu_inline: None,
            sub_inline: None,
            menu_focus_back: None,
            text_size_window: None,
            text_size_for: None,
            text_size_dismissed: None,
            text_size_anchors: Default::default(),
            snooze_window: None,
            snooze_reopen: None,
            snooze_anchor: Default::default(),
            snooze_alert: false,
            snooze_time: (9, 0),
            snooze_day: None,
            snooze_keys: None,
            shortcuts_on_start: screen == "shortcuts",
            more_on_start: screen == "more",
            grouped_on_start: open_group::OnStart::of(&screen),
            quick_on_start: screen.starts_with("quick-actions"),
            person_on_start: screen == "person",
            queue_on_start: screen.starts_with("queue") && screen != "queue-toast",
            queue_toast_on_start: screen == "queue-toast",
            send_later_on_start: match screen.as_str() {
                "send-later" => Some(false),
                "send-later-date" => Some(true),
                _ => None,
            },
            snooze_on_start: match screen.as_str() {
                "snooze" => Some(false),
                "snooze-time" => Some(true),
                _ => None,
            },
            undo_window: None,
            undo_sending: None,
            undo_discarded: None,
            on_its_way: Vec::new(),
            sent_copies: Vec::new(),
            stood_in: Vec::new(),
            undo_gen: 0,
            undo_free: false,
            frame: None,
            window_frames: HashMap::new(),
            menu: None,
            menu_dismissed: None,
            person_card: None,
            person_serial: 0,
            person_sorts: Vec::new(),
            person_sorting: false,
            person_file: None,
            person_counts: Default::default(),
            // NIMBRA_SCREEN=summary: the sample's summary open (screenshots).
            brief_shown: screen == "summary",
            copy_from: None,
            image_menu: None,
            #[cfg(target_os = "linux")]
            email_menu: None,
            from_anchor: Default::default(),
            menu_anchors: Default::default(),
            scam: Default::default(),
            sender_mail: Default::default(),
            original: false,
            original_for_found: None,
            original_images: true,
            reader_images_in: None,
            mail_views,
            html_shown: None,
            history_shown: HashSet::new(),
            light_shown: HashSet::new(),
            whole_shown: HashSet::new(),
            print_view: None,
            compose: None,
            pending_focus: None,
            unread_only: false,
            unread_held: None,
            read_here: HashMap::new(),
            unread_in: None,
            unread_idled: None,
            unread_return: None,
            removed_by: HashMap::new(),
            drafted: HashMap::new(),
            removed_duplicates: HashMap::new(),
            duplicate_unread_overlap: 0,
            notified_ids: crate::dedup::Deduplicator::new(),
            config,
            microsoft,
            connection: None,
            // The shown account's address once one is added; none yet.
            account: if demo {
                "Luan Gjokaj".into()
            } else {
                "".into()
            },
            me_initials: if demo { "LG".into() } else { "ME".into() },
            photos: HashMap::new(),
            pictures: pictures::Pictures::new(picture_lookup, Some(wake_pictures)),
            photo_answers: HashMap::new(),
            photos_asked: HashSet::new(),
            apple: if demo {
                apple_contacts::sample()
            } else {
                apple_contacts::AppleContacts::new(
                    crate::system_contacts::status(),
                    apple_contacts::load_on(),
                )
            },
            apple_watch: None,
            _activation: None,
            _placement: None,
            panes: None,
            chosen_photos: HashSet::new(),
            picture_error: None,
            asking_site_icon: HashMap::new(),
            account_hint: None,
            notice: None,
            done: vec![zero; mails.len()],
            history: if zero {
                (0..mails.len()).collect()
            } else {
                Vec::new()
            },
            // NIMBRA_OPEN=<row> opens that thread first (screenshots).
            selected: std::env::var("NIMBRA_OPEN")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|i| *i < mails.len())
                .unwrap_or(0),
            mails,
            palette: false,
            palette_sel: 0,
            palette_mode: palette::PaletteMode::Commands,
            palette_into: None,
            palette_copy: false,
            palette_input,
            _palette_events: palette_events,
            palette_rows: Vec::new(),
            palette_scroll: gpui::ScrollHandle::new(),
            palette_after: None,
            palette_record: None,
            palette_answered: None,
            recent_moves: Vec::new(),
            dark: std::env::var("NIMBRA_THEME").as_deref() != Ok("light"),
            list_open: std::env::var("NIMBRA_LIST").as_deref() != Ok("closed"),
            list_by_back: false,
            list_width,
            look: {
                let mut look = crate::list_look::load();
                // NIMBRA_SCREEN=grouped and its like show the sample grouped.
                look.group_by_sender |= screen.contains("grouped");
                crate::flags::follow(look.mark, cx);
                look
            },
            group_cursor: None,
            open_group: None,
            list_swapped: false,
            group_mail: HashMap::new(),
            group_mail_for: None,
            groups_due: false,
            groups_behind: false,
            groups_filled: None,
            reading_groups: false,
            found_mail: Vec::new(),
            whole_groups: Default::default(),
            groups_opened: 0,
            kept_groups: Default::default(),
            frame_rows: Default::default(),
            pages_here: false,
            composer_place: crate::composer_place::load(),
            swipes: crate::swipe::load(),
            sidebar_prefs: crate::sidebar_prefs::load(),
            swiping: Default::default(),
            list_grab: None,
            sidebar_grab: None,
            list_toggled: None,
            list_gen: 0,
            list_scroll: gpui::ScrollHandle::new(),
            sidebar_scroll: gpui::ScrollHandle::new(),
            sidebar_tops: Default::default(),
            sidebar_glide: None,
            sidebar_edge: None,
            checked: HashMap::new(),
            counted: None,
            feed_changes: 0,
            tally: crate::tally::Tally::default(),
            sync_owed: false,
            keep_up_due: false,
            paged: HashSet::new(),
            relisted: HashSet::new(),
            finder_scroll: gpui::ScrollHandle::new(),
            finder_scope_scroll: gpui::ScrollHandle::new(),
            pill_drag: None,
            pill_dragged: false,
            label_account_scroll: gpui::ScrollHandle::new(),
            pull: 0.,
            pull_armed: false,
            pull_coast: None,
            pull_anim: None,
            pull_gen: 0,
            pull_hold: false,
            pull_done: false,
            sidebar_open,
            pane: Pane::List,
            sidebar_cursor: 0,
            sidebar_for_keys: false,
            narrow: Narrow::default(),
            sidebar_narrowed: false,
            pick_end: None,
            list_cursor: false,
            // Screenshots (NIMBRA_SCREEN) and NIMBRA_OPEN start on an open thread.
            reader_idle: screen.is_empty() && std::env::var_os("NIMBRA_OPEN").is_none(),
            reveal_row: Default::default(),
            reveal_cursor: Default::default(),
            space_revealed: Default::default(),
            shortcuts_window: None,
            reader_scroll: gpui::ScrollHandle::new(),
            reader_stops: Default::default(),
            stops_now: Default::default(),
            find: None,
            finding: Default::default(),
            _stop_lost: None,
            reader_scrolled: Default::default(),
            reader_scrolled_for: None,
            found_scroll: Default::default(),
            reader_to_latest: Default::default(),
            reload_gen: 0,
            images: HashMap::new(),
            image_requests: HashSet::new(),
            image_failed: HashSet::new(),
            back: Vec::new(),
            forward: Vec::new(),
        };
        // The sample's scheduled messages, so Scheduled shows.
        if this.is_demo() {
            this.seed_sample_scheduled();
            // Opened in Scheduled (NIMBRA_MAILBOX): on its first message.
            if this.in_scheduled() {
                this.select_first();
            }
        }
        // NIMBRA_SCREEN=scheduled-toast: the notice Send later shows, with its View.
        if screen == "scheduled-toast" {
            this.notice = Some(
                outgoing::scheduled_notice(&long_date(
                    this.scheduled.first().map_or(0, |s| s.at_ms),
                ))
                .into(),
            );
            this.notice_action = this
                .notice
                .clone()
                .map(|text| (text, NoticeAction::ViewScheduled));
        }
        // NIMBRA_SCREEN=compose opens a new message on the sample data (screenshots), as
        // Compose does.
        if matches!(
            screen.as_str(),
            "compose" | "send-later" | "send-later-date"
        ) {
            // The assistants' demo (`mcp::demo`) opens the draft of its conversation there.
            #[cfg(all(target_os = "macos", debug_assertions))]
            let draft = std::env::var_os("NIMBRA_DEMO_DRAFT");
            #[cfg(not(all(target_os = "macos", debug_assertions)))]
            let draft: Option<std::ffi::OsString> = None;
            match draft {
                #[cfg(all(target_os = "macos", debug_assertions))]
                Some(path) => {
                    this.edit_draft(send_window::made_up(&path).1, None, cx);
                }
                _ => this.open_compose(ComposeKind::New, cx),
            }
        }
        this.show_sample_subscriptions(&screen, cx);
        // NIMBRA_SCREEN=reply: a reply docked under the open conversation (screenshots).
        // reply-ai: with writing help writing it.
        if screen == "reply" || screen == "reply-ai" {
            let written = screen == "reply-ai";
            // Once the conversation is open, as a click on Reply would find it.
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(800))
                    .await;
                this.update(cx, |this, cx| {
                    this.open_compose(ComposeKind::Reply, cx);
                    if written {
                        let intent = String::new();
                        this.start_review(crate::ai::actions::Action::Reply { intent }, cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        // NIMBRA_SCREEN=reply-fix: a reply with mistakes in it, being proofread.
        // reply-ask: the same reply, its formatting being improved.
        // reply-words: the same reply, with the field that asks what to change.
        if ["reply-fix", "reply-ask", "reply-words"].contains(&screen.as_str()) {
            let words = screen == "reply-words";
            let action = if screen == "reply-fix" {
                crate::ai::actions::Action::FixGrammar
            } else {
                let instruction = "improve the formatting".into();
                crate::ai::actions::Action::Ask { instruction }
            };
            cx.spawn(async move |this, cx| {
                let clock = cx.background_executor().clone();
                let wait = |ms| clock.timer(std::time::Duration::from_millis(ms));
                wait(800).await;
                this.update(cx, |this, cx| {
                    this.open_compose(ComposeKind::Reply, cx);
                    if let Some(composer) = this.compose.as_mut() {
                        composer.load = Some(
                            "<div>Hi Mira,</div><div><br></div><div>The launch on \
                             <b>Desember 9</b> work for me, and I has checked the \
                             <a href=\"https://example.com/deck\">pricing teirs</a>.</div>\
                             <div>I send you a date for the embargo <i>before friday</i>.</div>"
                                .into(),
                        );
                    }
                    cx.notify();
                })
                .ok();
                // Once the editor shows it.
                wait(1500).await;
                this.update(cx, |this, cx| {
                    if words {
                        this.ask_in_message(ai_compose::AskFor::Ask, cx);
                    } else {
                        this.start_review(action, cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        // NIMBRA_SCREEN=offline: as if the network were gone (screenshots).
        // NIMBRA_SCREEN=up-to-date: Check for Updates, a moment after the window is up (the
        // sample checks, then finds nothing newer).
        if screen == "up-to-date" {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(800))
                    .await;
                // It shows while Nimbra is in front, so it comes to the front.
                this.update(cx, |this, cx| {
                    cx.activate(true);
                    this.check_for_updates(cx);
                })
                .ok();
            })
            .detach();
        }
        if screen == "offline" {
            this.offline = true;
            this.unreached
                .insert(this.account_id.clone(), Unreached::Offline);
        }
        // NIMBRA_SCREEN=queue: the action queue as the design has it, Actions open;
        // queue-offline, offline with what waits; queue-slow, the same on a slow server; queue-detail, on the move's threads
        // (screenshots).
        if screen.starts_with("queue") {
            let slow = screen == "queue-slow";
            let offline = slow || screen == "queue-offline";
            this.jobs = queue::Jobs::sample(offline);
            if screen == "queue-detail" {
                this.jobs.open = this.jobs.first();
            }
            // The finished one is the last Undo group, so it offers Undo.
            this.history_groups.push(0);
            if offline {
                this.offline = true;
                this.outbox.changes = queue::Jobs::sample_waiting();
                let why = match slow {
                    true => Unreached::Slow("Gmail".into()),
                    false => Unreached::Offline,
                };
                this.unreached.insert(this.account_id.clone(), why);
            } else {
                // Moving on as a server's answers would, a few threads at a time.
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_secs(3))
                        .await;
                    loop {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(120))
                            .await;
                        let going = this.update(cx, |this, cx| {
                            let going = this.jobs.sample_tick(6);
                            this.queue_changed();
                            cx.notify();
                            going
                        });
                        if !matches!(going, Ok(true)) {
                            break;
                        }
                    }
                })
                .detach();
            }
        }
        // NIMBRA_SCREEN=window: the open thread in a window of its own (screenshots).
        if screen == "window" {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(800))
                    .await;
                this.update(cx, |this, cx| this.open_message_window(this.selected, cx))
                    .ok();
            })
            .detach();
        }
        // NIMBRA_SCREEN=welcome: what a new user sees first (signed out, no account), with
        // nothing read from the keychain (screenshots).
        if screen == "welcome" {
            this.status = Status::SignedOut;
            this.mails.clear();
            this.settings.accounts.clear();
        }
        // NIMBRA_SCREEN=connect, signing-in or failed: the status screen past the welcome,
        // its account kept (Connect your inbox, Waiting for Google, Couldn't connect).
        match screen.as_str() {
            "connect" => this.status = Status::SignedOut,
            "signing-in" => this.status = Status::SigningIn,
            "failed" => {
                this.status = Status::Failed("The mail server didn't answer in time.".into())
            }
            _ => {}
        }
        if matches!(screen.as_str(), "connect" | "signing-in" | "failed") {
            this.mails.clear();
            // A Gmail account of the sample's, so it is not the first run's welcome.
            if this.settings.accounts.is_empty()
                && let Ok(account) = serde_json::from_value(serde_json::json!({
                    "id": this.account_id.clone(),
                    "email": "you@gmail.com",
                }))
            {
                this.settings.accounts.push(account);
            }
        }
        // NIMBRA_SCREEN=palette: the command palette open (screenshots).
        // NIMBRA_SCREEN=palette-move: Move to.
        match screen.as_str() {
            "palette" => this.open_palette(palette::PaletteMode::Commands, cx),
            "palette-move" => this.open_palette(palette::PaletteMode::Move, cx),
            _ => {}
        }
        // NIMBRA_SCREEN=compose-suggest: a new message with "j" typed in To, so the address
        // suggestions show (screenshots).
        if screen == "compose-suggest" {
            this.open_compose(ComposeKind::New, cx);
            // Once the sample mail, where addresses are suggested from, is in.
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                this.update(cx, |this, cx| {
                    if let Some(to) = this.compose.as_ref().map(|c| c.to.clone()) {
                        to.update(cx, |input, cx| input.set("j".into(), usize::MAX, cx));
                        this.pending_focus = Some(to.read(cx).focus_handle(cx));
                        this.field_changed(Field::To, cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        // Mail opens in its original formatting by default; NIMBRA_READER=1 starts in the
        // native reader instead. Messages without HTML always use the reader.
        this.original = this.settings.original_view && std::env::var_os("NIMBRA_READER").is_none();
        this.original_images = this.settings.load_images;
        // The print view's pages loading, and their answers (`print_event`).
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            let mut events = print_incoming;
            while let Some(event) = events.next().await {
                if this
                    .update(cx, |this, cx| this.print_event(event, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        // Faces drawn that are not known yet, once the frame is drawn (`pictures`).
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            let mut noted = pictures_noted;
            while noted.next().await.is_some() {
                if this.update(cx, |this, cx| this.ask_pictures(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        // Each email's height, as its page works it out (`mail_views.rs`).
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            let mut events = mail_events;
            while let Some(event) = events.next().await {
                let changed = this
                    .update(cx, |this, cx| {
                        if matches!(event, crate::mail_views::Event::Pressed(_)) {
                            this.clear_reader_selection(cx);
                        }
                        this.mail_views.handle(event)
                    })
                    .unwrap_or(false);
                if changed {
                    this.update(cx, |_, cx| cx.notify()).ok();
                }
            }
        })
        .detach();
        // A right-click in an email the app draws opens Nimbra's own menu, in the email's
        // window (the main one or a message window).
        #[cfg(target_os = "linux")]
        {
            let nimbra = cx.weak_entity();
            crate::webview::menu::set_menu_handler(move |menu, cx| {
                let nimbra = nimbra.clone();
                let _ = cx.update_window(menu.window, move |_, window, cx| {
                    nimbra.update(cx, |n, cx| n.open_email_menu(menu, window, cx))
                });
            });
            // An open menu's keys never reach the message being written.
            let nimbra = cx.weak_entity();
            crate::webview::menu::set_menu_keys(move |window, cx| {
                nimbra
                    .upgrade()
                    .is_some_and(|n| n.read(cx).menu_has_keys(window, cx))
            });
        }
        // NIMBRA_SCREEN=draft opens a sample draft in the composer (screenshots).
        if screen == "draft" {
            this.edit_draft(
                mail::Draft {
                    id: "sample".into(),
                    thread_id: String::new(),
                    from: None,
                    to: "mira@example.com".into(),
                    cc: String::new(),
                    bcc: String::new(),
                    attachments: Vec::new(),
                    subject: "Fwd: Billing problem".into(),
                    body: "Hi Mira,\n\nCan you take a look at this one?\n\nLuan Gjokaj\nUX Engineer & Designer".into(),
                    quoted: Some("---------- Forwarded message ---------\nFrom: Stripe\nSubject: Billing problem\n\nYour last payment could not be processed.".into()),
                    html: None,
                    reply: None,
                    protection: Default::default(),
                },
                None,
                cx,
            );
            if let Some(composer) = &mut this.compose {
                composer.show_quoted = true;
            }
        }
        // NIMBRA_SCREEN=bulk picks three threads (screenshots).
        if matches!(screen.as_str(), "bulk" | "quick-actions-bulk") {
            this.picked = this.visible().into_iter().take(3).collect();
        }
        // NIMBRA_SCREEN=update: a new version is ready, with its card (screenshots).
        if screen == "update" {
            this.update_ready = Some("0.1.4".into());
            this.show_update_ready("0.1.4", cx);
        }
        // NIMBRA_SCREEN=updated: the first run after an update, with the sidebar's link to
        // the release notes (screenshots).
        if screen == "updated" {
            this.just_updated = Some(env!("CARGO_PKG_VERSION").into());
        }
        // NIMBRA_SCREEN=update-download: a new version downloads, is checked, and is ready,
        // with nothing fetched (screenshots).
        if screen == "update-download" {
            this.pretend_update_download(cx);
        }
        // NIMBRA_SCREEN=downloading: the sidebar's download of older mail, from listing
        // the conversations to their messages.
        if screen == "downloading" {
            this.pretend_fill(cx);
        }
        // NIMBRA_SCREEN=about opens the About panel (screenshots).
        if screen == "about" {
            cx.defer(|_| crate::about::show());
        }
        // NIMBRA_SCREEN=settings (or settings-<section>, see `settings_window::SCREENS`)
        // opens the Settings window on that section (screenshots). settings-account opens
        // it on Add account, settings-remove asks to remove an account.
        // The Space shown's item in the switcher in view, as it first draws.
        if this.spaces_shown() {
            this.space_band_scroll.reveal(this.space_index());
        }
        // NIMBRA_SCREEN=home-menu: Home's menu in the switcher with no Spaces, as a
        // right-click on Home leaves it.
        if screen == "home-menu" && this.home_band_shown() {
            this.open_home_menu((24., 820.), cx);
        }
        // The sample's Spaces: each account's own rows, and its mail arriving.
        if sample_spaces {
            this.start_sample_spaces(cx);
            // NIMBRA_SCREEN=palette-move: Move to again, for the mail now shown, with the
            // inbox of the Space's other account. palette-copy: with Copy to clicked.
            if matches!(screen.as_str(), "palette-move" | "palette-copy") {
                this.close_palette(cx);
                this.open_palette(palette::PaletteMode::Move, cx);
                this.set_palette_copy(screen == "palette-copy", cx);
            }
            // NIMBRA_SCREEN=settings-space: the page of the Space shown.
            if screen == "settings-space" {
                this.settings_space = Some(this.settings.active_space_id().to_string());
            }
            // NIMBRA_SCREEN=space-menu: the second Space's menu, its Icon submenu open, as a
            // right-click on its switcher item leaves it.
            if screen == "space-menu"
                && let Some(id) = this.settings.spaces.get(1).map(|s| s.id.clone())
            {
                this.open_space_menu(id, (58., 818.), cx);
                this.space_menu_icons(true, cx);
            }
            // NIMBRA_SCREEN=space-menu-color: the Space shown's menu, on Color, its swatches
            // scrolled partway (both ends fade).
            if screen == "space-menu-color" {
                let id = this.settings.active_space_id().to_string();
                this.open_space_menu(id, (58., 818.), cx);
                if let Some(menu) = this.space_menu.as_mut() {
                    menu.swatches
                        .scroll
                        .set_offset(gpui::point(px(-15.), px(0.)));
                }
            }
            // NIMBRA_SCREEN=space-new: New Space open.
            if screen == "space-new" {
                this.open_space_sheet(None, cx);
            }
            // NIMBRA_SCREEN=space-swipe: the sidebar held 40% of the way from the Space shown
            // to the next, as fingers resting mid-swipe leave it.
            if screen == "space-swipe" {
                let home = this.space_index();
                this.warm_space_pages();
                this.space_pager.hold(home as f32 + 0.4, home);
            }
            // NIMBRA_SCREEN=space-slide: a click's switch to the Space after the one shown
            // (before it, from the last), held 40% of the way as its rows slide.
            if screen == "space-slide" {
                let from = this.space_index();
                let to = if from + 1 < this.settings.spaces.len() {
                    from + 1
                } else {
                    from.saturating_sub(1)
                };
                if let Some(id) = this.settings.spaces.get(to).map(|s| s.id.clone())
                    && to != from
                {
                    this.switch_space(&id, cx);
                    this.warm_space_pages();
                    this.space_pager
                        .hold_slide(from, to, 0.4, std::time::Instant::now());
                }
            }
            // NIMBRA_SCREEN=space-keys: the sidebar's keyboard cursor in the switcher, on the
            // Space after the one shown.
            if screen == "space-keys" {
                this.focus_sidebar(cx);
                let rows = this.sidebar_now().rows();
                if let Some(at) = rows.iter().position(|r| *r == SidebarRow::Spaces) {
                    this.sidebar_cursor = at;
                    this.space_cursor = this.space_index() + 1;
                }
            }
            // NIMBRA_SCREEN=space-swipe-play (debug builds): swipes and switches played after
            // launch, for their timings in the log (`space_swipe::SwipePerf`).
            if cfg!(debug_assertions) && screen == "space-swipe-play" {
                this.play_space_swipes(cx);
            }
        }
        if let Some(tab) = settings_window::screen_tab(&screen) {
            let form = screen == "settings-account";
            // settings-accounts-picture: the first account shows as having a picture of the
            // user's own, in memory only, for its ×.
            let chosen = screen == "settings-accounts-picture";
            // settings-grouped: Appearance scrolled to "Group mail by sender".
            let row = (screen == "settings-grouped").then_some("group-by-sender");
            // After the main window is up.
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| {
                    if form {
                        this.open_account_form_in_settings(cx);
                    }
                    if chosen && let Some(first) = this.settings.accounts.first() {
                        this.chosen_photos.insert(first.id.clone());
                    }
                    this.open_settings_with(Some(tab), None, false, row, cx);
                })
                .ok();
            })
            .detach();
        }
        // NIMBRA_SCREEN=account (and account-servers, with the server fields) opens the
        // Add account sheet (screenshots).
        if screen == "account" || screen == "account-servers" {
            let servers = screen == "account-servers";
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| {
                    this.open_account_sheet(None, cx);
                    if servers {
                        this.show_account_servers(cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        // NIMBRA_SCREEN=compose-account: a new message being written, then the Add account
        // sheet over it, once the message editor is up (screenshots).
        if screen == "compose-account" {
            this.open_compose(ComposeKind::New, cx);
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(2))
                    .await;
                this.update(cx, |this, cx| this.open_account_sheet(None, cx))
                    .ok();
            })
            .detach();
        }
        // NIMBRA_SCREEN=delete-label: deleting a label two accounts have, one picked.
        if screen == "delete-label" {
            this.confirm = Some(Ask::DeleteEveryLabel(
                "Design".into(),
                vec![
                    (
                        "mira@northwind.studio".into(),
                        mail::Label::new("Label_1", "Design"),
                        true,
                    ),
                    (
                        "mira.kovac@gmail.com".into(),
                        mail::Label::new("Label_2", "Design"),
                        false,
                    ),
                ],
            ));
        }
        if screen == "ask" {
            this.show_sample_ask(cx);
        }
        // NIMBRA_SCREEN=news: the newsletter question, as it asks by itself.
        if screen == "news" {
            this.open_news(true, cx);
        }
        // NIMBRA_SCREEN=edit-label: the label sheet editing a label, Blue picked (the sample
        // mail has no account, so the sheet opens without one).
        if screen == "edit-label" {
            let t = this.theme();
            let input = cx.new(|cx| TextInput::new(cx, &t!("app-label-name"), t.faint, t.violet));
            input.update(cx, |input, cx| input.set("Travel".into(), usize::MAX, cx));
            this.label_sheet = LabelSheet::Edit("Label_4".into());
            this.label_color = Some("#4a86e8".into());
            this.new_label = Some(input);
        }
        // NIMBRA_SCREEN=smart, smart-open, smart-new, smart-edit: smart mailboxes in the
        // sidebar, one of them open, and the sheet one is made or changed in.
        if screen.starts_with("smart") {
            crate::smart_mailboxes::show_sample(crate::smart_mailboxes::samples());
            this.refresh_smart_counts(cx);
            match screen.as_str() {
                "smart-open" => this.open_smart("launch", cx),
                "smart-new" => this.open_smart_sheet(None, cx),
                "smart-edit" => this.open_smart_sheet(Some("launch".into()), cx),
                _ => {}
            }
        }
        // NIMBRA_SCREEN=loading holds the loading skeleton on screen (screenshots).
        if screen == "loading" {
            this.status = Status::Loading;
            this.checks.start(View::Inbox, "");
        }
        // Listed before a preview can be made, so that none made since is removed.
        let mut previews = previews_now();
        // Earlier versions kept assistants' copies (decrypted mail) here, for good.
        previews.extend(crate::folders::cache().map(|cache| cache.join("Assistant files")));
        cx.background_spawn(async move { remove_previews(previews) })
            .detach();
        this.watch_for_mail(cx);
        this.watch_other_accounts(cx);
        this.watch_upkeep(cx);
        this.watch_system(cx);
        // Every way out: ⌘Q, the Dock, logging out.
        cx.on_app_quit(|this, cx| {
            this.finish_before_quit(cx);
            this.write_settings_file(true, cx);
            // A new version waiting takes this one's place once it has quit.
            if this.update_ready.is_some() && crate::update::enabled() {
                crate::update::install_on_quit(this.restart_for_update);
            }
            async {}
        })
        .detach();
        this.read_settings_file(cx);
        this.watch_for_updates(cx);
        this.greet_new_version(cx);
        // A portable copy whose folders could not be kept to this user (a FAT or exFAT
        // drive): said once (`folders::take_unguarded_notice`).
        #[cfg(target_os = "windows")]
        if crate::folders::take_unguarded_notice() {
            this.notice = Some(t!("app-portable-unguarded"));
        }
        this.watch_news(cx);
        cx.background_spawn(async { crate::notes::load() }).detach();
        cx.background_spawn(async { crate::reply_later::load() })
            .detach();
        cx.background_spawn(async { crate::color_rules_kept::load() })
            .detach();
        cx.background_spawn(async { crate::smart_mailboxes::load() })
            .detach();
        // Already signed in on a previous run: go straight to the inbox. The keychain is
        // read off the main thread because macOS may show a permission prompt for it, and
        // the window should not freeze (or fail to appear) while that is open.
        let active = this.settings.active.clone();
        if mail::is_account_id(&active)
            && (active.is_empty() || this.settings.accounts.iter().any(|a| a.id == active))
            && !this.settings.is_off(&active)
        {
            this.account_id = active;
        }
        // No Google sign-in to use: show an account with its own servers instead.
        if this.config.is_none()
            && !this.is_demo()
            && !this.not_gmail(&this.account_id)
            && let Some(id) = this
                .settings
                .on_accounts()
                .find(|a| a.kind() != AccountKind::Gmail)
                .map(|a| a.id.clone())
        {
            this.account_id = id;
        }
        // The Space shown is the shown account's; each other one opens where it was left.
        this.follow_shown_account();
        spaces::sync_space_keys(this.spaces_shown(), cx);
        this.space_places = this
            .restore_place
            .as_ref()
            .map(|place| place.spaces.clone().into_iter().collect())
            .unwrap_or_default();
        if this.config.is_some() || (!this.is_demo() && this.own_servers()) {
            this.status = Status::Loading;
            this.inbox_saved_empty = crate::store::Store::saved_empty(
                &this.account_id,
                &record(View::Inbox, this.messages_in(View::Inbox)),
            );
            if this.opening_to_zero() && !crate::system::reduces_motion() {
                this.arrival = Some(Arrival::START);
            }
            // On every change, whichever action made it: the next launch goes by this.
            cx.observe_self(|this, cx| {
                let now = this.zero_inputs();
                if this.zero_seen.as_ref() != Some(&now) {
                    this.zero_seen = Some(now);
                    this.save_if_zero_changed(cx);
                }
                // Gmail rows shown that do not say whether they have files: asked apart.
                this.ask_attachment_flags(cx);
            })
            .detach();
            this.connect(false, cx);
        }
        // NIMBRA_SEARCH=<query> starts with that search already run.
        if let Ok(query) = std::env::var("NIMBRA_SEARCH") {
            this.search
                .update(cx, |input, cx| input.set(query, usize::MAX, cx));
            this.run_search(cx);
        }
        // NIMBRA_SCREEN=finder: the search panel open (holding NIMBRA_SEARCH, if given).
        if screen == "finder" {
            this.focus_search(cx);
        }
        // The sample's account has a certificate; a real one's is in the keychain.
        if sample {
            let account = this.account_id.clone();
            this.certificates
                .insert(account.clone(), crate::data::sample_certificate());
            this.openpgp = openpgp_keys::OpenPgp::sample(&account);
        } else {
            this.load_certificates(cx);
        }
        this
    }

    /// Whether the main window's panes may claim the screen reader's focus
    /// (`aria_active_descendant`) for their selected row: not while a menu, the finder,
    /// the palette, a Space's menu or a sheet is over them, which claims its own lit item.
    /// GPUI keeps a claim only under the focused node, and those menus are drawn under the
    /// window's focused root too: two claims there in one frame panic in debug builds.
    pub(super) fn panes_claim_a11y_focus(&self) -> bool {
        self.menu.is_none()
            && !self.menu_open()
            && !self.finder_open
            && !self.palette
            && self.space_menu.is_none()
            && self.home_menu.is_none()
            && !self.modal_open()
    }

    /// A sheet or dialog is open over the main window's content (Add account or Sign in
    /// again, a confirmation, New label). While it is, it alone takes the keyboard: the
    /// window's shortcuts and the composer's keys are off (its key context is `shortcuts::MODAL`), and
    /// the message editor, a native view that would draw over it and take the typing, steps
    /// aside (`sync_editor`). When it closes, the keyboard goes back where it was.
    pub(super) fn modal_open(&self) -> bool {
        self.account_sheet_over_main()
            || self.confirm.is_some()
            || self.new_label.is_some()
            || self.space_sheet_here()
            || self.rule_sheet_here()
            || self.smart_sheet_here()
            || self.news.is_some()
            || self.raw_source_over_main()
    }

    /// Follows a sheet or dialog opening and closing over the main window (`modal_open`),
    /// before the frame's focus is applied: on opening, remembers what had the keyboard
    /// and, for a dialog with no field of its own, takes it to the window (out of the
    /// editor or an email); on closing, gives it back, unless closing moved it on.
    fn follow_modal(&mut self, window: &Window, cx: &App) {
        let open = self.modal_open();
        if open == self.modal_shown {
            return;
        }
        self.modal_shown = open;
        if open {
            self.modal_return = window.focused(cx);
            if self.pending_focus.is_none() {
                self.pending_focus = Some(self.focus.clone());
            }
            return;
        }
        let Some(back) = self.modal_return.take() else {
            return;
        };
        if self
            .pending_focus
            .as_ref()
            .is_some_and(|f| *f != self.focus)
        {
            return;
        }
        if back == self.editor_focus {
            // The message's text: the editor takes the keyboard again as it shows.
            match self.compose.as_mut().filter(|c| c.rich) {
                Some(composer) => composer.focus_body = true,
                None => return,
            }
        }
        self.pending_focus = Some(back);
    }

    /// Moves the keyboard to `focus`. GPUI's focus is its own: an email (a web view) that was
    /// clicked keeps the system's keyboard, and typing would go there, even with the email
    /// hidden under the search panel. So the email gives it back, unless the message editor
    /// (a web view too) is what gets it.
    fn apply_focus(&self, focus: &FocusHandle, window: &mut Window, cx: &mut App) {
        window.focus(focus, cx);
        if *focus != self.editor_focus {
            self.mail_views.release_keyboard();
        }
    }

    fn is_demo(&self) -> bool {
        self.status == Status::Demo
    }

    fn inbox_name(&self) -> SharedString {
        self.title(self.mailbox)
    }

    fn title(&self, view: View) -> SharedString {
        if let Some(name) = self.look.names.called(view) {
            return name;
        }
        match view {
            View::ALL_INBOXES => t!("app-view-all-inboxes"),
            // Every account's: named as each account's is, a label by its shared name.
            View::Every(_) => match view.base() {
                View::Label(_) => self.label_title(view, Default::default()),
                base => self.title(base),
            },
            View::Inbox if self.is_demo() => t!("app-view-important"),
            View::Inbox => t!("app-view-inbox"),
            View::Primary => t!("app-view-primary"),
            View::Priority => t!("app-view-important"),
            View::Updates => t!("app-view-updates"),
            View::Promotions => t!("app-view-promotions"),
            View::Social => t!("app-view-social"),
            View::Other => t!("app-view-other"),
            View::Starred => t!("app-view-starred"),
            View::Snoozed => t!("app-view-snoozed"),
            View::Reminders => t!("app-view-reminders"),
            View::Scheduled => t!("app-view-scheduled"),
            View::Screener => t!("app-view-screener"),
            View::Files => t!("app-view-files"),
            View::Drafts => t!("app-view-drafts"),
            View::Sent => t!("app-view-sent"),
            View::Done => t!("app-view-done"),
            View::AllMail => t!("app-view-all-mail"),
            View::Important => t!("app-view-important"),
            View::Spam => t!("app-view-spam"),
            View::Trash => t!("app-view-trash"),
            View::Search => match self.smart_shown() {
                Some(mailbox) => mailbox.name.clone().into(),
                None if self.later_shown() => t!("reply-later-title"),
                None => t!("app-view-search"),
            },
            View::Label(_) => self.label_title(view, self.label_holders()),
        }
    }

    /// The store record (and sync point) of a mailbox. Labels are kept by their Gmail id,
    /// so creating or deleting a label never mixes up what another label holds.
    fn record_for(&self, view: View) -> String {
        let label_id = match view {
            View::Label(index) => self.labels.get(index).map(|label| label.id.as_str()),
            _ => None,
        };
        record_of(view, label_id, self.messages_in(view))
    }

    /// Whether `view` lists each message on its own (Settings › Appearance, conversations
    /// off), rather than conversations.
    pub(super) fn messages_in(&self, view: View) -> bool {
        !self.settings.conversations && can_list_messages(view)
    }

    /// What deleting the account shown's `label` does to its mail, and the button that
    /// deletes it.
    pub(super) fn delete_label_words(&self, label: &mail::Label) -> (SharedString, SharedString) {
        // One of Proton Mail Bridge's labels, or an IMAP tag: the mail it is on stays
        // in its folders.
        let tag = crate::keyboard::is_tag(label);
        let imap_tag = label.is_tag();
        // One of its folders: Proton keeps the mail in it, in All Mail.
        let proton_folder = label.proton == Some(crate::keyboard::Proton::Folders);
        (
            if imap_tag {
                t!("app-delete-tag-body")
            } else if tag {
                t!("app-delete-proton-label-body")
            } else if proton_folder {
                t!("app-delete-proton-folder-body")
            } else if self.folders_hold_mail(&self.account_id) {
                t!("app-delete-folder-body")
            } else if self.kind_of(&self.account_id) == Some(AccountKind::Jmap) {
                t!("app-delete-jmap-label-body")
            } else {
                t!("app-delete-label-body")
            },
            if imap_tag {
                t!("app-delete-tag")
            } else if self.shows_folders() && !tag {
                t!("app-delete-folder")
            } else {
                t!("app-delete-label")
            },
        )
    }

    /// The yes-or-no sheet for permanent actions.
    fn confirm_view(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, body, yes): (SharedString, SharedString, SharedString) = match &self.confirm {
            Some(Ask::DeleteForever(ids)) => (
                t!("app-delete-forever-title", n = ids.len()),
                t!("app-delete-forever-body"),
                t!("app-delete-forever"),
            ),
            Some(Ask::DoneGroup(ask)) => (
                t!("list-group-done-title", n = ask.threads.len()),
                ask.said(),
                t!("actions-menu-mark-done"),
            ),
            Some(Ask::TrashGroup(ask)) => (
                t!("list-group-trash-title", n = ask.threads.len()),
                ask.said(),
                t!("actions-menu-move-to-trash"),
            ),
            Some(Ask::DeleteGroupForever(ask)) => (
                t!("app-delete-forever-title", n = ask.threads.len()),
                ask.said_forever(),
                t!("app-delete-forever"),
            ),
            Some(Ask::GrantFullAccess(_)) => (
                t!("app-full-access-title"),
                t!("app-full-access-body"),
                t!("app-full-access-continue"),
            ),
            Some(Ask::DeleteSpace(id)) => {
                let name_of = |id: &str| {
                    self.settings
                        .spaces
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| s.name.clone())
                        .unwrap_or_default()
                };
                let first = self.space_heir(id);
                (
                    t!("spaces-delete-title", name = name_of(id)),
                    t!("spaces-delete-detail", first = first),
                    t!("spaces-delete-confirm"),
                )
            }
            Some(Ask::EmptyBin(bin, accounts)) => {
                let bin = match bin {
                    mail::Bin::Spam => "spam",
                    mail::Bin::Trash => "trash",
                };
                (
                    t!("app-empty-bin-title", bin = bin),
                    t!("app-empty-bin-body", bin = bin, n = accounts.len()),
                    t!("app-empty-bin", bin = bin),
                )
            }
            Some(Ask::DeleteLabel(label, name)) => {
                let (body, yes) = self.delete_label_words(label);
                (
                    t!("app-delete-label-title", name = short(name, 30)),
                    body,
                    yes,
                )
            }
            Some(Ask::DeleteEveryLabel(name, accounts)) => (
                t!("app-delete-label-title", name = short(name, 30)),
                t!("app-delete-every-label-body", n = accounts.len()),
                if accounts.iter().all(|(_, label, _)| label.is_tag()) {
                    t!("app-delete-tag")
                } else if (accounts.iter()).any(|(account, label, _)| {
                    self.has_folders(account) && !keyboard::is_tag(label)
                }) {
                    t!("app-delete-folder")
                } else {
                    t!("app-delete-label")
                },
            ),
            Some(Ask::AllowAssistant(client, _)) => (
                t!("app-allow-assistant-title", name = short(client, 30)),
                t!("app-allow-assistant-body", name = short(client, 30)),
                t!("app-allow-assistant"),
            ),
            Some(Ask::SendForAssistant(send)) if send.delete => (
                t!("app-assistant-delete-title"),
                SharedString::default(),
                t!("reading-delete"),
            ),
            Some(Ask::SendForAssistant(send)) => (
                t!(
                    "app-assistant-send-title",
                    name = short(&assistant_name(&send.client), 30)
                ),
                t!(
                    "app-assistant-send-body",
                    name = short(&assistant_name(&send.client), 30),
                    account = send.email.clone()
                ),
                t!("app-assistant-send"),
            ),
            Some(Ask::FilterForAssistant(asked)) => {
                let name = short(&assistant_name(&asked.client), 30);
                let account = asked.email.clone();
                if asked.delete {
                    (
                        t!("app-assistant-filter-delete-title", name = &name),
                        t!(
                            "app-assistant-filter-delete-body",
                            name = &name,
                            account = account
                        ),
                        t!("settings-filter-delete"),
                    )
                } else {
                    (
                        t!("app-assistant-filter-title", name = &name),
                        t!("app-assistant-filter-body", name = &name, account = account),
                        t!("settings-filter-create"),
                    )
                }
            }
            Some(Ask::SetupForAssistant(asked)) => asked.words(),
            Some(Ask::SuggestForAssistant(asked)) => {
                let name = short(&assistant_name(&asked.client), 30);
                let subject = match asked.subject.trim() {
                    "" => t!("mcp-view-no-subject"),
                    subject => short(subject, 80),
                };
                (
                    t!("app-assistant-suggest-title", name = &name),
                    t!(
                        "app-assistant-suggest-body",
                        name = &name,
                        subject = subject,
                        account = asked.email.clone()
                    ),
                    t!("app-allow-assistant"),
                )
            }
            None => (
                SharedString::default(),
                SharedString::default(),
                SharedString::default(),
            ),
        };
        // As wide as its message on one line (with its padding and border), from 440 up to
        // 560; a longer message wraps rather than stretching the sheet across the window.
        let width =
            (text_width(&body, 13., crate::theme::SANS, cx) + 2. * 22. + 2. + 2.).clamp(440., 560.);
        // The accounts to delete a label of every account's from, each picked or not, and
        // what deleting it there does to the mail.
        let picker = match &self.confirm {
            Some(Ask::DeleteEveryLabel(_, accounts)) => {
                Some(self.label_accounts(t, accounts, cx).into_any_element())
            }
            Some(Ask::SendForAssistant(send)) => {
                Some(assistant_send_details(t, send).into_any_element())
            }
            Some(Ask::FilterForAssistant(asked)) => {
                Some(assistant_filter_details(t, asked).into_any_element())
            }
            Some(Ask::SetupForAssistant(asked)) => Some(asked.details(t).into_any_element()),
            _ => None,
        };
        let none_picked = matches!(
            &self.confirm,
            Some(Ask::DeleteEveryLabel(_, accounts)) if !accounts.iter().any(|(_, _, on)| *on)
        );
        // Sending is not destructive: the accent's button, with Edit beside it to take the
        // message to the composer (not while one is open: it would open beneath it).
        let sending = matches!(&self.confirm, Some(Ask::SendForAssistant(send)) if !send.delete);
        let can_edit = sending && self.compose.is_none();
        // Nor is making a filter, or setting something up.
        let primary = match &self.confirm {
            Some(Ask::FilterForAssistant(asked)) => !asked.delete,
            Some(Ask::SetupForAssistant(asked)) => asked.is_primary(),
            Some(Ask::SuggestForAssistant(_)) => true,
            _ => sending,
        };
        div()
            .id("confirm-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.confirm = None;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id("confirm")
                    .role(gpui::Role::AlertDialog)
                    .aria_label(title.clone())
                    .aria_description(body.clone())
                    .w(dp(width))
                    // A narrow window: narrower, its buttons wrapping (`ui::dialog_buttons`).
                    .max_w(gpui::relative(0.9))
                    .flex()
                    .flex_col()
                    .gap(dp(12.))
                    .p(dp(22.))
                    .rounded(dp(18.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(vec![shadow(
                        c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                        30.,
                        80.,
                        -10.,
                    )])
                    .own_press()
                    .child(title_text(&title, 20., t.text))
                    .when(!body.is_empty(), |d| {
                        d.child(div().text_color(t.text2).child(body))
                    })
                    .children(picker)
                    .child(
                        crate::ui::dialog_buttons(
                            None,
                            [
                                Some(
                                    button(t, ButtonKind::Ghost, &t!("app-cancel"), Some("esc"))
                                        .id("confirm-cancel")
                                        .a11y_button(t!("app-cancel"))
                                        .press_soft()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.confirm = None;
                                            cx.notify();
                                        }))
                                        .into_any_element(),
                                ),
                                can_edit.then(|| {
                                    button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("app-assistant-edit"),
                                        None,
                                    )
                                    .id("confirm-edit")
                                    .a11y_button(t!("app-assistant-edit"))
                                    .press_soft()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(Ask::SendForAssistant(send)) =
                                            this.confirm.take()
                                        {
                                            this.edit_for_assistant(send, cx);
                                        }
                                        cx.notify();
                                    }))
                                    .into_any_element()
                                }),
                                Some(
                                    button(
                                        t,
                                        if primary {
                                            ButtonKind::Primary
                                        } else {
                                            ButtonKind::Secondary
                                        },
                                        &yes,
                                        None,
                                    )
                                    .id("confirm-yes")
                                    .a11y_button(yes.clone())
                                    .press_soft()
                                    .when(!primary, |d| d.text_color(t.rose))
                                    // Nothing picked: nothing to delete.
                                    .when(none_picked, |d| d.opacity(0.4).cursor_default())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if none_picked {
                                            return;
                                        }
                                        this.confirm_pressed(cx);
                                    }))
                                    .into_any_element(),
                                ),
                            ]
                            .into_iter()
                            .flatten(),
                        )
                        .pt(dp(6.)),
                    ),
            )
    }

    /// Asks an assistant's question in the sheet.
    fn ask_in_sheet(&mut self, ask: Ask) {
        self.confirm = Some(ask);
        self.assistant_asked = std::time::Instant::now();
    }

    /// The sheet's yes is pressed. Not to an assistant's question that has just opened: that
    /// is the second click of a double click in the conversation (`send_window::SETTLE`).
    fn confirm_pressed(&mut self, cx: &mut Context<Self>) {
        let assistants = matches!(
            self.confirm,
            Some(
                Ask::AllowAssistant(..)
                    | Ask::SendForAssistant(_)
                    | Ask::FilterForAssistant(_)
                    | Ask::SetupForAssistant(_)
                    | Ask::SuggestForAssistant(_)
            )
        );
        if !assistants || self.assistant_asked.elapsed() >= send_window::SETTLE {
            self.confirm_yes(cx);
        }
    }

    /// Yes, to what the sheet asks.
    fn confirm_yes(&mut self, cx: &mut Context<Self>) {
        match self.confirm.take() {
            Some(Ask::DeleteForever(ids)) => self.delete_forever(ids, cx),
            Some(Ask::DoneGroup(ask)) => self.remove_group(ask, mail::Change::Archive, cx),
            Some(Ask::TrashGroup(ask)) => self.remove_group(ask, mail::Change::Trash, cx),
            Some(Ask::DeleteGroupForever(ask)) => self.delete_group_forever(ask, cx),
            Some(Ask::GrantFullAccess(granted)) => self.grant_full_access(granted, cx),
            Some(Ask::DeleteSpace(id)) => self.delete_space(&id, cx),
            Some(Ask::EmptyBin(bin, accounts)) => self.empty_bin(bin, accounts, cx),
            Some(Ask::DeleteLabel(label, _)) => self.delete_label(label.id, cx),
            Some(Ask::DeleteEveryLabel(_, accounts)) => {
                for (account, label, on) in accounts {
                    if on {
                        self.delete_label_in(account, label.id, cx);
                    }
                }
            }
            Some(Ask::AllowAssistant(_, answer)) => answer.give(true),
            Some(Ask::SendForAssistant(send)) => self.send_for_assistant(send, None, cx),
            Some(Ask::FilterForAssistant(asked)) if asked.answer.wanted(asked.until) => {
                asked.answer.give(true)
            }
            Some(Ask::SetupForAssistant(asked)) => self.set_up_for_assistant(&asked, cx),
            Some(Ask::SuggestForAssistant(asked)) => self.allow_suggestions(&asked),
            Some(Ask::FilterForAssistant(_)) | None => {}
        }
        cx.notify();
    }

    /// Where the reading pane starts right now (following a sidebar or list slide), and
    /// where it will start once the slide ends.
    pub(super) fn pane_layout(&self) -> (f32, f32) {
        self.pane_layout_at(0.)
    }

    /// `pane_layout` as it will be `ahead` seconds from now.
    fn pane_layout_at(&self, ahead: f32) -> (f32, f32) {
        const SLIDE: f32 = PANEL_SLIDE_SECONDS;
        // The same curve as the slide itself.
        let ease = panel_ease;
        let part = |open: bool, at: Option<std::time::Instant>, size: f32| {
            let to = if open { 1. } else { 0. };
            match at.map(|at| at.elapsed().as_secs_f32() + ahead) {
                Some(elapsed) if elapsed < SLIDE => {
                    let from = 1. - to;
                    size * (from + (to - from) * ease(elapsed / SLIDE))
                }
                _ => size * to,
            }
        };
        let side_now = part(self.sidebar_open, self.sidebar_toggled, self.side_w());
        // Over the reading pane, the list takes none of its width.
        let list = if self.below() { 0. } else { self.list_shown() };
        let list_now = part(self.list_open, self.list_toggled, list);
        let end = if self.sidebar_open { self.side_w() } else { 0. }
            + if self.list_open { list } else { 0. };
        (side_now + list_now, end)
    }

    /// The reading pane's width once any slide ends. What is in it is laid out at this width
    /// from the slide's start, so it wraps once instead of at every width on the way; the
    /// pane cuts off what it has no room for yet.
    pub(super) fn reader_w(&self) -> f32 {
        self.frame.map_or(0., |f| from_screen(f.size.width))
            - self.pane_layout().1
            - self.ask_room()
    }

    /// How far the reading pane's left edge will move during the next frame of a sidebar or
    /// list slide. The email is a native view that is placed one frame after the rest of the
    /// window is drawn; moving it by this much in advance keeps it in step with the slide.
    fn pane_lead(&self) -> f32 {
        let (now, end) = self.pane_layout();
        if !crate::webview::placed_a_frame_ahead() || (now - end).abs() < 0.5 {
            return 0.;
        }
        self.pane_layout_at(self.frame_interval.get()).0 - now
    }

    /// Where the reading pane starts right now, following any slide in progress.
    fn pane_left(&self) -> f32 {
        self.pane_layout().0
    }

    /// Full view: the open message across the whole window, without the sidebar and list
    /// (they slide away and come back with their usual animation).
    fn toggle_full_view(&mut self, cx: &mut Context<Self>) {
        match self.focus_restore.take() {
            Some((sidebar, list)) => {
                if self.sidebar_open != sidebar {
                    self.slide_sidebar(cx);
                }
                if self.list_open != list {
                    self.toggle_list(cx);
                }
            }
            None => {
                if self.visible().is_empty() {
                    return;
                }
                self.focus_restore = Some((self.sidebar_open, self.list_open));
                if self.sidebar_open {
                    self.slide_sidebar(cx);
                }
                if self.list_open {
                    self.toggle_list(cx);
                }
            }
        }
        cx.notify();
    }

    /// The list's conversation at `i` in a window of its own (`open_mail_window`).
    fn open_message_window(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(mail) = self.mails.get(i).cloned() {
            self.open_mail_window(mail, cx);
        }
    }

    /// A conversation in a window of its own (brought forward if it already has one): one
    /// of the list, or one a link named (`message_links`), from any account (`mail.account`).
    pub(super) fn open_mail_window(&mut self, mail: Mail, cx: &mut Context<Self>) {
        self.note_again(&self.thread_key(&mail));
        let key = message_window::key_of(&mail);
        let account = self.account_of(&mail).to_string();
        self.message_windows
            .retain(|handle| handle.read(cx).is_ok());
        let open: Vec<gpui::AnyWindowHandle> =
            self.message_windows.iter().map(|h| (*h).into()).collect();
        self.window_frames.retain(|handle, _| open.contains(handle));
        for handle in &self.message_windows {
            // One of a file is of no account: the same whichever is shown.
            if handle.read(cx).is_ok_and(|w| {
                w.key() == key && (w.account() == account || crate::eml_files::is_file(&key))
            }) {
                handle
                    .update(cx, |_, window, _| window.activate_window())
                    .ok();
                return;
            }
        }
        let owner = cx.entity();
        let original = if self
            .open_mail()
            .is_some_and(|open| self.thread_key(&open) == self.thread_key(&mail))
        {
            self.original
        } else {
            self.settings.original_view
        };
        let offset = self.message_windows.len() as f32 * 24.;
        // Opened after this update: the new window reads the app as it draws.
        cx.defer(move |cx| {
            let size = crate::ui::window_size((900., 780.), cx);
            // Over the main window, on its display, each further one a step down and right.
            let (display_id, mut bounds) = crate::popup::over_main_window(size, cx);
            bounds.origin.x += to_screen(offset);
            bounds.origin.y += to_screen(offset);
            let me = owner.clone();
            let opened = cx.open_window_sync(
                gpui::WindowOptions {
                    window_min_size: Some(crate::ui::window_size((520., 420.), cx)),
                    ..crate::ui::app_window(
                        mail.subject.clone(),
                        gpui::WindowBounds::Windowed(bounds),
                        display_id,
                        18.,
                    )
                },
                |window, cx| {
                    // Not seen until its emails are drawn (`MessageWindow::reveal`), so it
                    // opens whole, as the main window shows an email.
                    crate::blur::set_alpha(window, 0.);
                    crate::blur::track_pointer_always(window);
                    let guard = owner.clone();
                    window.on_window_should_close(cx, move |window, cx| {
                        let handle = window.window_handle();
                        guard.update(cx, |n, cx| n.may_close_window(handle, cx))
                    });
                    // Replies are written here in a composer of its own (`desk.rs`).
                    let key = Some(window.window_handle());
                    owner.update(cx, |n, cx| n.watch_desk(window, key, cx));
                    cx.new(|cx| MessageWindow::new(owner, mail, account, original, cx))
                },
            );
            if let Ok(handle) = opened {
                me.update(cx, |n, _| n.message_windows.push(handle));
                handle
                    .update(cx, |view, window, cx| view.watch_front(window, cx))
                    .ok();
                // Shown by now whatever it drew (`MessageWindow::reveal`).
                cx.spawn(async move |cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(900))
                        .await;
                    handle
                        .update(cx, |view, window, cx| view.reveal_now(window, cx))
                        .ok();
                })
                .detach();
            }
        });
    }

    /// The account a thread is from (`None` on a mail means the one shown).
    fn account_of<'a>(&'a self, mail: &'a Mail) -> &'a str {
        mail.account.as_deref().unwrap_or(&self.account_id)
    }

    /// What Tab walks: the Subscriptions page's buttons while it is open, else the open
    /// conversation's.
    fn stops_here(&self) -> reader_keys::Scope {
        if self.subscriptions.is_open() {
            self.subscriptions.stops.clone()
        } else {
            self.reader_stops.clone()
        }
    }

    /// Whether `view` shows the same email in several accounts as one row: every account's
    /// inbox and its categories, while the setting is on. Never Search, Sent, Trash and the
    /// like, where each account's own copy is what is looked for.
    pub(super) fn should_dedup(&self, view: View) -> bool {
        self.look.deduplicate_mail && !self.is_demo() && view.is_every() && inbox_like(view)
    }

    /// Account priority for choosing the primary copy in a deduplicated group:
    /// default account first, then `Settings::accounts` order, unknown last.
    pub(super) fn account_rank(&self, account: Option<&str>) -> usize {
        let id = account.unwrap_or(&self.account_id);
        if self.settings.default_account() == Some(id) {
            return 0;
        }
        self.settings
            .accounts
            .iter()
            .position(|a| a.id == id)
            .map_or(usize::MAX, |i| 1 + i)
    }

    /// The emails snoozed now, each with the accounts it is snoozed in: the other accounts'
    /// copies stay in their inboxes on the server, and are hidden here meanwhile.
    fn snoozed_emails(&self) -> HashMap<crate::dedup::EmailKey, Vec<&str>> {
        let mut emails: HashMap<_, Vec<&str>> = HashMap::new();
        for snooze in self.snoozed.iter().chain(&self.snoozed_elsewhere) {
            if let Some(email) = crate::dedup::EmailKey::of_row(&snooze.mail) {
                let owner = threads::owner_of(snooze, &self.account_id);
                emails.entry(email).or_default().push(owner);
            }
        }
        emails
    }

    /// `rows`, each account's on its own, as `view` shows them: the same email in several
    /// accounts as one row (`should_dedup`), without the other copies of one that is snoozed
    /// (until it wakes, or a new message comes: `EmailKey`). With how many unread copies
    /// All inboxes then does not show.
    pub(super) fn deduplicate_rows(&self, view: View, rows: Vec<Mail>) -> (Vec<Mail>, u32) {
        let mut rows = crate::data::flatten_mails(rows);
        if !self.should_dedup(view) {
            return (rows, 0);
        }
        let mut listed = HashSet::new();
        rows.retain(|m| listed.insert(self.thread_key(m)));
        let snoozed = self.snoozed_emails();
        let mut hidden = 0;
        if !snoozed.is_empty() {
            rows.retain(|m| {
                let copy_of_snoozed = crate::dedup::EmailKey::of_row(m)
                    .and_then(|email| snoozed.get(&email))
                    .is_some_and(|owners| !owners.contains(&self.account_of(m)));
                hidden += u32::from(copy_of_snoozed && m.unread);
                !copy_of_snoozed
            });
        }
        let groups = crate::dedup::deduplicate(rows, |a| self.account_rank(a));
        let overlap = hidden + crate::dedup::duplicate_unread_overlap(&groups);
        let mails = groups.into_iter().map(Mail::from_grouped).collect();
        (mails, overlap)
    }

    /// Recomputes `duplicate_unread_overlap` from the open All inboxes list (or its cache).
    pub(super) fn refresh_duplicate_overlap(&mut self) {
        if !self.look.deduplicate_mail || self.is_demo() {
            self.duplicate_unread_overlap = 0;
            return;
        }
        if self.mailbox == View::ALL_INBOXES {
            let raw = crate::data::flatten_mails(self.listed());
            let (_, overlap) = self.deduplicate_rows(View::ALL_INBOXES, raw);
            self.duplicate_unread_overlap = overlap;
        } else if let Some(cached) = self.cache.get(&View::ALL_INBOXES) {
            let (_, overlap) = self.deduplicate_rows(View::ALL_INBOXES, cached.clone());
            self.duplicate_unread_overlap = overlap;
        }
    }

    /// Every account's rows as its inbox lists them here: on screen, or kept for a return.
    fn inbox_copies(&self) -> impl Iterator<Item = Mail> {
        let on_screen = inbox_like(self.mailbox).then(|| self.listed_rows());
        let kept = self.cache.iter().filter(|(view, _)| inbox_like(**view));
        on_screen
            .into_iter()
            .flatten()
            .chain(kept.flat_map(|(_, rows)| rows))
            .flat_map(Mail::raw_copies)
    }

    /// Whether another account than `account` has `email` in its inbox, read already.
    pub(super) fn is_read_elsewhere(&self, account: &str, email: &crate::dedup::EmailKey) -> bool {
        self.inbox_copies().any(|copy| {
            !copy.unread
                && self.account_of(&copy) != account
                && crate::dedup::EmailKey::of_row(&copy).as_ref() == Some(email)
        })
    }

    /// The other accounts' copies of `mail` in their inboxes, one of each account: those a
    /// combined row would stand for.
    pub(super) fn copies_elsewhere(&self, mail: &Mail) -> Vec<Mail> {
        let mut accounts = HashSet::from([self.account_of(mail).to_string()]);
        self.inbox_copies()
            .filter(|copy| {
                crate::dedup::same_email(mail, copy)
                    && accounts.insert(self.account_of(copy).to_string())
            })
            .collect()
    }

    /// Picks the best account to reply from for a grouped row: prefers an account whose
    /// email directly appears in `To:` (then `delivered_to`), falling back to primary.
    pub(super) fn preferred_reply_account(
        &self,
        mail: &Mail,
        header: &crate::data::Header,
    ) -> Option<String> {
        if mail.duplicates.is_empty() {
            return mail.account.clone();
        }
        let account_email = |id: &str| {
            self.settings
                .accounts
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.email.to_ascii_lowercase())
        };
        let to_addrs: HashSet<String> = header
            .to
            .iter()
            .map(|p| p.address.trim().to_ascii_lowercase())
            .filter(|a| !a.is_empty())
            .collect();
        let delivered_addrs: HashSet<String> = header
            .delivered_to
            .iter()
            .map(|a| a.trim().to_ascii_lowercase())
            .filter(|a| !a.is_empty())
            .collect();
        let copies: Vec<&Mail> = std::iter::once(mail)
            .chain(mail.duplicates.iter())
            .collect();
        for copy in &copies {
            let id = self.account_of(copy);
            if account_email(id).is_some_and(|addr| to_addrs.contains(&addr)) {
                return Some(id.to_string());
            }
        }
        for copy in &copies {
            let id = self.account_of(copy);
            if account_email(id).is_some_and(|addr| delivered_addrs.contains(&addr)) {
                return Some(id.to_string());
            }
        }
        mail.account.clone()
    }

    /// The other accounts with a copy of `mail`, by address, or `None` when it has none.
    pub(super) fn also_in(&self, mail: &Mail) -> Option<String> {
        let accounts: Vec<String> = mail
            .duplicates
            .iter()
            .map(|copy| {
                let id = self.account_of(copy);
                self.email_of(id).unwrap_or_else(|| id.to_string())
            })
            .collect();
        (!accounts.is_empty()).then(|| accounts.join(", "))
    }

    /// Where a thread is in the open mailbox's list.
    fn row_of(&self, key: &str, account: &str) -> Option<usize> {
        self.mails
            .iter()
            .position(|m| message_window::has_key(m, key) && self.account_of(m) == account)
    }

    fn thread_key(&self, mail: &Mail) -> ThreadKey {
        (
            message_window::key_of(mail),
            self.account_of(mail).to_string(),
        )
    }

    /// These rows' threads, to find or compare later, when rows may have moved.
    fn meant_for(&self, rows: &[usize]) -> MeantFor {
        let mut threads: Vec<ThreadKey> = rows
            .iter()
            .filter_map(|&i| Some(self.thread_key(self.mails.get(i)?)))
            .collect();
        threads.sort();
        MeantFor {
            mailbox: self.mailbox,
            threads,
            group: rows.len() > 1 && self.group_at(rows[0]).is_some(),
        }
    }

    /// Whether an action on the open or picked threads would still reach the ones `meant`.
    /// If not, a notice says so, and nothing is to be done.
    fn still_meant(&mut self, meant: &Option<MeantFor>, cx: &mut Context<Self>) -> bool {
        let now = self.meant_for(&self.targets());
        let same = meant
            .as_ref()
            .is_some_and(|m| m.mailbox == now.mailbox && m.threads == now.threads);
        if !same {
            self.list_changed(cx);
        }
        same
    }

    fn list_changed(&mut self, cx: &mut Context<Self>) {
        self.notice = Some(t!("app-list-changed"));
        cx.notify();
    }

    /// ⌘⇧L and the sun/moon button: the other appearance, or following the Mac again
    /// when that is what it shows (`system_events::flipped`).
    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.set_theme(
            system_events::flipped(self.dark, system_events::system_is_dark(cx)),
            cx,
        );
    }

    /// The first screen's hello: played once, and remembered so it never plays again. Silent in
    /// tests, which would play it to whoever runs them.
    fn play_welcome(&mut self, cx: &mut Context<Self>) {
        if self.settings.welcomed {
            return;
        }
        self.settings.welcomed = true;
        if !cfg!(test) {
            crate::notify::welcome_sound();
        }
        self.save_settings(cx);
    }

    /// Keeps the list as large as it was dragged, for the next launch.
    fn keep_list_size(&mut self, cx: &mut Context<Self>) {
        if self.below() {
            self.set_look(self.look, cx);
        } else {
            self.keep_list_width(cx);
        }
    }

    /// Keeps the list's width as it was dragged to, for the next launch.
    pub(super) fn keep_list_width(&mut self, cx: &mut Context<Self>) {
        if self.settings.list_width != self.list_width {
            self.settings.list_width = self.list_width;
            self.save_settings(cx);
        }
    }

    /// Settings › Appearance: the list beside the reading pane, over it or no split, and how
    /// dense its rows are. Switching between them shows the list.
    pub(super) fn set_look(&mut self, look: crate::list_look::ListLook, cx: &mut Context<Self>) {
        if (look.no_split, look.below) != (self.look.no_split, self.look.below) {
            self.reset_list();
        }
        if look.density != self.look.density {
            self.fold_line.set(Self::folded_line_height(look.density));
        }
        self.look = look;
        crate::flags::follow(look.mark, cx);
        cx.background_spawn(async move { crate::list_look::save(look) })
            .detach();
        cx.notify();
    }

    /// Settings › General: where saved attachments go.
    pub(super) fn set_save_to(&mut self, to: crate::saving::SaveTo, cx: &mut Context<Self>) {
        self.save_to = to.clone();
        cx.background_spawn(async move { crate::saving::save(to) })
            .detach();
        cx.notify();
    }

    fn save_settings(&self, cx: &mut Context<Self>) {
        // ⌃1 to ⌃9 bound only while there are Spaces.
        spaces::sync_space_keys(self.spaces_shown(), cx);
        crate::data::note_picked_tones(&self.settings);
        // Written on the settings thread, newest last; quitting waits for it.
        if crate::settings::save(&self.settings).is_err() {
            eprintln!("nimbra: could not save settings");
        }
    }

    /// The accounts that can have signatures, as (id, address): every account, or with
    /// none, the sample one.
    pub(super) fn signature_accounts(&self) -> Vec<(String, String)> {
        if self.settings.accounts.is_empty() && self.is_demo() {
            return vec![(self.account_id.clone(), "luan@example.com".into())];
        }
        self.settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.email.clone()))
            .collect()
    }

    /// ⌘, or the account menu: the Settings window (brought forward if already open).
    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.open_settings_on(None, None, cx);
    }

    /// The sidebar's Settings row: the shown account's settings (Accounts, with that
    /// account's signatures and addresses picked), or under All inboxes the Settings window
    /// as ⌘, opens it.
    pub(super) fn open_shown_account_settings(&mut self, cx: &mut Context<Self>) {
        if self.settings.accounts.is_empty() && !self.is_demo() {
            // No account yet: where one is added.
            self.open_settings_on(Some(settings_window::Tab::Accounts), None, cx);
        } else if self.every_mode() || self.account_id.is_empty() {
            self.open_settings(cx);
        } else {
            let account = self.account_id.clone();
            self.open_settings_on(Some(settings_window::Tab::Accounts), Some(account), cx);
        }
    }

    /// The Settings window, on `tab` (and for Composing, on `account`'s signatures) when
    /// one is given; brought forward as it is if already open and none is.
    fn open_settings_on(
        &mut self,
        tab: Option<settings_window::Tab>,
        account: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_settings_with(tab, account, false, None, cx);
    }

    /// Settings › Filters, on the page of a new filter in `account` matching `search`.
    pub(super) fn open_new_filter(
        &mut self,
        account: String,
        search: String,
        cx: &mut Context<Self>,
    ) {
        self.pending_filter = Some((account, search));
        self.open_settings_with(Some(settings_window::Tab::Filters), None, false, None, cx);
        // An open window draws again to take it.
        if let Some(handle) = &self.settings_window {
            handle.update(cx, |_, _, cx| cx.notify()).ok();
        }
    }

    /// Settings › Accounts, on `account`'s page.
    pub(super) fn open_account_page(&mut self, account: String, cx: &mut Context<Self>) {
        self.open_settings_with(
            Some(settings_window::Tab::Accounts),
            Some(account),
            true,
            None,
            cx,
        );
    }

    /// Settings › Accounts, on `account`'s page with its Sent in Mailbox behaviors focused:
    /// where a folder is chosen for an account with none (`NoticeAction::ChooseSent`).
    pub(super) fn open_sent_setting(&mut self, account: String, cx: &mut Context<Self>) {
        self.open_settings_with(
            Some(settings_window::Tab::Accounts),
            Some(account),
            true,
            Some("mailbox-sent"),
            cx,
        );
    }

    /// `open_settings_on`; with `page`, on `account`'s page in Accounts, and with `focus`,
    /// the control of that setting focused and scrolled into view.
    fn open_settings_with(
        &mut self,
        tab: Option<settings_window::Tab>,
        account: Option<String>,
        page: bool,
        focus: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        self.palette = false;
        self.login_item = crate::system::opens_at_login();
        if let Some(handle) = &self.settings_window
            && handle
                .update(cx, |settings, window, cx| {
                    if let Some(tab) = tab {
                        settings.show(tab, account.clone(), cx);
                    }
                    if page {
                        settings.open_account_page(account.clone());
                    }
                    if let Some(focus) = focus {
                        settings.focus_setting(focus, cx);
                    }
                    window.activate_window()
                })
                .is_ok()
        {
            return;
        }
        let owner = cx.entity();
        let dark = self.dark;
        // Opened once this update is over: the new window reads the app as it draws.
        cx.defer(move |cx| {
            // Over the main window, on its display.
            let (display_id, bounds) =
                crate::popup::over_main_window(crate::ui::window_size((860., 620.), cx), cx);
            let me = owner.clone();
            let opened = cx.open_window_sync(
                gpui::WindowOptions {
                    window_min_size: Some(crate::ui::window_size(SETTINGS_MIN_SIZE, cx)),
                    ..crate::ui::app_window(
                        t!("app-settings-window"),
                        gpui::WindowBounds::Windowed(bounds),
                        display_id,
                        16.,
                    )
                },
                |_, cx| {
                    cx.new(|cx| {
                        let mut settings = SettingsWindow::new(owner, dark, cx);
                        if let Some(tab) = tab {
                            settings.show(tab, account.clone(), cx);
                        }
                        if page {
                            settings.open_account_page(account);
                        }
                        if let Some(focus) = focus {
                            settings.focus_setting(focus, cx);
                        }
                        settings
                    })
                },
            );
            me.update(cx, |n, _| n.settings_window = opened.ok());
        });
    }

    /// Puts `text` on the clipboard and marks `key` as just copied for a moment.
    fn copy_text(&mut self, key: String, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        self.copied = Some((key.clone(), std::time::Instant::now()));
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1400))
                .await;
            this.update(cx, |this, cx| {
                if this.copied.as_ref().is_some_and(|(k, _)| *k == key) {
                    this.copied = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn fail(&mut self, error: anyhow::Error, cx: &mut Context<Self>) {
        // Offline says what lay under it below; everything else, here, for the debug log.
        if !error.is::<mail::Offline>() {
            eprintln!("nimbra: {:?} did not load: {error:#}", self.mailbox);
        }
        // Offline is a state, not an error: keep showing what is here, and catch up later.
        if error.is::<mail::Offline>() {
            // What lay under it (a server that hung up, a timeout): "offline" alone hides it.
            eprintln!("nimbra: {error:#}");
            if self.mails.is_empty() && !matches!(self.status, Status::Ready) {
                self.load_failed(error_text(&error).into());
            }
            self.heard_why(&self.account_id.clone(), &error);
            self.went_offline(cx);
            cx.notify();
            return;
        }
        eprintln!("nimbra: {error}");
        // This one takes its place, and goes once the mailbox loads though it may say the
        // same (`fail_change` keeps its own).
        self.must_show = None;
        if let Some(out) = error.downcast_ref::<mail::SignedOut>()
            && !self.shown_signed_out(&error)
        {
            // Another account's: the mail, snoozes and sign-in of the one shown are not its.
            let whose = self
                .settings
                .accounts
                .iter()
                .find(|a| a.id == out.account)
                .map(|a| a.email.clone());
            self.say_load_failure(match whose {
                Some(whose) => t!("app-other-sign-in-expired", whose = whose),
                None => t!("app-another-sign-in-expired"),
            });
            cx.notify();
            return;
        }
        if self.shown_signed_out(&error) {
            // What is being written from it goes with it, written down (while its connection
            // and store are here) for its Drafts once it signs in again: not another
            // account's.
            let shown = self.account_id.clone();
            let kept = self.keep_writing_of(&shown, cx);
            // Its composer closes under the user: whether what it had is safe.
            let mut closed_kept = false;
            if self
                .compose
                .as_ref()
                .is_some_and(|c| c.account.as_deref().unwrap_or(&shown) == shown)
            {
                closed_kept = self.compose.take().is_some_and(|c| {
                    let saved = !c.saving && !c.dirty();
                    c.has_content(cx) && (saved || kept.contains(&c.serial))
                });
                self.composer_gone(cx);
            }
            self.connection = None;
            // Closed, but kept on disk: signing in again (to the same address, which the
            // sign-in checks) opens it where it was. Only signing out or removing the
            // account deletes it.
            self.store = None;
            self.inbox_rows_saved = None;
            self.checks.forget();
            self.offline = false;
            self.stop_retrying();
            // Whoever signs in next must not send this account's mail.
            self.outbox = Outbox::default();
            self.outbox_pending = None;
            self.inboxes_saved_empty.remove(&self.account_id);
            let shown = self.account_id.clone();
            self.forget_photo(&shown);
            // On disk still: signing in again picks them up (`Job::recover`).
            self.let_go_sends(&shown);
            self.parked
                .retain(|(_, c)| c.account.as_ref().is_some_and(|a| *a != shown));
            self.next_pages.clear();
            self.forget_checked();
            let account = self.account_id.clone();
            self.forget_db(&account);
            self.cache.clear();
            self.mails.clear();
            self.done.clear();
            self.forget_undo();
            self.undo_away.clear();
            self.picked.clear();
            self.back.clear();
            self.forward.clear();
            self.selected = 0;
            self.palette = false;
            self.status = Status::SignedOut;
            let why = if self.is_microsoft(&self.account_id) {
                t!("app-microsoft-expired")
            } else if self.jmap_password(&self.account_id) {
                t!("app-password-refused")
            } else if self.kind_of(&self.account_id) == Some(AccountKind::Jmap) {
                t!("app-token-refused")
            } else if self.servers_of(&self.account_id).is_some() {
                t!("app-password-refused")
            } else {
                t!("app-google-expired")
            };
            self.say_load_failure(if closed_kept {
                t!("sending-why-drafts-later", why = why)
            } else {
                why
            });
        // A rate limit, or a server slow to answer, before anything loaded: keep loading,
        // and try again by itself.
        } else if self.wait_out_busy(&error, cx) {
            return;
        // An error is no reason to hide a mailbox known to be empty.
        } else if self.mails.is_empty() && self.status != Status::Ready {
            self.load_failed(error_text(&error).into());
        // A rate limit while mail is shown: what asked is tried again later, quietly.
        } else if !self.limited(&self.account_id, &error) {
            self.say_load_failure(error_text(&error));
        }
        cx.notify();
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    fn theme(&self) -> Theme {
        Theme::of(self.dark)
    }

    /// Every row listed, those folded away too.
    fn all_listed(&self) -> Vec<usize> {
        let query = self.demo_query();
        let mut rows: Vec<usize> = (0..self.mails.len())
            .filter(|&i| self.shows(i, &query))
            .collect();
        self.drop_unshown_beyond(&mut rows, true);
        rows
    }

    /// The rows listed, in the list's order, and the dates folded away: `visible` keeps them
    /// for the frame.
    fn work_out_visible(&self) -> (Vec<usize>, date_folds::FoldedDates) {
        let mut rows = self.all_listed();
        // The sample's arrivals (kept after its other rows) on top, the newest first.
        if self.sample_spaces {
            rows.sort_by_key(|&i| std::cmp::Reverse(self.mails[i].timestamp_ms));
        }
        // In sections: in the list's order, a folded section's rows left out (the open
        // thread stays open), so the keys move from one section to the next.
        if self.in_sections() {
            rows.retain(|&i| i == self.selected || !self.folded_away(self.section_at(i)));
            rows.sort_by_key(|&i| self.section_at(i) == list::Section::Rest);
        }
        let folded = self.fold_dates(&mut rows);
        (rows, folded)
    }

    /// Whether threads read under Unread are still listed there (`ListLook::keep_read`).
    fn keeps_read(&self) -> bool {
        self.look.keep_read && !self.read_here.is_empty()
    }

    /// Whether this row was read under Unread, and is still listed there for it. Asked of each
    /// row each time the list is worked out: nothing is copied.
    fn read_here(&self, mail: &Mail) -> bool {
        self.keeps_read()
            && (self.read_here.get(self.account_of(mail)))
                .is_some_and(|read| read.contains(message_window::key(mail)))
    }

    /// Whether `visible` has this row, without working out the others.
    fn is_visible(&self, i: usize) -> bool {
        i < self.mails.len()
            && self.shows(i, &self.demo_query())
            && !self.is_beyond_the_list(i)
            && (i == self.selected || !self.folded_away(self.section_at(i)) || !self.in_sections())
            && (self.folded_dates().ages.is_empty() || self.visible().contains(&i))
    }

    /// The Unread filter's number: the unread listed, or while more of the mailbox is still
    /// to load, the server's count for it, as the sidebar shows (only a page or two is
    /// listed at first, and the unread can be further down). Never fewer than are listed.
    pub(super) fn unread_shown(&self) -> usize {
        // A smart mailbox still being searched has no next page yet either.
        let searching = self.smart_shown().is_some() && self.status != Status::Ready;
        let whole = self.is_demo() || (self.more().is_none() && !searching);
        unread_to_show(self.unread_listed(), whole, || {
            self.server_unread(self.mailbox)
        })
    }

    /// The server's count of unread threads in the mailbox, where it has one (the sidebar's
    /// numbers; every account's summed under All inboxes and the like): none for Search and
    /// mailboxes without a count. A smart mailbox's is counted in the kept mail.
    fn server_unread(&self, view: View) -> Option<u32> {
        if view.base() == View::Search {
            let unread = self.smart_counts.get(&self.smart_shown()?.id)?;
            return u32::try_from(*unread).ok();
        }
        if view.is_every() {
            return self
                .every_sum(view)
                .and_then(|(sum, total)| (!total).then_some(sum));
        }
        let id = match view.base() {
            View::Inbox => return Some(self.inbox_unread()),
            View::Social => "CATEGORY_SOCIAL",
            base if mailbox::in_split(base) => {
                return sidebar::category_unread(base, &self.counts)
                    .map(|n| n.saturating_sub(self.screened_unread(&self.account_id, base)));
            }
            View::Spam => "SPAM",
            View::Label(index) => return self.counts.get(&self.labels.get(index)?.id).map(|c| c.0),
            _ => return None,
        };
        self.counts.get(id).map(|(unread, _)| *unread)
    }

    /// Whether any thread is listed, without collecting them.
    pub(super) fn any_visible(&self) -> bool {
        let query = self.demo_query();
        (0..self.mails.len()).any(|i| !self.mails[i].beyond && self.shows(i, &query))
            || (self.open_group.is_some()
                && (self.more_older()
                    || !self.shown_rows().is_empty()
                    || !self.folded_dates().ages.is_empty()))
    }

    /// The sample data is searched locally, for this.
    fn demo_query(&self) -> String {
        if self.is_demo() && self.mailbox == View::Search {
            self.typed_query()
        } else {
            String::new()
        }
    }

    /// A sample row its Inbox lists until it is cleared: neither a draft nor scheduled.
    pub(super) fn in_sample_inbox(&self, i: usize) -> bool {
        let mail = &self.mails[i];
        !mail.is_sample_draft() && !mail.labels.iter().any(|l| l == SCHEDULED_LABEL)
    }

    fn shows(&self, i: usize, demo_query: &str) -> bool {
        // With its Spaces, each sample account's rows are its own.
        if self.is_demo() && !self.sample_listed_here(i) {
            return false;
        }
        // Files: each listed file's conversation (the sample's that have one).
        if self.in_files() {
            return !self.done[i] && (!self.is_demo() || self.files_hold(i));
        }
        // The sample's scheduled messages are in Scheduled only.
        if self.is_demo() && self.mails[i].labels.iter().any(|l| l == SCHEDULED_LABEL) {
            return self.mailbox.base() == View::Scheduled && !self.done[i];
        }
        match (self.is_demo(), self.mailbox) {
            (true, View::Done) => self.done[i] && !self.mails[i].is_sample_draft(),
            (true, View::Search) if self.smart_shown().is_some() => {
                !self.done[i] && self.smart_takes(&self.mails[i])
            }
            (true, View::Search) if self.later_shown() => self.is_later(&self.mails[i]),
            (true, View::Search) => {
                let asks = crate::notes::Asks::of(demo_query);
                let found = !asks.alone() && finder::sample_found(&self.mails[i], demo_query);
                !self.done[i] && (found || self.note_found(&self.mails[i], &asks))
            }
            (true, View::Drafts) => self.mails[i].is_sample_draft(),
            (true, View::Promotions) => !self.done[i] && self.mails[i].header.unsubscribe.is_some(),
            (true, View::Inbox | View::ALL_INBOXES) if self.mails[i].is_sample_draft() => false,
            (true, View::Inbox | View::ALL_INBOXES) | (false, _) => {
                // The open thread stays listed under Unread even once it is read
                // (`unread_held`), and with `keep_read` all those read there (`read_here`).
                !self.done[i]
                    && self.smart_takes(&self.mails[i])
                    && self.later_takes(&self.mails[i])
                    && (!self.unread_only
                        || self.mails[i].unread
                        || self.read_here(&self.mails[i])
                        || (i == self.selected
                            && self.unread_held.as_ref() == Some(&self.thread_key(&self.mails[i]))))
            }
            (true, _) => false,
        }
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        // A key moved the keys: where they are shows (`ui::focus_edge`) until a click.
        crate::ui::set_keyboard_focus(true);
        if self.palette {
            self.palette_step(delta, cx);
        } else if self.pane == Pane::Sidebar {
            let rows = self.sidebar_now().rows();
            let was = rows.get(self.sidebar_cursor).cloned();
            self.sidebar_cursor = keyboard::step(self.sidebar_cursor, delta, rows.len());
            // Into the Space switcher: on the Space shown.
            if rows.get(self.sidebar_cursor) == Some(&SidebarRow::Spaces)
                && was != Some(SidebarRow::Spaces)
            {
                self.space_cursor = self.space_index();
                self.space_band_scroll.reveal(self.space_cursor);
            }
            self.reveal_cursor.set(true);
        } else if self.step_subscriptions(delta, cx) {
            // The page has the keys.
        } else if self.in_files() {
            self.files_step(delta, cx);
        } else if delta.abs() == 1 && self.group_cursor.is_none() && self.aimless() {
            // No row lit (no split) or none open (beside the reader): the first J or K
            // lights, or opens, the one it moves from.
            self.aim(cx);
        } else {
            self.picked.clear();
            self.pick_end = None;
            self.list_cursor = true;
            // Moved on: a thread asked for earlier does not take over when it is listed.
            self.open_when_listed = None;
            let stops = self.stops();
            let next = match self.cursor_in(&stops) {
                Some(pos) => Some(keyboard::step(pos, delta, stops.slots.len())),
                None if stops.slots.is_empty() || !self.off_the_list() => None,
                None if delta.abs() == 1 => Some(0),
                None => Some(keyboard::step(0, delta, stops.slots.len())),
            };
            if let Some(next) = next {
                if delta > 0 && next + 1 == stops.slots.len() {
                    self.wake_older(cx);
                }
                match stops.slots[next] {
                    list::Slot::Row(row) => {
                        self.open(row);
                        // No split: J and K move along the list, opening nothing until Return.
                        if self.list_fills() {
                            self.load_selected(cx);
                        } else {
                            self.open_selected(cx);
                        }
                    }
                    // Nor does a group open as the keys pass it.
                    group => {
                        self.light_group(group, &stops);
                    }
                }
                if next == 0 {
                    // The top, with the heading above the first thread.
                    self.list_scroll.set_offset(gpui::point(px(0.), px(0.)));
                } else {
                    self.reveal_row.set(true);
                }
            }
        }
        cx.notify();
    }

    /// Opens the next unread conversation below the open one (`next_unread_in`), as J would
    /// open a row, from any account under All inboxes; a group with unread mail is lit.
    /// Nothing when none is left, or when several conversations are picked, since then
    /// "next" is not clear.
    pub(super) fn open_next_unread(&mut self, cx: &mut Context<Self>) {
        if self.picked.len() > 1 {
            return;
        }
        let stops = self.stops();
        match self.next_unread_in(&stops) {
            Some(list::Slot::Row(row)) => self.open_unread(row, cx),
            Some(group) => {
                self.light_group(group, &stops);
                cx.notify();
            }
            None => {}
        }
    }

    /// Opens the unread row `row` for Space, as J would open it.
    pub(super) fn open_unread(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.subscriptions.is_open() {
            return;
        }
        self.picked.clear();
        self.pick_end = None;
        self.list_cursor = true;
        self.open_when_listed = None;
        self.open(row);
        if self.list_fills() {
            self.load_selected(cx);
        } else {
            self.open_selected(cx);
        }
        self.reveal_row.set(true);
        cx.notify();
    }

    /// Home and End: the first or last thread, palette row or sidebar row.
    fn step_to_end(&mut self, last: bool, cx: &mut Context<Self>) {
        let far = if last { isize::MAX / 2 } else { isize::MIN / 2 };
        self.step(far, cx);
    }

    /// G then a letter, from anywhere in the window.
    fn go_to(&mut self, view: View, cx: &mut Context<Self>) {
        if self.window_covered() {
            return;
        }
        self.leave_sidebar(cx);
        // Under All inboxes, to every account's: G then T goes to every account's Trash.
        let view = if self.every_mode() {
            View::every(view)
        } else {
            view
        };
        self.select_mailbox(view, cx);
    }

    /// ⌘1 to ⌘9.
    fn go_number(&mut self, n: usize, cx: &mut Context<Self>) {
        if self.window_covered() {
            return;
        }
        let Some(row) = n
            .checked_sub(1)
            .and_then(|i| self.sidebar_now().numbered().get(i).cloned())
        else {
            return;
        };
        self.leave_sidebar(cx);
        self.go_to_row(row, cx);
    }

    /// Opens a thread and records the previous one so Back can return to it.
    fn open(&mut self, i: usize) {
        self.group_cursor = None;
        if i != self.selected {
            // A note being written in the reader stays with its conversation, to go on with
            // when it is open again (`note_card.rs`).
            self.leave_note_edits();
            // Only a conversation that was showing: the lit row of an idle pane is no
            // place to go back to, and going there would read it.
            if !self.reader_idle {
                self.back.push(self.selected);
            }
            self.forward.clear();
            self.selected = i;
        }
    }

    fn can_go_back(&self) -> bool {
        self.subscriptions.is_open() || self.back.iter().any(|i| !self.done[*i])
    }

    fn can_go_forward(&self) -> bool {
        !self.subscriptions.is_open() && self.forward.iter().any(|i| !self.done[*i])
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        // Back from the Subscriptions page is to the list under it.
        if self.close_subscriptions(cx) {
            return;
        }
        // Skip threads that were marked done in the meantime. With none left, nothing
        // opens: the row lit in an idle pane would be read.
        while let Some(i) = self.back.pop() {
            if !self.done[i] {
                if !self.reader_idle {
                    self.forward.push(self.selected);
                }
                self.selected = i;
                self.open_selected(cx);
                break;
            }
        }
        cx.notify();
    }

    /// The mouse's back button (and a Mac's swipe between pages): with no split, from the
    /// open conversation to the list, as the reader's back arrow, and on the list nothing
    /// (a conversation opened there would be read unseen); otherwise as the toolbar's
    /// back arrow, and nothing when it is dimmed (never opening the top conversation).
    fn mouse_back(&mut self, cx: &mut Context<Self>) {
        if self.no_split() && !self.list_open && self.compose.is_none() && !self.palette {
            self.show_list(true, cx);
            self.list_by_back = true;
        } else if !self.list_fills() && self.can_go_back() {
            self.go_back(cx);
        }
    }

    /// The mouse's forward button: with no split, back into the conversation the back
    /// button left; otherwise as the toolbar's forward arrow, when it is not dimmed.
    fn mouse_forward(&mut self, cx: &mut Context<Self>) {
        if self.list_fills() {
            if self.list_by_back && self.visible().contains(&self.selected) {
                self.show_list(false, cx);
                self.open_selected(cx);
            }
        } else if self.can_go_forward() {
            self.go_forward(cx);
        }
    }

    fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.subscriptions.is_open() {
            return;
        }
        while let Some(i) = self.forward.pop() {
            if !self.done[i] {
                if !self.reader_idle {
                    self.back.push(self.selected);
                }
                self.selected = i;
                self.open_selected(cx);
                break;
            }
        }
        cx.notify();
    }
}

// ---------------------------------------------------------------- helpers

/// Breaks a title into lines for `width` (in points) at `size`, the way a typesetter
/// would: only at spaces (so "(PR #3345)" or "owner/repo" never split), and with no word or
/// two left alone on the last (`title_lines`). The breaks are returned as newlines in place
/// of those spaces, so character positions do not change.
fn balance_title(text: &str, size: f32, width: f32, cx: &App) -> String {
    if width <= 0. || !text.contains(' ') {
        return text.to_string();
    }
    let measure =
        |s: &str| -> f32 { text_width_in(s, size, crate::theme::SANS, SUBJECT_WEIGHT, cx) };
    let words: Vec<&str> = text.split(' ').collect();
    let widths: Vec<f32> = words.iter().map(|w| measure(w)).collect();
    // A little slack: the italic tail and kerning make real lines slightly wider.
    let starts = title_lines(&widths, measure(" "), width * 0.97);
    let mut out = String::with_capacity(text.len());
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            out.push(if starts.contains(&i) { '\n' } else { ' ' });
        }
        out.push_str(word);
    }
    out
}

/// The first word of each line of a title whose words are `widths` wide, in `limit`: each
/// line filled, so no blank is left beside the title. When that leaves a last line under a
/// third of the room, the lines are about even instead, and no more of them.
fn title_lines(widths: &[f32], space: f32, limit: f32) -> Vec<usize> {
    // The lines at a given width, and how wide the last is.
    let fill = |limit: f32| -> (Vec<usize>, f32) {
        let mut starts = vec![0];
        let mut line = 0.;
        for (i, w) in widths.iter().enumerate() {
            let next = if line == 0. { *w } else { line + space + w };
            if next > limit && line > 0. {
                starts.push(i);
                line = *w;
            } else {
                line = next;
            }
        }
        (starts, line)
    };
    let (full, last) = fill(limit);
    if full.len() == 1 || last >= limit / 3. {
        return full;
    }
    // The narrowest width that still needs no more lines than that: balanced lines.
    let (mut lo, mut hi) = (limit * 0.4, limit);
    for _ in 0..14 {
        let mid = (lo + hi) / 2.;
        if fill(mid).0.len() <= full.len() {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    fill(hi).0
}

#[cfg(test)]
#[test]
fn a_title_fills_its_lines_unless_the_last_would_be_short() {
    // Ten words of 50 in 300: five on the first line, and as many on the second.
    assert_eq!(title_lines(&[50.; 10], 10., 300.), [0, 5]);
    // Eight: three on the last line are enough to leave the first full.
    assert_eq!(title_lines(&[50.; 8], 10., 300.), [0, 5]);
    // Six would leave one alone: three and three.
    assert_eq!(title_lines(&[50.; 6], 10., 300.), [0, 3]);
    assert_eq!(title_lines(&[50.; 3], 10., 300.), [0]);
}

/// An open email's subject: Geist in semibold, broken into lines by `balance_title`.
fn subject_title(text: impl IntoElement, size: f32, color: Hsla) -> Div {
    div()
        .font_family(crate::theme::SANS)
        .font_weight(SUBJECT_WEIGHT)
        .text_size(dp(size))
        .line_height(dp(subject_line(size)))
        .text_color(color)
        .child(text)
}

/// The weight of an open email's subject (`subject_title`).
const SUBJECT_WEIGHT: FontWeight = FontWeight::SEMIBOLD;

/// The height of a line of an open email's subject at `size`.
fn subject_line(size: f32) -> f32 {
    (size * 1.25).round()
}

/// The room at either side of a big centred title on an empty pane, when it wraps.
pub(crate) const EMPTY_SIDE: f32 = 48.;

/// The room between an empty pane's tile (`empty_tile`) and its title.
pub(crate) const EMPTY_TILE_GAP: f32 = 22.;

/// The room between an empty pane's big title and the line under it: little, so the two
/// read as one block (the title's and the line's own leading add to it).
pub(crate) const EMPTY_TITLE_GAP: f32 = 4.;

/// An empty pane's big title and the one line under it, `EMPTY_TITLE_GAP` apart: an empty
/// mailbox, the reader waiting for a conversation, the status screen.
fn empty_heading(title: impl IntoElement, line: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(dp(EMPTY_TITLE_GAP))
        .child(title)
        .child(line)
}

/// The tile over an empty pane's title: the pane's icon on a raised, rounded square, as
/// the reader shows while no conversation is open and an empty mailbox shows.
fn empty_tile(t: &Theme, name: &str) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(56.))
        .rounded(dp(16.))
        .bg(t.raised)
        .border_1()
        .border_color(t.border)
        .shadow(vec![shadow(t.shadow, 6., 18., -4.)])
        .child(icon(name, 24., t.text2))
}

/// The line under an empty pane's big title (`empty_heading`).
fn empty_line(line: impl IntoElement, color: Hsla) -> Div {
    div()
        .text_size(dp(15.))
        .line_height(dp(24.))
        .text_color(color)
        .child(line)
}

/// A big title: a page's, a sheet's or an empty pane's, in Geist semibold at `size`.
pub(crate) fn title_text(text: &str, size: f32, color: Hsla) -> Div {
    div()
        .font_family(crate::theme::SANS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(dp(size))
        .line_height(dp((size * 1.25).round()))
        .text_color(color)
        .child(text.to_string())
}

/// Shortens text to `max` characters with an ellipsis.
///
/// Used instead of GPUI's own ellipsis truncation, which in 0.2.2 can panic when the cut
/// lands inside a multi-byte character such as an emoji. The element still clips whatever
/// does not fit.
/// Two signatures for the sample account (whose id is ""): a short formatted one, the
/// default, and one in HTML with a logo, a table and colours.
fn sample_signatures(settings: &mut crate::settings::Settings) {
    let simple = settings.add_signature("");
    let studio = settings.add_signature("");
    for (id, name, html) in [
        (
            simple,
            "Work",
            "<div><b>Luan Gjokaj</b></div><div>UX Engineer &amp; Designer</div>\
             <div><a href=\"https://nimbra.me\">nimbra.me</a></div>",
        ),
        (
            studio,
            "Studio",
            "<table cellpadding=\"0\" cellspacing=\"0\"><tr>\
             <td style=\"padding-right:14px\"><img src=\"https://nimbra.me/icons/android-chrome-192x192.png\" alt=\"Nimbra logo\" width=\"48\" height=\"48\"></td>\
             <td style=\"border-left:2px solid #8b7cff;padding-left:14px\">\
             <div style=\"font-weight:600;color:#16151c\">Luan Gjokaj</div>\
             <div style=\"color:#6b6878\">Design, Nimbra Studio</div>\
             <div><a href=\"https://nimbra.me\">nimbra.me</a> · <a href=\"mailto:luan@example.com\">luan@example.com</a></div>\
             </td></tr></table>",
        ),
    ] {
        let Some(signature) = id
            .as_deref()
            .and_then(|id| settings.signatures.iter_mut().find(|s| s.id == id))
        else {
            continue;
        };
        signature.name = name.into();
        signature.html = crate::signature::clean(html);
    }
}

fn short(text: &str, max: usize) -> SharedString {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        format!("{}…", head.trim_end()).into()
    } else {
        head.into()
    }
}
/// The width of `text` on one line.
fn text_width(text: &str, size: f32, family: &'static str, cx: &App) -> f32 {
    text_width_in(text, size, family, FontWeight::NORMAL, cx)
}

/// How wide `ui::mono` draws `text`: its medium runs a little wider than what is measured.
fn mono_width(text: &str, cx: &App) -> f32 {
    (text_width(text, 11., crate::theme::MONO, cx) * 1.07).ceil()
}

/// As `text_width`, in `weight` (an open mailbox's name is drawn in medium).
///
/// Each character is laid out as drawing does, in the font that has it: Geist and the
/// serif have no Japanese, Chinese or Korean (nor the serif Cyrillic), and the system's
/// font that draws them is wider than the box a missing glyph would measure. Widths are
/// kept per character, so the cache stays as small as the characters ever shown.
pub(crate) fn text_width_in(
    text: &str,
    size: f32,
    family: &'static str,
    weight: FontWeight,
    cx: &App,
) -> f32 {
    // A character, its family, weight and size (as bits): its width.
    type Widths = HashMap<(char, &'static str, u32, u32), f32>;
    thread_local! {
        static WIDTHS: std::cell::RefCell<Widths> = Default::default();
    }
    let system = cx.text_system();
    let mut font = None;
    WIDTHS.with(|widths| {
        let mut widths = widths.borrow_mut();
        text.chars()
            .map(|c| {
                *widths
                    .entry((c, family, weight.0.to_bits(), size.to_bits()))
                    .or_insert_with(|| {
                        let font = *font.get_or_insert_with(|| {
                            system.resolve_font(&gpui::Font {
                                weight,
                                ..gpui::font(family)
                            })
                        });
                        f32::from(system.layout_width(font, px(size), c))
                    })
            })
            .sum()
    })
}
/// The mailboxes that are an inbox, one account's or every account's: Done archives there,
/// Snooze and Move to take the thread out.
fn inbox_like(view: View) -> bool {
    nimbra_core::listing::inbox_like(view)
}

/// A stable number per mailbox, for element ids (the one its store record goes by).
fn view_key(view: View) -> usize {
    nimbra_core::listing::view_number(view)
}

fn card(t: &Theme) -> Div {
    div()
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
        .rounded(dp(12.))
}

// ---------------------------------------------------------------- panes

impl Nimbra {
    /// Shown in place of the mail panes while signed out, signing in, loading or failed.
    fn status_screen(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let servers = self.servers_of(&self.account_id);
        let own_servers = self.own_servers();
        let jmap = self.kind_of(&self.account_id) == Some(AccountKind::Jmap);
        let jmap_password = jmap && self.jmap_password(&self.account_id);
        let gmail_password = servers.is_some_and(|s| s.is_gmail());
        let microsoft = self.is_microsoft(&self.account_id);
        // No account yet, while Google's sign-in is closed to new accounts: Gmail comes in
        // with an app password (`add_account::GOOGLE_SIGN_IN_FOR_NEW`).
        let first_gmail = !add_account::GOOGLE_SIGN_IN_FOR_NEW && self.settings.accounts.is_empty();
        let (title, message, action): (SharedString, SharedString, Option<SharedString>) =
            match &self.status {
                Status::SignedOut if microsoft => (
                    t!("app-status-sign-in-again"),
                    t!("app-status-microsoft-ended"),
                    Some(t!("app-status-sign-in")),
                ),
                Status::SigningIn if microsoft => (
                    t!("app-status-waiting-microsoft"),
                    t!("app-status-finish-in-browser"),
                    None,
                ),
                Status::SignedOut if gmail_password => (
                    t!("app-status-sign-in-again"),
                    t!("app-status-google-app-password"),
                    Some(t!("app-status-sign-in")),
                ),
                Status::SignedOut if jmap_password => (
                    t!("app-status-sign-in-again"),
                    t!("app-status-jmap-password"),
                    Some(t!("app-status-sign-in")),
                ),
                Status::SignedOut if jmap => (
                    t!("app-status-sign-in-again"),
                    t!("app-status-jmap-token"),
                    Some(t!("app-status-sign-in")),
                ),
                Status::SignedOut if own_servers => (
                    t!("app-status-sign-in-again"),
                    t!("app-status-own-servers"),
                    Some(t!("app-status-sign-in")),
                ),
                Status::SignedOut if first_gmail => (
                    t!("app-status-connect"),
                    t!("app-status-first-gmail"),
                    Some(t!("app-status-add-gmail")),
                ),
                Status::SignedOut => (
                    t!("app-status-connect"),
                    t!("app-status-google"),
                    Some(t!("app-status-connect-gmail")),
                ),
                Status::SigningIn => (
                    t!("app-status-waiting-google"),
                    t!("app-status-finish-in-browser"),
                    None,
                ),
                Status::Failed(reason) => (
                    t!("app-status-failed"),
                    reason.clone(),
                    Some(t!("app-status-try-again")),
                ),
                _ if self.waiting_for_keychain() => {
                    (t!("app-status-waiting-secrets"), keychain_waiting(), None)
                }
                _ => (
                    t!("app-status-fetching"),
                    self.busy_note()
                        .unwrap_or_else(|| t!("app-status-few-seconds")),
                    None,
                ),
            };
        // The first thing a new user sees (signed out, no account yet): the icon, and the
        // screen coming in one part after another.
        let welcome = self.status == Status::SignedOut && self.settings.accounts.is_empty();
        // On it, the providers' cards (Add account's), in place of a button that opens them.
        let layout = StatusLayout::at(self.status_width());
        // The cards' column: 560 wide, or the pane's width less its sides in a narrow tile
        // (a definite width: one in percent left them as wide as their words).
        let column = (self.status_width() - 2. * layout.side).clamp(0., 560.);
        let cards = welcome
            .then(|| self.welcome_choices(t, column, cx))
            .flatten();
        let message = if cards.is_some() {
            t!("app-welcome-private")
        } else {
            message
        };
        let action = action.filter(|_| cards.is_none());
        let motion = welcome && !crate::system::reduces_motion();
        // A new user's very first look: a hello with the animation (once, ever).
        if welcome && !self.settings.welcomed {
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| this.play_welcome(cx)).ok();
            })
            .detach();
        }
        let enter = |part: usize, element: AnyElement| -> AnyElement {
            if motion {
                welcome_entrance(part, element)
            } else {
                element
            }
        };
        let icon = welcome.then(|| enter(0, welcome_icon(t, motion, layout.welcome_icon())));
        // Narrow (a tiling window manager's tile): the buttons one above the other, as wide
        // as each other; a little wider, side by side and wrapping when they must.
        let stacked = !welcome && StatusLayout::at(self.status_width()).stacked;
        let action_row = action.map(|label| {
            div()
                .when(welcome, |d| d.pt(dp(10.)))
                .flex()
                .gap(dp(8.))
                .when(!welcome, |d| d.flex_wrap().justify_center())
                .when(stacked, |d| d.flex_col().w_full().max_w(dp(280.)))
                .child(crate::ui::glow(
                    button(t, ButtonKind::Primary, &label, None)
                        .when(stacked, |d| d.justify_center())
                        .id("status-action")
                        .a11y_button(label.clone())
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if matches!(this.status, Status::Failed(_)) {
                                this.try_again(cx);
                            } else if first_gmail && this.status == Status::SignedOut {
                                this.open_account_sheet_for_gmail(cx);
                            } else {
                                this.sign_in(cx);
                            }
                        })),
                    "status-action",
                    true,
                ))
                // Signed out of Gmail (or never in): any other address works too.
                .when(self.status == Status::SignedOut && !own_servers, |d| {
                    d.child(
                        button(
                            t,
                            ButtonKind::Secondary,
                            &t!("app-status-other-address"),
                            None,
                        )
                        .when(stacked, |d| d.justify_center())
                        .id("status-other")
                        .a11y_button(t!("app-status-other-address"))
                        .press_soft()
                        .on_click(
                            cx.listener(|this, _, _, cx| this.open_account_sheet_for_address(cx)),
                        ),
                    )
                })
                .into_any_element()
        });
        // Under Add Gmail: Google's own sign-in, for a Google account that used it before
        // (it takes no new place under Google's cap). While it waits on Google: a way out,
        // as Google's page can be a dead end (its cap reached) that never comes back.
        let (dim, bright, accent) = (t.text3, t.text, t.violet);
        type OnClick = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>;
        let quiet_link =
            |id: &'static str, lead: SharedString, label: SharedString, on_click: OnClick| {
                div()
                    .pt(dp(4.))
                    .flex()
                    .gap(dp(4.))
                    .text_size(dp(13.))
                    .text_color(dim)
                    .child(lead)
                    .child(
                        div()
                            .id(id)
                            .role(gpui::Role::Link)
                            .aria_label(label.clone())
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(accent)
                            .cursor_pointer()
                            .hover(move |s| s.text_color(bright).underline())
                            .child(label)
                            .on_click(on_click),
                    )
                    .into_any_element()
            };
        let google_link =
            (first_gmail && self.config.is_some() && cards.is_none()).then(|| match self.status {
                Status::SignedOut => quiet_link(
                    "status-google",
                    t!("app-google-before"),
                    t!("app-use-google-sign-in"),
                    Box::new(cx.listener(|this, _, _, cx| this.sign_in(cx))),
                ),
                Status::SigningIn => quiet_link(
                    "status-app-password",
                    t!("app-google-stuck"),
                    t!("app-use-app-password"),
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.status = Status::SignedOut;
                        this.open_account_sheet_for_gmail(cx);
                    })),
                ),
                _ => div().into_any_element(),
            });
        if welcome {
            // Centred in the pane while it fits; in a short or narrow tile it scrolls, the
            // icon and title step down and the cards take the width there is.
            let content = div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(dp(14.))
                // A title too long for one line wraps centred, clear of the pane's edges.
                .px(dp(layout.side))
                .text_center()
                .children(icon)
                .child(empty_heading(
                    enter(
                        1,
                        title_text(&title, layout.welcome_title(), t.text).into_any_element(),
                    ),
                    enter(
                        2,
                        empty_line(message, t.text2)
                            .max_w(dp(560.))
                            .text_center()
                            .into_any_element(),
                    ),
                ))
                .children(action_row.map(|row| enter(3, row)))
                .children(cards.map(|cards| {
                    enter(
                        3,
                        div()
                            .pt(dp(10.))
                            .w_full()
                            .min_w(dp(0.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(cards)
                            .into_any_element(),
                    )
                }))
                .children(google_link.map(|link| enter(4, link)));
            div()
                .id("status-welcome")
                .debug_selector(|| "status-welcome".into())
                .relative()
                .flex_1()
                .min_w(dp(0.))
                .h_full()
                .overflow_hidden()
                .bg(t.surface)
                .child(
                    div()
                        .id("status-welcome-scroll")
                        .absolute()
                        .inset_0()
                        .overflow_y_scroll()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .w_full()
                                .min_h(gpui::relative(1.))
                                .py(dp(32.))
                                .child(div().flex_1())
                                .child(content)
                                .child(div().flex_1()),
                        ),
                )
                .into_any_element()
        } else {
            self.status_pane(
                t,
                title,
                message,
                self.status_hero(t),
                action_row,
                google_link,
            )
            .into_any_element()
        }
    }

    /// The pane's width, for the status screen's layout (`StatusLayout`): the window's,
    /// less the room the sidebar takes (there is no list on this screen).
    fn status_width(&self) -> f32 {
        self.frame.map_or(f32::MAX, |f| {
            from_screen(f.size.width) - self.sidebar_width(0.) - self.ask_room()
        })
    }

    /// The status screen's tile: who it signs in with (Google's or Microsoft's logo), or
    /// what it is doing (a key for a password or token, the alert on a failure, a lock
    /// while it waits for the keyring, the inbox while it fetches), with a turning badge
    /// while it waits on something.
    fn status_hero(&self, t: &Theme) -> StatusHero {
        let microsoft = self.is_microsoft(&self.account_id);
        let jmap = self.kind_of(&self.account_id) == Some(AccountKind::Jmap);
        let google = !microsoft && !jmap && !self.own_servers();
        let glyph = |name: &'static str, color: Hsla| StatusHero {
            face: StatusFace::Icon(name),
            color,
            busy: false,
        };
        let logo = |face: StatusFace| StatusHero {
            face,
            color: t.violet,
            busy: false,
        };
        match &self.status {
            Status::SignedOut | Status::SigningIn => {
                let mut hero = if microsoft {
                    logo(StatusFace::Microsoft)
                } else if google {
                    logo(StatusFace::Google)
                } else {
                    glyph("key", t.violet)
                };
                hero.busy = self.status == Status::SigningIn;
                hero
            }
            Status::Failed(_) => glyph("alert", t.amber),
            _ if self.waiting_for_keychain() => StatusHero {
                busy: true,
                ..glyph("lock", t.violet)
            },
            _ => StatusHero {
                busy: true,
                ..glyph("inbox", t.violet)
            },
        }
    }

    /// The status screen past the welcome: as an empty Space's pane, a wash and a glowing
    /// tile over the headline and its line, then what to do. It fits any width a tiling
    /// window manager gives it: the tile and headline step down, the buttons stack, and
    /// the pane scrolls when it is shorter than what it holds.
    fn status_pane(
        &self,
        t: &Theme,
        title: SharedString,
        message: SharedString,
        hero: StatusHero,
        action_row: Option<AnyElement>,
        google_link: Option<AnyElement>,
    ) -> impl IntoElement {
        let layout = StatusLayout::at(self.status_width());
        let (side, radius, glyph, title_size) = if layout.small {
            (56., 18., 26., 19.)
        } else {
            (72., 22., 32., 22.)
        };
        let color = hero.color;
        let face = match hero.face {
            StatusFace::Icon(name) => (
                empty_space::Face::Tinted,
                icon(name, glyph, empty_space::hero_ink(color)).into_any_element(),
            ),
            StatusFace::Google => (
                empty_space::Face::Raised,
                gpui::img(add_account::GOOGLE_LOGO.clone())
                    .size(dp(glyph))
                    .into_any_element(),
            ),
            StatusFace::Microsoft => (
                empty_space::Face::Raised,
                add_account::microsoft_logo((glyph / 2.).floor() - 1.).into_any_element(),
            ),
        };
        let badge = hero.busy.then(|| {
            div()
                .absolute()
                .right(dp(-6.))
                .bottom(dp(-6.))
                .size(dp(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(t.raised)
                .border_1()
                .border_color(t.border_strong)
                .shadow(vec![shadow(
                    c(0x000000, if t.dark { 0.35 } else { 0.12 }),
                    4.,
                    12.,
                    -2.,
                )])
                .child(crate::ui::spinning(
                    icon("loader-circle", 13., t.text2),
                    Duration::from_millis(1100),
                ))
        });
        let tile = empty_space::hero_tile(t, color, (side, radius), !layout.small, face.0, face.1)
            .children(badge);
        // The wash: from the top, gone at 55% of the height.
        let wash = div().absolute().inset_0().bg(gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(color.opacity(if t.dark { 0.05 } else { 0.10 }), 0.),
            gpui::linear_color_stop(color.opacity(0.), 0.55),
        ));
        let heading = title_text(&title, title_size, t.text)
            .id("status-title")
            .role(gpui::Role::Heading)
            .aria_level(1)
            .aria_label(title.clone())
            .max_w(dp(STATUS_COLUMN))
            .text_center();
        let line = empty_line(message.clone(), t.text2)
            .id("status-line")
            .role(gpui::Role::Paragraph)
            .aria_label(message)
            .max_w(dp(STATUS_COLUMN))
            .text_center();
        let content = div()
            .debug_selector(|| "status-content".into())
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .px(dp(layout.side))
            .child(tile)
            .child(div().h(dp(if layout.small { 20. } else { 26. })))
            .child(heading)
            .child(div().h(dp(8.)))
            .child(line)
            .children(action_row.map(|row| {
                div()
                    .pt(dp(if layout.small { 20. } else { 26. }))
                    .w_full()
                    .flex()
                    .justify_center()
                    .child(row)
            }))
            .children(google_link);
        div()
            .id("status-pane")
            .debug_selector(|| "status-pane".into())
            .relative()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .overflow_hidden()
            .bg(t.surface)
            .child(wash)
            .child(
                div()
                    .id("status-scroll")
                    .absolute()
                    .inset_0()
                    .overflow_y_scroll()
                    .child(
                        // At least the pane's height, the content centred in it; taller
                        // than the pane, it scrolls from the top.
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .w_full()
                            .min_h(gpui::relative(1.))
                            .py(dp(40.))
                            .child(div().flex_1())
                            .child(content)
                            .child(div().flex_1()),
                    ),
            )
    }
}

/// What the status screen's tile shows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum StatusFace {
    Icon(&'static str),
    Google,
    Microsoft,
}

/// The status screen's tile: its face, its colour (the halo and the wash), and whether a
/// turning badge says it waits on something.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StatusHero {
    face: StatusFace,
    color: Hsla,
    busy: bool,
}

/// The widest the status screen's headline and line get.
const STATUS_COLUMN: f32 = 460.;

/// How the status screen is laid out at a pane's width (design points).
#[derive(Clone, Copy, Debug, PartialEq)]
struct StatusLayout {
    /// The tile and the headline at their smaller size.
    small: bool,
    /// The buttons one above the other, as wide as the column.
    stacked: bool,
    /// The least room at the pane's sides.
    side: f32,
}

impl StatusLayout {
    /// The welcome's app icon: smaller in a narrow pane.
    fn welcome_icon(self) -> f32 {
        if self.stacked {
            80.
        } else if self.small {
            96.
        } else {
            112.
        }
    }

    /// The welcome's title: smaller in a narrow pane.
    fn welcome_title(self) -> f32 {
        if self.stacked {
            24.
        } else if self.small {
            28.
        } else {
            34.
        }
    }

    fn at(width: f32) -> Self {
        StatusLayout {
            small: width < 480.,
            stacked: width < 380.,
            side: if width < 380. {
                20.
            } else {
                EMPTY_SIDE.min(width / 10.)
            },
        }
    }
}

/// How long the welcome screen takes to come in, and how far apart its parts start.
const WELCOME_IN: Duration = Duration::from_millis(2000);
const WELCOME_PART: f32 = 0.12;
/// One part's own rise, as a share of `WELCOME_IN`.
const WELCOME_RISE: f32 = 0.6;

/// A part of the welcome screen rising into place and fading in, after the ones above it.
fn welcome_entrance(part: usize, element: AnyElement) -> AnyElement {
    div()
        .relative()
        .child(element)
        .with_animation(
            ("welcome-in", part),
            Animation::new(WELCOME_IN),
            move |d, delta| {
                let start = part as f32 * WELCOME_PART;
                let local = ((delta - start) / WELCOME_RISE).clamp(0., 1.);
                // Ease out (cubic): it rises from a little way down and settles gently,
                // fading in on a slower curve (smoothstep) so it never flashes up.
                let eased = 1. - (1. - local).powi(3);
                let shown = local * local * (3. - 2. * local);
                d.opacity(shown).top(dp(24. * (1. - eased)))
            },
        )
        .into_any_element()
}

/// The app icon over a soft glow that slowly breathes (still when the Mac asks for less
/// motion).
fn welcome_icon(t: &Theme, motion: bool, size: f32) -> AnyElement {
    let scale = size / 112.;
    let image = gpui::img(if t.dark {
        settings_window::APP_ICON_DARK.clone()
    } else {
        settings_window::APP_ICON.clone()
    })
    .size_full();
    let glow = move |level: f32| {
        shadow(
            c(crate::theme::primary().0, 0.28 + 0.2 * level),
            16. * scale,
            (40. + 16. * level) * scale,
            -8. * scale,
        )
    };
    let icon = div()
        .size(dp(size))
        .rounded(dp(size / 4.))
        .shadow(vec![glow(0.)])
        .child(image);
    let icon = if motion {
        icon.with_animation(
            "welcome-glow",
            Animation::new(Duration::from_millis(4200)).repeat(),
            move |d, delta| {
                // Up and down once a cycle, smoothly.
                let level = 0.5 - 0.5 * (delta * std::f32::consts::TAU).cos();
                d.shadow(vec![glow(level)])
            },
        )
        .into_any_element()
    } else {
        icon.into_any_element()
    };
    div().pb(dp(10.)).child(icon).into_any_element()
}

impl Render for Nimbra {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !cx.has_active_drag() {
            self.dragged_from = None;
        }
        // How long frames take, with `NIMBRA_FRAMES=1` (`frames.rs`).
        crate::frames::begin();
        // How long a switch of accounts took to draw the account's list (`switch_account`).
        if self.status == Status::Ready
            && let Some(began) = self.switch_began.take()
        {
            eprintln!(
                "nimbra: account switch drawn in {:.1} ms",
                began.elapsed().as_secs_f64() * 1000.0
            );
        }
        // A reader card left behind by another thread or a new message stops its request.
        self.with_held(|this| this.ai_card_follow(cx));
        // Another conversation opens at its top, not where the last one was scrolled to.
        self.reader_follow();
        // Before anything is built: whether to build what only a screen reader needs.
        crate::a11y::note_listening(window);
        // The main window's own composer (`desk.rs`), whichever window has the keyboard.
        let main = self.on_desk(None, cx, |this, cx| this.render_main(window, cx));
        // A dragged card lands or flies back over everything once let go (`glide.rs`).
        let root = div()
            .size_full()
            // Its last pixels at a fractional scale (`ui::backdrop`).
            .children(crate::ui::backdrop(self.theme().surface))
            .child(main)
            // Attachments let go where nothing in the window took them: maybe over a draft's
            // own window (`drop_dragged_files`).
            .on_drop(
                cx.listener(|this, dragged: &attachments_out::DraggedFile, window, cx| {
                    this.dragging_files = None;
                    this.drop_dragged_files(dragged, window, cx)
                }),
            )
            // Dragged past the window's edge, its card goes rather than stay at the edge.
            .on_drag_move(
                |e: &gpui::DragMoveEvent<attachments_out::DraggedFile>, window, cx| {
                    if e.drag(cx)
                        .left_window(e.event.position, window.viewport_size())
                    {
                        window.refresh();
                    }
                },
            )
            // Let go past the window's edge, still Nimbra's drag (over a draft's window):
            // no element of the window hears that drop.
            .on_mouse_up_out(
                gpui::MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if let Some(dragged) = this.dragging_files.take()
                        && cx.has_active_drag()
                    {
                        this.drop_dragged_files(&dragged, window, cx)
                    }
                }),
            )
            .child(crate::glide::layer(window))
            // Its own frame where the desktop draws none (`csd`).
            .children(crate::csd::frame(
                window,
                &self.theme(),
                false,
                crate::close_main_window,
            ))
            .children(crate::frames::marker());
        crate::frames::built();
        crate::csd::window(window, &self.theme(), root)
    }
}

impl Nimbra {
    fn render_main(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // The window the notices are attached to (`popup::enter`), and its display, which
        // they open on as they are placed by its frame.
        crate::popup::note_main(window);
        self.display = crate::popup::display_of(window, cx);
        crate::ui::note_main_display(self.display);
        // A window that only moves is not drawn again (GPUI, `Window::bounds_changed`), so
        // its frame and display are kept here too: the Undo pill opens at once, before the
        // next frame, and placed by the old ones it showed off its window after a move to
        // another screen.
        if self._placement.is_none() {
            self._placement = Some(cx.observe_window_bounds(window, |this, window, cx| {
                this.frame = Some(crate::csd::content_bounds(window));
                let display = crate::popup::display_of(window, cx);
                if display != this.display {
                    crate::ui::note_main_display(display);
                    // Another screen: the size picked may fit now, or no longer.
                    this.refit_zoom(cx);
                }
                this.display = display;
                // The desktop picture stays where it is on screen (`wallpaper_windows`).
                #[cfg(target_os = "windows")]
                if !crate::display_prefs::opaque_sidebar() {
                    this.notify_sidebar(cx);
                }
            }));
        }
        // Its panes, as views of their own (`panes.rs`): before anything below asks for a
        // frame for one of them.
        let panes = self
            .panes
            .get_or_insert_with(|| panes::Panes::new(cx))
            .clone();
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        self.fit_panes(window, cx);
        if self._stop_lost.is_none() {
            self._stop_lost = Some(cx.on_focus_lost(window, |this, window, cx| {
                if window.focused(cx).is_some_and(|f| {
                    this.reader_stops.owns(&f)
                        || this.subscriptions.stops.owns(&f)
                        || this.owns_note_field(&f, cx)
                        || this.ask_owns(&f, cx)
                }) {
                    window.focus(&this.focus, cx);
                }
            }));
        }
        if self._activation.is_none() {
            self._activation = Some(cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.front = None;
                    #[cfg(target_os = "macos")]
                    crate::notify::refresh_settings();
                    this.apple_contacts_activated(cx);
                    // Back from another device or Gmail on the web: a draft open here may
                    // have been sent or deleted there.
                    this.recheck_drafts(cx);
                    this.question_takes_keys(cx);
                    this.read_settings_file(cx);
                } else {
                    this.write_settings_file(false, cx);
                }
            }));
            // After the first frame: nothing of it waits on the Keychain or Contacts.
            let this = cx.weak_entity();
            window.on_next_frame(move |_, cx| {
                this.update(cx, |this, cx| this.start_apple_contacts(cx))
                    .ok();
            });
        }
        if std::mem::take(&mut self.more_on_start) {
            cx.defer_in(window, |this, window, cx| {
                this.toggle_menu(Menu::More, window, cx)
            });
        }
        if let Some(opens) = self.grouped_on_start.take() {
            // Once the list and the message are drawn: a menu opens at what it is for.
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                this.update_in(cx, |this, _, cx| this.open_on_start(opens, cx))
                    .ok();
            })
            .detach();
        }
        if std::mem::take(&mut self.quick_on_start) {
            cx.defer_in(window, |this, window, cx| {
                this.toggle_menu(Menu::Quick, window, cx)
            });
        }
        if std::mem::take(&mut self.person_on_start) {
            cx.defer_in(window, |this, window, cx| this.open_person(0, window, cx));
        }
        if std::mem::take(&mut self.queue_toast_on_start)
            && let Some(job) = self.jobs.first()
        {
            cx.defer_in(window, move |this, _, cx| {
                this.jobs.fresh = Some(job);
                this.offer_undo(SharedString::default(), cx);
            });
        }
        if std::mem::take(&mut self.queue_on_start) {
            cx.defer_in(window, |this, window, cx| {
                this.toggle_menu(Menu::Queue, window, cx)
            });
        }
        if std::mem::take(&mut self.shortcuts_on_start) {
            cx.defer_in(window, |this, _, cx| this.open_shortcuts(cx));
        }
        self.save_place(cx);
        self.keep_welcome_choices(cx);
        if let Some(hours) = self.snooze_on_start.take() {
            cx.defer_in(window, move |this, window, cx| {
                let mode = if hours {
                    let today = chrono::Local::now().date_naive();
                    snooze_menu::Mode::Calendar(
                        chrono::Datelike::with_day(&today, 1).unwrap_or(today),
                        true,
                    )
                } else {
                    snooze_menu::Mode::List
                };
                this.open_snooze_in(None, mode, false, window, cx)
            });
        }
        if let Some(date) = self.send_later_on_start.take() {
            cx.defer_in(window, move |this, window, cx| {
                let mode = if date {
                    let today = chrono::Local::now().date_naive();
                    snooze_menu::Mode::Calendar(
                        chrono::Datelike::with_day(&today, 1).unwrap_or(today),
                        false,
                    )
                } else {
                    snooze_menu::Mode::List
                };
                this.open_send_later_in(mode, window, cx)
            });
        }
        // The main window's desk follows it having the keyboard (`desk.rs`).
        if !self.desk_watch.iter().any(|(key, _)| key.is_none()) {
            self.watch_desk(window, None, cx);
        }
        // A window with a message being written in it closed: the message is closed as
        // the window was (its draft kept), and its desk goes.
        self.sweep_desks(cx);
        let composing_elsewhere = self.compose.is_some() && self.compose_host.is_some();
        if !composing_elsewhere {
            self.follow_modal(window, cx);
        }
        if !composing_elsewhere && let Some(focus) = self.pending_focus.take() {
            self.apply_focus(&focus, window, cx);
        }
        // The keyboard never stays with nothing: an email clicked has it, and when another
        // conversation opens its view goes or is hidden (letting go of its focus, `wpe`),
        // and with it what had the keyboard; the window would then take no key until
        // clicked again. The app's own view takes it back.
        if !composing_elsewhere && window.focused(cx).is_none() {
            let focus = self.focus.clone();
            self.apply_focus(&focus, window, cx);
        }
        if let Some(after) = self.palette_after.take() {
            cx.defer_in(window, move |this, window, cx| after(this, window, cx));
        }
        let t = self.theme();
        let viewport = crate::csd::content_size(window);
        let viewport = (from_screen(viewport.width), from_screen(viewport.height));
        // The floating composer needs a concrete position before it can be dragged: where
        // the last one was left (`composer_place.rs`), or centred near the top. Docked, the
        // card is not drawn and keeps its own height.
        let kept = self
            .composer_place
            .card_in(viewport, COMPOSER_MIN)
            .filter(|_| !self.compose_docked());
        let floating = !composing_elsewhere && !self.compose_docked();
        if let Some(composer) = &mut self.compose
            && composer.position.is_none()
            && !composing_elsewhere
        {
            if let Some((x, y, w, h)) = kept {
                composer.position = Some((x, y));
                composer.size = (w, h);
            } else {
                composer.size = fit_card(composer.size, viewport);
                composer.position = Some((
                    ((viewport.0 - composer.size.0) / 2.).max(0.),
                    96f32.min(viewport.1 - composer.size.1).max(0.),
                ));
            }
        }
        // Never larger than the window, which may have narrowed since it opened (a tiling
        // window manager, the window dragged smaller), nor left out of it further than a
        // drag may take it (`drag_composer`).
        if let Some(composer) = &mut self.compose
            && floating
            && composer.grab.is_none()
            && let Some((x, y)) = composer.position
        {
            let size = fit_card(composer.size, viewport);
            let at = (
                x.min(viewport.0 - 80.).max(80. - size.0),
                y.min(viewport.1 - 60.).max(0.),
            );
            if size != composer.size || at != (x, y) {
                composer.size = size;
                composer.position = Some(at);
            }
        }
        // Measure the display's frame interval from back-to-back frames (an animation keeps
        // them coming), smoothed; long gaps between idle frames are ignored.
        let now = std::time::Instant::now();
        let mut since_last = 0.;
        if let Some(last) = self.last_frame {
            let dt = now.duration_since(last).as_secs_f32();
            since_last = dt;
            if (0.004..0.035).contains(&dt) {
                let smooth = self.frame_interval.get() * 0.8 + dt * 0.2;
                self.frame_interval.set(smooth);
            }
        }
        self.last_frame = Some(now);
        self.roll_day(cx);
        self.pictures.drain_dropped(window);
        self.file_pictures.drain_dropped(window);
        self.with_held(|this| this.sync_html_view(window, cx));
        self.mail_views.settle_link(window, cx);
        // An email kept for a return goes with its account.
        let (shown, settings) = (&self.account_id, &self.settings);
        self.mail_views
            .keep_left_of(|id| id == shown || settings.on_accounts().any(|a| a.id == id));
        if !composing_elsewhere {
            self.sync_editor(window, cx);
        }
        // Nothing to suggest any more (or no composer): the suggestions' window goes. Only
        // while this window has the keyboard: another's composer may be suggesting.
        if self.suggest_window.is_some()
            && self.desk_focus.is_none()
            && !self
                .compose
                .as_ref()
                .is_some_and(|c| c.suggest.as_ref().is_some_and(|s| !s.people.is_empty()))
        {
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| this.sync_suggestions(cx)).ok();
            })
            .detach();
        }
        // A new message (or none): show it in its window, after this frame. Only while
        // Nimbra is the app in use and its window is out: the pill floats above every app,
        // so one from a background check would land on top of whatever else is in use.
        // It waits until then, and goes away meanwhile; so it does under the Add account
        // sheet, whose buttons it would cover.
        let seen = crate::integration::app_is_active()
            && crate::blur::is_visible(window)
            && !self.account_sheet_over_main();
        let notice = self.notice.clone().filter(|_| seen);
        let mut standing = self.standing_failures();
        standing.retain(|_| seen);
        let changed = !standing
            .iter()
            .map(|(text, _)| text)
            .eq(&self.standing_shown);
        if changed || notice != self.notice_shown {
            let room = from_screen(window.bounds().size.width);
            let dismiss = t!("actions-menu-dismiss");
            let toast = |text: &SharedString, action| {
                Toast::with_action(text, action, &dismiss, room, window.text_system())
            };
            let under = changed.then(|| {
                self.standing_shown = standing.iter().map(|(text, _)| text.clone()).collect();
                standing
                    .into_iter()
                    .map(|(text, action)| (text.clone(), toast(&text, action)))
                    .collect()
            });
            // The notice stands on them, so it moves with them.
            self.notice_shown = notice.clone();
            let action = self
                .notice_action
                .as_ref()
                .filter(|(text, _)| notice.as_ref() == Some(text))
                .map(|(_, action)| action.clone());
            let over = notice.as_ref().map(|text| toast(text, action));
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| {
                    if let Some(under) = under {
                        this.sync_standing(under, cx);
                    }
                    this.sync_notice_window(over, cx);
                })
                .ok();
            })
            .detach();
        }
        // Empty, with more out there that did not come: asked again in a while.
        self.tend_unlisted(cx);
        self.tend_groups(cx);
        // After what tends the mail: from here on it is only drawn.
        self.keep_groups_for_frame(cx);
        // Infinite list: the next page starts loading a few screens before the end of the
        // list (or straight away when the list does not fill the pane yet), and one page is
        // kept ahead: a page that lands within that reach asks for the next one. A check
        // running meanwhile does not hold it up (`load_more` drops a page it outdated).
        // Not under a folded Everything else (`in_sections`): its rows are not shown. Nor under
        // Unread with nothing unread: its list never fills, and every page would load. Nor
        // from the server under a date folded at the end, which would load all of it.
        let seeking = self.seeking_unread();
        if self.more_to_list()
            && !self.unread_empty()
            && !self.loading_page()
            && (seeking || !(self.in_sections() && self.folded_away(list::Section::Rest)))
            && (seeking || !self.ends_folded())
            && (seeking
                || !self.list_laid_out()
                || self.page_near()
                || self.next_page_coming()
                || self.selecting_all.is_some())
        {
            // Decided once this frame is laid out: until then a list that has just arrived
            // has no height, and it would look as if its end were in view.
            let this = cx.weak_entity();
            window.on_next_frame(move |_, cx| {
                this.update(cx, |this, cx| {
                    // Select all picks each page as it lands, and asks for the next.
                    let selecting = this.keep_selecting_all(cx);
                    if selecting
                        || this.page_near()
                        || this.next_page_coming()
                        || this.seeking_unread()
                    {
                        this.load_more(cx);
                    }
                })
                .ok();
            });
        }
        // The loading lines fade out when what they waited for is there, instead of
        // vanishing.
        let zero_waiting_now = !self.any_visible() && self.zero_while_loading();
        let checking = (self.shows_checking() || self.searching_here() || self.holding_unlisted())
            && !self.pull_hold
            && self.pull == 0.;
        let reading = self.reader_loading();
        let searching = self.finder_open && self.finder_coming.server;
        let at = [
            self.zero_line.update(zero_waiting_now),
            self.checking_line.update(checking),
            self.reader_line.update(reading),
            self.finder_line.update(searching),
        ]
        .into_iter()
        .flatten()
        .min();
        crate::ui::redraw_at(at, &mut self.line_timer, cx);
        self.frame = Some(crate::csd::content_bounds(window));
        // The update's progress stays on screen while Nimbra is the app in use. Asked of the
        // app, not of its key window: opening or clicking the card itself moves the key
        // window for a moment, and the card would close under the pointer, then reopen.
        // An update first; else a new account's first sync.
        let shown = self
            .update_progress
            .clone()
            .map(menus::Pill::Update)
            .or_else(|| self.first_sync_pill())
            .or_else(|| self.cooldown_pill())
            .filter(|_| crate::integration::app_is_active());
        // As big as the notice it turns into once the update is ready, so that notice takes
        // its place exactly.
        // Every stage is that size, so the card changes in place from one to the next
        // (checking, downloading, ready or up to date) rather than going and coming back.
        let placed = shown.as_ref().map(|p| {
            let room = from_screen(window.bounds().size.width);
            let version = match p {
                menus::Pill::Update(p) => p.version.as_str(),
                // As wide as an update's: the same card in the same place.
                menus::Pill::FirstSync { .. } | menus::Pill::Cooldown { .. } => "0.0.00",
            };
            let cards = [(
                system_events::update_notice(version),
                t!("actions-menu-restart"),
            )];
            // Linux may offer the version with an Update button instead: the card fits both.
            #[cfg(target_os = "linux")]
            let cards = [
                cards[0].clone(),
                (
                    system_events::available_notice(version),
                    t!("actions-menu-update"),
                ),
            ];
            let mut size = toast::fitting(&cards, room, window.text_system());
            // Wider for all of why an account is held back, and taller by its line.
            if let menus::Pill::Cooldown { account, .. } = p {
                let why = t!("app-cooldown-card", account = account.as_str());
                let why = toast::fitting(&[(why, "".into())], room, window.text_system());
                size = (size.0.max(why.0), size.1 + menus::COOLDOWN_LINE);
            }
            UpdatePlace {
                frame: self.popup_frame(window.bounds(), cx),
                dark: self.dark,
                size,
            }
        });
        let pushed = self
            .update_window
            .as_ref()
            .and_then(|floating| floating.read(cx).map(|pill| pill.progress.clone()));
        if !menus::UpdatePlace::holds(self.update_window_for, placed) || shown != pushed {
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| this.sync_update_window(shown, placed, cx))
                    .ok();
            })
            .detach();
        }
        if self.pull_hold && !self.fetching() {
            self.pull_hold = false;
            self.pull_done = true;
            // Close from wherever the strip is right now, so a fast refresh does not jump.
            let now = self
                .pull_anim
                .map_or(PULL_REST, |(from, to, start)| settle(from, to, start));
            self.pull_anim = Some((now, 0., std::time::Instant::now()));
            self.pull_gen += 1;
        }
        self.watch_edge(window, cx);
        self.settle_unread(cx);
        let place = self.sidebar_place(0.);
        if place.is_none() {
            // Nothing see-through to blur behind (`erase::sidebar` says where it is).
            window.set_background_blur_bounds(gpui::Bounds::default());
        }
        // 1 while the sidebar floats, down to 0 as it docks.
        let afloat = place.map_or(0., |place| place.inset / FLOAT_INSET);
        // The traffic lights travel with the sidebar (the inset is macOS's, the sidebar's
        // place is design points).
        crate::autohide::place_traffic_lights(window, place.map(|place| 18. + place.x * zoom()));
        if self.peek.moving() || self.sidebar_sliding() {
            window.request_animation_frame();
        }
        // Files says itself what it has none of, under its filters, and so does Unread.
        // Looking for the unread further down, the list shows, with its filters and the rows
        // still to come.
        let empty = !self.any_visible()
            && !self.in_files()
            && !self.seeking_unread()
            && !self.unread_empty();
        // An inbox known to be empty, checked again: the sky, waiting.
        // Also while it opens to what was empty last time.
        let zero_waiting = empty && self.zero_while_loading();
        let zero_shown = zero_waiting
            || match self.status {
                Status::Demo | Status::Ready => empty && self.is_zero(),
                _ => self.opening_to_zero() && !self.waiting_for_keychain(),
            };
        self.arrival = self
            .arrival
            .filter(|_| zero_shown)
            .and_then(|arrival| arrival.after(since_last));
        if self.arrival.is_some() {
            window.request_animation_frame();
        }
        self.move_sky(zero_shown, window, cx);
        // Only the sun and the moon move; Classic has neither.
        let daylight = zero_shown && self.look.zero == crate::list_look::ZeroLook::Daylight;
        self.move_daylight(daylight, window, cx);
        let list_shown =
            !empty && self.list_open && matches!(self.status, Status::Demo | Status::Ready);

        let enabled = self.menu_state();
        div()
            .id("nimbra")
            .key_context(if self.space_menu.is_some() || self.home_menu.is_some() {
                "Modal SpaceMenu"
            } else if self.modal_open() || (self.naming_template() && !composing_elsewhere) {
                crate::shortcuts::MODAL
            } else if self.compose.is_some() && !composing_elsewhere {
                "Composer"
            } else if self.pane == Pane::Sidebar {
                "Mail Sidebar"
            } else {
                "Mail"
            })
            .track_focus(&self.focus)
            // The node that holds keyboard focus in the main window: it needs a role to be
            // in the tree, or GPUI ignores the selected row's `aria_active_descendant`.
            .role(gpui::Role::Group)
            // A Space's menu takes the arrows, Return and Esc before anything else does. Also
            // when the message editor has stopped the key: GPUI still calls the first key
            // listener on the way to the focus, so this one stays first.
            .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if (this.space_menu.is_some() && this.space_menu_key(&event.keystroke, cx))
                    || (this.home_menu.is_some() && this.home_menu_key(&event.keystroke, cx))
                {
                    cx.stop_propagation();
                }
            }))
            .on_action(cx.listener(|this, _: &crate::input::Down, _, cx| {
                let arrow = gpui::Keystroke::parse("down").unwrap_or_default();
                let taken = (this.space_menu.is_some() && this.space_menu_key(&arrow, cx))
                    || (this.home_menu.is_some() && this.home_menu_key(&arrow, cx));
                if !taken {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &crate::input::Up, _, cx| {
                let arrow = gpui::Keystroke::parse("up").unwrap_or_default();
                let taken = (this.space_menu.is_some() && this.space_menu_key(&arrow, cx))
                    || (this.home_menu.is_some() && this.home_menu_key(&arrow, cx));
                if !taken {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &crate::input::Copy, _, cx| {
                if !this.copy_card_pick(cx) {
                    this.copy_reader_selection(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Next, _, cx| this.step(1, cx)))
            .on_action(cx.listener(|this, _: &Prev, _, cx| this.step(-1, cx)))
            .on_action(cx.listener(|this, _: &First, _, cx| this.step_to_end(false, cx)))
            .on_action(cx.listener(|this, _: &Last, _, cx| this.step_to_end(true, cx)))
            .on_action(cx.listener(|this, _: &FocusSidebar, _, cx| this.focus_sidebar(cx)))
            // The context menu, the Unread filter and the sidebar's order by key.
            .map(|d| keyboard_menus::on_keys(d, cx))
            // Tab: into the open conversation and through it (`reader_keys`).
            // The reading pane is drawn again for its ring (it is a cached view).
            .on_action(
                cx.listener(|this, _: &reader_keys::IntoReader, window, cx| {
                    if this.step_later_focus(true, window, cx) {
                        cx.notify();
                    } else if this.stops_here().enter(true, window, cx) {
                        this.notify_reader(cx);
                    }
                }),
            )
            .on_action(
                cx.listener(|this, _: &reader_keys::IntoReaderLast, window, cx| {
                    if this.stops_here().enter(false, window, cx) {
                        this.notify_reader(cx);
                    } else if this.step_later_focus(false, window, cx) {
                        cx.notify();
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &reader_keys::StopNext, window, cx| {
                if this.later_has_focus(window) {
                    if !this.step_later_focus(true, window, cx)
                        && !this.stops_here().enter(true, window, cx)
                    {
                        window.focus(&this.focus, cx);
                    }
                } else if !this.stops_here().step(true, window, cx) {
                    window.focus(&this.focus, cx);
                }
                this.notify_reader(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &reader_keys::StopPrev, window, cx| {
                if this.later_has_focus(window) {
                    if !this.step_later_focus(false, window, cx) {
                        window.focus(&this.focus, cx);
                    }
                } else if !this.stops_here().step(false, window, cx)
                    && !this.step_later_focus(false, window, cx)
                {
                    window.focus(&this.focus, cx);
                }
                this.notify_reader(cx);
                cx.notify();
            }))
            .children(crate::ui::title_band())
            .child(crate::ui::clicks_end_keyboard_focus())
            .on_action(cx.listener(|this, _: &OpenSidebarRow, _, cx| {
                if this.space_band_cursor().is_some() && !this.palette {
                    // In the Space switcher: the next Space.
                    this.step_band(1, cx)
                } else if this.pane == Pane::Sidebar && !this.palette {
                    this.open_sidebar_row(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &PickThread, _, cx| {
                if !this.act_on_subscriptions(subscriptions::Act::Pick, cx) {
                    this.pick_thread(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &PickDown, _, cx| this.pick_more(1, cx)))
            .on_action(cx.listener(|this, _: &PickUp, _, cx| this.pick_more(-1, cx)))
            .on_action(cx.listener(|this, _: &OpenInWindow, _, cx| {
                if !this.palette && this.visible().contains(&this.selected) && this.aim(cx) {
                    // A draft opens to be written (as a double-click on it does).
                    if this.mailbox.base() == View::Drafts && !this.is_demo() {
                        this.open_draft(this.selected, true, cx)
                    } else {
                        this.open_message_window(this.selected, cx)
                    }
                }
            }))
            .on_action(cx.listener(|this, _: &PageDown, _, cx| this.page_message(true, cx)))
            .on_action(cx.listener(|this, _: &PageUp, _, cx| this.page_message(false, cx)))
            .on_action(cx.listener(|this, _: &ToggleShortcuts, _, cx| this.open_shortcuts(cx)))
            .on_action(cx.listener(|this, _: &GoInbox, _, cx| this.go_to(View::Inbox, cx)))
            .on_action(cx.listener(|this, _: &GoStarred, _, cx| this.go_to(View::Starred, cx)))
            .on_action(cx.listener(|this, _: &GoSnoozed, _, cx| this.go_to(View::Snoozed, cx)))
            .on_action(cx.listener(|this, _: &GoSent, _, cx| this.go_to(View::Sent, cx)))
            .on_action(cx.listener(|this, _: &GoDrafts, _, cx| this.go_to(View::Drafts, cx)))
            // Only while something is scheduled: Scheduled is not listed otherwise.
            .on_action(cx.listener(|this, _: &GoScheduled, _, cx| {
                if this.waiting_count() > 0 {
                    this.go_to(View::Scheduled, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &SendScheduledNow, _, cx| {
                if this.in_scheduled() && !this.palette {
                    this.send_scheduled_now(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &GoAllMail, _, cx| {
                if !this.is_demo() {
                    this.go_to(View::AllMail, cx)
                }
            }))
            .on_action(cx.listener(|this, go: &GoNumber, _, cx| this.go_number(go.0, cx)))
            .on_action(
                cx.listener(|this, row: &RunPaletteRow, _, cx| this.run_row_by_key(&row.0, cx)),
            )
            // Doing nothing (no Spaces, or none at that place), the key goes on: the
            // Outlook preset's ⌃5 still stars.
            .on_action(cx.listener(|this, go: &GoSpace, _, cx| {
                if !this.go_space(go.0, cx) {
                    cx.propagate();
                }
            }))
            .on_action(
                cx.listener(|this, run: &crate::quick_actions::RunQuickAction, _, cx| {
                    if !this.palette && this.aim(cx) {
                        this.run_quick_action(&run.0, cx)
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &NextSpace, _, cx| this.step_space(1, cx)))
            .on_action(cx.listener(|this, _: &PrevSpace, _, cx| this.step_space(-1, cx)))
            // A click anywhere but the sidebar gives the keys back to the list.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    if from_screen(event.position.x) > this.side_w() + FLOAT_INSET {
                        this.leave_sidebar(cx);
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &MarkDone, _, cx| {
                if !this.act_on_subscriptions(subscriptions::Act::Keep, cx)
                    && !this.palette
                    && !this.in_drafts()
                    && this.aim(cx)
                {
                    this.mark_done(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.undo(cx)))
            .on_action(
                cx.listener(|this, _: &Compose, _, cx| this.open_compose(ComposeKind::New, cx)),
            )
            .on_action(cx.listener(|this, _: &Reply, _, cx| {
                if this.aim(cx) {
                    this.open_compose(ComposeKind::Reply, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &SendMail, window, cx| {
                // Opened from an assistant's conversation, it is not yet what is typed in.
                let asked_in = this.compose.as_ref().is_some_and(|c| c.for_assistant);
                if !(asked_in && this.focus.is_focused(window)) {
                    this.send_mail(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &SaveDraft, _, cx| this.save_draft(cx)))
            .on_action(cx.listener(|this, _: &AttachFiles, _, cx| {
                if this.compose.is_some() {
                    this.pick_files(cx)
                }
            }))
            .on_action(
                cx.listener(|this, _: &ToggleCcBcc, window, cx| this.toggle_cc(Some(window), cx)),
            )
            .on_action(
                cx.listener(|this, _: &SendLaterMenu, window, cx| this.open_send_later(window, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleOriginal, _, cx| this.toggle_original(cx)))
            .on_action(cx.listener(|this, _: &FindInMessage, _, cx| this.find_in_mail(cx)))
            .on_action(cx.listener(|this, _: &FindNext, _, cx| this.find_step(true, cx)))
            .on_action(cx.listener(|this, _: &FindPrev, _, cx| this.find_step(false, cx)))
            .on_action(cx.listener(|this, _: &FocusSearch, _, cx| this.focus_search(cx)))
            .on_action(
                cx.listener(|this, _: &ToggleFullCompose, _, cx| this.toggle_compose_window(cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleStar, _, cx| {
                if this.aim(cx) {
                    this.toggle_star(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &MarkUnread, _, cx| {
                if !this.in_drafts() && this.aim(cx) {
                    this.toggle_unread(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Trash, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.trash(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ReportSpam, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.report_spam(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &FindFromSender, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.find_related(this.selected, finder::Related::From, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &FindWithSender, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.find_related(this.selected, finder::Related::With, cx)
                }
            }))
            .on_action(
                cx.listener(|this, _: &ToggleReaderImages, _, cx| this.toggle_reader_images(cx)),
            )
            .on_action(cx.listener(|this, _: &FindSameSubject, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.find_related(this.selected, finder::Related::Subject, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &CopySenderAddress, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.copy_sender_address(this.selected, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ColorMail, _, cx| {
                if !this.palette
                    && this.aim(cx)
                    && let Some(row) = this.one_target()
                {
                    this.color_mail(row, None, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ShowPerson, window, cx| {
                if !this.palette && this.aim(cx) {
                    this.show_person(window, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &AiSummarize, window, cx| {
                this.ai_message = None;
                this.ai_summarize(Some(window.window_handle()), cx)
            }))
            .on_action(cx.listener(|this, _: &AiTranslateMessage, window, cx| {
                this.ai_translate_message(Some(window.window_handle()), cx)
            }))
            .on_action(
                cx.listener(|this, _: &AiTranslateTo, window, cx| {
                    this.ai_translate_menu(window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &ShowSubscriptions, _, cx| this.show_subscriptions(cx)),
            )
            .on_action(cx.listener(|this, _: &AiAsk, _, cx| this.toggle_ask(cx)))
            .on_action(cx.listener(|this, _: &TogglePalette, _, cx| {
                if this.palette {
                    this.close_palette(cx);
                } else {
                    this.open_palette(palette::PaletteMode::Commands, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSnooze, window, cx| {
                if !this.palette
                    && !this.in_drafts()
                    && !this.visible().is_empty()
                    && !this.modal_open()
                    && this.aim(cx)
                {
                    this.leave_sidebar(cx);
                    this.open_snooze(None, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &MoveTo, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.open_palette(palette::PaletteMode::Move, cx);
                }
            }))
            // L: the tag button's menu, where the mail has labels (not on a server of folders
            // only, `targets_in_folders`).
            .on_action(cx.listener(|this, _: &AddNote, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.edit_open_note(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ReplyLater, _, cx| {
                if !this.palette && this.aim(cx) {
                    this.toggle_later(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &AddLabel, window, cx| {
                if !this.palette && this.aim(cx) && !this.targets_in_folders() {
                    this.toggle_menu(Menu::Labels, window, cx);
                }
            }))
            // Menu items grey out when they would do nothing (`MenuState`).
            .when(enabled.open, |d| {
                d.on_action(cx.listener(|this, _: &Print, _, cx| {
                    this.print_selected(crate::print::Scope::Conversation, cx)
                }))
                .on_action(cx.listener(|this, _: &PrintMessage, _, cx| {
                    this.print_selected(crate::print::Scope::Message, cx)
                }))
            })
            .when(enabled.source, |d| {
                d.on_action(cx.listener(|this, _: &MenuViewSource, _, cx| {
                    this.view_message_source(0, None, cx)
                }))
            })
            .when(enabled.answer, |d| {
                d.on_action(cx.listener(|this, _: &MenuReply, _, cx| {
                    this.open_compose(ComposeKind::Reply, cx)
                }))
                .on_action(cx.listener(|this, _: &MenuReplyAll, _, cx| {
                    this.open_compose(ComposeKind::ReplyAll, cx)
                }))
                .on_action(cx.listener(|this, _: &MenuForwardMessage, _, cx| {
                    this.open_compose(ComposeKind::Forward, cx)
                }))
                .on_action(cx.listener(
                    |this, _: &MenuForwardAsAttachment, _, cx| {
                        this.open_compose(ComposeKind::ForwardAsAttachment, cx)
                    },
                ))
            })
            .when(enabled.done, |d| {
                d.on_action(cx.listener(|this, _: &MenuMarkDone, _, cx| this.mark_done(cx)))
            })
            .when(enabled.targets, |d| {
                d.on_action(cx.listener(|this, _: &MenuStar, _, cx| this.toggle_star(cx)))
                    .on_action(cx.listener(|this, _: &MenuTrash, _, cx| this.trash(cx)))
                    .on_action(cx.listener(|this, _: &MenuMoveTo, _, cx| {
                        this.open_palette(palette::PaletteMode::Move, cx)
                    }))
            })
            .when(enabled.received, |d| {
                d.on_action(cx.listener(|this, _: &MenuMarkUnread, _, cx| this.toggle_unread(cx)))
                    .on_action(cx.listener(|this, _: &MenuSnooze, window, cx| {
                        this.open_snooze(None, window, cx)
                    }))
            })
            .when(enabled.spam, |d| {
                d.on_action(cx.listener(|this, _: &MenuReportSpam, _, cx| this.report_spam(cx)))
            })
            .when(enabled.undo, |d| {
                d.on_action(cx.listener(|this, _: &MenuUndo, _, cx| this.undo(cx)))
            })
            .when(enabled.original, |d| {
                d.on_action(
                    cx.listener(|this, _: &MenuToggleOriginal, _, cx| this.toggle_original(cx)),
                )
            })
            .on_action(cx.listener(|this, _: &ReplyAll, _, cx| {
                if this.aim(cx) {
                    this.open_compose(ComposeKind::ReplyAll, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ForwardMessage, _, cx| {
                if this.aim(cx) {
                    this.open_compose(ComposeKind::Forward, cx)
                }
            }))
            // T: the templates, to answer with one.
            .on_action(cx.listener(|this, _: &ReplyWith, window, cx| {
                if !this.palette && this.aim(cx) {
                    this.pick_answer(None, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &MenuToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .on_action(cx.listener(|this, _: &MenuSearch, _, cx| this.focus_search(cx)))
            .on_action(cx.listener(|this, _: &MenuFindInMessage, _, cx| this.find_in_mail(cx)))
            .on_action(cx.listener(|this, _: &MenuCommandPalette, _, cx| {
                this.open_palette(palette::PaletteMode::Commands, cx)
            }))
            .on_action(cx.listener(|this, _: &MenuShortcuts, _, cx| this.open_shortcuts(cx)))
            .on_action(cx.listener(|this, _: &SelectAllThreads, _, cx| this.select_all(cx)))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                // Esc during a mouse's swipe lets the row go, as releasing the button would.
                if this.mouse_swipe_up(window, cx) {
                    return;
                }
                if this.palette {
                    this.close_palette(cx);
                } else if this.menu.take().is_some() {
                    cx.notify();
                } else if this.close_note_with_keys(window, cx) {
                } else if this.finder_open {
                    this.close_finder(cx);
                } else if this.confirm.take().is_some() {
                    cx.notify();
                } else if this
                    .compose
                    .as_ref()
                    .is_some_and(|c| c.template_ask.is_some())
                {
                    this.answer_template(false, cx);
                } else if this.raw_source_over_main() {
                    this.close_raw_source(cx);
                } else if this.compose.is_none() && this.close_reader_ai_card(cx) {
                } else if this.new_label.is_some() {
                    this.close_new_label(cx);
                } else if this.space_menu.is_some() {
                    this.close_space_menu(cx);
                } else if this.home_menu.is_some() {
                    this.close_home_menu(cx);
                } else if this.space_sheet_here() {
                    this.close_space_sheet(cx);
                } else if this.news.is_some() {
                    this.close_news(cx);
                } else if this.account_sheet_over_main() {
                    this.close_account_sheet(cx);
                } else if this.rule_sheet_here() {
                    this.dismiss_rule_sheet(cx);
                } else if this.smart_sheet_here() {
                    this.close_smart_sheet(cx);
                } else if this.dismiss_notice(cx) {
                    // The notice at the bottom, before the panes (`menus::notices`).
                } else if this.close_find(cx) {
                    // The find bar over the open conversation, before what is picked in it.
                } else if this.escape_picked_attachments(cx) {
                } else if this.stops_here().has_focus(window) || this.later_has_focus(window) {
                    // On a stop in the open conversation or the Reply later heading: back to the list.
                    window.focus(&this.focus, cx);
                    this.notify_reader(cx);
                    cx.notify();
                } else if this.pane == Pane::Sidebar && !this.palette {
                    this.leave_sidebar(cx);
                } else if this.escape_subscriptions(cx) {
                    // Back to the mailbox under the page, in the end.
                } else if !this.picked.is_empty() && !this.palette {
                    this.clear_picked(cx);
                } else if this.list_fills()
                    && this.list_cursor
                    && this.open_group.is_none()
                    && !this.palette
                {
                    // No split: the keyboard's lit row goes dark, as when the list first shows.
                    this.list_cursor = false;
                    cx.notify();
                } else if this.focus_restore.is_some() && !this.palette && this.compose.is_none() {
                    this.toggle_full_view(cx);
                } else if let Some(composer) = this.compose.as_mut()
                    && composer.suggest.take().is_some()
                {
                    cx.notify();
                } else if this.review_discard(cx) {
                    // Writing help's card goes before the message does.
                } else if this.compose.is_some() {
                    this.request_close_compose(cx);
                } else if this.no_split() && !this.list_open && !this.palette {
                    this.show_list(true, cx);
                } else if this.open_group.is_some() && !this.palette {
                    this.close_group(cx);
                } else if !this.no_split() && !this.reader_idle && !this.palette {
                    // Beside the list: the open thread closes, back to the idle pane.
                    this.reader_idle = true;
                    cx.notify();
                } else if this.mailbox.base() == View::Search
                    || !this.search.read(cx).text().is_empty()
                {
                    this.clear_search(cx);
                } else {
                    this.palette = false;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &Confirm, _, cx| {
                if this.act_on_subscriptions(subscriptions::Act::Leave, cx) {
                } else if this.palette {
                    this.run_palette(cx);
                } else if this.pane == Pane::Sidebar {
                    this.open_sidebar_row(cx);
                } else if let Some(entry) = this.group_cursor.clone() {
                    this.open_group(&entry, true, cx);
                } else if this.list_fills() {
                    // No split: the thread under the cursor, in the list's place.
                    if this.visible().contains(&this.selected) && this.aim(cx) {
                        this.show_list(false, cx);
                        this.open_selected(cx);
                    }
                } else if this.aim(cx) {
                    // Return: the open message in full view (and back).
                    this.toggle_full_view(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, _, cx| this.toggle_theme(cx)))
            .on_action(cx.listener(|this, _: &MenuToggleTheme, _, cx| this.toggle_theme(cx)))
            // Here too, as the theme: the app-wide handlers reach this window only from
            // the others (updating it from inside its own dispatch does nothing).
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.step_zoom(1, cx)))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.step_zoom(-1, cx)))
            .on_action(cx.listener(|this, _: &ActualSize, _, cx| this.set_interface_zoom(100, cx)))
            .on_action(cx.listener(|this, _: &TextBigger, _, cx| this.step_text_size(1, cx)))
            .on_action(cx.listener(|this, _: &TextSmaller, _, cx| this.step_text_size(-1, cx)))
            .on_action(cx.listener(|this, _: &TextDefault, _, cx| this.default_text_size(cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| this.open_settings(cx)))
            .on_action(cx.listener(|this, _: &Diagnostics, _, cx| {
                this.open_settings_on(Some(settings_window::Tab::Diagnostics), None, cx)
            }))
            .on_action(cx.listener(|this, _: &CheckForUpdates, _, cx| this.check_for_updates(cx)))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            // Not under a sheet or dialog: what it is about would change beneath it.
            .when(!self.modal_open(), |d| {
                d.on_action(cx.listener(|this, _: &Back, _, cx| this.go_back(cx)))
                    .on_action(cx.listener(|this, _: &Forward, _, cx| this.go_forward(cx)))
                    .on_mouse_down(
                        MouseButton::Navigate(gpui::NavigationDirection::Back),
                        cx.listener(|this, _, _, cx| this.mouse_back(cx)),
                    )
                    .on_mouse_down(
                        MouseButton::Navigate(gpui::NavigationDirection::Forward),
                        cx.listener(|this, _, _, cx| this.mouse_forward(cx)),
                    )
            })
            .on_action(cx.listener(|this, _: &Reload, _, cx| this.reload(cx)))
            .on_action(cx.listener(|this, _: &MenuReload, _, cx| this.reload(cx)))
            // ⌘W hides the window on a Mac; elsewhere it goes to the tray, when there is one
            // to bring it back from.
            .on_action(|_: &HideWindow, window, cx: &mut App| {
                if cfg!(target_os = "macos") {
                    crate::blur::set_visible(window, false);
                } else if crate::tray::keeps(cx) {
                    let handle = window.window_handle();
                    cx.defer(move |cx| {
                        handle
                            .update(cx, |_, window, cx| crate::tray::put_away(window, cx))
                            .ok();
                    });
                }
            })
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .on_action(|_: &Quit, _, cx: &mut App| cx.quit())
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if this.mail_views.pointer_moved(event.position) {
                    cx.notify();
                }
                let Some((start, width)) = this.list_grab else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    this.list_grab = None;
                    this.keep_list_size(cx);
                    return;
                }
                if this.below() {
                    let height = width + from_screen(event.position.y) - start;
                    this.drag_list_height(Some(height));
                    cx.notify();
                    return;
                }
                this.list_width =
                    (width + from_screen(event.position.x) - start).clamp(LIST_MIN, LIST_MAX);
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.list_grab.take().is_some() {
                        this.keep_list_size(cx);
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &ToggleList, _, cx| this.toggle_list(cx)))
            .on_action(cx.listener(|this, _: &MenuToggleList, _, cx| this.toggle_list(cx)))
            .relative()
            .flex()
            .size_full()
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            // The room the docked sidebar takes. The sidebar itself is drawn over it, so
            // floating in does not move or re-wrap anything. As it docks, what is around the
            // panel is filled (the panel's own shape is erased out of it).
            .child(
                div()
                    .flex_none()
                    .h_full()
                    .w(dp(self.sidebar_width(0.)))
                    .when(afloat > 0., |d| d.bg(t.surface)),
            )
            .map(|d| match self.status {
                _ if self.in_empty_space() => {
                    let width = viewport.0 - self.sidebar_width(0.) - self.ask_room();
                    d.child(self.empty_space(&t, width, cx))
                }
                _ if self.subscriptions.is_open() => {
                    d.child(self.subscriptions_view(&t, window.is_a11y_active(), cx))
                }
                _ if zero_shown => d.child(self.zero(&t, self.zero_line.showing(), cx)),
                Status::Ready
                    if empty
                        && (self.next_page_coming()
                            || self.searching_here()
                            || self.holding_unlisted()) =>
                {
                    d.child(self.skeleton(&t, cx))
                }
                Status::Demo | Status::Ready if empty => d.child(self.empty_mailbox(&t, cx)),
                Status::Demo | Status::Ready => {
                    let list = self.list_slot(&panes.list);
                    if self.below() {
                        let handle = list.is_some().then(|| self.list_height_handle(cx));
                        d.child(
                            div()
                                .relative()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(dp(0.))
                                .h_full()
                                .children(list)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_h(dp(0.))
                                        .w_full()
                                        .child(panes::embed(&panes.reader)),
                                )
                                .children(handle),
                        )
                    } else {
                        d.children(list).when(!self.list_fills(), |d| {
                            d.child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .h_full()
                                    .child(panes::embed(&panes.reader)),
                            )
                        })
                    }
                }
                Status::Loading if self.waiting_for_keychain() => {
                    d.child(self.status_screen(&t, cx))
                }
                Status::Loading => d.child(self.skeleton(&t, cx)),
                _ => d.child(self.status_screen(&t, cx)),
            })
            .children(self.ask_slot())
            .when(self.offline && !list_shown && place.is_none(), |d| {
                // No list and no reload button to carry it.
                d.child(
                    div()
                        .id("offline-dot")
                        .role(gpui::Role::Image)
                        .aria_label(self.offline_label())
                        .absolute()
                        .left(dp(8.))
                        .top(dp(22.))
                        .size(dp(6.))
                        .rounded_full()
                        .bg(t.amber)
                        .tooltip(tip(t.dark, self.offline_label(), "")),
                )
            })
            .when_some(place, |d, place| {
                let floating = afloat > 0.;
                let radius = FLOAT_RADIUS * afloat;
                let height = viewport.1 - 2. * place.inset;
                d.when(floating, |d| {
                    // The panel is the docked sidebar's material, see-through to the blurred
                    // desktop. The window's blur is only of what is behind the window, so
                    // what is painted under the panel is erased in its exact shape: its
                    // shadow (which is filled) too, leaving it only around the outside.
                    d.child(
                        div()
                            .absolute()
                            .left(dp(place.x))
                            .top(dp(place.inset))
                            .w(dp(self.side_w()))
                            .h(dp(height))
                            .rounded(dp(radius))
                            .shadow(vec![shadow(t.shadow.opacity(afloat), 10., 30., -6.)]),
                    )
                })
                // On Linux, docked too, while it is see-through: the window has its own colour
                // under everything there (`ui::backdrop`), and its frame's shadow (`csd`).
                .when(
                    if cfg!(target_os = "linux") {
                        t.sidebar.a < 1.
                    } else {
                        floating
                    },
                    |d| {
                        d.child(
                            div()
                                .absolute()
                                .left(dp(place.x))
                                .top(dp(place.inset))
                                .w(dp(self.side_w()))
                                .h(dp(height))
                                .child(crate::erase::sidebar(radius, t.surface)),
                        )
                    },
                )
                .child(
                    div()
                        .absolute()
                        .left(dp(place.x))
                        .top(dp(place.inset))
                        .w(dp(self.side_w()))
                        .h(dp(height))
                        .overflow_hidden()
                        .occlude()
                        .when(floating, |d| {
                            d.rounded(dp(radius)).bg(self.space_theme(t).sidebar)
                        })
                        // Conversations dragged over it shrink, so its rows show past them.
                        .on_drag_move::<drag_threads::DraggedThreads>(cx.listener(
                            |this,
                             event: &gpui::DragMoveEvent<drag_threads::DraggedThreads>,
                             _,
                             cx| {
                                let over = event.bounds.contains(&event.event.position);
                                crate::glide::over_zone(over);
                                this.dragged_label = None;
                                let from = Some(event.drag(cx).accounts());
                                if this.dragged_from != from {
                                    this.dragged_from = from;
                                    cx.notify();
                                }
                                this.drag_over_sidebar(event, false, cx);
                            },
                        ))
                        // Its own rows too: near its top or bottom edge, it scrolls.
                        .on_drag_move::<sidebar::DraggedView>(cx.listener(
                            |this, event: &gpui::DragMoveEvent<sidebar::DraggedView>, _, cx| {
                                this.dragged_from = None;
                                this.dragged_label = (event.drag(cx).row.view())
                                    .filter(|view| matches!(view.base(), View::Label(_)));
                                this.drag_over_sidebar(event, true, cx);
                            },
                        ))
                        .on_drag_move::<sidebar::DraggedAccountRow>(cx.listener(
                            |this, event: &gpui::DragMoveEvent<_>, _, cx| {
                                this.dragged_label = None;
                                this.dragged_from = None;
                                this.drag_over_sidebar(event, true, cx);
                            },
                        ))
                        // Moved up by the gap, so that docking shifts nothing vertically.
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .top(dp(-place.inset))
                                .w(dp(self.side_w()))
                                .h(dp(viewport.1 - place.inset))
                                .child(panes::embed(&panes.sidebar)),
                        )
                        // Over the contents, so it takes no width from them.
                        .when(floating, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .rounded(dp(radius))
                                    .border_1()
                                    .border_color(t.border_strong.opacity(afloat)),
                            )
                        }),
                )
                // Its right edge: drag to resize, docked or floating; double-click for the
                // usual width. Out here, over the sidebar and the pane beside it, where
                // nothing clips or covers it.
                // Dragging it follows the pointer over the whole window: the sidebar keeps its
                // moves from the window's own listeners, so shrinking would stop at once.
                .when(self.sidebar_grab.is_some(), |d| {
                    d.child(self.sidebar_drag(cx))
                })
                // Deferred: painted after the panes, which would cover its right half.
                .child(gpui::deferred(
                    div()
                        .id("sidebar-resize")
                        // Takes the press itself: what is under it (the list, under a
                        // floating sidebar) must not take it as a click.
                        .occlude()
                        .absolute()
                        .left(dp(place.x + self.side_w() - 4.))
                        .top(dp(place.inset))
                        .w(dp(8.))
                        .h(dp(height))
                        .cursor(gpui::CursorStyle::ResizeLeftRight)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                if event.click_count == 2 {
                                    this.sidebar_grab = None;
                                    this.settings.sidebar_width =
                                        crate::settings::Settings::default().sidebar_width;
                                    this.save_settings(cx);
                                } else {
                                    this.sidebar_grab =
                                        Some((from_screen(event.position.x), this.side_w()));
                                }
                                cx.notify();
                            }),
                        ),
                ))
                .child(self.window_controls(&t, place.x, place.inset, cx))
                .child(self.reload_control(
                    &t,
                    place.x,
                    place.inset,
                    list_shown,
                    cx,
                ))
            })
            // Always mounted outside the sidebar block so fingers lifting off the list
            // disarm `pull_armed` even when the sidebar is hidden and without redrawing on
            // every trackpad touch.
            .child(self.pull_release(cx))
            // A press on a row, with Swipe with the mouse on, followed anywhere in the
            // window (`swiping.rs`). Whether or not the sidebar is on screen.
            .when(self.swipes.mouse, |d| d.child(self.mouse_swipe_events(cx)))
            .when(self.palette, |d| d.child(self.palette(&t, cx)))
            .when(
                self.compose.is_some() && !composing_elsewhere && !self.compose_docked(),
                |d| d.child(self.compose_view(&t, viewport, None, false, cx)),
            )
            .when(self.new_label.is_some(), |d| {
                d.child(self.new_label_view(&t, cx))
            })
            .when(self.space_sheet_here(), |d| {
                d.child(self.space_sheet_view(&t, cx))
            })
            .when(self.rule_sheet_here(), |d| {
                d.child(self.rule_sheet_view(&t, cx))
            })
            .when(self.smart_sheet_here(), |d| {
                d.child(self.smart_sheet_view(&t, cx))
            })
            .when(self.space_menu.is_some(), |d| {
                d.child(self.space_menu_view(&t, viewport, cx))
            })
            .when(self.home_menu.is_some(), |d| {
                d.child(self.home_menu_view(&t, viewport, cx))
            })
            .when(self.account_sheet_over_main(), |d| {
                d.child(self.account_sheet_view(&t, cx))
            })
            .when(self.confirm.is_some(), |d| {
                d.child(self.confirm_view(&t, cx))
            })
            .when(self.raw_source_over_main(), |d| {
                d.child(self.raw_source_view(&t, viewport, cx))
            })
            .when(self.news.is_some(), |d| {
                d.child(self.news_view(&t, viewport, cx))
            })
            .when(self.finder_open, |d| d.child(self.finder_view(&t, cx)))
            // On Linux the notices at the bottom are drawn here, over everything else
            // (`menus::NOTICES_IN_WINDOW`).
            .children(self.inline_notice_views(viewport))
            .children(self.inline_menu_view(window.window_handle(), cx))
    }
}

/// The floating composer's size, made to fit a window `viewport` big (design points): no
/// larger than the window less a margin, and no smaller than `COMPOSER_MIN` where there is
/// room for it.
fn fit_card(size: (f32, f32), viewport: (f32, f32)) -> (f32, f32) {
    const MARGIN: f32 = 12.;
    let fit = |length: f32, room: f32, min: f32| {
        let room = (room - 2. * MARGIN).max(1.);
        length.min(room).max(min.min(room))
    };
    (
        fit(size.0, viewport.0, COMPOSER_MIN.0),
        fit(size.1, viewport.1, COMPOSER_MIN.1),
    )
}

/// A profile photo's bytes as an image, if they are one of the formats Google serves, no
/// larger than it is drawn (`pictures::small_photo`). Off the main thread.
fn photo_image(bytes: Vec<u8>) -> Option<Arc<gpui::Image>> {
    let bytes = pictures::small_photo(bytes)?;
    let format = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        gpui::ImageFormat::Png
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        gpui::ImageFormat::Jpeg
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        gpui::ImageFormat::Webp
    } else if bytes.starts_with(b"GIF8") {
        gpui::ImageFormat::Gif
    } else {
        return None;
    };
    Some(Arc::new(gpui::Image::from_bytes(format, bytes)))
}

/// The signed-in account's avatar: its profile photo, or its initial.
fn me_avatar(photo: Option<&Arc<gpui::Image>>, initials: &str, size: f32) -> AnyElement {
    match photo {
        // The photo full size, the hairline over it (`ui::avatar_ring`), so it stays centred.
        Some(photo) => div()
            .relative()
            .flex_none()
            .size(dp(size))
            .child(
                gpui::img(photo.clone())
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(dp(size))
                    .rounded_full(),
            )
            .child(crate::ui::avatar_ring(size))
            .into_any_element(),
        None => avatar(Tone::Graphite, initials, size).into_any_element(),
    }
}

impl Nimbra {
    /// While the sidebar's edge is dragged: its width follows the pointer anywhere in the
    /// window, and is kept when the button is let go.
    fn sidebar_drag(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        gpui::canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let moved = entity.clone();
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, _, cx| {
                    if phase != gpui::DispatchPhase::Bubble {
                        return;
                    }
                    moved.update(cx, |this, cx| {
                        let Some((start, width)) = this.sidebar_grab else {
                            return;
                        };
                        if event.pressed_button != Some(MouseButton::Left) {
                            this.sidebar_grab = None;
                            this.save_settings(cx);
                        } else {
                            this.settings.sidebar_width = (width + from_screen(event.position.x)
                                - start)
                                .clamp(SIDEBAR_MIN, SIDEBAR_MAX);
                        }
                        cx.notify();
                    });
                });
                let released = entity.clone();
                window.on_mouse_event(move |_: &gpui::MouseUpEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Bubble {
                        released.update(cx, |this, cx| {
                            if this.sidebar_grab.take().is_some() {
                                this.save_settings(cx);
                                cx.notify();
                            }
                        });
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

#[cfg(test)]
mod forward_tests {
    use super::*;

    #[test]
    fn a_forward_sends_the_message_as_it_was() {
        let mails = crate::data::inbox();
        let mail = mails
            .iter()
            .find(|m| m.html.as_deref().is_some_and(|h| h.contains("<table")))
            .expect("sample HTML mail");
        let source = Source::latest(mail);
        let answered = nimbra_core::composing::answer(
            nimbra_core::composing::Answer::Forward,
            &nimbra_core::composing::Source {
                subject: &source.subject,
                sender: &source.sender,
                header: &source.header,
                body: &source.body,
                html: source.html.as_deref(),
                reply_to: None,
                fallback_to: None,
                fallback_all: &[],
            },
            &["luan@example.com"],
            "Tue",
            false,
        );
        let quote = answered.quoted_html.expect("an HTML forward");
        let sent = crate::editor::message_html_quoting("<div>FYI</div>", None, &quote);
        // What was written, then Gmail's forward block with the original's markup.
        assert!(
            sent.starts_with(
                "<div dir=\"ltr\"><div>FYI</div></div><br><div class=\"gmail_quote\">"
            )
        );
        for kept in [
            "<h2>What I would keep</h2>",
            "<a href=\"https://example.com/nimbra-moodboard\">nimbra-moodboard</a>",
            "<img src=\"https://example.com/aurora-reference.png\" alt=\"Aurora reference\" width=\"560\">",
            "<th align=\"right\">Votes</th>",
            "<p>Thanks,<br>Elena</p>",
        ] {
            assert!(sent.contains(kept), "{kept} in {sent}");
        }
        // Its style sheet stays, kept to the forwarded message: its dark mode too, never
        // the page or what is written above it.
        assert!(sent.contains("<style>.nimbra-forwarded{"), "{sent}");
        assert!(sent.contains("@media (prefers-color-scheme: dark){.nimbra-forwarded{"));
        assert!(!sent.contains("body{") && !sent.contains("}a{"));
        // Found again when the draft is saved.
        assert_eq!(
            crate::editor::draft_parts(&sent)
                .map(|(own, _)| own)
                .as_deref(),
            Some("<div>FYI</div>")
        );
    }

    #[test]
    fn a_forward_as_attachment_sends_the_message_as_it_arrived() {
        let mails = crate::data::inbox();
        let mail = mails
            .iter()
            .find(|m| m.html.as_deref().is_some_and(|h| h.contains("<table")))
            .expect("sample HTML mail");
        let mut source = Source::latest(mail);
        let forward = |source: &Source| {
            nimbra_core::composing::answer(
                ComposeKind::ForwardAsAttachment.answer(),
                &nimbra_core::composing::Source {
                    subject: &source.subject,
                    sender: &source.sender,
                    header: &source.header,
                    body: &source.body,
                    html: source.html.as_deref(),
                    reply_to: None,
                    fallback_to: None,
                    fallback_all: &[],
                },
                &["luan@example.com"],
                "Tue",
                false,
            )
        };
        // Sample mail has no key: forwarded as Forward is, quoted, with its own files.
        let fallback = forward(&source);
        assert!(fallback.quoted.is_some() && fallback.quoted_html.is_some());
        assert_eq!(fallback.kept, source.header.attachments);
        // With its key: one file, the message as it arrived, and nothing quoted.
        source.header.key = "18c2f".into();
        let answered = forward(&source);
        assert_eq!(answered.subject, format!("Fwd: {}", source.subject));
        assert!(answered.quoted.is_none() && answered.quoted_html.is_none());
        assert!(answered.to.is_empty() && answered.reply.is_none());
        let [eml] = answered.kept.as_slice() else {
            panic!("one attachment: {:?}", answered.kept);
        };
        assert_eq!(eml.message_id, "18c2f");
        assert_eq!(eml.attachment_id, mail::ORIGINAL);
        assert_eq!(eml.mime, "message/rfc822");
        assert!(eml.name.ends_with(".eml"), "{}", eml.name);
        // Not known until it is read at send (`file_size` shows nothing for it).
        assert_eq!(eml.size, 0);
        assert_eq!(file_size(eml.size), "");
    }
}

#[cfg(test)]
mod header_tests {
    use super::*;

    #[test]
    fn a_pop_up_shadow_fades_inside_its_window() {
        // On Linux a pop-up draws no shadow and its window is its card (`POPUP_OWN_SHADOW`).
        if !POPUP_OWN_SHADOW {
            assert_eq!(MENU_MARGIN, 0.);
            assert!(popup_shadows(&Theme::of(true)).is_empty());
            return;
        }
        let (down, blur, spread) = POPUP_SHADOW;
        // How far the shadow reaches past the card, below and to the sides.
        // GPUI's shader draws a shadow out to 3 times its blur (see `shaders.metal`).
        let below = down + spread + 3. * blur;
        let sides = spread + 3. * blur;
        assert!(
            below <= MENU_MARGIN && sides <= MENU_MARGIN,
            "{below} {sides}"
        );
    }

    #[test]
    fn the_list_header_fits_at_every_width() {
        let icons = 2. * FILTER_ICON_W + 2.;
        let used = |fit: HeaderFit, switch: f32, pill: Option<f32>| {
            let switch = if fit.labels { switch } else { icons };
            switch + HeaderFit::pill(pill, fit.words) + HEADER_GAP + fit.compose.width()
        };
        for list in 300..=720 {
            let room = list as f32 - 1. - LIST_LEFT - LIST_RIGHT;
            // All and Unread, with up to four digits; and as wide as with Needs reply.
            for switch in [131., 152., 290.] {
                for pill in [None, Some(67.), Some(140.), Some(240.)] {
                    let fit = HeaderFit::new(room, (switch, icons), pill);
                    assert!(used(fit, switch, pill) <= room, "{list} {switch} {pill:?}");
                }
            }
        }
        let room = 452. - 1. - LIST_LEFT - LIST_RIGHT;
        // At the default width there is room for all of it.
        let full = HeaderFit::new(room, (131., icons), None);
        assert_eq!((full.labels, full.compose), (true, ComposeLook::Keyed));
        // While the queue's pill shows, Compose folds to its icon and the pill has words.
        let queued = HeaderFit::new(room, (131., icons), Some(190.));
        assert_eq!(
            (queued.labels, queued.words, queued.compose),
            (true, true, ComposeLook::Icon)
        );
        // Too narrow for the filters' words beside the pill's: the filters give theirs up
        // first; the pill its own only when even that is not enough.
        let tight = HeaderFit::new(room, (290., icons), Some(190.));
        assert_eq!((tight.labels, tight.words), (false, true));
        let long = HeaderFit::new(room, (300., icons), Some(320.));
        assert_eq!((long.labels, long.words), (true, false));
    }
}

/// The Unread filter's number (`Nimbra::unread_shown`): the unread `listed` when the whole
/// mailbox is, else the server's count for it, and never fewer than are listed.
fn unread_to_show(listed: usize, whole: bool, server: impl FnOnce() -> Option<u32>) -> usize {
    if whole {
        return listed;
    }
    server().map_or(listed, |unread| listed.max(unread as usize))
}

#[cfg(test)]
mod unread_tests {
    use super::unread_to_show;

    #[test]
    fn the_unread_filter_counts_what_the_server_has_until_all_is_listed() {
        // A big inbox: one unread in the first pages, 244 on the server.
        assert_eq!(unread_to_show(1, false, || Some(244)), 244);
        // All listed: what is listed is the count.
        assert_eq!(unread_to_show(3, true, || panic!("not asked")), 3);
        // Never fewer than are listed (a count from before new mail came in).
        assert_eq!(unread_to_show(5, false, || Some(2)), 5);
        // No count for the mailbox: what is listed.
        assert_eq!(unread_to_show(4, false, || None), 4);
    }
}

#[cfg(test)]
mod assistant_name_tests {
    use super::assistant_name;

    #[test]
    fn assistants_go_by_the_names_people_know() {
        assert_eq!(assistant_name("claude"), "Claude");
        assert_eq!(assistant_name("claude-ai"), "Claude");
        assert_eq!(assistant_name("claude-code"), "Claude Code");
        assert_eq!(assistant_name("cursor-vscode"), "Cursor");
        assert_eq!(assistant_name("my_mail-helper"), "My Mail Helper");
        assert_eq!(assistant_name(""), "");
    }
}

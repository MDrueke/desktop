//! The mail actions' keyboard shortcuts, which can be changed in Settings › Shortcuts.
//!
//! One table says what each action is called, where Settings lists it, its keys out of the
//! box and the GPUI action it runs. Keys the user changed are kept per Mac in
//! `shortcuts.json`, only for the actions that differ from their defaults. The keys that
//! stay as they are (⌘Q, ⌘C, zoom, the composer's) are bound in `main.rs`.
//!
//! A key is written as GPUI writes it ("cmd-f", "shift-j", "g i" for G then I), but "cmd"
//! is ⌘ on a Mac and Ctrl elsewhere (`secondary`). A key
//! without ⌘ or ⌃ belongs to the mail view alone, so it never fires while typing; a key
//! with one of them takes the action's own context (`Shortcut::chord`).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{LazyLock, Mutex, RwLock};

use gpui::{
    Action, KeyBinding, KeyBindingContextPredicate, Keystroke, OperatingSystem, SharedString,
};

use crate::app::keyboard_menus::{
    ContextMenu, DiscardDraft, SidebarMoveDown, SidebarMoveUp, SidebarNest, SidebarUnnest,
    ToggleUnreadOnly,
};
use crate::app::{
    AddLabel, AddNote, AiAsk, AiCompose, AiSummarize, AiTranslateMessage, AiTranslateTo,
    AttachFiles, Back, ColorMail, Compose, Confirm, CopySenderAddress, FindFromSender,
    FindInMessage, FindNext, FindPrev, FindSameSubject, FindWithSender, First, FocusSearch,
    FocusSidebar, Forward, ForwardMessage, GoAllMail, GoDrafts, GoInbox, GoScheduled, GoSent,
    GoSnoozed, GoStarred, HideApp, HideWindow, Last, MarkDone, MarkUnread, Minimize, MoveTo, Next,
    NextSpace, OpenInWindow, OpenSettings, OpenSnooze, PageDown, PageUp, PickDown, PickThread,
    PickUp, Prev, PrevSpace, Print, PrintMessage, Reload, Reply, ReplyAll, ReplyLater, ReplyWith,
    ReportSpam, SaveDraft, SearchAnywhere, SelectAllThreads, SendLaterMenu, SendMail,
    SendScheduledNow, ShowPerson, ShowSubscriptions, ToggleCcBcc, ToggleFullCompose, ToggleList,
    ToggleOriginal, TogglePalette, ToggleReaderImages, ToggleShortcuts, ToggleSidebar, ToggleStar,
    ToggleTheme, Trash, Undo,
};

/// The operating system key bindings are read and written for: GPUI spells the platform
/// key, and reads `secondary-`, by it.
pub const OS: OperatingSystem = if cfg!(target_os = "macos") {
    OperatingSystem::Mac
} else if cfg!(target_os = "windows") {
    OperatingSystem::Windows
} else {
    OperatingSystem::Linux
};

/// The mail view, while no text field has the keyboard.
pub const MAIL: &str = "Mail && !TextInput";
/// A window with a message being written in it, the keyboard outside the message and any
/// text field (in an email, say): Reply, Reply all and Forward still answer there, taking
/// the message's place or switching it (`Nimbra::open_compose_from`). The window's other
/// single-letter keys stay off while a message is written. Not while the message's editor
/// loads (`EDITOR_LOADING`): what is typed right after R is text, not another answer.
pub const ANSWERING: &str = "Composer && !ComposeCard && !TextInput && !EditorLoading";
/// The actions whose single-letter keys also work in `ANSWERING`.
const ANSWERS: [&str; 3] = ["reply", "reply-all", "forward-message"];
/// The composer, and the message editor in it (a web view, whose page runs the formatting
/// keys itself: `editor_keys`).
pub const COMPOSER: &str = "Composer";
pub const EDITOR: &str = "Editor";
/// The search panel.
pub const FINDER: &str = "Finder";
/// The editor before its page has loaded: it has the keyboard, and can't take it yet.
pub const EDITOR_LOADING: &str = "Editor EditorLoading";
/// The main window while a sheet or dialog is open over it (`Nimbra::modal_open`): none of
/// the mail view's or the composer's keys apply, only the sheet's own and the app's.
pub const MODAL: &str = "Modal";

/// Where Settings › Shortcuts lists an action.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Reading,
    Organising,
    Writing,
    App,
}

impl Section {
    pub const ALL: [Section; 4] = [
        Section::Reading,
        Section::Organising,
        Section::Writing,
        Section::App,
    ];

    pub fn title(self) -> SharedString {
        match self {
            Section::Reading => t!("shortcuts-section-reading"),
            Section::Organising => t!("shortcuts-section-organising"),
            Section::Writing => t!("shortcuts-section-writing"),
            Section::App => t!("shortcuts-section-app"),
        }
    }
}

/// A mail action whose keys can be changed.
pub struct Shortcut {
    /// Its name in `shortcuts.json`, which never changes.
    pub id: &'static str,
    pub section: Section,
    /// Its keys out of the box. The first is the one tooltips show; the ⌃ twins of ⌘ keys,
    /// for keyboards without ⌘, come last.
    pub defaults: &'static [&'static str],
    /// The context of its keys with ⌘ or ⌃ (`None`: anywhere in the app); in the composer
    /// and the search panel, of all its keys.
    pub chord: Option<&'static str>,
    pub action: fn() -> Box<dyn Action>,
}

impl Shortcut {
    /// What Settings, the menus and the conflict prompt call it: the message
    /// `shortcuts-action-<id>`.
    pub fn name(&self) -> SharedString {
        crate::i18n::lookup(&self.name_key(), None)
    }

    pub(crate) fn name_key(&self) -> String {
        format!("shortcuts-action-{}", self.id)
    }
}

fn boxed<A: Action + Default>() -> Box<dyn Action> {
    Box::new(A::default())
}

const fn s(
    id: &'static str,
    section: Section,
    defaults: &'static [&'static str],
    chord: Option<&'static str>,
    action: fn() -> Box<dyn Action>,
) -> Shortcut {
    Shortcut {
        id,
        section,
        defaults,
        chord,
        action,
    }
}

const M: Option<&str> = Some(MAIL);
const C: Option<&str> = Some(COMPOSER);
const E: Option<&str> = Some(EDITOR);
const F: Option<&str> = Some(FINDER);

/// The context menu's keys: Shift+F10 and the Menu key on every system (a PC keyboard on a
/// Mac has the Menu key too). Not ⌃↩, macOS's Show Contextual Menu: on a Mac that is one of
/// Send's keys, and the composer sits in the mail view, so it would open a menu or send by
/// where the keys are.
const CONTEXT_MENU: &[&str] = &["shift-f10", "menu"];

/// Every action whose keys can be changed, in the order Settings lists them.
pub static TABLE: &[Shortcut] = {
    use Section::*;
    &[
        s("next", Reading, &["j", "down"], M, boxed::<Next>),
        s("prev", Reading, &["k", "up"], M, boxed::<Prev>),
        s("full-view", Reading, &["enter"], M, boxed::<Confirm>),
        s(
            "toggle-original",
            Reading,
            &["shift-v"],
            M,
            boxed::<ToggleOriginal>,
        ),
        // Not ⌘F, which looks in all the mail, but in Apple Mail's keys.
        s(
            "find-in-message",
            Reading,
            &["alt-cmd-f", "ctrl-alt-f"],
            Some("Mail"),
            boxed::<FindInMessage>,
        ),
        s(
            "find-next",
            Reading,
            &["cmd-g", "ctrl-g"],
            Some("Mail"),
            boxed::<FindNext>,
        ),
        s(
            "find-prev",
            Reading,
            &["cmd-shift-g", "ctrl-shift-g"],
            Some("Mail"),
            boxed::<FindPrev>,
        ),
        s(
            "ai-summarize",
            Reading,
            &["cmd-j", "ctrl-j"],
            M,
            boxed::<AiSummarize>,
        ),
        s("ai-translate", Reading, &[], M, boxed::<AiTranslateMessage>),
        s("ai-translate-to", Reading, &[], M, boxed::<AiTranslateTo>),
        s(
            "subscriptions",
            Reading,
            &[],
            None,
            boxed::<ShowSubscriptions>,
        ),
        s(
            "ai-ask",
            Reading,
            &["alt-cmd-j", "ctrl-alt-j"],
            None,
            boxed::<AiAsk>,
        ),
        s("back", Reading, &["cmd-["], None, boxed::<Back>),
        s("forward", Reading, &["cmd-]"], None, boxed::<Forward>),
        s("first", Reading, &["home", "cmd-up"], M, boxed::<First>),
        s("last", Reading, &["end", "cmd-down"], M, boxed::<Last>),
        s(
            "page-down",
            Reading,
            &["space", "pagedown"],
            M,
            boxed::<PageDown>,
        ),
        s(
            "page-up",
            Reading,
            &["shift-space", "pageup"],
            M,
            boxed::<PageUp>,
        ),
        s("open-in-window", Reading, &["o"], M, boxed::<OpenInWindow>),
        s(
            "focus-sidebar",
            Reading,
            &["left"],
            M,
            boxed::<FocusSidebar>,
        ),
        s("go-inbox", Reading, &["g i"], M, boxed::<GoInbox>),
        s("go-starred", Reading, &["g s"], M, boxed::<GoStarred>),
        s("go-snoozed", Reading, &["g b"], M, boxed::<GoSnoozed>),
        s("go-scheduled", Reading, &["g l"], M, boxed::<GoScheduled>),
        s("go-sent", Reading, &["g t"], M, boxed::<GoSent>),
        s("go-drafts", Reading, &["g d"], M, boxed::<GoDrafts>),
        s("go-all-mail", Reading, &["g a"], M, boxed::<GoAllMail>),
        s(
            "unread-only",
            Reading,
            &["shift-u"],
            M,
            boxed::<ToggleUnreadOnly>,
        ),
        s("mark-done", Organising, &["e"], M, boxed::<MarkDone>),
        s("mark-unread", Organising, &["u"], M, boxed::<MarkUnread>),
        s("toggle-star", Organising, &["s"], M, boxed::<ToggleStar>),
        s("snooze", Organising, &["h"], None, boxed::<OpenSnooze>),
        s("move-to", Organising, &["v"], M, boxed::<MoveTo>),
        s("label", Organising, &["l"], M, boxed::<AddLabel>),
        s("note", Organising, &["n"], M, boxed::<AddNote>),
        s(
            "reply-later",
            Organising,
            &["shift-r"],
            M,
            boxed::<ReplyLater>,
        ),
        s(
            "trash",
            Organising,
            &["backspace", "delete", "cmd-backspace", "ctrl-backspace"],
            M,
            boxed::<Trash>,
        ),
        s(
            "report-spam",
            Organising,
            &["!", "shift-1"],
            M,
            boxed::<ReportSpam>,
        ),
        // No keys out of the box: Settings can give them some.
        s("person", Reading, &[], M, boxed::<ShowPerson>),
        s("find-from", Reading, &[], M, boxed::<FindFromSender>),
        s("find-with", Reading, &[], M, boxed::<FindWithSender>),
        s("find-subject", Reading, &[], M, boxed::<FindSameSubject>),
        s(
            "copy-sender",
            Reading,
            &["cmd-shift-c", "ctrl-shift-c"],
            M,
            boxed::<CopySenderAddress>,
        ),
        s("color-mail", Organising, &[], M, boxed::<ColorMail>),
        s(
            "reader-images",
            Reading,
            &[],
            M,
            boxed::<ToggleReaderImages>,
        ),
        s(
            "undo",
            Organising,
            &["z", "cmd-z", "ctrl-z"],
            Some("Mail"),
            boxed::<Undo>,
        ),
        // In the sidebar, on the row the keys are on (elsewhere they do nothing).
        s(
            "sidebar-move-up",
            Organising,
            &["alt-up"],
            M,
            boxed::<SidebarMoveUp>,
        ),
        s(
            "sidebar-move-down",
            Organising,
            &["alt-down"],
            M,
            boxed::<SidebarMoveDown>,
        ),
        s(
            "sidebar-nest",
            Organising,
            &["alt-right"],
            M,
            boxed::<SidebarNest>,
        ),
        s(
            "sidebar-unnest",
            Organising,
            &["alt-left"],
            M,
            boxed::<SidebarUnnest>,
        ),
        s("pick-thread", Organising, &["x"], M, boxed::<PickThread>),
        s(
            "pick-down",
            Organising,
            &["shift-down", "shift-j"],
            M,
            boxed::<PickDown>,
        ),
        s(
            "pick-up",
            Organising,
            &["shift-up", "shift-k"],
            M,
            boxed::<PickUp>,
        ),
        s(
            "select-all",
            Organising,
            &["cmd-a", "ctrl-a"],
            M,
            boxed::<SelectAllThreads>,
        ),
        s("compose", Writing, &["c", "cmd-n"], None, boxed::<Compose>),
        s("reply", Writing, &["r"], M, boxed::<Reply>),
        s("reply-all", Writing, &["a"], M, boxed::<ReplyAll>),
        s("reply-with", Writing, &["t"], M, boxed::<ReplyWith>),
        s(
            "forward-message",
            Writing,
            &["f"],
            M,
            boxed::<ForwardMessage>,
        ),
        s(
            "ai-compose",
            Writing,
            &["cmd-j", "ctrl-j"],
            C,
            boxed::<AiCompose>,
        ),
        s(
            "send",
            Writing,
            &["cmd-enter", "ctrl-enter"],
            C,
            boxed::<SendMail>,
        ),
        s(
            "send-later",
            Writing,
            &["cmd-shift-enter", "ctrl-shift-enter"],
            C,
            boxed::<SendLaterMenu>,
        ),
        s(
            "send-scheduled-now",
            Writing,
            &["cmd-shift-s", "ctrl-shift-s"],
            M,
            boxed::<SendScheduledNow>,
        ),
        s(
            "save-draft",
            Writing,
            &["cmd-s", "ctrl-s"],
            C,
            boxed::<SaveDraft>,
        ),
        s(
            "discard-draft",
            Writing,
            &["cmd-shift-backspace", "ctrl-shift-backspace"],
            C,
            boxed::<DiscardDraft>,
        ),
        s(
            "attach-files",
            Writing,
            &["cmd-shift-a", "ctrl-shift-a"],
            C,
            boxed::<AttachFiles>,
        ),
        s(
            "full-compose",
            Writing,
            &["cmd-shift-f", "ctrl-shift-f"],
            C,
            boxed::<ToggleFullCompose>,
        ),
        // The same key as the search panel's switch (`meet`): what each place has more of.
        s(
            "toggle-cc-bcc",
            Writing,
            &["alt-t"],
            C,
            boxed::<ToggleCcBcc>,
        ),
        s(
            "bold",
            Writing,
            &["cmd-b", "ctrl-b"],
            E,
            boxed::<gpui::NoAction>,
        ),
        s(
            "italic",
            Writing,
            &["cmd-i", "ctrl-i"],
            E,
            boxed::<gpui::NoAction>,
        ),
        s(
            "underline",
            Writing,
            &["cmd-u", "ctrl-u"],
            E,
            boxed::<gpui::NoAction>,
        ),
        s(
            "link",
            Writing,
            &["cmd-k", "ctrl-k"],
            E,
            boxed::<gpui::NoAction>,
        ),
        s(
            "paste-plain",
            Writing,
            &["cmd-shift-v", "alt-cmd-shift-v", "ctrl-shift-v"],
            E,
            boxed::<gpui::NoAction>,
        ),
        s(
            "command-palette",
            App,
            &["cmd-k", "ctrl-k"],
            None,
            boxed::<TogglePalette>,
        ),
        s("context-menu", App, CONTEXT_MENU, M, boxed::<ContextMenu>),
        s(
            "focus-search",
            App,
            &["/", "cmd-f", "ctrl-f"],
            Some("Mail"),
            boxed::<FocusSearch>,
        ),
        s(
            "search-anywhere",
            App,
            &["alt-t"],
            F,
            boxed::<SearchAnywhere>,
        ),
        s("reload", App, &["cmd-r", "ctrl-r"], None, boxed::<Reload>),
        s(
            "toggle-sidebar",
            App,
            &["cmd-b", "ctrl-b"],
            None,
            boxed::<ToggleSidebar>,
        ),
        s(
            "toggle-list",
            App,
            &["cmd-shift-b", "ctrl-shift-b"],
            None,
            boxed::<ToggleList>,
        ),
        s(
            "toggle-theme",
            App,
            &["cmd-shift-l", "ctrl-shift-l"],
            None,
            boxed::<ToggleTheme>,
        ),
        s(
            "shortcuts",
            App,
            &["?", "shift-/"],
            M,
            boxed::<ToggleShortcuts>,
        ),
        // The next and the previous Space (`app::spaces`); ⌃1 to ⌃9 are fixed.
        s("next-space", App, &["ctrl-tab"], None, boxed::<NextSpace>),
        s(
            "prev-space",
            App,
            &["ctrl-shift-tab"],
            None,
            boxed::<PrevSpace>,
        ),
        s("settings", App, &["cmd-,"], None, boxed::<OpenSettings>),
        s("print", App, &["cmd-p"], None, boxed::<Print>),
        s(
            "print-message",
            App,
            &["cmd-shift-p"],
            None,
            boxed::<PrintMessage>,
        ),
        s("close-window", App, &["cmd-w"], None, boxed::<HideWindow>),
        s("minimise", App, &["cmd-m"], None, boxed::<Minimize>),
        s("hide-app", App, &["cmd-h"], None, boxed::<HideApp>),
    ]
};

pub fn find(id: &str) -> Option<&'static Shortcut> {
    TABLE.iter().find(|s| s.id == id)
}

/// What the id of a command palette row starts with, when a key was given to it there and
/// it is no action of the table: a mailbox, a label, an account (`app::palette_keys`).
pub const ROW: &str = "palette:";

/// Every such row, as the table would have it: no key of its own, and one given to it works
/// where the mail view's do (with ⌘ or ⌃, while typing in one of its fields too).
static PALETTE_ROW: Shortcut = Shortcut {
    id: ROW,
    section: Section::Reading,
    defaults: &[],
    chord: Some("Mail"),
    action: || Box::new(gpui::NoAction),
};

/// The action of the table with this id, or `PALETTE_ROW` for a row's.
pub fn given(id: &str) -> Option<&'static Shortcut> {
    if id.starts_with(ROW) {
        Some(&PALETTE_ROW)
    } else {
        find(id)
    }
}

/// The palette's rows with keys, by id.
pub fn rows(overrides: &Overrides) -> impl Iterator<Item = (&String, &Vec<String>)> {
    overrides.iter().filter(|(id, _)| id.starts_with(ROW))
}

// ------------------------------------------------------------------ keys

/// The keys changed from their defaults, by action id (or a palette row's, `ROW`). An empty
/// list: no key at all.
pub type Overrides = BTreeMap<String, Vec<String>>;

/// The overrides in effect, read by everything that shows a key.
static CURRENT: LazyLock<RwLock<Overrides>> = LazyLock::new(Default::default);

pub fn current() -> Overrides {
    CURRENT.read().map(|o| o.clone()).unwrap_or_default()
}

pub fn set_current(overrides: Overrides) {
    if let Ok(mut current) = CURRENT.write() {
        *current = overrides;
    }
}

/// The names GPUI gives to modifiers pressed on their own, which are no key.
const MODIFIER_NAMES: [&str; 5] = ["shift", "control", "alt", "platform", "function"];

/// A key in one spelling (GPUI's own, modifiers in its order), or `None` when it is no key
/// a binding can take. A sequence has two steps at most.
pub fn normalize(key: &str) -> Option<String> {
    let steps = key
        .split_whitespace()
        .map(|step| {
            let parsed = keystroke(step)?;
            (!MODIFIER_NAMES.contains(&parsed.key.as_str()))
                .then(|| parsed.unparse(crate::shortcuts::OS))
        })
        .collect::<Option<Vec<_>>>()?;
    (!steps.is_empty() && steps.len() <= 2).then(|| steps.join(" "))
}

/// Whether the key has ⌘ or ⌃ (in any step).
fn is_chord(key: &str) -> bool {
    key.split_whitespace()
        .any(|step| keystroke(step).is_some_and(|k| k.modifiers.platform || k.modifiers.control))
}

/// Whether the key has ⌥ (Alt), which types nothing the fields need once a binding has it.
fn is_alt(key: &str) -> bool {
    keystroke(key).is_some_and(|k| k.modifiers.alt)
}

/// Whether the action's keys act over a text field of its own place: the composer's and the
/// search panel's. They can have ⌥ alone.
fn over_fields(shortcut: &Shortcut) -> bool {
    matches!(shortcut.chord, Some(COMPOSER) | Some(FINDER))
}

/// Where a key of the action applies. The editor's keys apply in the editor alone.
pub fn context_for(shortcut: &Shortcut, key: &str) -> Option<&'static str> {
    if shortcut.chord == Some(EDITOR) {
        Some(EDITOR)
    } else if is_chord(key) || over_fields(shortcut) {
        shortcut.chord
    } else {
        Some(MAIL)
    }
}

/// Whether the action's key must have a modifier: the composer's, the search panel's and the
/// editor's run while typing, so a plain key would type nothing else.
pub fn needs_chord(shortcut: &Shortcut) -> bool {
    over_fields(shortcut) || shortcut.chord == Some(EDITOR)
}

/// Whether `key` can be given to the action: one step, with ⌘ or ⌃ (or ⌥,
/// `over_fields`), where typing goes on.
pub fn fits(shortcut: &Shortcut, key: &str) -> bool {
    !needs_chord(shortcut)
        || (!key.contains(' ') && (is_chord(key) || over_fields(shortcut) && is_alt(key)))
}

fn defaults_of(shortcut: &Shortcut) -> Vec<String> {
    shortcut
        .defaults
        .iter()
        .filter_map(|key| normalize(key))
        .collect()
}

/// The action's keys with `overrides`.
pub fn keys_in(overrides: &Overrides, shortcut: &Shortcut) -> Vec<String> {
    overrides
        .get(shortcut.id)
        .cloned()
        .unwrap_or_else(|| defaults_of(shortcut))
}

/// The action's keys now.
/// Whether any action of the table, or row of the palette, has `key` now (its defaults, a
/// preset or the user's).
pub fn in_table(key: &str) -> bool {
    let current = current();
    TABLE
        .iter()
        .any(|shortcut| keys_in(&current, shortcut).iter().any(|k| k == key))
        || rows(&current).any(|(_, keys)| keys.iter().any(|k| k == key))
}

pub fn keys(id: &str) -> Vec<String> {
    let current = current();
    find(id).map_or_else(
        || current.get(id).cloned().unwrap_or_default(),
        |s| keys_in(&current, s),
    )
}

/// Every action whose keys can be changed, with those it has now.
pub fn all_keys() -> Overrides {
    let current = current();
    let keys = |s: &Shortcut| (s.id.to_string(), keys_in(&current, s));
    TABLE.iter().map(keys).collect()
}

/// `keys` for `shortcut` as shown where room is short: Nimbra's own for `None`.
pub fn shown_keys(shortcut: &Shortcut, keys: Option<Vec<String>>) -> String {
    compact(&keys.unwrap_or_else(|| defaults_of(shortcut))).join(" ")
}

/// A binding of `key` to `action` in `context`, or `None` when GPUI cannot take the key.
pub fn binding(key: &str, action: Box<dyn Action>, context: Option<&str>) -> Option<KeyBinding> {
    let context = context
        .and_then(|c| KeyBindingContextPredicate::parse(c).ok())
        .map(Rc::new);
    KeyBinding::load_for_os(&secondary(key), action, context, None, OS).ok()
}

/// A binding of a key written in the code, as `KeyBinding::new` makes one, but one that can
/// have "secondary-": ⌘ on a Mac, Ctrl elsewhere.
pub fn fixed<A: Action>(key: &str, action: A, context: Option<&str>) -> KeyBinding {
    binding(key, Box::new(action), context).expect("a key and context GPUI takes")
}

/// `key` as GPUI writes it. Nimbra's "cmd" is ⌘ on a Mac and Ctrl elsewhere (the table,
/// the presets and the keys people saved have it), which GPUI calls "secondary". No key is
/// named "cmd", so only modifiers change.
fn secondary(key: &str) -> String {
    key.split('-')
        .map(|part| {
            if part.eq_ignore_ascii_case("cmd") {
                "secondary"
            } else {
                part
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// One step of a key (`secondary`), or `None` when GPUI cannot read it.
pub fn keystroke(step: &str) -> Option<Keystroke> {
    Keystroke::parse_with_os(&secondary(step), OS).ok()
}

/// `bindings` with exact repeats taken out, the first kept. Off a Mac ⌘ is Ctrl, so an
/// action bound to both is bound twice there; on a Mac nothing repeats.
pub fn unique(bindings: Vec<KeyBinding>) -> Vec<KeyBinding> {
    let mut seen = std::collections::HashSet::new();
    bindings
        .into_iter()
        .filter(|b| {
            let keys: Vec<String> = b
                .keystrokes()
                .iter()
                .map(|k| k.unparse(crate::shortcuts::OS))
                .collect();
            seen.insert((
                keys.join(" "),
                b.predicate().map(|p| p.to_string()),
                b.action().name(),
            ))
        })
        .collect()
}

/// Every binding of the table with `overrides`. The message editor's (its formatting, and
/// the composer's keys, which its page reports itself) come last, so they win there over
/// the app's (⌘B shows the sidebar everywhere else).
pub fn bindings(overrides: &Overrides) -> Vec<KeyBinding> {
    let mut app = Vec::new();
    let mut editor = Vec::new();
    for shortcut in TABLE {
        for key in keys_in(overrides, shortcut) {
            let context = context_for(shortcut, &key);
            let made = binding(&key, (shortcut.action)(), context);
            if context == Some(MAIL) && ANSWERS.contains(&shortcut.id) {
                app.extend(binding(&key, (shortcut.action)(), Some(ANSWERING)));
            }
            if context == Some(EDITOR) {
                editor.extend(made);
                continue;
            }
            app.extend(made);
            if shortcut.chord == Some(COMPOSER) {
                editor.extend(binding(&key, Box::new(gpui::NoAction), Some(EDITOR)));
            }
        }
    }
    for (id, keys) in rows(overrides) {
        for key in keys {
            let run = Box::new(crate::app::RunPaletteRow(id.clone()));
            app.extend(binding(key, run, context_for(&PALETTE_ROW, key)));
        }
    }
    app.extend(editor);
    unique(app)
}

/// The keys the message editor's page runs itself, as GPUI writes them, by what the page
/// calls them: Send, Send later, Save draft, Attach files and Open in its own window (reported
/// to the app) and the
/// formatting. One-step keys only: the page sees one key at a time.
pub fn editor_keys() -> serde_json::Value {
    let of = |id: &str| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for key in keys(id).into_iter().filter(|k| !k.contains(' ')) {
            // Off a Mac, ⌘ and ⌃ keys are the same key.
            if !out.contains(&key) {
                out.push(key);
            }
        }
        out
    };
    serde_json::json!({
        "send": of("send"),
        "save": of("save-draft"),
        "later": of("send-later"),
        "attach": of("attach-files"),
        "cc": of("toggle-cc-bcc"),
        "discard": of("discard-draft"),
        "full": of("full-compose"),
        "bold": of("bold"),
        "italic": of("italic"),
        "underline": of("underline"),
        "link": of("link"),
        "plain": of("paste-plain"),
        "ai": of("ai-compose"),
    })
}

// ------------------------------------------------------------------ glyphs

/// A key's name in the language shown, as its keyboards have it ("Strg", "Entrée"). `None`
/// for one drawn as a symbol or written the same everywhere (Alt, Tab, F5, a letter).
fn key_name(key: &str) -> Option<SharedString> {
    Some(match key {
        "ctrl" => t!("keyboard-key-ctrl"),
        "shift" => t!("keyboard-key-shift"),
        "enter" => t!("keyboard-key-enter"),
        "backspace" => t!("keyboard-key-backspace"),
        "delete" => t!("keyboard-key-delete"),
        "insert" => t!("keyboard-key-insert"),
        "home" => t!("keyboard-key-home"),
        "end" => t!("keyboard-key-end"),
        "pageup" => t!("keyboard-key-page-up"),
        "pagedown" => t!("keyboard-key-page-down"),
        "space" => t!("keyboard-key-space"),
        "escape" => t!("keyboard-key-escape"),
        _ => return None,
    })
}

/// A key hint as it is shown: the Mac's own on a Mac ("⇧⌘F"); elsewhere written out, with
/// ⌘ as Ctrl ("Ctrl+Shift+F"), as `cmd` bindings are Ctrl ones there. One written out
/// already (`glyph`) stays as it is.
pub fn shown(hint: &str) -> String {
    if cfg!(target_os = "macos") {
        return hint.to_string();
    }
    let named = |key: &str| key_name(key).unwrap_or_default().to_string();
    hint.split(' ')
        .map(|step| {
            let rest = step.trim_start_matches(['⌃', '⌥', '⇧', '⌘']);
            let mods = &step[..step.len() - rest.len()];
            let mut parts: Vec<String> = Vec::new();
            if mods.contains(['⌃', '⌘']) {
                parts.push(named("ctrl"));
            }
            if mods.contains('⌥') {
                parts.push("Alt".into());
            }
            if mods.contains('⇧') {
                parts.push(named("shift"));
            }
            parts.push(match rest {
                // A modifier alone (a hint drawn as ⌘ then J).
                "" => return parts.join("+"),
                "↵" => named("enter"),
                "⌫" => named("backspace"),
                "⌦" => named("delete"),
                "⇥" => "Tab".into(),
                "esc" | "Esc" => named("escape"),
                key => key.into(),
            });
            parts.join("+")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A key as Windows writes it: "ctrl-shift-b" is Ctrl+Shift+B.
fn pc_glyph(k: &Keystroke) -> String {
    let m = k.modifiers;
    let named = |key: &str| key_name(key).map(|name| name.to_string());
    let mut parts: Vec<String> = Vec::new();
    if m.control {
        parts.extend(named("ctrl"));
    }
    if m.alt {
        parts.push("Alt".into());
    }
    if m.shift {
        parts.extend(named("shift"));
    }
    if m.platform {
        parts.push("Win".into());
    }
    parts.push(match k.key.as_str() {
        "up" => "↑".into(),
        "down" => "↓".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        key => named(key).unwrap_or_else(|| {
            let mut chars = key.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        }),
    });
    parts.join("+")
}

/// A key as the Mac writes it: "cmd-shift-b" is ⇧⌘B, "g i" is G I.
pub fn glyph(key: &str) -> String {
    key.split_whitespace()
        .map(step_glyph)
        .collect::<Vec<_>>()
        .join(" ")
}

fn step_glyph(step: &str) -> String {
    let Some(k) = keystroke(step) else {
        return step.to_string();
    };
    let m = k.modifiers;
    // ⇧/ is ? on the keyboards GPUI spells it for.
    if k.key == "/" && m.shift && !m.control && !m.alt && !m.platform && !m.function {
        return "?".into();
    }
    if cfg!(not(target_os = "macos")) {
        return pc_glyph(&k);
    }
    let mut out = String::new();
    if m.function {
        out.push_str("fn ");
    }
    if m.control {
        out.push('⌃');
    }
    if m.alt {
        out.push('⌥');
    }
    if m.shift {
        out.push('⇧');
    }
    if m.platform {
        out.push('⌘');
    }
    let name = match k.key.as_str() {
        "enter" => "↵".to_string(),
        "backspace" => "⌫".into(),
        "delete" => "⌦".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "escape" => "esc".into(),
        "tab" => "⇥".into(),
        key if key.chars().count() == 1 => key.to_uppercase(),
        key if key.starts_with('f') && key[1..].chars().all(|c| c.is_ascii_digit()) => {
            key.to_uppercase()
        }
        key => key_name(key).map_or_else(
            || {
                let mut chars = key.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect())
                    .unwrap_or_default()
            },
            |name| name.to_string(),
        ),
    };
    out.push_str(&name);
    out
}

/// The keys as caps, one per glyph (? and ⇧/ are one cap), each with the keys it stands for.
pub fn caps(keys: &[String]) -> Vec<(String, Vec<String>)> {
    let mut caps: Vec<(String, Vec<String>)> = Vec::new();
    for key in keys {
        let glyph = glyph(key);
        match caps.iter_mut().find(|(g, _)| *g == glyph) {
            Some((_, keys)) => keys.push(key.clone()),
            None => caps.push((glyph, vec![key.clone()])),
        }
    }
    caps
}

/// The keys to show where room is short (the ? sheet, tooltips, the menu bar): without
/// the ⌃ twin of a ⌘ key.
pub fn compact(keys: &[String]) -> Vec<String> {
    let twin_of = |key: &str| -> Option<String> {
        let k = keystroke(key)?;
        if key.contains(' ') || !k.modifiers.control || k.modifiers.platform {
            return None;
        }
        let mut cmd = k.clone();
        cmd.modifiers.control = false;
        cmd.modifiers.platform = true;
        Some(cmd.unparse(crate::shortcuts::OS))
    };
    let shown: Vec<String> = keys
        .iter()
        .filter(|key| twin_of(key).is_none_or(|cmd| !keys.contains(&cmd)))
        .cloned()
        .collect();
    caps(&shown).into_iter().map(|(glyph, _)| glyph).collect()
}

/// The key a tooltip or hint shows for the action: its first, or nothing.
pub fn label(id: &str) -> SharedString {
    compact(&keys(id))
        .into_iter()
        .next()
        .map(SharedString::from)
        .unwrap_or_default()
}

// ------------------------------------------------------------------ changes

/// Whether two keys clash: the same, or one starts the other (G and G I).
pub fn clashes(a: &str, b: &str) -> bool {
    a == b || b.starts_with(&format!("{a} ")) || a.starts_with(&format!("{b} "))
}

/// Who has a key already.
#[derive(Debug, PartialEq)]
pub enum Taken {
    Free,
    /// The action itself.
    Own,
    /// A key that cannot be changed, by what it does.
    Fixed(SharedString),
    /// Other actions, or rows of the palette, by id.
    Used(Vec<String>),
}

/// Who has `key` (normalized) besides `id`. `fixed` is the keys that stay, with their names.
pub fn taken(
    overrides: &Overrides,
    id: &str,
    key: &str,
    fixed: &[(String, SharedString)],
) -> Taken {
    if let Some((_, name)) = fixed.iter().find(|(k, _)| clashes(k, key)) {
        return Taken::Fixed(name.clone());
    }
    let Some(own) = given(id) else {
        return Taken::Free;
    };
    let mut used = Vec::new();
    for shortcut in TABLE.iter().filter(|s| meet(own, s)) {
        if keys_in(overrides, shortcut).iter().any(|k| clashes(k, key)) {
            if shortcut.id == id {
                if keys_in(overrides, shortcut).iter().any(|k| k == key) {
                    return Taken::Own;
                }
            } else {
                used.push(shortcut.id.to_string());
            }
        }
    }
    if meet(own, &PALETTE_ROW) {
        for (row, keys) in rows(overrides) {
            if row != id && keys.iter().any(|k| clashes(k, key)) {
                used.push(row.clone());
            } else if row == id && keys.iter().any(|k| k == key) {
                return Taken::Own;
            }
        }
    }
    if used.is_empty() {
        Taken::Free
    } else {
        Taken::Used(used)
    }
}

/// Whether an action's keys work in the mail view: not the composer's or the editor's.
fn works_in_mail(shortcut: &Shortcut) -> bool {
    shortcut.chord != Some(EDITOR) && shortcut.chord != Some(COMPOSER)
}

/// `works_in_mail` for the action with this id.
pub fn in_mail(id: &str) -> bool {
    given(id).is_some_and(works_in_mail)
}

/// The actions of the table with a key that clashes with `key` in the mail view, where a
/// quick action's works.
fn users_in_mail<'a>(
    overrides: &'a Overrides,
    key: &'a str,
) -> impl Iterator<Item = &'static Shortcut> + 'a {
    TABLE
        .iter()
        .filter(|s| works_in_mail(s))
        .filter(move |s| keys_in(overrides, s).iter().any(|k| clashes(k, key)))
}

/// `taken` for a quick action's key (`quick_actions`), which is no action of the table.
pub fn taken_in_mail(overrides: &Overrides, key: &str, fixed: &[(String, SharedString)]) -> Taken {
    if let Some((_, name)) = fixed.iter().find(|(k, _)| clashes(k, key)) {
        return Taken::Fixed(name.clone());
    }
    let mut used: Vec<String> = users_in_mail(overrides, key)
        .map(|s| s.id.to_string())
        .collect();
    let with_it = rows(overrides).filter(|(_, keys)| keys.iter().any(|k| clashes(k, key)));
    used.extend(with_it.map(|(row, _)| row.clone()));
    if used.is_empty() {
        Taken::Free
    } else {
        Taken::Used(used)
    }
}

/// Takes `key`, and any that clashes with it, from the actions of the mail view and the rows
/// of the palette, for a quick action to have it.
pub fn give_up(overrides: &Overrides, key: &str) -> Overrides {
    let mut next = without_rows_keys(overrides, &[key.to_string()]);
    for shortcut in users_in_mail(overrides, key) {
        let mut kept = keys_in(overrides, shortcut);
        kept.retain(|k| !clashes(k, key));
        put(&mut next, shortcut, kept);
    }
    next
}

/// Whether two actions' keys can meet: the message editor's formatting is only ever pressed
/// in the editor, where it wins, so it shares keys with the app's (⌘B is Bold there and the
/// sidebar everywhere else). The composer's keys run in the editor too, so they meet both.
/// Writing help is one key in two places: in the composer it opens its menu (the
/// composer's is the deeper context, so it wins there), and the reader's never runs while
/// typing. Cc and Bcc, and the search panel's Trash and Spam, are one key in two places too.
fn meet(a: &Shortcut, b: &Shortcut) -> bool {
    const ONE_KEY: [(&str, &str); 2] = [
        ("ai-summarize", "ai-compose"),
        ("toggle-cc-bcc", "search-anywhere"),
    ];
    if ONE_KEY
        .iter()
        .any(|&(x, y)| (a.id, b.id) == (x, y) || (a.id, b.id) == (y, x))
    {
        return false;
    }
    let editor = |s: &Shortcut| s.chord == Some(EDITOR);
    let app = |s: &Shortcut| !editor(s) && s.chord != Some(COMPOSER);
    !(editor(a) && app(b) || editor(b) && app(a))
}

/// Keeps only what differs from the defaults.
fn put(overrides: &mut Overrides, shortcut: &Shortcut, keys: Vec<String>) {
    if keys == defaults_of(shortcut) {
        overrides.remove(shortcut.id);
    } else {
        overrides.insert(shortcut.id.to_string(), keys);
    }
}

/// Gives `id` the one key `key`, in place of the keys it had, and takes it (and any key it
/// clashes with) from every other action, which may be left with none.
pub fn replace(overrides: &Overrides, id: &str, key: &str) -> Overrides {
    set_keys(overrides, id, &[key.to_string()])
}

/// `overrides` with `keys` for `id` (none given: Nimbra's own), as an assistant asks: held to
/// what Settings takes, and taken from the other actions as it does. `Err` says why not.
pub fn asked(
    overrides: &Overrides,
    id: &str,
    keys: Option<&[String]>,
    fixed: &[(String, SharedString)],
) -> Result<Overrides, String> {
    let shortcut = find(id).ok_or_else(|| format!("no action {id} to give keys to"))?;
    let Some(keys) = keys else {
        return Ok(set_keys(overrides, id, &defaults_of(shortcut)));
    };
    let mut clean = Vec::new();
    for key in keys {
        let key = normalize(key)
            .filter(|key| fits(shortcut, key))
            .ok_or_else(|| format!("{id} can't have the key {key}"))?;
        if let Taken::Fixed(name) = taken(overrides, id, &key, fixed) {
            return Err(format!("{key} is always {name}: give {id} another key"));
        }
        if !clean.contains(&key) {
            clean.push(key);
        }
    }
    Ok(set_keys(overrides, id, &clean))
}

/// `overrides` with `keys`, and any that clashes with one, taken from the palette's rows. A
/// row has no key of its own to come back to: left with none, it is not kept.
fn without_rows_keys(overrides: &Overrides, keys: &[String]) -> Overrides {
    let mut next = overrides.clone();
    for (row, had) in rows(overrides) {
        let mut kept = had.clone();
        kept.retain(|k| !keys.iter().any(|key| clashes(k, key)));
        if kept.is_empty() {
            next.remove(row);
        } else {
            next.insert(row.clone(), kept);
        }
    }
    next
}

/// Gives `id` exactly `keys`, taking each from the other actions.
fn set_keys(overrides: &Overrides, id: &str, keys: &[String]) -> Overrides {
    let Some(own) = given(id) else {
        return overrides.clone();
    };
    let mut next = if meet(own, &PALETTE_ROW) {
        without_rows_keys(overrides, keys)
    } else {
        overrides.clone()
    };
    if id.starts_with(ROW) {
        if keys.is_empty() {
            next.remove(id);
        } else {
            next.insert(id.to_string(), keys.to_vec());
        }
    }
    for shortcut in TABLE {
        if shortcut.id == id {
            put(&mut next, shortcut, keys.to_vec());
            continue;
        }
        if !meet(own, shortcut) {
            continue;
        }
        let had = keys_in(overrides, shortcut);
        let kept: Vec<String> = had
            .iter()
            .filter(|k| !keys.iter().any(|key| clashes(k, key)))
            .cloned()
            .collect();
        if kept != had {
            put(&mut next, shortcut, kept);
        }
    }
    next
}

/// The other actions, and rows of the palette, that would lose a key if `id` took `keys`.
pub fn losers(overrides: &Overrides, id: &str, keys: &[String]) -> Vec<String> {
    let Some(own) = given(id) else {
        return Vec::new();
    };
    let lost = |had: &[String]| had.iter().any(|k| keys.iter().any(|key| clashes(k, key)));
    TABLE
        .iter()
        .filter(|shortcut| shortcut.id != id && meet(own, shortcut))
        .filter(|shortcut| lost(&keys_in(overrides, shortcut)))
        .map(|shortcut| shortcut.id.to_string())
        .chain(
            rows(overrides)
                .filter(|(row, had)| *row != id && meet(own, &PALETTE_ROW) && lost(had))
                .map(|(row, _)| row.clone()),
        )
        .collect()
}

/// The action's own keys out of the box.
pub fn defaults(id: &str) -> Vec<String> {
    find(id).map(defaults_of).unwrap_or_default()
}

/// Whether the action's keys are not its defaults.
pub fn changed(overrides: &Overrides, id: &str) -> bool {
    overrides.contains_key(id)
}

/// The action's keys back to its defaults, taken from any action that has one of them now
/// (`losers` says which, to ask first).
pub fn reset_taking(overrides: &Overrides, id: &str) -> Overrides {
    let mut next = set_keys(overrides, id, &defaults(id));
    next.remove(id);
    next
}

/// Leaves `id` with no key at all.
pub fn clear(overrides: &Overrides, id: &str) -> Overrides {
    set_keys(overrides, id, &[])
}

// ------------------------------------------------------------------ presets

/// A set of keys to start from: Nimbra's own, or another mail app's, for someone coming
/// from it or using both. A preset is overrides like any change made in Settings (keys a
/// preset takes from another action are taken as a change would take them), so changing a
/// key after choosing one keeps working the same way. Which one is in use is not kept:
/// it is the one the keys now are closest to (`Preset::nearest`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    Nimbra,
    Gmail,
    AppleMail,
    Outlook,
}

impl Preset {
    /// The presets offered here: Apple Mail's only on a Mac.
    pub fn offered() -> &'static [Preset] {
        if cfg!(target_os = "macos") {
            &[
                Preset::Nimbra,
                Preset::Gmail,
                Preset::AppleMail,
                Preset::Outlook,
            ]
        } else {
            &[Preset::Nimbra, Preset::Gmail, Preset::Outlook]
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Preset::Nimbra => "Nimbra",
            Preset::Gmail => "Gmail",
            Preset::AppleMail => "Apple Mail",
            Preset::Outlook => "Outlook",
        }
    }

    /// The keys each action has in this preset, where they are not Nimbra's, in order:
    /// a later one takes its keys from an earlier one.
    fn changes(self) -> &'static [(&'static str, &'static [&'static str])] {
        match self {
            Preset::Nimbra => &[],
            Preset::Gmail => GMAIL,
            Preset::AppleMail => APPLE_MAIL,
            Preset::Outlook if cfg!(target_os = "macos") => OUTLOOK_MAC,
            Preset::Outlook => OUTLOOK_WINDOWS,
        }
    }

    /// The overrides this preset is.
    pub fn overrides(self) -> Overrides {
        self.changes()
            .iter()
            .fold(Overrides::new(), |overrides, (id, keys)| {
                // Once each: off a Mac, ⌘ and Ctrl are one key (cmd-backspace is
                // ctrl-backspace), as a saved file reads them.
                let mut once: Vec<String> = Vec::new();
                for key in keys.iter().filter_map(|k| normalize(k)) {
                    if !once.contains(&key) {
                        once.push(key);
                    }
                }
                set_keys(&overrides, id, &once)
            })
    }

    /// The preset `overrides` are closest to, and how many actions' keys differ from it
    /// (0: exactly it). Nimbra's on a tie.
    pub fn nearest(overrides: &Overrides) -> (Preset, usize) {
        // Reading the presets' keys takes longer than comparing them, and Settings asks at
        // each frame.
        static OFFERED: std::sync::LazyLock<Vec<(Preset, Overrides)>> =
            std::sync::LazyLock::new(|| {
                let offered = Preset::offered().iter();
                offered
                    .map(|preset| (*preset, preset.overrides()))
                    .collect()
            });
        OFFERED
            .iter()
            .map(|(preset, keys)| (*preset, differences(keys, overrides)))
            .min_by_key(|&(_, differ)| differ)
            .unwrap_or((Preset::Nimbra, overrides.len()))
    }
}

/// How many actions, and rows of the palette, have other keys in `a` than in `b`.
fn differences(a: &Overrides, b: &Overrides) -> usize {
    let changed = TABLE
        .iter()
        .filter(|s| keys_in(a, s) != keys_in(b, s))
        .count();
    let given = rows(a).filter(|(id, keys)| b.get(*id) != Some(*keys));
    changed + given.count() + rows(b).filter(|(id, _)| !a.contains_key(*id)).count()
}

/// Gmail's keys (with its keyboard shortcuts on), where they are not Nimbra's. Each preset
/// has only keys its app's own help pages list (support.google.com/mail/answer/6594,
/// support.apple.com's Mail guide, support.microsoft.com's Outlook pages).
static GMAIL: &[(&str, &[&str])] = &[
    ("full-view", &["enter", "o"]),
    ("open-in-window", &["shift-o"]),
    ("back", &["cmd-[", "u"]),
    ("mark-unread", &["shift-u", "shift-i"]),
    ("snooze", &["b"]),
    (
        "trash",
        &[
            "#",
            "shift-3",
            "backspace",
            "delete",
            "cmd-backspace",
            "ctrl-backspace",
        ],
    ),
];

/// Apple Mail's, where they are not Nimbra's: its keys are added to Nimbra's single
/// letters, which it has none of.
static APPLE_MAIL: &[(&str, &[&str])] = &[
    ("reply", &["r", "cmd-r"]),
    ("reply-all", &["a", "cmd-shift-r"]),
    ("forward-message", &["f", "cmd-shift-f"]),
    ("reload", &["cmd-shift-n"]),
    ("mark-done", &["e", "ctrl-cmd-a"]),
    ("mark-unread", &["u", "cmd-shift-u"]),
    ("send", &["cmd-shift-d", "cmd-enter", "ctrl-enter"]),
    ("toggle-sidebar", &["ctrl-cmd-s", "cmd-b", "ctrl-b"]),
    ("report-spam", &["!", "shift-1", "cmd-shift-j"]),
    ("focus-search", &["/", "alt-cmd-f"]),
    ("find-in-message", &["cmd-f", "ctrl-f"]),
];

/// Outlook for Mac's.
static OUTLOOK_MAC: &[(&str, &[&str])] = &[
    ("next", &["j", "down", "ctrl-]"]),
    ("prev", &["k", "up", "ctrl-["]),
    ("full-view", &["enter", "cmd-o"]),
    ("reply", &["r", "cmd-r"]),
    ("reply-all", &["a", "cmd-shift-r"]),
    ("forward-message", &["f", "cmd-j"]),
    ("mark-done", &["e", "ctrl-e"]),
    ("mark-unread", &["u", "cmd-t", "cmd-shift-t"]),
    ("toggle-star", &["s", "ctrl-5"]),
    ("reload", &["ctrl-cmd-k"]),
    ("attach-files", &["cmd-e"]),
    ("focus-search", &["/", "alt-cmd-f", "cmd-f", "ctrl-f"]),
];

/// Outlook for Windows' (its own set, not the Gmail or Yahoo set it can be switched to).
static OUTLOOK_WINDOWS: &[(&str, &[&str])] = &[
    ("next", &["j", "down", "ctrl-shift-."]),
    ("prev", &["k", "up", "ctrl-shift-,"]),
    ("reply", &["r", "ctrl-r"]),
    ("reply-all", &["a", "ctrl-shift-r"]),
    ("reload", &["f9"]),
    ("forward-message", &["f", "ctrl-f"]),
    // After Forward, which takes Ctrl F from it.
    ("focus-search", &["/", "ctrl-e", "f3"]),
    ("mark-unread", &["u", "ctrl-q", "ctrl-u"]),
    ("toggle-star", &["s", "insert"]),
];

// ------------------------------------------------------------------ the file

fn path() -> Option<PathBuf> {
    crate::folders::data_file("shortcuts.json")
}

/// The overrides in a file's bytes: actions Nimbra knows, keys it can bind. Anything else
/// (a file that is not JSON, say) is left out, and leaves the defaults.
pub fn parse(bytes: &[u8]) -> Option<Overrides> {
    let raw: BTreeMap<String, Vec<String>> = serde_json::from_slice(bytes).ok()?;
    let saved = raw
        .into_iter()
        .filter_map(|(id, keys)| {
            let shortcut = given(&id)?;
            let mut clean: Vec<String> = Vec::new();
            for key in keys.iter().filter_map(|k| normalize(k)) {
                if !clean.contains(&key) && !retired(&id, &key) {
                    clean.push(key);
                }
            }
            (clean != defaults_of(shortcut)).then_some((id, clean))
        })
        .collect();
    Some(saved_keys_win(saved))
}

/// The saved keys over defaults that came after them. A change in Settings (or a preset)
/// takes its keys from every other action, so saved keys never clash with each other; but
/// an action, or a default key, added since the file was saved can clash with one of them
/// (the Gmail preset's Shift+U for Mark as unread, and Unread only's newer default). The
/// user's key wins: the clashing default is taken from the action that has it out of the
/// box, as a change made now would take it, so no key does two things or shows twice.
fn saved_keys_win(saved: Overrides) -> Overrides {
    let mut next = saved.clone();
    for shortcut in TABLE.iter().filter(|s| !saved.contains_key(s.id)) {
        let had = defaults_of(shortcut);
        let kept: Vec<String> = had
            .iter()
            .filter(|key| {
                !TABLE.iter().any(|other| {
                    other.id != shortcut.id
                        && meet(shortcut, other)
                        && saved
                            .get(other.id)
                            .is_some_and(|keys| keys.iter().any(|k| clashes(k, key)))
                }) && !(meet(shortcut, &PALETTE_ROW)
                    && rows(&saved).any(|(_, keys)| keys.iter().any(|k| clashes(k, key))))
            })
            .cloned()
            .collect();
        if kept != had {
            put(&mut next, shortcut, kept);
        }
    }
    next
}

/// Keys an action had out of the box once and another has now, which a file saved before
/// keeps with the action (the Gmail preset saved Snooze with ⌘K, now the command
/// palette's): dropped as the file is read.
const RETIRED: &[(&str, &[&str])] = &[("snooze", &["cmd-k", "ctrl-k"])];

fn retired(id: &str, key: &str) -> bool {
    RETIRED
        .iter()
        .any(|(action, keys)| *action == id && keys.contains(&key))
}

/// The overrides saved on this Mac. Missing or unreadable: none.
pub fn load() -> Overrides {
    if !crate::window_frame::kept() {
        return Overrides::new();
    }
    let Some(bytes) = path().and_then(|path| std::fs::read(path).ok()) else {
        return Overrides::new();
    };
    match parse(&bytes) {
        Some(overrides) => {
            if !overrides.is_empty() {
                eprintln!("nimbra: {} changed shortcuts", overrides.len());
            }
            overrides
        }
        None => {
            eprintln!("nimbra: the shortcuts file could not be read, using the defaults");
            Overrides::new()
        }
    }
}

/// One save at a time, so the last change is the one on disk.
static SAVING: Mutex<()> = Mutex::new(());

/// Saves the overrides in effect. Blocking: call it off the main thread.
pub fn save() {
    if !crate::window_frame::kept() {
        return;
    }
    let Some(path) = path() else {
        return;
    };
    let _one = SAVING.lock();
    let overrides = current();
    let written = serde_json::to_vec_pretty(&overrides)
        .map_err(std::io::Error::other)
        .and_then(|json| crate::folders::write_whole(&path, &json));
    if written.is_err() {
        eprintln!("nimbra: could not save the shortcuts");
    }
}

#[cfg(test)]
mod tests {
    use super::{Overrides, Preset, find, fits, normalize, replace};

    #[test]
    fn every_action_has_a_name_in_english() {
        for shortcut in super::TABLE {
            let key = format!("shortcuts-action-{}", shortcut.id);
            assert_ne!(shortcut.name().as_ref(), key, "no English for {key}");
        }
    }

    #[test]
    fn every_preset_names_real_actions_and_keys_they_can_take() {
        for preset in [Preset::Gmail, Preset::AppleMail, Preset::Outlook] {
            for (id, keys) in preset.changes() {
                let shortcut = find(id).unwrap_or_else(|| panic!("{preset:?}: no action {id}"));
                for key in *keys {
                    let key = normalize(key)
                        .unwrap_or_else(|| panic!("{preset:?}: {id} has no key {key:?}"));
                    assert!(fits(shortcut, &key), "{preset:?}: {id} cannot take {key}");
                }
            }
        }
    }

    #[test]
    fn a_preset_is_known_as_itself_and_counts_what_was_changed_since() {
        assert!(Preset::Nimbra.overrides().is_empty());
        assert_eq!(Preset::nearest(&Overrides::new()), (Preset::Nimbra, 0));
        for &preset in Preset::offered() {
            let keys = preset.overrides();
            assert_eq!(Preset::nearest(&keys), (preset, 0), "{preset:?}");
            // One key changed by hand after: still that preset, one change from it.
            let changed = replace(&keys, "print", "cmd-alt-shift-p");
            assert_eq!(Preset::nearest(&changed), (preset, 1), "{preset:?}");
        }
        let offered = Preset::offered();
        for (i, a) in offered.iter().enumerate() {
            for b in &offered[i + 1..] {
                assert_ne!(
                    a.overrides(),
                    b.overrides(),
                    "{a:?} and {b:?} are the same keys"
                );
            }
        }
    }

    #[test]
    fn hints_read_as_the_system_writes_them() {
        if cfg!(target_os = "macos") {
            assert_eq!(shown("⇧⌘F"), "⇧⌘F");
        } else {
            assert_eq!(shown("⇧⌘F"), "Ctrl+Shift+F");
            assert_eq!(shown("⌘↵"), "Ctrl+Enter");
            assert_eq!(shown("G I"), "G I");
            assert_eq!(shown("esc"), "Esc");
            assert_eq!(shown("⌘"), "Ctrl");
            // Written out already, as `glyph` writes a key.
            assert_eq!(shown("Ctrl+Shift+Enter"), "Ctrl+Shift+Enter");
        }
    }

    /// A hint's steps are parted by a space and its keys by a +, so no name has either.
    #[test]
    fn a_keys_name_is_one_word_in_every_language() {
        for language in crate::i18n::Language::ALL {
            for key in [
                "ctrl",
                "shift",
                "enter",
                "backspace",
                "delete",
                "insert",
                "home",
                "end",
                "page-up",
                "page-down",
                "space",
                "escape",
            ] {
                let id = format!("keyboard-key-{key}");
                let name = crate::i18n::lookup_in(language, &id).expect("named");
                assert!(!name.is_empty(), "{id} in {}", language.id());
                assert!(!name.contains([' ', '+']), "{name} in {}", language.id());
            }
        }
        let german = |key| crate::i18n::lookup_in(crate::i18n::Language::German, key).unwrap();
        assert_eq!(german("keyboard-key-ctrl"), "Strg");
        assert_eq!(german("keyboard-key-delete"), "Entf");
    }

    use super::*;

    /// Reply, Reply all and Forward answer from an email while a message is written, never
    /// from inside the message: there "a" is typed (the reply in the reader once took it).
    #[test]
    fn answers_are_typed_inside_a_message() {
        let answering = KeyBindingContextPredicate::parse(ANSWERING).unwrap();
        let at = |stack: &[&str]| {
            let contexts: Vec<gpui::KeyContext> = stack
                .iter()
                .map(|c| gpui::KeyContext::parse(c).unwrap())
                .collect();
            answering.eval(&contexts)
        };
        // The email in the reader, with a reply open under it.
        assert!(at(&["Composer"]));
        // The reply in the reader, the floating card, the docked one: the editor (Nimbra's
        // own or a web view's), a field, a button.
        assert!(!at(&["Composer", "ComposeCard", "Editor"]));
        assert!(!at(&["Composer", "ComposeCard", "TextInput"]));
        assert!(!at(&["Composer", "ComposeCard"]));
        assert!(!at(&[
            "Composer",
            "Composer ComposeCard",
            "ComposeCard",
            "Editor"
        ]));
        // A field in the reader (search in the email, say).
        assert!(!at(&["Composer", "TextInput"]));
    }

    /// The bindings `main.rs` had before the table, for the actions now in it:
    /// (key, context, action).
    const BEFORE: &[(&str, Option<&str>, &str)] = &[
        // Once fixed in main.rs, now in the table with the same keys and contexts.
        ("enter", M, "Confirm"),
        ("cmd-enter", Some("Composer"), "SendMail"),
        ("ctrl-enter", Some("Composer"), "SendMail"),
        ("cmd-s", Some("Composer"), "SaveDraft"),
        ("ctrl-s", Some("Composer"), "SaveDraft"),
        ("cmd-shift-f", Some("Composer"), "ToggleFullCompose"),
        ("ctrl-shift-f", Some("Composer"), "ToggleFullCompose"),
        ("cmd-z", Some("Mail"), "Undo"),
        ("ctrl-z", Some("Mail"), "Undo"),
        ("cmd-,", None, "OpenSettings"),
        ("cmd-p", None, "Print"),
        ("cmd-shift-p", None, "PrintMessage"),
        ("cmd-w", None, "HideWindow"),
        ("cmd-h", None, "HideApp"),
        ("cmd-m", None, "Minimize"),
        // The editor's formatting: the page runs it, the app leaves it alone.
        ("cmd-b", Some("Editor"), "zed::NoAction"),
        ("ctrl-b", Some("Editor"), "zed::NoAction"),
        ("cmd-i", Some("Editor"), "zed::NoAction"),
        ("ctrl-i", Some("Editor"), "zed::NoAction"),
        ("cmd-u", Some("Editor"), "zed::NoAction"),
        ("ctrl-u", Some("Editor"), "zed::NoAction"),
        ("cmd-k", Some("Editor"), "zed::NoAction"),
        ("ctrl-k", Some("Editor"), "zed::NoAction"),
        ("cmd-shift-v", Some("Editor"), "zed::NoAction"),
        ("alt-cmd-shift-v", Some("Editor"), "zed::NoAction"),
        ("ctrl-shift-v", Some("Editor"), "zed::NoAction"),
        ("/", M, "FocusSearch"),
        ("cmd-f", Some("Mail"), "FocusSearch"),
        ("ctrl-f", Some("Mail"), "FocusSearch"),
        ("c", M, "Compose"),
        ("r", M, "Reply"),
        ("a", M, "ReplyAll"),
        ("t", M, "ReplyWith"),
        ("f", M, "ForwardMessage"),
        ("j", M, "Next"),
        ("down", M, "Next"),
        ("k", M, "Prev"),
        ("up", M, "Prev"),
        ("e", M, "MarkDone"),
        ("z", M, "Undo"),
        ("s", M, "ToggleStar"),
        ("u", M, "MarkUnread"),
        ("shift-v", M, "ToggleOriginal"),
        ("cmd-backspace", M, "Trash"),
        ("backspace", M, "Trash"),
        ("delete", M, "Trash"),
        ("ctrl-backspace", M, "Trash"),
        ("cmd-k", None, "TogglePalette"),
        // Writing help, added with the table.
        ("cmd-j", M, "AiSummarize"),
        ("ctrl-j", M, "AiSummarize"),
        ("cmd-j", Some("Composer"), "AiCompose"),
        ("ctrl-j", Some("Composer"), "AiCompose"),
        ("ctrl-k", None, "TogglePalette"),
        ("h", M, "OpenSnooze"),
        // Added since: V moves (Show original went to ⇧V).
        ("v", M, "MoveTo"),
        ("cmd-shift-l", None, "ToggleTheme"),
        ("ctrl-shift-l", None, "ToggleTheme"),
        // Spaces' next and previous, new with them.
        ("ctrl-tab", None, "NextSpace"),
        ("ctrl-shift-tab", None, "PrevSpace"),
        ("cmd-b", None, "ToggleSidebar"),
        ("cmd-shift-b", None, "ToggleList"),
        ("ctrl-shift-b", None, "ToggleList"),
        ("ctrl-b", None, "ToggleSidebar"),
        ("cmd-[", None, "Back"),
        ("cmd-]", None, "Forward"),
        ("cmd-r", None, "Reload"),
        ("ctrl-r", None, "Reload"),
        ("cmd-n", None, "Compose"),
        ("left", M, "FocusSidebar"),
        ("home", M, "First"),
        ("end", M, "Last"),
        ("cmd-up", M, "First"),
        ("cmd-down", M, "Last"),
        ("x", M, "PickThread"),
        ("shift-down", M, "PickDown"),
        ("shift-j", M, "PickDown"),
        ("shift-up", M, "PickUp"),
        ("shift-k", M, "PickUp"),
        ("o", M, "OpenInWindow"),
        // Finding words in the open conversation, new with its bar.
        ("alt-cmd-f", Some("Mail"), "FindInMessage"),
        ("ctrl-alt-f", Some("Mail"), "FindInMessage"),
        ("cmd-g", Some("Mail"), "FindNext"),
        ("ctrl-g", Some("Mail"), "FindNext"),
        ("cmd-shift-g", Some("Mail"), "FindPrev"),
        ("ctrl-shift-g", Some("Mail"), "FindPrev"),
        ("space", M, "PageDown"),
        ("shift-space", M, "PageUp"),
        ("?", M, "ToggleShortcuts"),
        ("shift-/", M, "ToggleShortcuts"),
        ("g i", M, "GoInbox"),
        ("g s", M, "GoStarred"),
        ("g b", M, "GoSnoozed"),
        ("g t", M, "GoSent"),
        ("g d", M, "GoDrafts"),
        ("g a", M, "GoAllMail"),
        ("cmd-a", M, "SelectAllThreads"),
        ("ctrl-a", M, "SelectAllThreads"),
        // Added since, in the composer.
        ("cmd-shift-a", Some("Composer"), "AttachFiles"),
        ("ctrl-shift-a", Some("Composer"), "AttachFiles"),
        ("cmd-shift-enter", Some("Composer"), "SendLaterMenu"),
        ("ctrl-shift-enter", Some("Composer"), "SendLaterMenu"),
        // And for Scheduled.
        ("g l", M, "GoScheduled"),
        ("cmd-shift-s", M, "SendScheduledNow"),
        ("ctrl-shift-s", M, "SendScheduledNow"),
        // And Report spam.
        ("!", M, "ReportSpam"),
        ("shift-1", M, "ReportSpam"),
        // And the Page keys, paging the message as Space does.
        ("pagedown", M, "PageDown"),
        ("pageup", M, "PageUp"),
        // And L, the tag button's menu.
        ("l", M, "AddLabel"),
        // And N, the conversation's note.
        ("n", M, "AddNote"),
        // And ⇧R, the Reply later pile.
        ("shift-r", M, "ReplyLater"),
        // And without a mouse: the context menu, the Unread filter, the sidebar's order and
        // nesting, and the composer's Discard (`keyboard_menus`).
        ("shift-f10", M, "ContextMenu"),
        ("menu", M, "ContextMenu"),
        ("shift-u", M, "ToggleUnreadOnly"),
        ("alt-up", M, "SidebarMoveUp"),
        ("alt-down", M, "SidebarMoveDown"),
        ("alt-right", M, "SidebarNest"),
        ("alt-left", M, "SidebarUnnest"),
        ("cmd-shift-backspace", Some("Composer"), "DiscardDraft"),
        ("ctrl-shift-backspace", Some("Composer"), "DiscardDraft"),
        // And one key for Cc and Bcc, and for the search panel's Trash and Spam.
        ("alt-t", Some("Composer"), "ToggleCcBcc"),
        ("alt-t", Some("Finder"), "SearchAnywhere"),
        // And copying the sender's address.
        ("cmd-shift-c", M, "CopySenderAddress"),
        ("ctrl-shift-c", M, "CopySenderAddress"),
        // And the Ask panel.
        ("alt-cmd-j", None, "AiAsk"),
        ("ctrl-alt-j", None, "AiAsk"),
    ];

    #[test]
    fn cmd_is_command_on_a_mac_and_ctrl_elsewhere() {
        assert_eq!(secondary("alt-cmd--"), "alt-secondary--");
        assert_eq!(secondary("g i"), "g i");
        for (os, mac) in [
            (OperatingSystem::Mac, true),
            (OperatingSystem::Windows, false),
            (OperatingSystem::Linux, false),
        ] {
            let k = Keystroke::parse_with_os(&secondary("cmd-k"), os).unwrap();
            assert_eq!((k.modifiers.platform, k.modifiers.control), (mac, !mac));
        }
    }

    fn spelled(key: &str) -> Vec<String> {
        fixed(key, gpui::NoAction, None)
            .keystrokes()
            .iter()
            .map(|k| k.unparse(crate::shortcuts::OS))
            .collect()
    }

    #[test]
    fn the_defaults_bind_what_main_did() {
        let mut before: Vec<_> = BEFORE
            .iter()
            .map(|(key, context, action)| {
                (
                    spelled(key),
                    context.map(str::to_string),
                    if action.contains("::") {
                        action.to_string()
                    } else {
                        format!("nimbra::{action}")
                    },
                )
            })
            .collect();
        let mut now: Vec<_> = TABLE
            .iter()
            .flat_map(|s| {
                s.defaults.iter().map(move |key| {
                    (
                        spelled(key),
                        context_for(s, key).map(str::to_string),
                        (s.action)().name().to_string(),
                    )
                })
            })
            .collect();
        before.sort();
        now.sort();
        assert_eq!(before, now);
        // The bindings themselves, built as at launch.
        let bound: Vec<_> = bindings(&Overrides::new())
            .iter()
            .map(|b| {
                (
                    b.keystrokes()
                        .iter()
                        .map(|k| k.unparse(crate::shortcuts::OS))
                        .collect::<Vec<_>>(),
                    b.action().name().to_string(),
                )
            })
            .collect();
        let mut bound = bound;
        bound.sort();
        let mut expected = before;
        // The composer's keys also leave the editor alone, whose page reports them itself.
        for key in [
            "cmd-enter",
            "ctrl-enter",
            "cmd-s",
            "ctrl-s",
            "cmd-shift-f",
            "ctrl-shift-f",
            "cmd-shift-a",
            "ctrl-shift-a",
            "cmd-shift-enter",
            "ctrl-shift-enter",
            "cmd-j",
            "ctrl-j",
            "cmd-shift-backspace",
            "ctrl-shift-backspace",
            "alt-t",
        ] {
            expected.push((
                spelled(key),
                Some(EDITOR.to_string()),
                "zed::NoAction".to_string(),
            ));
        }
        // Reply, Reply all and Forward also answer while a message is written (`ANSWERING`).
        for (key, action) in [
            ("r", Reply.name()),
            ("a", ReplyAll.name()),
            ("f", ForwardMessage.name()),
        ] {
            expected.push((
                spelled(key),
                Some(ANSWERING.to_string()),
                action.to_string(),
            ));
        }
        // Bound once each (`unique`): off a Mac ⌘ is Ctrl, so a ⌘ key and its ⌃ twin are one.
        expected.sort();
        expected.dedup();
        let mut expected: Vec<_> = expected.into_iter().map(|(k, _, a)| (k, a)).collect();
        expected.sort();
        assert_eq!(bound, expected);
    }

    #[test]
    fn ids_are_unique_and_every_default_is_a_key() {
        let mut ids: Vec<_> = TABLE.iter().map(|s| s.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), TABLE.len());
        for s in TABLE {
            assert_eq!(defaults_of(s).len(), s.defaults.len(), "{}", s.id);
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn keys_read_as_on_the_mac() {
        // The Mac's order: ⌃⌥⇧⌘.
        assert_eq!(glyph("cmd-shift-b"), "⇧⌘B");
        assert_eq!(glyph("cmd-f"), "⌘F");
        assert_eq!(glyph("ctrl-alt-shift-cmd-x"), "⌃⌥⇧⌘X");
        assert_eq!(glyph("cmd-enter"), "⌘↵");
        assert_eq!(glyph("backspace"), "⌫");
        assert_eq!(glyph("cmd-backspace"), "⌘⌫");
        assert_eq!(glyph("up"), "↑");
        assert_eq!(glyph("shift-down"), "⇧↓");
        assert_eq!(glyph("e"), "E");
        assert_eq!(glyph("shift-j"), "⇧J");
        assert_eq!(glyph("g i"), "G I");
        assert_eq!(glyph("?"), "?");
        assert_eq!(glyph("shift-/"), "?");
        assert_eq!(glyph("/"), "/");
        assert_eq!(glyph("cmd-["), "⌘[");
        assert_eq!(glyph("space"), "Space");
        assert_eq!(glyph("shift-space"), "⇧Space");
        assert_eq!(glyph("home"), "Home");
        assert_eq!(glyph("f5"), "F5");
        assert_eq!(glyph("escape"), "esc");
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn keys_read_as_windows_writes_them() {
        // ⌘ is Ctrl here, so a ⌘ key and its ⌃ twin read the same.
        assert_eq!(glyph("cmd-shift-b"), "Ctrl+Shift+B");
        assert_eq!(glyph("ctrl-alt-shift-x"), "Ctrl+Alt+Shift+X");
        assert_eq!(glyph("cmd-enter"), "Ctrl+Enter");
        assert_eq!(glyph("cmd-backspace"), "Ctrl+Backspace");
        assert_eq!(glyph("shift-j"), "Shift+J");
        assert_eq!(glyph("g i"), "G I");
        assert_eq!(glyph("shift-/"), "?");
        assert_eq!(glyph("escape"), "Esc");
        assert_eq!(glyph("f5"), "F5");
    }

    #[test]
    fn short_lists_leave_out_the_control_twins_and_doubles() {
        let keys = |list: &[&str]| list.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        let (cmd_k, ctrl_y) = if cfg!(target_os = "macos") {
            ("⌘K", "⌃Y")
        } else {
            ("Ctrl+K", "Ctrl+Y")
        };
        assert_eq!(compact(&keys(&["h", "cmd-k", "ctrl-k"])), ["H", cmd_k]);
        assert_eq!(compact(&keys(&["?", "shift-/"])), ["?"]);
        // A ⌃ key with no ⌘ twin stays.
        assert_eq!(compact(&keys(&["ctrl-y"])), [ctrl_y]);
        assert_eq!(
            caps(&keys(&["?", "shift-/", "x"])),
            [
                ("?".to_string(), keys(&["?", "shift-/"])),
                ("X".to_string(), keys(&["x"]))
            ]
        );
    }

    #[test]
    fn keys_have_one_spelling() {
        // ⌘ is Ctrl off a Mac.
        let (b, i) = if cfg!(target_os = "macos") {
            ("cmd-shift-b", "alt-cmd-shift-i")
        } else {
            ("ctrl-shift-b", "ctrl-alt-shift-i")
        };
        assert_eq!(normalize("shift-cmd-b").as_deref(), Some(b));
        assert_eq!(normalize("alt-shift-cmd-i").as_deref(), Some(i));
        assert_eq!(normalize("J").as_deref(), Some("shift-j"));
        assert_eq!(normalize("g  i").as_deref(), Some("g i"));
        let minus = if cfg!(target_os = "macos") {
            "cmd--"
        } else {
            "ctrl--"
        };
        assert_eq!(normalize("cmd--").as_deref(), Some(minus));
        assert_eq!(normalize(""), None);
        assert_eq!(normalize("shift"), None);
        assert_eq!(normalize("a b c"), None);
        assert_eq!(normalize("ctrl-nope-x"), None);
    }

    #[test]
    fn a_bad_file_leaves_the_defaults() {
        assert_eq!(parse(b"not json"), None);
        assert_eq!(parse(b"[1, 2]"), None);
        assert_eq!(parse(br#"{"mark-done": "e"}"#), None);
        // Unknown actions and keys that are no keys go; the rest stays.
        let parsed =
            parse(br#"{"mark-done": ["d", "shift", "D", "d"], "nope": ["x"], "reply": ["r"]}"#)
                .unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed["mark-done"], ["d", "shift-d"]);
        // No keys at all is a choice, kept.
        let none = parse(br#"{"undo": []}"#).unwrap();
        assert_eq!(keys_in(&none, find("undo").unwrap()), Vec::<String>::new());
        assert_eq!(parse(b"{}"), Some(Overrides::new()));
    }

    #[test]
    fn a_file_from_before_gives_the_command_palette_its_key_back() {
        // The Gmail preset saved Snooze with ⌘K, and Show original on ⇧V (now its own).
        let parsed =
            parse(br#"{"snooze": ["b", "cmd-k", "ctrl-k"], "toggle-original": ["shift-v"]}"#)
                .unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed["snooze"], ["b"]);
        let palette = find("command-palette").unwrap();
        // ⌘K on a Mac, Ctrl+K elsewhere (cmd- reads as ctrl- there).
        assert_eq!(keys_in(&parsed, palette), defaults_of(palette));
        assert!(keys_in(&parsed, palette).contains(&"ctrl-k".to_string()));
    }

    #[test]
    fn a_saved_key_wins_over_a_newer_default_that_clashes() {
        // The Gmail preset as saved before Unread only had ⇧U out of the box.
        let mut before = Preset::Gmail.overrides();
        before.remove("unread-only");
        let parsed = parse(&serde_json::to_vec(&before).unwrap()).unwrap();
        let unread_only = find("unread-only").unwrap();
        assert_eq!(keys_in(&parsed, unread_only), Vec::<String>::new());
        assert!(keys_in(&parsed, find("mark-unread").unwrap()).contains(&"shift-u".to_string()));
        // It is the Gmail preset, exactly, as choosing it now gives.
        assert_eq!(parsed, Preset::Gmail.overrides());
        assert_eq!(Preset::nearest(&parsed), (Preset::Gmail, 0));
        // No key is any two actions' that meet (Settings would show it twice).
        for a in TABLE {
            for b in TABLE.iter().filter(|b| b.id != a.id && meet(a, b)) {
                for key in keys_in(&parsed, a) {
                    assert!(
                        !keys_in(&parsed, b).iter().any(|k| clashes(k, &key)),
                        "{} and {} both have {key}",
                        a.id,
                        b.id
                    );
                }
            }
        }
        // Generally: a saved key takes a clashing default (a sequence's start too).
        let parsed = parse(br#"{"reply": ["g"]}"#).unwrap();
        assert_eq!(
            keys_in(&parsed, find("go-inbox").unwrap()),
            Vec::<String>::new()
        );
        assert_eq!(parsed["go-inbox"], Vec::<String>::new());
        // Keys that clash with nothing saved stay defaults, and nothing more is written.
        assert_eq!(parse(br#"{"mark-done": ["d"]}"#).unwrap().len(), 1);
    }

    #[test]
    fn replacing_moves_the_key() {
        let none = Overrides::new();
        let fixed = vec![("cmd-q".to_string(), SharedString::from("Quit"))];
        assert_eq!(
            taken(&none, "reply", "e", &fixed),
            Taken::Used(vec!["mark-done".into()])
        );
        assert_eq!(
            taken(&none, "reply", "cmd-q", &fixed),
            Taken::Fixed("Quit".into())
        );
        assert_eq!(taken(&none, "reply", "r", &fixed), Taken::Own);
        assert_eq!(taken(&none, "reply", "y", &fixed), Taken::Free);
        // G starts every Go to.
        assert!(matches!(taken(&none, "reply", "g", &fixed), Taken::Used(ids) if ids.len() == 7));

        // Replacing: Reply takes E alone, and Mark done is left with no key.
        let moved = replace(&none, "reply", "e");
        let reply = find("reply").unwrap();
        let done = find("mark-done").unwrap();
        assert_eq!(keys_in(&moved, reply), ["e"]);
        assert_eq!(keys_in(&moved, done), Vec::<String>::new());
        assert_eq!(losers(&none, "reply", &["e".into()]), ["mark-done"]);
        // Reset takes Reply's R back, and gives E back to nobody: Mark done says so first.
        assert_eq!(
            losers(&moved, "mark-done", &defaults("mark-done")),
            ["reply"]
        );
        let back = reset_taking(&moved, "mark-done");
        assert_eq!(keys_in(&back, done), ["e"]);
        assert_eq!(keys_in(&back, reply), Vec::<String>::new());
        assert!(changed(&back, "reply") && !changed(&back, "mark-done"));
        // No key at all, and every one back.
        let none_left = clear(&none, "snooze");
        assert!(keys_in(&none_left, find("snooze").unwrap()).is_empty());
        assert!(reset_taking(&none_left, "snooze").is_empty());
        // A two-step key clashes with its first step: G takes every Go to's key.
        assert_eq!(losers(&none, "reply", &["g".into()]).len(), 7);
    }

    #[test]
    fn a_palette_rows_key_is_kept_and_wins_like_an_actions() {
        let row = format!("{ROW}primary");
        let file = |json: &str| parse(json.as_bytes()).expect("a file");
        let given = file(r#"{"palette:primary": ["g p", "a b c", "g p"], "gone": ["y"]}"#);
        assert_eq!(given, [(row.clone(), vec!["g p".to_string()])].into());
        assert_eq!(taken(&given, &row, "g p", &[]), Taken::Own);
        assert_eq!(
            taken(&given, "reply", "g p", &[]),
            Taken::Used(vec![row.clone()])
        );
        assert_eq!(losers(&given, "reply", &["g p".into()]), [row.as_str()]);
        // Bold is only ever pressed in the editor, where a row's key does nothing.
        assert_eq!(taken(&given, "bold", "g p", &[]), Taken::Free);
        // Taken by an action: the row has none, and is not kept. Reset all sees the rows.
        assert_eq!(
            replace(&given, "reply", "g p"),
            [("reply".to_string(), vec!["g p".to_string()])].into()
        );
        assert_eq!(Preset::nearest(&given), (Preset::Nimbra, 1));
        // Saved over a default: the action that has it out of the box goes without.
        let over = file(r#"{"palette:primary": ["e"], "palette:done": []}"#);
        assert_eq!(over.get("mark-done"), Some(&vec![]));
        assert!(!over.contains_key("palette:done"));
        assert_eq!(replace(&Overrides::new(), &row, "e"), over);
    }

    #[test]
    fn a_quick_action_and_a_palette_row_never_share_a_key() {
        let row = format!("{ROW}primary");
        let given: Overrides = [(row.clone(), vec!["g p".to_string(), "g y".into()])].into();
        assert_eq!(
            taken_in_mail(&given, "g p", &[]),
            Taken::Used(vec![row.clone()])
        );
        assert_eq!(taken_in_mail(&given, "g q", &[]), Taken::Free);
        assert!(in_mail(&row));
        let left = give_up(&given, "g p");
        assert_eq!(left, [(row, vec!["g y".to_string()])].into());
        assert_eq!(give_up(&left, "g y"), Overrides::new());
    }

    #[test]
    fn out_of_the_box_no_key_does_two_things() {
        let none = Overrides::new();
        for shortcut in TABLE {
            let keys = keys_in(&none, shortcut);
            assert!(
                losers(&none, shortcut.id, &keys).is_empty(),
                "{}",
                shortcut.id
            );
        }
        // ⌘K is the command palette, and Link in the editor; they never take it from each
        // other.
        let key = |k: &str| vec![normalize(k).unwrap()];
        assert!(losers(&none, "link", &key("cmd-k")).is_empty());
        assert_eq!(losers(&none, "bold", &key("cmd-s")), ["save-draft"]);
    }

    #[test]
    fn writing_keys_need_a_modifier_and_stay_in_the_editor() {
        let bold = find("bold").unwrap();
        let send = find("send").unwrap();
        assert!(fits(bold, "cmd-shift-b") && fits(send, "ctrl-enter"));
        // A plain key would type nothing else, and the page sees one key at a time.
        assert!(!fits(bold, "b") && !fits(send, "g s") && !fits(send, "shift-s"));
        assert!(fits(find("mark-done").unwrap(), "g e"));
        // ⌥ will do in the composer and the search panel, not for the page's formatting.
        for id in ["toggle-cc-bcc", "search-anywhere"] {
            let shortcut = find(id).unwrap();
            assert!(fits(shortcut, "alt-t") && !fits(shortcut, "t"), "{id}");
            assert_eq!(context_for(shortcut, "alt-t"), shortcut.chord);
        }
        assert!(!fits(bold, "alt-b"));
        assert_eq!(context_for(bold, "cmd-b"), Some(EDITOR));
        assert_eq!(context_for(send, "cmd-enter"), Some(COMPOSER));
        // The page gets the keys in effect.
        let keys = editor_keys();
        // Off a Mac ⌘ is Ctrl: one key each.
        if cfg!(target_os = "macos") {
            assert_eq!(keys["bold"], serde_json::json!(["cmd-b", "ctrl-b"]));
            assert_eq!(keys["send"], serde_json::json!(["cmd-enter", "ctrl-enter"]));
        } else {
            assert_eq!(keys["bold"], serde_json::json!(["ctrl-b"]));
            assert_eq!(keys["send"], serde_json::json!(["ctrl-enter"]));
        }
    }

    #[test]
    fn a_chord_takes_the_actions_context_and_a_letter_the_mail_views() {
        let compose = find("compose").unwrap();
        assert_eq!(context_for(compose, "cmd-shift-n"), None);
        assert_eq!(context_for(compose, "n"), Some(MAIL));
        assert_eq!(context_for(compose, "alt-n"), Some(MAIL));
        let search = find("focus-search").unwrap();
        assert_eq!(context_for(search, "ctrl-s"), Some("Mail"));
    }
}

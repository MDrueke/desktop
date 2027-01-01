//! Menus and the other small pop-ups (the Undo pill, notices). Each is a window of its own,
//! so it can lie over the email, which is a native view above everything GPUI draws.

use super::*;

#[path = "notices.rs"]
mod notices;
pub(super) use notices::{Failure, NoticeClock};
use notices::{Slot, notice_role, reading_time};

/// What the reading pane's ⋯ menu can do (what the toolbar leaves out).
#[derive(Clone, Copy, PartialEq)]
pub(super) enum MoreAction {
    ToggleOriginal,
    /// The bar that finds words in the conversation (`find_bar.rs`).
    Find,
    /// Hide or show the conversation's images in the reader (`flip_open_images`).
    ToggleImages,
    /// The Snooze menu with "Only if nobody replies" on (`open_remind_menu`).
    Remind,
    /// The whole conversation (a single message with its full headers).
    Print,
    OpenInGmail,
    Spam,
    /// Writing help's summary and translation of the whole conversation (`ai_ui`).
    AiSummarize,
    AiTranslate,
    /// The conversation's note, to write or change (`note_card.rs`).
    Note,
    /// On the Reply later pile, or off it (`reply_later_run.rs`).
    ReplyLater,
    /// The inbox categories for the sender of its latest message (`Menu::RowCategory`).
    Category,
}

/// What a message's own ⋯ menu (in its header, beside Reply) can do, to that message.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum MessageAction {
    /// Reply, Reply all or Forward, where its header has no room for the buttons
    /// (`reading::header_fit`).
    Answer(ComposeKind),
    /// A draft, opened to be written (`edit_message`).
    EditDraft,
    /// To Trash, the rest of the conversation staying (`delete_message`).
    Delete,
    /// A draft, deleted for good, the rest of the conversation staying (`discard_message`).
    DiscardDraft,
    /// A message deleted alone, back among the others (`restore_message`).
    Restore,
    /// It and every later one unread, then back to the list (`mark_unread_from`).
    MarkUnreadFromHere,
    /// A new filter for mail from its sender (Settings › Filters, `open_new_filter`).
    Filter,
    /// Its sender, by name (`toggle_block_from`); unblocks one whose thread is in Blocked.
    Block,
    /// The emails' text size (`text_size.rs`), from under the ⋯.
    TextSize,
    /// What was said and sent with its sender lately (`person_card.rs`).
    Person,
    /// Its email as in the light theme, or back to the dark one (`toggle_light`): a
    /// switch in its row, the menu staying open.
    ToggleLight,
    /// Writing help's summary and translation of this message alone (`ai_ui`).
    AiSummarize,
    AiTranslate,
    /// The message as it arrived, attached to a new one (`ComposeKind::ForwardAsAttachment`).
    ForwardAsAttachment,
    /// The raw RFC 5322 message (.eml), shown in the source viewer (`raw_source.rs`).
    ViewSource,
    /// The link to it (`message_links`), by its Message-ID.
    CopyLink,
    Print,
    /// Every one of its attachments, saved together (`save_message_files`).
    SaveAll,
    /// The inbox category its sender always goes to, where the inbox is sorted on
    /// this device (`Menu::Category`).
    Category,
}

impl MessageAction {
    /// Its group in the menu, a line between one and the next: what answers it, what keeps or passes the
    /// message on, how it reads, what is seldom wanted, and what removes it.
    fn group(self) -> u8 {
        match self {
            Self::Answer(_) => 0,
            Self::EditDraft | Self::MarkUnreadFromHere | Self::ForwardAsAttachment => 1,
            Self::AiSummarize | Self::AiTranslate | Self::TextSize | Self::ToggleLight => 2,
            Self::Print | Self::SaveAll | Self::CopyLink | Self::ViewSource => 3,
            Self::Person
            | Self::Category
            | Self::Filter
            | Self::Block
            | Self::Delete
            | Self::DiscardDraft
            | Self::Restore => 4,
        }
    }
}

/// A sender whose mail can be put in an inbox category, on `account`.
pub(super) struct Sender {
    address: String,
    name: SharedString,
    account: String,
}

/// A sender put in a category, as Undo takes it back: the category picked for them before.
pub(super) struct CategoryPut {
    address: String,
    pub(super) account: String,
    client: Arc<mail::Client>,
    before: Option<nimbra_core::sorting::Category>,
}

/// What a row's right-click menu can do.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum RowAction {
    MarkRead,
    MarkUnread,
    Star,
    Unstar,
    Done,
    MoveToInbox,
    Trash,
    DeleteForever,
    /// In Drafts: the draft, deleted for good (`sync`).
    DiscardDraft,
    ReportSpam,
    /// Opens Move to or Labels beside the menu, for the thread (`row_sub`).
    MoveTo,
    Label,
    /// Opens the inbox categories for the sender beside the menu, as Move to is.
    Category,
    /// Opens the quick actions beside the menu, as Move to and Labels are.
    Quick,
    /// A colour rule for mail like it (`color_rule_sheet.rs`).
    Color,
    /// The thread's note, to write or change (whether it has one), in the reader
    /// (`note_card.rs`).
    Note(bool),
    /// On the Reply later pile, or off it (whether it is on).
    ReplyLater(bool),
    OpenInGmail,
    /// The link to the conversation's latest email (`message_links`).
    CopyLink,
    /// Searches for mail related to the thread (`finder::Related`).
    Find(super::finder::Related),
}

/// What the menu that puts labels on and takes them off is called: tags, where the account keeps
/// `tags`.
pub(super) fn label_menu_words(tags: bool) -> SharedString {
    if tags {
        t!("reading-tags")
    } else {
        t!("reading-labels")
    }
}

impl RowAction {
    /// Icon and label for the menu.
    pub(super) fn label(self) -> (&'static str, SharedString) {
        match self {
            RowAction::MarkRead => ("mail-open", t!("actions-menu-mark-read")),
            RowAction::MarkUnread => ("mail-dot", t!("actions-menu-mark-unread")),
            RowAction::Star => (crate::flags::icon("star"), t!("actions-menu-star")),
            RowAction::Unstar => (crate::flags::icon("star-minus"), t!("actions-menu-unstar")),
            RowAction::Done => ("done", t!("actions-menu-mark-done")),
            RowAction::MoveToInbox => ("inbox", t!("actions-menu-move-to-inbox")),
            RowAction::Trash => ("trash", t!("actions-menu-move-to-trash")),
            RowAction::DeleteForever => ("trash", t!("actions-menu-delete-forever")),
            RowAction::DiscardDraft => ("trash", t!("reading-discard-draft")),
            RowAction::ReportSpam => ("ban", t!("actions-menu-report-spam")),
            RowAction::MoveTo => ("folder-input", t!("reading-move-to")),
            RowAction::Label => ("tag", label_menu_words(false)),
            RowAction::Category => ("inbox", t!("reading-person-show-in")),
            RowAction::Quick => ("zap", t!("settings-quick-actions")),
            RowAction::Color => ("palette", t!("shortcuts-action-color-mail")),
            RowAction::Note(false) => ("sticky-note", t!("notes-add")),
            RowAction::Note(true) => ("sticky-note", t!("notes-edit")),
            RowAction::ReplyLater(false) => ("reply", t!("reply-later-title")),
            RowAction::ReplyLater(true) => ("reply", t!("reply-later-remove")),
            RowAction::OpenInGmail => ("link", t!("actions-menu-open-in-gmail")),
            RowAction::CopyLink => ("link", t!("actions-menu-copy-nimbra-link")),
            RowAction::Find(related) => (related_icon(related), t!("actions-menu-find-subject")),
        }
    }
}

impl RowAction {
    /// The menu it opens beside the row's (`Nimbra::row_sub`).
    fn opens(self) -> Option<Menu> {
        match self {
            RowAction::MoveTo => Some(Menu::MoveTo),
            RowAction::Label => Some(Menu::Labels),
            RowAction::Category => Some(Menu::RowCategory),
            RowAction::Quick => Some(Menu::Quick),
            _ => None,
        }
    }

    /// The key that does the same, as a screen reader is told it (empty for none).
    fn key(self) -> SharedString {
        let id = match self {
            RowAction::MarkRead | RowAction::MarkUnread => "mark-unread",
            RowAction::Star | RowAction::Unstar => "toggle-star",
            RowAction::Done => "mark-done",
            RowAction::Trash | RowAction::DiscardDraft => "trash",
            RowAction::ReportSpam => "report-spam",
            RowAction::MoveTo => "move-to",
            RowAction::Label => "label",
            RowAction::Color => "color-mail",
            RowAction::Note(_) => "note",
            RowAction::ReplyLater(_) => "reply-later",
            RowAction::Find(super::finder::Related::From) => "find-from",
            RowAction::Find(super::finder::Related::With) => "find-with",
            RowAction::Find(super::finder::Related::Subject) => "find-subject",
            RowAction::MoveToInbox
            | RowAction::DeleteForever
            | RowAction::Category
            | RowAction::Quick
            | RowAction::OpenInGmail
            | RowAction::CopyLink => return SharedString::default(),
        };
        let key = crate::shortcuts::label(id);
        if key.is_empty() {
            key
        } else {
            crate::shortcuts::shown(&key).into()
        }
    }
}

impl Menu {
    /// What a screen reader calls the menu: the words of what opens it, where it has them.
    /// `tags`: where it puts tags on, not labels.
    pub(super) fn a11y_name(self, tags: bool) -> SharedString {
        match self {
            Menu::Labels => label_menu_words(tags),
            Menu::More | Menu::Message(_) => t!("reading-more-actions"),
            Menu::From => t!("compose-from"),
            Menu::MoveTo => t!("reading-move-to"),
            Menu::Quick => t!("settings-quick-actions"),
            Menu::Label(_) | Menu::EveryLabel(_) => t!("actions-menu-label-a11y"),
            Menu::Row(_) => t!("actions-menu-conversation-a11y"),
            Menu::Mailbox(_) | Menu::Subscriptions | Menu::Hidden(_) | Menu::Smart(_) => {
                t!("actions-menu-mailbox-a11y")
            }
            Menu::Signature => t!("settings-signatures"),
            Menu::Templates => t!("compose-templates"),
            Menu::ReplyWith => t!("shortcuts-action-reply-with"),
            Menu::Answer => t!("compose-answer-tip"),
            Menu::Copy | Menu::Email => t!("actions-menu-copy"),
            Menu::Image => t!("actions-menu-image-a11y"),
            Menu::Ai(_) => t!("settings-ai-on"),
            Menu::Queue => t!("queue-title"),
            Menu::AvatarColor(_) => t!("actions-menu-avatar-color"),
            // Drawn with its own (`draw_person`).
            Menu::Person(_) => SharedString::default(),
            Menu::Account => t!("actions-menu-account-a11y"),
            Menu::Category(_) | Menu::RowCategory => t!("reading-person-show-in"),
            Menu::FileKinds => t!("files-kinds-a11y"),
            Menu::FileSenders => t!("files-senders-a11y"),
            Menu::SubscriptionMailbox => t!("subscriptions-mailbox-a11y"),
        }
    }
}

/// The icon of a Find Related item, in the menu and the command palette.
pub(super) fn related_icon(related: super::finder::Related) -> &'static str {
    match related {
        super::finder::Related::From => "search",
        super::finder::Related::With => "users",
        super::finder::Related::Subject => "file-text",
    }
}

/// A small menu dropped from the reading toolbar.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Menu {
    Labels,
    More,
    /// Which account a new message is from (the composer's From).
    From,
    /// Inbox, a label or Spam, for the open thread.
    MoveTo,
    /// The quick actions, for the open or picked threads, then their settings.
    Quick,
    /// Edit a label, make one inside it (Gmail's), or delete it (right-click in the
    /// sidebar), by index.
    Label(usize),
    /// The menu of a label under All inboxes, by index in `every_labels`.
    EveryLabel(usize),
    /// Edit or delete a smart mailbox (right-click in the sidebar), by index.
    Smart(usize),
    /// The right-click menu of a row in the list (by index into the loaded threads).
    Row(usize),
    /// The right-click menu of a mailbox in the sidebar: hide it, or reset its section.
    Mailbox(View),
    /// The same for the Subscriptions page's row.
    Subscriptions,
    /// The right-click menu of a section's "4 hidden" row: show one of them again, all of
    /// them, or Settings › Appearance › Sidebar.
    Hidden(&'static str),
    /// The From account's signatures, from the handle above the composer's signature.
    Signature,
    /// The composer's templates, Save as template and Manage templates (`templates.rs`).
    Templates,
    /// The templates, to answer the open conversation with one.
    ReplyWith,
    /// Reply, Reply all or Forward, from the composer's switch on an answer (`switch_answer`).
    Answer,
    /// Right-click on the reader's text: Copy (`copy_from` says which reader).
    Copy,
    /// Right-click on a picture in the reader (`image_menu`): Save as, Copy and Open.
    Image,
    /// Right-click in an email the app draws (Linux's WPE views): Copy, its link's items,
    /// Select all (`email_menu`).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Email,
    /// Writing help: the composer's menu, the tones, or the languages (`ai_compose.rs`).
    Ai(super::ai_compose::AiPage),
    /// Actions: the action queue, from the list header's pill (`queue.rs`).
    Queue,
    /// A message's own ⋯ in the reader, by its place there (0 the latest, k + 1 is
    /// `earlier[k]`).
    Message(usize),
    /// The colours for the initials of a message's sender, from a click on them on
    /// the sender's card (`set_avatar_color`), by the message's place as `Message`'s.
    AvatarColor(usize),
    /// The card of a message's sender, under their name in the reader (`person_card.rs`), by
    /// the message's place as `Message`'s.
    Person(usize),
    /// The right-click menu of an account in the sidebar: its colour, or its page in
    /// Settings (`menu_account` says which).
    Account,
    /// Automatic or a inbox category for a message's sender, from its ⋯
    /// (`choose_category`), by the message's place as `Message`'s.
    Category(usize),
    /// The same for the sender of a conversation's latest message, beside its row's menu or
    /// from the toolbar's ⋯
    /// (`Nimbra::row_category`).
    RowCategory,
    /// Files' type and sender filters, from their chips in the list header
    /// (`files_view.rs`).
    FileKinds,
    FileSenders,
    /// The mailbox the Subscriptions page is about, from its top bar (`subscriptions.rs`).
    SubscriptionMailbox,
}

/// What an item of the signature menu does.
#[derive(Clone, PartialEq)]
pub(super) enum SignatureChoice {
    Use(String),
    /// The saved signature again, in place of the one edited for this message.
    Reset(String),
    None,
    /// Settings › Composing, on the account's signatures.
    Edit,
}

pub(super) const MENU_WIDTH: f32 = 220.;

/// The notices at the bottom of the main window (Undo, a message, an update's progress) are
/// drawn in the main window itself on Linux, and in a pop-up window of their own elsewhere.
/// A Linux compositor blurs and dims what is behind a window across all of its rectangle
/// (Hyprland by default, picom often), and an X11 window cannot opt out: a pop-up's
/// see-through round corners showed as dark squares. In the main window they are drawn over
/// the app like the floating sidebar, and the emails, native views above the app, leave a
/// hole for them (`Nimbra::notice_holes`). Tests choose either way (`drawn_in_window`).
#[cfg_attr(test, allow(dead_code))]
pub(super) const NOTICES_IN_WINDOW: bool = !POPUP_OWN_SHADOW;

/// A notice at the bottom of the main window: in a pop-up window of its own, or drawn in the
/// main window (`NOTICES_IN_WINDOW`).
pub(super) enum Floating<V: 'static> {
    Window(gpui::WindowHandle<V>),
    /// Drawn `size` (design points) at the bottom centre of the window's mail area, `above`
    /// its bottom edge (`Nimbra::inline_notices`).
    Inline {
        view: gpui::Entity<V>,
        size: (f32, f32),
        above: f32,
    },
}

impl<V: 'static + Render> Floating<V> {
    /// Changes the notice, wherever it is; `None` once its window has gone.
    pub(super) fn update<R>(
        &self,
        cx: &mut App,
        change: impl FnOnce(&mut V, &mut Context<V>) -> R,
    ) -> Option<R> {
        match self {
            Floating::Window(handle) => handle.update(cx, |view, _, cx| change(view, cx)).ok(),
            Floating::Inline { view, .. } => Some(view.update(cx, change)),
        }
    }

    pub(super) fn read<'a>(&self, cx: &'a App) -> Option<&'a V> {
        match self {
            Floating::Window(handle) => handle.read(cx).ok(),
            Floating::Inline { view, .. } => Some(view.read(cx)),
        }
    }

    /// Puts it away: a window fades out first (`remove_popup`); one drawn in the main window
    /// goes with the next frame.
    pub(super) fn remove(self, cx: &mut App) {
        if let Floating::Window(handle) = self {
            remove_popup(handle, cx);
        }
    }

    /// Where it is drawn in the main window, in design points (`viewport` the window's
    /// size, `left` where the mail area starts): `None` for one in a window of its own.
    pub(super) fn inline_bounds(&self, viewport: (f32, f32), left: f32) -> Option<Bounds4> {
        let Floating::Inline { size, above, .. } = self else {
            return None;
        };
        Some((
            left + (viewport.0 - left - size.0) / 2.,
            viewport.1 - above - size.1,
            size.0,
            size.1,
        ))
    }

    /// The view drawn in the main window, if it is drawn there.
    pub(super) fn inline_view(&self) -> Option<gpui::AnyView> {
        match self {
            Floating::Inline { view, .. } => Some(view.clone().into()),
            Floating::Window(_) => None,
        }
    }
}

/// Left, top, width and height, in design points.
pub(super) type Bounds4 = (f32, f32, f32, f32);

/// Shows the view `build` makes as a notice of `size` (design points), `above` the bottom
/// of the main window's mail area: in the main window on Linux (`NOTICES_IN_WINDOW`), else in
/// a pop-up window at `bounds` (screen) on `display`, set up by `enter`.
pub(super) fn open_notice<V: 'static + Render>(
    cx: &mut App,
    inline: Option<((f32, f32), f32)>,
    bounds: gpui::Bounds<gpui::Pixels>,
    display: Option<gpui::DisplayId>,
    enter: impl FnOnce(&gpui::Window),
    build: impl FnOnce(Option<&mut gpui::Window>, &mut App) -> gpui::Entity<V>,
) -> Option<Floating<V>> {
    if let Some((size, above)) = inline.filter(|_| drawn_in_window()) {
        let view = build(None, cx);
        return Some(Floating::Inline { view, size, above });
    }
    if crate::popup::held_back() {
        return None;
    }
    crate::popup::open(cx, bounds, display, false, false, |window, cx| {
        enter(window);
        build(Some(window), cx)
    })
    .ok()
    .map(Floating::Window)
}

/// Closes one of the small pop-up windows (a menu, the Undo or notice pill), once it has
/// faded out.
pub(super) fn remove_popup<V: 'static>(handle: gpui::WindowHandle<V>, cx: &mut App) {
    // It fades out first (`popup::leave`), then goes. A window busy with its own button's
    // click (Undo, Restart) cannot be reached now: it fades as soon as that is over.
    let faded = handle
        .update(cx, |_, window, _| crate::popup::leave(window))
        .is_ok();
    cx.spawn(async move |cx| {
        if !faded {
            handle
                .update(cx, |_, window, _| crate::popup::leave(window))
                .ok();
        }
        cx.background_executor()
            .timer(std::time::Duration::from_secs_f64(crate::popup::FADE))
            .await;
        handle
            .update(cx, |_, window, _| window.remove_window())
            .ok();
    })
    .detach();
}

/// What a menu row has beside its label: the card's border (1) and padding (6) and the row's
/// padding (10) on each side, and the icon (16) with its gap (10).
pub(super) const MENU_ROW_CHROME: f32 = 2. * (1. + 6. + 10.) + 16. + 10.;

/// Pop-up windows draw their card's shadow themselves, in a see-through margin, only where
/// the window server leaves a see-through window alone (macOS, Windows). A Linux compositor
/// may blur what is behind every window, or shadow its whole rectangle (Hyprland does both
/// by default, picom often): the margin would show there as a box around the card. So on
/// Linux the window is the card, and any shadow is the compositor's.
pub(super) const POPUP_OWN_SHADOW: bool = cfg!(any(target_os = "macos", target_os = "windows"));

/// Transparent space around the menu inside its window, so its shadow is not cut off.
pub(super) const MENU_MARGIN: f32 = if POPUP_OWN_SHADOW { 28. } else { 0. };

/// The margin around a menu's or notice's card (`MENU_MARGIN`): none for one drawn in the
/// main window (`drawn_in_window`), whose place is the card's own size.
pub(super) fn card_margin(in_window: bool) -> f32 {
    if in_window { 0. } else { MENU_MARGIN }
}

/// The shadow of a pop-up window's card (menus, the Undo and notice pills), none on Linux
/// (`POPUP_OWN_SHADOW`). It has to fade out inside the window's margin: GPUI draws a shadow
/// out to 3 times its blur, and what reaches the window's edge is cut off there, which
/// shows as a box around the card.
pub(super) fn popup_shadows(t: &Theme) -> Vec<gpui::BoxShadow> {
    if POPUP_OWN_SHADOW {
        vec![shadow(
            t.shadow,
            POPUP_SHADOW.0,
            POPUP_SHADOW.1,
            POPUP_SHADOW.2,
        )]
    } else {
        Vec::new()
    }
}

/// Offset down, blur, spread.
pub(super) const POPUP_SHADOW: (f32, f32, f32) = (4., 8., -2.);

/// One account in a list of accounts to pick from (the composer's From, Settings ›
/// Composing's account field).
pub(super) struct AccountChoice {
    pub(super) id: String,
    pub(super) email: String,
    /// Its initials, for when it has no photo (`data::account_initials`).
    pub(super) initials: String,
    pub(super) photo: Option<Arc<gpui::Image>>,
    /// The one picked now, which has a check.
    pub(super) on: bool,
}

/// How far the photo sits in from the composer's From button's left edge (its padding):
/// 3 more than the 4 that would start it where the fields' values do, as a recipient's
/// sits in its chip (border and padding).
pub(super) const FROM_PHOTO_INSET: f32 = 7.;

/// The height of a row in a list of accounts.
pub(super) const ACCOUNT_ROW: f32 = 40.;

/// What a list of accounts has around its rows, top and bottom: the card's border (1) and
/// padding (4) on each side.
pub(super) const ACCOUNT_LIST_CHROME: f32 = 2. * (1. + 4.);

/// A row of the composer's From menu (`from_choices`, in the same order).
pub(super) enum FromRow {
    /// An account: its photo (else its initials) and address.
    Account {
        email: String,
        initials: String,
        photo: Option<Arc<gpui::Image>>,
        on: bool,
    },
    /// One of its aliases, under it: the address, lined up with the account's, and the
    /// name it is sent with.
    Alias {
        address: String,
        name: String,
        on: bool,
    },
    /// "Edit addresses…": Settings › Composing.
    Edit,
}

/// What a row of the From menu picks: an account's own address (`alias` `None`) or one of
/// its aliases, or Settings.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FromChoice {
    Address {
        account: String,
        alias: Option<mail::Person>,
    },
    Edit,
}

/// The From menu's choices: each account (id, address, aliases), then its aliases, and
/// "Edit addresses…" last.
pub(super) fn from_choices(
    accounts: &[(String, String, Vec<crate::settings::Alias>)],
) -> Vec<FromChoice> {
    let mut choices = Vec::new();
    for (id, _, aliases) in accounts {
        choices.push(FromChoice::Address {
            account: id.clone(),
            alias: None,
        });
        choices.extend(aliases.iter().map(|alias| FromChoice::Address {
            account: id.clone(),
            alias: Some(super::composer::alias_person(alias)),
        }));
    }
    choices.push(FromChoice::Edit);
    choices
}

/// The height of a row of the From menu, and of the hairline between its accounts.
const FROM_ROW: f32 = 32.;
const FROM_DIVIDER: f32 = 9.;

/// What a From row has beside its address (and an alias's name, with its gap of 10): the
/// card's border (1) and padding (6) and the row's padding (10) on each side, the photo
/// (18) and the check (16) with their gaps (10).
const FROM_ROW_CHROME: f32 = 2. * (1. + 6. + 10.) + 18. + 10. + 16. + 10.;

/// How far a From row's photo sits in from the menu's left edge: the card's border (1) and
/// padding (6) and the row's padding (10).
const FROM_ROW_INSET: f32 = 1. + 6. + 10.;

/// Whether a hairline goes above the From row `index`: before every account but the first,
/// and before "Edit addresses…".
fn divider_before(rows: &[FromRow], index: usize) -> bool {
    index > 0
        && matches!(
            rows.get(index),
            Some(FromRow::Account { .. } | FromRow::Edit)
        )
}

/// Where each menu's button is drawn, by window (a conversation's own window has the same
/// toolbar): left, bottom and right, in the window's points.
pub(super) type Anchors =
    std::rc::Rc<std::cell::RefCell<HashMap<(gpui::WindowId, Menu), (f32, f32, f32)>>>;

/// An invisible layer over a button that records where it is drawn, for `menu` to open
/// under it (`menu_anchors`).
pub(super) fn anchor_for(anchors: &Anchors, menu: Menu) -> impl IntoElement {
    let anchors = anchors.clone();
    gpui::canvas(
        move |bounds, window, _| {
            anchors.borrow_mut().insert(
                (window.window_handle().window_id(), menu),
                (
                    from_screen(bounds.left()),
                    from_screen(bounds.bottom()),
                    from_screen(bounds.right()),
                ),
            );
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// An account's photo, or its initials (`data::account_initials`) on its tone when it has
/// none: the same face wherever an account is shown.
pub(super) fn account_face(
    initials: &str,
    email: &str,
    photo: Option<&Arc<gpui::Image>>,
    size: f32,
) -> AnyElement {
    match photo {
        Some(photo) => me_avatar(Some(photo), initials, size),
        None => avatar(crate::data::tone_of(email, email), initials, size).into_any_element(),
    }
}

/// An account's face as `account_face`, in the same room, inside a ring of the account's
/// `color` when it has one to show (`Nimbra::account_ring`).
pub(super) fn ringed_face(
    initials: &str,
    email: &str,
    photo: Option<&Arc<gpui::Image>>,
    size: f32,
    color: Option<Hsla>,
) -> AnyElement {
    let Some(color) = color else {
        return account_face(initials, email, photo, size);
    };
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(size))
        // A point past the face's own edge, so the photo inside stays large enough.
        .child(
            div()
                .absolute()
                .inset(dp(-1.))
                .rounded_full()
                .border(dp(2.))
                .border_color(color),
        )
        .child(account_face(initials, email, photo, size - 4.))
        .into_any_element()
}

/// An account pill, as Search's row of accounts draws them: its face (an account's photo,
/// or `every_accounts_face`) and its label, on surface/selected while picked. The caller
/// adds what a click does.
pub(super) fn account_pill(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    on: bool,
    face: AnyElement,
    label: SharedString,
) -> Stateful<Div> {
    let hover = t.hover;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(6.))
        .h(dp(26.))
        .pl(dp(4.))
        // Without a label, the face alone, as far from either side.
        .pr(dp(if label.is_empty() { 4. } else { 10. }))
        .rounded_full()
        .border_1()
        .cursor_pointer()
        .when(on, |d| d.bg(t.selected).border_color(t.selected))
        .when(!on, |d| {
            d.border_color(t.border).hover(move |s| s.bg(hover))
        })
        .press(t)
        .child(face)
        .when(!label.is_empty(), |d| {
            d.child(
                div()
                    .text_size(dp(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if on { t.text } else { t.text2 })
                    .child(label),
            )
        })
}

impl Nimbra {
    /// A row of account pills on one line, scrolled sideways (a trackpad's swipe, or click
    /// and drag, as a mouse has no sideways wheel); the pills fade out under an edge that
    /// has more past it, rather than being cut off there. `inset` is the room before the
    /// first and after the last. A pill's click should do nothing when `pill_dragged`.
    pub(super) fn account_pill_row(
        &self,
        t: &Theme,
        id: &'static str,
        scroll: &gpui::ScrollHandle,
        inset: f32,
        pills: Vec<Stateful<Div>>,
        cx: &mut Context<Self>,
    ) -> Div {
        let offset = from_screen(-scroll.offset().x);
        let max = from_screen(scroll.max_offset().x);
        let raised = t.raised;
        let edge = move |left: bool| {
            let clear = Hsla { a: 0., ..raised };
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(dp(40.))
                .when(left, |d| d.left_0().bg(gradient(90., raised, clear)))
                .when(!left, |d| d.right_0().bg(gradient(270., raised, clear)))
        };
        let dragging = self
            .pill_drag
            .as_ref()
            .is_some_and(|(row, drag)| *row == id && drag.moved);
        let (down, moving) = (scroll.clone(), scroll.clone());
        div()
            .relative()
            .child(
                div()
                    .id(id)
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .px(dp(inset))
                    .overflow_x_scroll()
                    .track_scroll(scroll)
                    .when(dragging, |d| d.cursor(gpui::CursorStyle::ClosedHand))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, _, _| {
                            this.pill_dragged = false;
                            this.pill_drag = Some((
                                id,
                                crate::drag_scroll::DragScroll::start(event.position.x, &down),
                            ));
                        }),
                    )
                    .on_mouse_move(
                        cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                            if event.pressed_button != Some(MouseButton::Left) {
                                this.pill_drag = None;
                                return;
                            }
                            if let Some((row, drag)) = &mut this.pill_drag
                                && *row == id
                            {
                                let moved = drag.follow(event.position.x, &moving);
                                this.pill_dragged |= drag.moved;
                                if moved || drag.moved {
                                    cx.notify();
                                }
                            }
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.pill_drag = None;
                            cx.notify();
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.pill_drag = None;
                            cx.notify();
                        }),
                    )
                    // The edges follow the scrolling. A sideways swipe is the row's alone
                    // (GPUI scrolls the row first): nothing under it takes the swipe's small
                    // vertical part.
                    .on_scroll(cx.listener(|_, event: &gpui::ScrollEvent, window, cx| {
                        let delta = event.delta.pixel_delta(window.line_height());
                        if delta.x.abs() > delta.y.abs() {
                            cx.stop_propagation();
                        }
                        cx.notify();
                    }))
                    .children(pills),
            )
            .when(offset > 0.5, |d| d.child(edge(true)))
            .when(max - offset > 0.5, |d| d.child(edge(false)))
    }
}

/// "All accounts"' face in an account pill: the mail glyph, in an avatar's place.
pub(super) fn every_accounts_face(t: &Theme) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(18.))
        .child(icon("mail", 13., t.text2))
        .into_any_element()
}

/// A row in a list of accounts: its photo, its address, and a check on the one picked. The
/// caller adds what a click does.
pub(super) fn account_row(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    account: &AccountChoice,
) -> Stateful<Div> {
    let hover = t.hover;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(10.))
        .h(dp(ACCOUNT_ROW))
        .px(dp(8.))
        .rounded(dp(7.))
        .cursor_pointer()
        .press(t)
        .child(account_face(
            &account.initials,
            &account.email,
            account.photo.as_ref(),
            24.,
        ))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(account.email.clone()),
        )
        .when(account.on, |d| d.child(icon("done", 14., t.violet)))
        .hover(move |s| s.bg(hover))
}

/// The card a list of accounts sits on, inside its pop-up window's margin. A list taller
/// than its window scrolls, by `scroll`.
pub(super) fn account_list(
    t: &Theme,
    scroll: &gpui::ScrollHandle,
    rows: impl IntoIterator<Item = Stateful<Div>>,
) -> Div {
    div()
        .size_full()
        .p(dp(MENU_MARGIN))
        .font_family(crate::theme::SANS)
        .text_size(dp(13.))
        .line_height(dp(18.))
        .text_color(t.text)
        .child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .p(dp(4.))
                .rounded(dp(10.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border_strong)
                .shadow(popup_shadows(t))
                .overflow_hidden()
                .child(
                    div()
                        .id("list-rows")
                        .size_full()
                        .flex()
                        .flex_col()
                        .overflow_y_scroll()
                        .track_scroll(scroll)
                        .children(rows),
                )
                .child(crate::scrollbars::bar(t, scroll)),
        )
}

/// A toolbar menu, shown in a small window of its own (see `Nimbra::toggle_menu`).
pub(super) struct MenuPopup {
    /// Drawn in the main window (`NOTICES_IN_WINDOW`), not in a window of its own.
    pub(super) inline: bool,
    /// In a window of its own that takes the keyboard, the menu holds the focus there
    /// (keys still reach it through `_keys`): the node its lit item is said as focused
    /// under. Drawn in the main window, the window's own focus is that node.
    pub(super) focus: gpui::FocusHandle,
    pub(super) owner: gpui::WeakEntity<Nimbra>,
    pub(super) menu: Menu,
    /// It puts tags on, not labels (`Menu::a11y_name`). Told as it opens: its window may
    /// draw at once, while the owner is being changed.
    pub(super) tags: bool,
    pub(super) items: Vec<(&'static str, SharedString, Hsla)>,
    /// The composer's From: the accounts and their aliases, drawn in place of `items`.
    pub(super) from: Vec<FromRow>,
    /// False for a menu that only carries a message (no labels yet).
    pub(super) enabled: bool,
    /// The theme `items` have their colours from (`follow_theme`).
    pub(super) dark: bool,
    pub(super) was_active: bool,
    pub(super) opened: std::time::Instant,
    pub(super) _activation: gpui::Subscription,
    /// The row ↑ and ↓ are on, if they were pressed.
    pub(super) active: Option<usize>,
    /// A row's menu: the items that open a menu beside it (Move to, Label), with an arrow.
    pub(super) arrows: Vec<usize>,
    /// The items with a line over them, starting a group (a message's menu).
    pub(super) breaks: Vec<usize>,
    /// Words drawn at the right of each item, dimmed (Files' counts).
    pub(super) trail: Vec<SharedString>,
    /// A message's menu: the row with the light and dark switch (`toggle_light`), and
    /// whether its email is light.
    pub(super) switch: Option<(usize, bool)>,
    /// The row of colours, for a sender's initials (`set_avatar_color`) or an account
    /// (`set_account_color`): its place, the one picked (None: the automatic one), and the
    /// swatches' sideways scroll.
    pub(super) colors: Option<(usize, Option<String>, crate::side_scroll::SideScroll)>,
    /// Opened beside a row's menu, as its submenu (`Nimbra::row_sub`).
    pub(super) sub: bool,
    /// A row's menu: each item's key, as a screen reader says it (empty for none).
    pub(super) keys: Vec<SharedString>,
    /// A row's menu: the item whose menu it last opened beside it (Move to, Label), while
    /// it is lit: said as expanded.
    pub(super) sub_shown: Option<usize>,
    /// A row's menu: where the pointer is and was a move before (window points), and the
    /// row it is over but not lit while it heads for the menu beside (`aiming`).
    pub(super) pointer: Option<gpui::Point<f32>>,
    pub(super) last: Option<gpui::Point<f32>>,
    pub(super) pending: Option<usize>,
    /// Labels and Move to, with labels: a search over them, as a tree.
    pub(super) picker: Option<Picker>,
    /// Label: each label's tick, by item (`Nimbra::label_ticks`). A label picked here goes
    /// on, or off when all have it, and the menu stays open for the next.
    pub(super) ticks: Vec<Tick>,
    /// Actions: the queue as it was last told (`Nimbra::queue_rows`). Kept here, not read
    /// from the owner as it is drawn: a window of its own draws as it opens, while the
    /// owner is still being changed.
    pub(super) queue: Option<super::queue::Rows>,
    /// A person's card, as it was last told (`Nimbra::person_card`), kept here as `queue` is.
    pub(super) person: Option<super::person_card::PersonCard>,
    /// What is picked of the card's name and address.
    pub(super) person_pick: Option<super::person_card::Pick>,
    /// The card's line whose Copy shows its check.
    pub(super) person_copied: Option<usize>,
    /// The colours over the card's name: open or closed, and since when (sliding), and how
    /// many times that changed (the slide's id).
    pub(super) person_turn: (bool, Option<std::time::Instant>),
    pub(super) person_turns: usize,
    /// The keys, while it is open: ↑ and ↓ move, Return or Space picks, Esc closes. A
    /// pop-up never has the keyboard itself, so they are taken on their way to the window
    /// that has it, before its own keys (Esc would close the composer too).
    pub(super) _keys: gpui::Subscription,
}

/// The labels of the Labels and Move to menus: the first items, as the sidebar's tree,
/// narrowed by what is typed in its search. The items after them always show.
pub(super) struct Picker {
    pub(super) tree: Vec<PickLabel>,
    /// The first item that is not a label.
    pub(super) rest: usize,
    pub(super) search: Entity<crate::input::TextInput>,
    /// The labels whose labels inside show, by item.
    pub(super) open: HashSet<usize>,
    /// Labels folding or unfolding now, by item: since when, and the fold's number (the
    /// sidebar's animation, `sidebar::folding_row`).
    pub(super) folding: HashMap<usize, (std::time::Instant, usize)>,
    pub(super) folds: usize,
    pub(super) scroll: gpui::ScrollHandle,
    /// The menu's width, which its rows' names are cut to.
    pub(super) width: f32,
    /// Writing help's languages: the item that takes what was typed as the language, shown
    /// last while the search names none of those listed.
    pub(super) free: Option<usize>,
    pub(super) _typing: gpui::Subscription,
}

impl Picker {
    /// The typed row's item, while it shows: something typed that is not exactly a listed
    /// name (its own, or its English one).
    fn free_row(&self, cx: &App) -> Option<usize> {
        let free = self.free?;
        let query = labels::search_fold(&self.search.read(cx).text());
        let listed = self.tree.iter().any(|l| {
            labels::search_fold(&l.whole) == query || labels::search_fold(&l.also) == query
        });
        (!query.is_empty() && !listed).then_some(free)
    }
}

/// Whether `p` is inside the triangle `a`, `b`, `c` (on an edge counts).
fn in_triangle(p: gpui::Point<f32>, a: gpui::Point<f32>, b: (f32, f32), c: (f32, f32)) -> bool {
    let side = |(x1, y1): (f32, f32), (x2, y2): (f32, f32)| {
        (x2 - x1) * (p.y - y1) - (y2 - y1) * (p.x - x1)
    };
    let a = (a.x, a.y);
    let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
    let negative = d1 < 0. || d2 < 0. || d3 < 0.;
    let positive = d1 > 0. || d2 > 0. || d3 > 0.;
    !(negative && positive)
}

/// Whether a menu that lost the keyboard closes: not a row's menu while its submenu is
/// open, which a click in the submenu takes the keyboard to, whether the pointer or a key
/// opened it (closed, the row's menu would take the submenu with it before the click lands).
/// The submenu itself still closes.
fn closes_unfocused(is_sub: bool, sub_open: bool) -> bool {
    is_sub || !sub_open
}

/// How long the pointer may stop on another row, on its way to the menu beside a row's
/// menu, before that row is lit and its menu closes.
const AIM_PAUSE: Duration = Duration::from_millis(300);

/// How long the pointer rests on a row's Move to or Label before its menu opens beside it.
const SUB_DELAY: Duration = Duration::from_millis(200);

/// How many labels the picker shows before its list scrolls.
const PICK_ROWS: usize = 8;
/// A plain menu row's height: its padding (7) and line (18).
const MENU_ROW: f32 = 32.;
/// A line between a menu's groups, with the room over and under it.
const MENU_LINE: f32 = 9.;
/// The widest the picker grows for its labels' names.
const PICK_WIDTH: f32 = 320.;
/// The room a Label menu's tick takes after a label's name: the tick and the gap before it.
const TICK_ROOM: f32 = 15. + 10.;

/// Whether the threads a Label menu is for have a label: none, only some, or all of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tick {
    None,
    Some,
    All,
}

impl Tick {
    /// The tick for a label that `on` of `of` threads have.
    pub(super) fn of(on: usize, of: usize) -> Tick {
        match on {
            0 => Tick::None,
            on if on == of => Tick::All,
            _ => Tick::Some,
        }
    }
}

/// Where an update's progress is shown: over the main window's `frame`, in its look, and
/// as big as the notice that takes its place when the update is ready.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct UpdatePlace {
    pub(super) frame: gpui::Bounds<gpui::Pixels>,
    pub(super) dark: bool,
    pub(super) size: (f32, f32),
}

impl UpdatePlace {
    /// Whether the card at `before` still fits `now`: the window may have moved, but a
    /// child window moves with it. Only a window of another size, or another look, needs a
    /// card of its own. Closing and opening it again at each step of a drag made it shake.
    pub(super) fn holds(before: Option<Self>, now: Option<Self>) -> bool {
        match (before, now) {
            (Some(a), Some(b)) => {
                a.frame.size == b.frame.size && a.dark == b.dark && a.size == b.size
            }
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}

/// What the card at the bottom of the window shows: a new version on its way in, or an
/// account's mail coming down for the first time (`first_sync.rs`).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Pill {
    Update(crate::update::Progress),
    /// The service's name ("Gmail"), if it has one to show, and the conversations kept
    /// so far.
    FirstSync {
        service: Option<&'static str>,
        threads: u64,
    },
    /// An account held back by its mail service's limit (`first_sync::cool_down`): its
    /// address, the time left (`4:07`; none once it is being checked again), and how much
    /// of the wait is over.
    Cooldown {
        account: String,
        left: Option<String>,
        done: f32,
    },
}

impl Pill {
    /// The same kind of thing at the same stage (only its amount moved on).
    fn same_stage(&self, other: &Pill) -> bool {
        match (self, other) {
            (Pill::Update(a), Pill::Update(b)) => {
                std::mem::discriminant(&a.stage) == std::mem::discriminant(&b.stage)
            }
            (Pill::FirstSync { .. }, Pill::FirstSync { .. }) => true,
            (Pill::Cooldown { .. }, Pill::Cooldown { .. }) => true,
            _ => false,
        }
    }
}

/// A new version on its way in, or a first sync: what is happening and a bar, at the
/// bottom of the window until it is done (see `Nimbra::sync_update_window`).
pub(super) struct UpdatePill {
    pub(super) owner: gpui::WeakEntity<Nimbra>,
    pub(super) progress: Pill,
    pub(super) dark: bool,
    /// What it said before it moved on to another stage, fading out over it (`show`).
    pub(super) previous: Option<Pill>,
    /// How many times it moved on, so each fade is an animation of its own.
    pub(super) changes: u64,
    /// When it opened: the checking bar moves by this clock, so it carries on unbroken
    /// while it fades out (an animation of its own would start over in the fading layer).
    pub(super) opened: std::time::Instant,
    /// Drawn in the main window (`drawn_in_window`), not in a window of its own.
    pub(super) inline: bool,
}

/// The card's second line, why an account is held back: it is this much taller for it.
pub(super) const COOLDOWN_LINE: f32 = 18.;

/// How long the card's content takes to fade from one stage to the next.
const UPDATE_FADE: Duration = Duration::from_millis(240);

impl UpdatePill {
    pub(super) fn new(
        owner: gpui::WeakEntity<Nimbra>,
        progress: Pill,
        dark: bool,
        inline: bool,
    ) -> Self {
        Self {
            owner,
            progress,
            dark,
            previous: None,
            changes: 0,
            opened: std::time::Instant::now(),
            inline,
        }
    }

    /// Shows `progress`. Moving on to another stage (checking to up to date, downloading
    /// to ready), what it said fades out over the new one; a download only counts up.
    pub(super) fn show(&mut self, progress: Pill, cx: &mut Context<Self>) {
        let moved_on = !progress.same_stage(&self.progress);
        if moved_on {
            self.previous = Some(std::mem::replace(&mut self.progress, progress));
            self.changes += 1;
            let change = self.changes;
            // Gone once faded, so it never sits over the new one's Restart button.
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(UPDATE_FADE).await;
                this.update(cx, |this, cx| {
                    if this.changes == change {
                        this.previous = None;
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        } else {
            self.progress = progress;
        }
        cx.notify();
    }
}

impl Render for UpdatePill {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        let progress = self.progress.clone();
        let now = self.card(&progress, window, cx);
        let Some(previous) = self.previous.clone() else {
            return now;
        };
        // The new stage underneath, whole; the old one over it, fading out.
        let before = self.card(&previous, window, cx);
        div()
            .size_full()
            .relative()
            .child(div().absolute().inset_0().child(now))
            .child(div().absolute().inset_0().child(before).with_animation(
                gpui::ElementId::NamedInteger("update-fade".into(), self.changes),
                gpui::Animation::new(UPDATE_FADE).with_easing(gpui::ease_in_out),
                |layer, delta| layer.opacity(1. - delta),
            ))
            .into_any_element()
    }
}

impl UpdatePill {
    /// The card as it is at `pill`.
    fn card(&self, pill: &Pill, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        use crate::update::Stage;
        let t = Theme::of(self.dark);
        // A first sync has no end it knows: the bar goes back and forth as a check does.
        let progress = match pill {
            Pill::Update(progress) => progress,
            Pill::FirstSync { service, threads } => {
                let amount = match threads {
                    0 => String::new(),
                    n => t!("actions-menu-first-sync-count", n = *n).to_string(),
                };
                let title = match service {
                    Some(service) => t!("actions-menu-first-sync", service = *service),
                    None => t!("actions-menu-first-sync-mail"),
                };
                return self.bar_card(&t, title.to_string(), None, amount, None, window);
            }
            Pill::Cooldown {
                account,
                left,
                done,
            } => {
                let title = t!("app-cooldown-title").to_string();
                // Why, and whose, on a line of its own: beside the time it was cut away.
                let why = t!("app-cooldown-card", account = account.as_str()).to_string();
                let amount = match left {
                    Some(time) => t!("app-cooldown-left", time = time.as_str()),
                    None => t!("app-cooldown-now"),
                };
                let amount = amount.to_string();
                return self.bar_card(&t, title, Some(why), amount, Some(*done), window);
            }
        };
        let version = &progress.version;
        let frame = div()
            .size_full()
            .p(dp(card_margin(self.inline)))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text);
        let card = div()
            .size_full()
            .flex()
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(popup_shadows(&t));
        // Asked for, and there is nothing newer: the same card says so, with the check
        // Settings shows beside Nimbra as the default mail app, and goes by itself.
        if progress.stage == Stage::Current {
            return frame
                .child(
                    card.items_center()
                        .gap(dp(10.))
                        .pl(dp(toast::LEFT))
                        .pr(dp(toast::LEFT))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(dp(18.))
                                .rounded_full()
                                .bg(t.mint)
                                .child(icon("done", 11., t.surface)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(dp(toast::FONT))
                                .line_height(dp(toast::LINE))
                                .child(system_events::up_to_date_text()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_color(t.text3)
                                .child(t!("actions-menu-version", version = version)),
                        ),
                )
                .into_any_element();
        }
        // Ready: the same card says so, laid out as a notice with its Restart button. On
        // Linux a newer version the system can install says so the same way, with Update.
        if matches!(progress.stage, Stage::Ready | Stage::Available) {
            let owner = self.owner.clone();
            let ready = progress.stage == Stage::Ready;
            return frame
                .child(
                    card.items_center()
                        .justify_between()
                        .gap(dp(toast::GAP))
                        .pl(dp(toast::LEFT))
                        .pr(dp(toast::RIGHT))
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .text_size(dp(toast::FONT))
                                .line_height(dp(toast::LINE))
                                .child(if ready {
                                    system_events::update_notice(version)
                                } else {
                                    system_events::available_notice(version)
                                }),
                        )
                        .child(
                            button(
                                &t,
                                ButtonKind::Primary,
                                &if ready {
                                    t!("actions-menu-restart")
                                } else {
                                    t!("actions-menu-update")
                                },
                                None,
                            )
                            .id("restart-to-update")
                            .justify_center()
                            .flex_none()
                            // As wide as its label: the card was measured with it (`Toast`).
                            .min_w(dp(toast::DISMISS.0))
                            .h(dp(toast::DISMISS.1))
                            .press_soft()
                            .on_click(cx.listener(
                                move |_, _, _, cx| {
                                    owner
                                        .update(cx, |owner, cx| {
                                            if ready {
                                                owner.restart_to_update(cx)
                                            } else {
                                                owner.install_update(cx)
                                            }
                                        })
                                        .ok();
                                },
                            )),
                        ),
                )
                .into_any_element();
        }
        let (label, amount) = match progress.stage {
            Stage::Downloading { done, total } => (
                t!("actions-menu-updating", version = version).to_string(),
                match progress.fraction() {
                    Some(f) if total.is_some() => format!("{}%", (f * 100.).floor() as u32),
                    _ => crate::storage::size(done),
                },
            ),
            Stage::Checking => (system_events::checking_text().to_string(), String::new()),
            Stage::Verifying | Stage::Ready | Stage::Available | Stage::Current => (
                t!("actions-menu-checking", version = version).to_string(),
                String::new(),
            ),
        };
        let fraction =
            (progress.stage != Stage::Checking).then(|| progress.fraction().unwrap_or(0.));
        self.bar_card(&t, label, None, amount, fraction, window)
    }

    /// The card with what is happening, why on a line under it if there is one to say, an
    /// amount, and a bar: `fraction` of the way, or none known (a short piece of it goes
    /// back and forth).
    fn bar_card(
        &self,
        t: &Theme,
        label: String,
        why: Option<String>,
        amount: String,
        fraction: Option<f32>,
        window: &mut Window,
    ) -> AnyElement {
        let frame = div()
            .size_full()
            .p(dp(card_margin(self.inline)))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text);
        let card = div()
            .size_full()
            .flex()
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(popup_shadows(t));
        let bar = if fraction.is_none() {
            const ROUND: f32 = 1.1;
            let delta = (self.opened.elapsed().as_secs_f32() % ROUND) / ROUND;
            // There and back: 0 → 1 → 0 over one round, easing at each end.
            let at = gpui::ease_in_out(1. - (2. * delta - 1.).abs());
            window.request_animation_frame();
            div()
                .absolute()
                .top_0()
                .left(gpui::relative(0.7 * at))
                .h_full()
                .w(gpui::relative(0.3))
                .rounded_full()
                .bg(crate::ui::bar_fill(t))
                .into_any_element()
        } else {
            div()
                .h_full()
                .w(gpui::relative(fraction.unwrap_or(0.)))
                .rounded_full()
                .bg(crate::ui::bar_fill(t))
                .into_any_element()
        };
        frame
            .child(
                card.flex_col()
                    .justify_center()
                    .gap(dp(10.))
                    .px(dp(toast::LEFT))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(12.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(label),
                            )
                            .child(div().flex_none().text_color(t.text3).child(amount)),
                    )
                    .children(why.map(|why| {
                        div()
                            .mt(dp(-10.))
                            .h(dp(COOLDOWN_LINE))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_color(t.text2)
                            .child(why)
                    }))
                    .child(
                        div()
                            .relative()
                            .overflow_hidden()
                            .h(dp(4.))
                            .w_full()
                            .rounded_full()
                            .bg(t.hover)
                            .child(bar),
                    ),
            )
            .into_any_element()
    }
}

/// A short message at the bottom of the window (see `Nimbra::sync_notice_window`).
pub(super) struct NoticeToast {
    pub(super) owner: gpui::WeakEntity<Nimbra>,
    pub(super) toast: Toast,
    /// Over a message window (`Nimbra::window_notice`), not the main one.
    pub(super) over: bool,
    /// The notice it shows, by its text (`toast.text` is broken into lines).
    pub(super) about: SharedString,
    /// Its whole text for a screen reader (`toast.text` may end in an ellipsis).
    pub(super) said: SharedString,
    /// A failure under a newer notice (`Nimbra::standing`): said already, and it has no
    /// time to stand still.
    pub(super) standing: bool,
    /// It reports a failure (`Nimbra::say_failure`): an alert, said at once.
    pub(super) failed: bool,
    /// Drawn in the main window (`NOTICES_IN_WINDOW`), so it is said from there as it
    /// comes. A pop-up never has the focus: its window's words are said from the window that
    /// has it (`Nimbra::notice_echo`), and only read here.
    pub(super) live: bool,
}

/// Stops the time of the notice in `slot` while the pointer is over `pill`. It stops as the
/// pointer moves there, never on `on_hover` alone: a window keeps the last place the pointer
/// had in it, so drawn again once it left (a small pop-up is left between two moves), the
/// pill counted as under it again, and stayed for good.
fn held_under_pointer(
    pill: gpui::Stateful<Div>,
    slot: Slot,
    owner: gpui::WeakEntity<Nimbra>,
) -> gpui::Stateful<Div> {
    let left = owner.clone();
    pill.on_mouse_move(move |_, _, cx| {
        owner
            .update(cx, |owner, cx| owner.notice_hovered(slot, true, cx))
            .ok();
    })
    .on_hover(move |over, _, cx| {
        if !*over {
            left.update(cx, |owner, cx| owner.notice_hovered(slot, false, cx))
                .ok();
        }
    })
}

impl Render for NoticeToast {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        use crate::a11y::Accessible as _;
        let t = Theme::of(crate::theme::shown_dark());
        let owner = self.owner.clone();
        let slot = if self.over {
            Slot::OverWindow
        } else {
            Slot::Main
        };
        let role = notice_role(self.failed);
        let standing = self.standing;
        div()
            .size_full()
            .p(dp(card_margin(self.live)))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .id("notice")
                    .role(role)
                    .aria_label(self.said.clone())
                    .when_some(
                        crate::a11y::live_of(role).filter(|_| self.live && !standing),
                        |d, live| d.aria_live(live),
                    )
                    // Its time stands still while the pointer is over it (`notices`).
                    .when(!standing, |d| {
                        held_under_pointer(d, slot, self.owner.clone())
                    })
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(dp(toast::GAP))
                    .size_full()
                    .pl(dp(toast::LEFT))
                    .pr(dp(toast::RIGHT))
                    .rounded(dp(12.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(popup_shadows(&t))
                    // As wide as it was measured, in the lines it was broken into
                    // (`toast::break_lines`), never wrapped again.
                    .child(
                        div()
                            .flex_none()
                            .w(dp(self.toast.text_width))
                            .whitespace_nowrap()
                            .text_size(dp(toast::FONT))
                            .line_height(dp(toast::LINE))
                            .child(self.toast.text.clone()),
                    )
                    .children(self.toast.action.clone().map(|action| {
                        let owner = owner.clone();
                        button(&t, ButtonKind::Primary, &action.label(), None)
                            .id("notice-action")
                            .a11y_button(action.label())
                            .justify_center()
                            .flex_none()
                            .w(dp(self.toast.action_width))
                            .h(dp(toast::DISMISS.1))
                            .mr(dp(toast::ACTION_GAP - toast::GAP))
                            .press_soft()
                            .on_click(cx.listener(move |_, _, _, cx| {
                                owner
                                    .update(cx, |owner, cx| owner.notice_acted(action.clone(), cx))
                                    .ok();
                            }))
                    }))
                    .child(
                        button(&t, ButtonKind::Secondary, &t!("actions-menu-dismiss"), None)
                            .id("dismiss-notice")
                            .a11y_button(t!("actions-menu-dismiss"))
                            .justify_center()
                            .w(dp(self.toast.button_width))
                            .h(dp(toast::DISMISS.1))
                            .press_soft()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let (over, about) = (this.over, this.about.clone());
                                owner
                                    .update(cx, |owner, cx| {
                                        if over {
                                            owner.close_window_notice(cx);
                                        } else {
                                            owner.put_away(&about);
                                        }
                                        cx.notify();
                                    })
                                    .ok();
                            })),
                    ),
            )
    }
}

/// How tall the Undo pill is: a message's (`sending`) has a bar under the label and the button.
fn undo_height(sending: bool) -> f32 {
    if sending { 62. } else { 44. }
}

/// How wide the Undo pill is to show `says` whole beside its `undo` button: 300 at least.
/// A bulk action's has `cancel` too; a message's (`sending`), Send now.
pub(super) fn undo_width(
    says: &str,
    undo: &str,
    cancel: Option<&str>,
    sending: bool,
    cx: &App,
) -> f32 {
    use super::reading::{button_width, key_width};
    let undo = button_width(undo, cx) + key_width(&t!("actions-menu-undo-key"), cx);
    // The padding, the gaps and a little air; an action's ring and rule, Send now's icon.
    let rest = match cancel {
        Some(cancel) => 146. + button_width(cancel, cx),
        None if sending => 152.,
        None => 52.,
    };
    (text_width(says, 13., crate::theme::SANS, cx) + undo + rest)
        .clamp(300., 560.)
        .ceil()
}

/// The "Undo" pill shown after a thread is removed (see `Nimbra::offer_undo`).
pub(super) struct UndoToast {
    pub(super) owner: gpui::WeakEntity<Nimbra>,
    pub(super) label: SharedString,
    /// How long it can still be undone, shown as a bar filling up (`offer_undo_for`).
    pub(super) countdown: Option<Duration>,
    /// Undo still stops it (a message is on its way once its delay is over).
    pub(super) can_undo: bool,
    /// What happened, in place of `label`, with the bar full (`show_sent`).
    pub(super) sent: Option<SharedString>,
    /// A message of the composer's on its way: Send now skips the rest of its delay.
    pub(super) send_now: bool,
    /// A bulk action's (`queue.rs`): it shows how far the action is, with Cancel while it
    /// runs, in place of `label`.
    pub(super) job: Option<u64>,
    /// ⌘Z would not reach it (a composer that has the keyboard takes it for its text): no
    /// key beside Undo.
    pub(super) keyless: bool,
    /// That action as it was last told (`queue::Toast`). Kept here, not read from the owner
    /// as it is drawn: a window of its own draws as it opens, while the owner is still
    /// being changed.
    pub(super) queue: Option<super::queue::Toast>,
    /// Drawn in the main window (`NOTICES_IN_WINDOW`): said from there as it comes.
    pub(super) live: bool,
}

impl Render for UndoToast {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        let t = Theme::of(crate::theme::shown_dark());
        let owner = self.owner.clone();
        // A click on the pill away from Undo puts it away early (⌘Z still undoes, as once
        // it has gone by itself). Not a message's, whose bar counts down to its sending.
        let closer = self.owner.clone();
        let closable = self.countdown.is_none();
        // A bulk action's: how far it is, from the queue as it is now.
        let queue = self.queue.clone();
        let canceller = self.owner.clone();
        let shows_undo = self.job.is_none() || self.can_undo;
        // A thread action's stands still under the pointer (`notices`); a message's bar
        // counts down to its sending, and an action's stays while it runs.
        let holds = self.countdown.is_none() && self.job.is_none();
        // What it says, for a screen reader: politely as it comes, but not each step of
        // an action's progress.
        let said = match &queue {
            Some(toast) => SharedString::from(toast.text.clone()),
            None => self.sent.clone().unwrap_or_else(|| self.label.clone()),
        };
        let live = self.live && self.job.is_none();
        div()
            .size_full()
            .p(dp(card_margin(self.live)))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(dp(8.))
                    .size_full()
                    .rounded(dp(12.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(popup_shadows(&t))
                    .id("undo-pill")
                    .role(gpui::Role::Status)
                    .aria_label(said)
                    .when(live, |d| d.aria_live(gpui::Live::Polite))
                    .when(holds, |d| {
                        held_under_pointer(d, Slot::Undo, self.owner.clone())
                    })
                    .when(closable, |d| {
                        d.on_click(move |_, _, cx| {
                            closer.update(cx, |owner, cx| owner.close_undo(cx)).ok();
                        })
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(12.))
                            .pl(dp(16.))
                            // The send icon's edge lines up with the countdown bar's.
                            .pr(dp(if self.send_now { 9. } else { 6. }))
                            .children(queue.as_ref().map(|toast| toast.lead(&t)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(match &queue {
                                        Some(toast) => SharedString::from(toast.text.clone()),
                                        None => {
                                            self.sent.clone().unwrap_or_else(|| self.label.clone())
                                        }
                                    }),
                            )
                            // An action's: a rule, then Cancel while it runs.
                            .when(
                                queue
                                    .as_ref()
                                    .is_some_and(|toast| toast.cancel.is_some() || shows_undo),
                                |d| {
                                    d.child(
                                        div().flex_none().w(dp(1.)).h(dp(16.)).bg(t.border_strong),
                                    )
                                },
                            )
                            .children(queue.as_ref().and_then(|toast| toast.cancel).map(|job| {
                                button(&t, ButtonKind::Ghost, &t!("queue-cancel"), None)
                                    .id("queue-toast-cancel")
                                    // Against Undo when it follows; otherwise at the edge.
                                    .when(shows_undo, |b| b.mr(dp(-10.)))
                                    .press_soft()
                                    .text_color(t.text2)
                                    .on_hover(|hovered, _, _| {
                                        crate::popup::pointing_cursor(*hovered)
                                    })
                                    .on_click(move |_, _, cx| {
                                        cx.stop_propagation();
                                        let canceller = canceller.clone();
                                        cx.defer(move |cx| {
                                            canceller
                                                .update(cx, |owner, cx| {
                                                    owner.queue_press(
                                                        super::queue::Press::Cancel(job),
                                                        cx,
                                                    )
                                                })
                                                .ok();
                                        });
                                    })
                            }))
                            // Kept in place but hidden once Undo can't stop it, so the words don't move.
                            .when(shows_undo, |d| {
                                d.child({
                                    let can_undo = self.can_undo;
                                    let key = t!("actions-menu-undo-key");
                                    button(
                                        &t,
                                        ButtonKind::Ghost,
                                        &t!("actions-menu-undo"),
                                        (!self.keyless).then_some(key.as_ref()),
                                    )
                                    .id("undo")
                                    .press_soft()
                                    .when(!can_undo, |b| b.invisible())
                                    .on_hover(move |hovered, _, _| {
                                        crate::popup::pointing_cursor(*hovered && can_undo)
                                    })
                                    .on_click(cx.listener(
                                        move |_, _, _, cx| {
                                            // Not a click on the pill as well.
                                            cx.stop_propagation();
                                            if can_undo {
                                                owner.update(cx, |owner, cx| owner.undo(cx)).ok();
                                            }
                                        },
                                    ))
                                })
                            })
                            // Send now: the send icon, beside Undo's shortcut. Hidden with Undo
                            // once it is on its way.
                            .when(self.send_now, |d| {
                                let can_undo = self.can_undo;
                                if !can_undo {
                                    // Gone with the message, its room kept.
                                    let plane = icon("send", 16., t.text2)
                                        .relative()
                                        .left(dp(-1.))
                                        .top(dp(1.));
                                    return d.child(
                                        div()
                                            .flex()
                                            .flex_none()
                                            .items_center()
                                            .justify_center()
                                            .size(dp(30.))
                                            .ml(dp(-11.))
                                            .child(with_motion(plane, Some(Motion::SENT))),
                                    );
                                }
                                let owner = self.owner.clone();
                                d.child(
                                    // Centred by eye: the plane's tip pulls it up and right.
                                    icon_button_nudged(&t, "send", -1., 1.)
                                        .id("send-now")
                                        // Against Undo's button but never over it: one hover
                                        // at a time (the row's gap is 12).
                                        .ml(dp(-11.))
                                        .press(&t)
                                        .tooltip(tip(t.dark, t!("actions-menu-send-now"), ""))
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            // After this click: sending changes this pill, whose
                                            // window can't be changed while it handles it.
                                            let owner = owner.clone();
                                            cx.defer(move |cx| {
                                                owner
                                                    .update(cx, |owner, cx| owner.send_now(cx))
                                                    .ok();
                                            });
                                        }),
                                )
                            }),
                    )
                    // The countdown's bar: a track, and the time gone by filling it.
                    .children(self.countdown.map(|countdown| {
                        let fill = div().h_full().rounded_full().bg(crate::ui::bar_fill(&t));
                        div()
                            .mx(dp(16.))
                            .h(dp(4.))
                            .rounded_full()
                            .bg(t.hover)
                            // Full once it is on its way (its delay over, or Send now).
                            .child(if self.sent.is_some() || !self.can_undo {
                                fill.w_full().into_any_element()
                            } else {
                                fill.with_animation(
                                    "undo-countdown",
                                    Animation::new(countdown),
                                    |fill, done| fill.w(gpui::relative(done)),
                                )
                                .into_any_element()
                            })
                    })),
            )
    }
}

impl MenuPopup {
    /// Actions, drawn from the app's queue as it is now (it is redrawn as the queue moves,
    /// `toggle_menu`). A window of its own follows the card's height.
    fn draw_queue(&self, t: &Theme, window: &mut Window) -> Div {
        let Some(rows) = self.queue.clone() else {
            return div();
        };
        if !self.inline {
            let size = gpui::size(
                to_screen(super::queue::QUEUE_WIDTH + 2. * MENU_MARGIN),
                to_screen(rows.height() + 2. * MENU_MARGIN),
            );
            if window.bounds().size != size {
                window.resize(size);
            }
        }
        let weak = self.owner.clone();
        let press = move |press: super::queue::Press, cx: &mut App| {
            weak.update(cx, |this, cx| this.queue_press(press, cx)).ok();
        };
        div()
            .size_full()
            .p(dp(card_margin(self.inline)))
            .text_color(t.text)
            .child(super::queue::queue_card(t, &rows, press))
    }

    /// Closes the menu without choosing anything, and tells the owner so a click on the
    /// menu's own button closes it and does not reopen it straight away.
    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (menu, sub) = (self.menu, self.sub);
        self.owner
            .update(cx, |owner, cx| {
                if sub {
                    owner.sub_window = None;
                    owner.sub_inline = None;
                    owner.sub_keys = false;
                    owner.sub_closed(cx);
                } else {
                    owner.menu_window = None;
                    owner.menu_dismissed = Some((menu, std::time::Instant::now()));
                    // What opened it shows it closed.
                    cx.notify();
                    owner.close_sub(cx);
                }
            })
            .ok();
        self.close(window, cx);
    }

    /// A press outside the menu. One in the submenu beside it is the submenu's: the menu
    /// stays, and goes on watching.
    fn pressed_outside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sub = (!self.sub)
            .then(|| {
                self.owner
                    .read_with(cx, |o, _| o.sub_window.map(|(_, h)| h))
            })
            .and_then(Result::ok)
            .flatten();
        let in_sub = sub.is_some_and(|sub| {
            sub.update(cx, |_, sub, _| {
                !crate::blur::mouse_pressed_outside(sub, f64::from(MENU_MARGIN))
            })
            .unwrap_or(false)
        });
        if in_sub {
            crate::popup::close_on_outside_click(window, cx, MENU_MARGIN, Self::pressed_outside);
        } else {
            self.dismiss(window, cx);
        }
    }

    #[cfg(test)]
    pub(super) fn words(&self) -> Vec<SharedString> {
        self.items
            .iter()
            .map(|(_, words, _)| words.clone())
            .collect()
    }

    /// Its rows, for the user flows to say them in another language.
    #[cfg(test)]
    pub(super) fn rows(&mut self) -> &mut Vec<(&'static str, SharedString, Hsla)> {
        &mut self.items
    }

    /// The theme shown now. Switched while the menu is open, its rows' icons take the new
    /// theme's colours too.
    fn follow_theme(&mut self) -> Theme {
        let dark = crate::theme::shown_dark();
        let now = Theme::of(dark);
        if self.dark != dark {
            let was = Theme::of(self.dark);
            for (_, _, tint) in &mut self.items {
                *tint = was.same_in(&now, *tint);
            }
            self.dark = dark;
        }
        now
    }

    /// The owner has a submenu open beside this menu (`keys`: one that has the keyboard).
    fn has_sub(&self, keys: bool, cx: &App) -> bool {
        self.owner
            .upgrade()
            .is_some_and(|o| o.read(cx).sub_menu().is_some() && (!keys || o.read(cx).sub_keys))
    }

    /// Still one of the owner's open menus: one put in another's place may live on until
    /// its window draws again, and takes no keys meanwhile.
    fn is_open(&self, window: &Window, cx: &Context<Self>) -> bool {
        let (me, handle) = (cx.entity(), window.window_handle());
        self.owner.upgrade().is_some_and(|owner| {
            let owner = owner.read(cx);
            owner.menu_inline.as_ref().is_some_and(|m| m.0 == me)
                || owner.sub_inline.as_ref().is_some_and(|m| m.1 == me)
                || owner
                    .menu_window
                    .is_some_and(|h| gpui::AnyWindowHandle::from(h) == handle)
                || owner
                    .sub_window
                    .is_some_and(|(_, h)| gpui::AnyWindowHandle::from(h) == handle)
        })
    }

    /// A submenu opened by the pointer: ↑, ↓, Return and Esc are its menu's.
    fn keys_elsewhere(&self, cx: &App) -> bool {
        (self.sub && !self.has_sub(true, cx)) || (!self.sub && self.has_sub(true, cx))
    }

    /// Takes the menu off the screen: its window, or (drawn in the main window) its place
    /// there. Never `remove_window` for one drawn in the main window: that is the app's.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inline {
            // The menu beside a row's menu goes alone; the row's menu takes it along.
            let sub = self.sub;
            self.owner
                .update(cx, |owner, cx| {
                    if sub {
                        owner.close_sub(cx);
                        cx.notify();
                    } else {
                        owner.drop_inline_menu(cx);
                    }
                })
                .ok();
        } else {
            window.remove_window();
        }
    }

    /// The rows the keyboard moves through, top to bottom, by item.
    fn order(&self, cx: &App) -> Vec<usize> {
        if !self.from.is_empty() {
            return (0..self.from.len()).collect();
        }
        if let Some(card) = &self.person {
            return (0..card.presses().len()).collect();
        }
        if !self.enabled {
            return Vec::new();
        }
        match &self.picker {
            Some(picker) => {
                let query = picker.search.read(cx).text();
                pick_rows(&picker.tree, &picker.open, &query)
                    .iter()
                    .map(|l| l.item)
                    .chain(picker.free_row(cx))
                    .chain(picker.rest..self.items.len())
                    .collect()
            }
            None => (0..self.items.len()).collect(),
        }
    }

    /// The search changed: the first row left is lit, so Return picks it.
    fn searched(&mut self, cx: &mut Context<Self>) {
        self.active = self.order(cx).first().copied();
        if let Some(picker) = &self.picker {
            picker.scroll.scroll_to_item(0);
        }
        cx.notify();
    }

    /// Shows the labels inside the label `item`, or folds them away.
    fn toggle_open(&mut self, item: usize, cx: &mut Context<Self>) {
        if let Some(picker) = &mut self.picker
            && !picker.open.remove(&item)
        {
            picker.open.insert(item);
        }
        self.fold_moves(item, cx);
    }

    /// The labels inside `item` grow or shrink as the sidebar's do, its arrow turning.
    fn fold_moves(&mut self, item: usize, cx: &mut Context<Self>) {
        cx.notify();
        let Some(picker) = self
            .picker
            .as_mut()
            .filter(|_| !crate::system::reduces_motion())
        else {
            return;
        };
        picker.folds += 1;
        picker
            .folding
            .insert(item, (std::time::Instant::now(), picker.folds));
        // Once folded, the rows leave the list.
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(sidebar::FOLD + Duration::from_millis(20))
                .await;
            this.update(cx, |this, cx| {
                if let Some(picker) = &mut this.picker {
                    picker
                        .folding
                        .retain(|_, (at, _)| at.elapsed() < sidebar::FOLD);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The picker has a search typed in it.
    fn searching(&self, cx: &App) -> bool {
        self.picker
            .as_ref()
            .is_some_and(|p| !p.search.read(cx).text().trim().is_empty())
    }

    /// Whether 1 to 9 pick a row, as its number says: a menu of templates, nothing typed.
    fn numbered(&self, cx: &App) -> bool {
        self.templates() && !self.searching(cx)
    }

    fn templates(&self) -> bool {
        matches!(self.menu, Menu::Templates | Menu::ReplyWith)
    }

    /// → and ←: shows or folds away the labels inside the lit one; whether it did.
    fn fold_active(&mut self, open: bool, cx: &mut Context<Self>) -> bool {
        let searching = self.searching(cx);
        let Some(picker) = &mut self.picker else {
            return false;
        };
        let parent = self
            .active
            .filter(|a| picker.tree.iter().any(|l| l.item == *a && l.parent));
        let Some(item) = parent.filter(|_| !searching) else {
            return false;
        };
        let changed = if open {
            picker.open.insert(item)
        } else {
            picker.open.remove(&item)
        };
        if changed {
            self.fold_moves(item, cx);
        }
        changed
    }

    /// Picks row `index`, as a click on it does.
    pub(super) fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let menu = self.menu;
        if let Some(card) = &self.person {
            let press = card.presses().get(index).copied();
            // Where their mail goes: picked where it is, the card staying open.
            if let Some(super::person_card::Press::Sort(at)) = press {
                self.owner
                    .update(cx, |owner, cx| owner.sort_person(at, cx))
                    .ok();
                return;
            }
            if press == Some(super::person_card::Press::Color) {
                self.toggle_person_colors(cx);
                return;
            }
            self.close(window, cx);
            self.owner
                .update(cx, |owner, cx| {
                    owner.menu_window = None;
                    owner.drop_inline_menu(cx);
                    if let Some(press) = press {
                        owner.person_press(press, cx)
                    }
                })
                .ok();
            return;
        }
        // The switch flips where it is, the menu staying open.
        if let (Some((row, light)), Menu::Message(at)) = (self.switch, menu)
            && row == index
        {
            self.switch = Some((row, !light));
            self.owner
                .update(cx, |owner, cx| owner.toggle_light(at, cx))
                .ok();
            cx.notify();
            return;
        }
        if self.arrows.contains(&index) {
            self.sub_shown = Some(index);
            self.owner
                .update(cx, |owner, cx| owner.row_sub(index, true, cx))
                .ok();
            cx.notify();
            return;
        }
        // A label goes on or off where it is, the menu staying open. Gone, or the threads
        // it was for moved: picked as before, which says so.
        if index < self.ticks.len()
            && let Some(ticks) = self
                .owner
                .update(cx, |owner, cx| owner.tick_label(index, cx))
                .ok()
                .flatten()
        {
            self.ticks = ticks;
            cx.notify();
            return;
        }
        // Writing help's languages: what was typed, for the row that takes it.
        let typed = self
            .picker
            .as_ref()
            .filter(|p| p.free.is_some())
            .map(|p| p.search.read(cx).text());
        self.close(window, cx);
        self.owner
            .update(cx, |owner, cx| {
                if let Some(typed) = typed {
                    owner.ai_typed = typed;
                }
                owner.menu_choice(menu, index, cx)
            })
            .ok();
    }

    /// The pointer onto a row: it is the one lit, and the keys go on from it. Leaving it
    /// keeps it lit, as the keys left it. In a row's menu, not while the pointer heads for
    /// the menu open beside it (`aiming`): only if it stops there, or turns away.
    fn hover_row(&mut self, index: usize, hovered: bool, cx: &mut Context<Self>) {
        if !hovered {
            if self.pending == Some(index) {
                self.pending = None;
            }
            return;
        }
        // The pointer leads now: the keys' edge (`ui::focus_edge`) goes until a key moves.
        if crate::ui::set_keyboard_focus(false) {
            cx.notify();
        }
        if self.active == Some(index) {
            return;
        }
        if self.aiming(cx) {
            self.pending = Some(index);
            let at = self.pointer;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(AIM_PAUSE).await;
                this.update(cx, |this, cx| {
                    if this.pending == Some(index) && this.pointer == at {
                        this.pending = None;
                        this.light(index, cx);
                    }
                })
                .ok();
            })
            .detach();
            return;
        }
        self.light(index, cx);
    }

    /// Row `index` lit. A row's menu opens Move to or Label beside it once the pointer
    /// rests on it, and closes it on another row, so passing over on the way does neither.
    fn light(&mut self, index: usize, cx: &mut Context<Self>) {
        self.active = Some(index);
        cx.notify();
        if matches!(self.menu, Menu::Row(_)) {
            let owner = self.owner.clone();
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SUB_DELAY).await;
                let still = this.update(cx, |this, cx| {
                    let still = this.active == Some(index);
                    if still {
                        // Opened beside it, or closed for another row.
                        let shown = this.arrows.contains(&index).then_some(index);
                        if this.sub_shown != shown {
                            this.sub_shown = shown;
                            cx.notify();
                        }
                    }
                    still
                });
                if still.unwrap_or(false) {
                    owner.update(cx, |o, cx| o.row_sub(index, false, cx)).ok();
                }
            })
            .detach();
        }
    }

    /// The pointer moved over a row's menu (window points). A row held back while it
    /// headed for the menu beside it is lit once it turns away.
    fn pointer_moved(&mut self, at: gpui::Point<f32>, cx: &mut Context<Self>) {
        self.last = self.pointer.replace(at);
        if let Some(index) = self.pending
            && !self.aiming(cx)
        {
            self.pending = None;
            self.light(index, cx);
        }
    }

    /// The pointer's last step heads into the menu open beside this row menu: it is inside
    /// the triangle from where it was to that menu's near edge (Amazon's mega menu).
    fn aiming(&self, cx: &App) -> bool {
        let (Some(from), Some(to)) = (self.last, self.pointer) else {
            return false;
        };
        let Some((left, top, width, height)) = self
            .owner
            .upgrade()
            .and_then(|o| o.read(cx).sub_menu().is_some().then(|| o.read(cx).sub_box))
            .filter(|_| matches!(self.menu, Menu::Row(_)) && from != to)
        else {
            return false;
        };
        let edge = if left >= from.x { left } else { left + width };
        in_triangle(to, from, (edge, top), (edge, top + height))
    }

    /// A key while the menu is open; whether the menu took it.
    fn key_down(
        &mut self,
        keystroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // A card's buttons: Tab goes through them too, and Shift-Tab back.
        if self.person.is_some() && keystroke.key == "tab" {
            let mut held = keystroke.modifiers;
            let way = if held.shift { "up" } else { "down" };
            held.shift = false;
            if !held.modified() {
                let arrow = gpui::Keystroke::parse(way).unwrap_or_default();
                return self.key_down(&arrow, window, cx);
            }
        }
        let held = keystroke.modifiers;
        if keystroke.key == "c" && held.secondary(cx) && !held.shift && self.copy_person_pick(cx) {
            return true;
        }
        // 1 to 9 pick a template, until a search is typed.
        if self.numbered(cx)
            && self.is_open(window, cx)
            && let Some(index) = super::templates::picked_by(keystroke, cx)
            && index < self.trail.len()
        {
            self.choose(index, window, cx);
            return true;
        }
        // Ctrl+N and Ctrl+P move too, also where a letter types in a search.
        let ctrl_way = if keystroke.modifiers == gpui::Modifiers::control() {
            match keystroke.key.as_str() {
                "n" => Some("down"),
                "p" => Some("up"),
                _ => None,
            }
        } else {
            None
        };
        if (ctrl_way.is_none() && keystroke.modifiers.modified())
            || self.keys_elsewhere(cx)
            || !self.is_open(window, cx)
        {
            return false;
        }
        let order = self.order(cx);
        let rows = order.len();
        // J and K move too, except where they type in a search.
        let key = ctrl_way.unwrap_or_else(|| match keystroke.key.as_str() {
            "j" if self.picker.is_none() => "down",
            "k" if self.picker.is_none() => "up",
            key => key,
        });
        match key {
            "escape" => self.dismiss(window, cx),
            // A folder's folders open and fold; then back to the row's menu, or into the
            // one beside it.
            "right" | "left" if self.fold_active(keystroke.key == "right", cx) => {}
            // While a search is typed, ← moves in it.
            "left" if self.sub && !self.searching(cx) => self.dismiss(window, cx),
            "right" | "left" if self.colors.is_some() => {
                self.step_color(if keystroke.key == "right" { 1 } else { -1 }, cx)
            }
            "right" if self.active.is_some_and(|a| self.arrows.contains(&a)) => {
                if let Some(index) = self.active {
                    self.choose(index, window, cx)
                }
            }
            "down" | "up" => {
                if rows > 0 {
                    let by = if key == "down" { 1 } else { rows - 1 };
                    let next = match self.active.and_then(|a| order.iter().position(|i| *i == a)) {
                        Some(at) => (at + by) % rows,
                        None if by == 1 => 0,
                        None => rows - 1,
                    };
                    crate::ui::set_keyboard_focus(true);
                    self.active = Some(order[next]);
                    if let Some(picker) = &self.picker {
                        picker.scroll.scroll_to_item(next);
                    }
                    cx.notify();
                }
            }
            // Space types in the picker's search, unless it is empty in Label, where it
            // ticks the lit label as Return does (a search starting with a space is none).
            "enter" | "space"
                if keystroke.key == "enter"
                    || self.picker.is_none()
                    || (!self.ticks.is_empty() && !self.searching(cx)) =>
            {
                if let Some(index) = self.active.filter(|i| order.contains(i)) {
                    self.choose(index, window, cx)
                }
            }
            _ => return false,
        }
        true
    }
}

impl MenuPopup {
    /// The colours for a sender's initials or an account, as a Space's menu has them: a
    /// heading, then the automatic one and each of `label_colors::PALETTE`, scrolling
    /// sideways. A click picks one; the menu stays open.
    fn color_row(
        &self,
        index: usize,
        picked: Option<&str>,
        side: &crate::side_scroll::SideScroll,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use super::space_menu::{COLOR_GAP, COLOR_HEAD, COLOR_PAD};
        let swatches = self.swatches(picked, side, 6. + COLOR_PAD.3, t, cx);
        let (_, label, _) = &self.items[index];
        // Beside other items, the keys show when they are on it.
        let lit = self.active == Some(index) && self.items.len() > 1;
        div()
            .id(("menu-item", index))
            .role(gpui::Role::RadioGroup)
            .aria_label(label.clone())
            .when(lit, |d| d.bg(t.hover).aria_active_descendant())
            .when(lit && crate::ui::keyboard_focus(), |d| {
                d.relative().child(crate::ui::focus_edge(t, 8.))
            })
            .flex()
            .flex_none()
            .flex_col()
            .gap(dp(COLOR_GAP))
            .pt(dp(COLOR_PAD.0))
            .pr(dp(COLOR_PAD.1))
            .pb(dp(COLOR_PAD.2))
            .pl(dp(COLOR_PAD.3))
            .rounded(dp(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .h(dp(COLOR_HEAD))
                    .child(icon("palette", 16., t.text2))
                    .child(label.clone()),
            )
            .child(swatches)
            .into_any_element()
    }

    /// The automatic colour and each of `label_colors::PALETTE`, scrolling sideways, from
    /// `edge` left of where it starts to as far right of its end.
    pub(super) fn swatches(
        &self,
        picked: Option<&str>,
        side: &crate::side_scroll::SideScroll,
        edge: f32,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        use super::space_menu::{color_name, swatch};
        crate::side_scroll::strip(
            "avatar-swatches",
            side,
            super::space_menu::swatch_look(super::space_menu::SWATCH_GAP, edge, t.raised),
            std::iter::once((None, t!("spaces-color-none")))
                .chain(
                    nimbra_core::label_colors::PALETTE
                        .iter()
                        .map(|(name, hex)| (Some(*hex), color_name(name))),
                )
                .enumerate()
                .map(|(n, (hex, name))| {
                    let on = picked == hex;
                    let side = side.clone();
                    swatch(t, ("avatar-color", n), hex, on)
                        .role(gpui::Role::RadioButton)
                        .aria_label(name)
                        .aria_selected(on)
                        .on_click(cx.listener(move |this, event, _, cx| {
                            // Not after a press that panned the row.
                            if side.clicks(event) {
                                this.pick_color(hex.map(str::to_string), cx)
                            }
                        }))
                }),
        )
        .mx(dp(-edge))
    }

    /// The colour `by` places after (or before) the one picked, as ← and → step a Space's.
    fn step_color(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some((_, picked, _)) = &self.colors else {
            return;
        };
        let last = nimbra_core::label_colors::PALETTE.len() as isize;
        let at = super::space_menu::swatch_index(picked.as_deref()) as isize;
        let next = (at + by).rem_euclid(last + 1) as usize;
        let hex = next
            .checked_sub(1)
            .map(|i| nimbra_core::label_colors::PALETTE[i].1.to_string());
        self.pick_color(hex, cx);
    }

    /// `hex` (None: the automatic colour) for the sender of the message, or the account, the
    /// menu is for.
    fn pick_color(&mut self, hex: Option<String>, cx: &mut Context<Self>) {
        let menu = self.menu;
        let Some((_, picked, side)) = &mut self.colors else {
            return;
        };
        side.reveal(super::space_menu::swatch_index(hex.as_deref()));
        *picked = hex.clone();
        self.owner
            .update(cx, |owner, cx| match menu {
                Menu::AvatarColor(at) => {
                    if let Some(at) = owner.menu_message_at(at) {
                        owner.set_avatar_color(at, hex.as_deref(), cx);
                    }
                }
                Menu::Account => {
                    let id = owner.menu_account.clone();
                    owner.set_account_color(&id, hex.as_deref(), cx);
                }
                Menu::Person(_) => {
                    let key = owner.person_card.as_ref().and_then(|c| c.avatar.clone());
                    if let Some(key) = key {
                        owner.set_avatar_color_of(&key, hex.as_deref(), cx);
                    }
                }
                _ => {}
            })
            .ok();
        cx.notify();
    }

    /// The composer's From menu: each account (photo and address), its aliases under it
    /// (their name at the right), a check on the one sending, a hairline between accounts,
    /// and "Edit addresses…" last. The menu's look, its rows lit by pointer and keys.
    fn draw_from(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let active = self.active;
        let check = |on: bool| {
            div()
                .flex_none()
                .size(dp(16.))
                .when(on, |d| d.child(icon("done", 16., t.text2)))
        };
        let address = |text: &str| {
            div()
                .flex_1()
                .min_w(dp(0.))
                .truncate()
                .child(text.to_string())
        };
        let mut children: Vec<AnyElement> = Vec::new();
        for (index, row) in self.from.iter().enumerate() {
            if divider_before(&self.from, index) {
                children.push(
                    div()
                        .flex_none()
                        .h(dp(FROM_DIVIDER))
                        .px(dp(4.))
                        .flex()
                        .items_center()
                        .child(div().w_full().h(dp(1.)).bg(t.border))
                        .into_any_element(),
                );
            }
            let (spoken, on) = match row {
                FromRow::Account { email, on, .. } => (SharedString::from(email.clone()), *on),
                FromRow::Alias {
                    address, name, on, ..
                } if !name.is_empty() => (format!("{name} <{address}>").into(), *on),
                FromRow::Alias { address, on, .. } => (SharedString::from(address.clone()), *on),
                FromRow::Edit => (t!("actions-menu-edit-addresses"), false),
            };
            let line = div()
                .id(("menu-from", index))
                .map(|d| match row {
                    FromRow::Edit => d.role(gpui::Role::MenuItem),
                    _ => d.role(gpui::Role::MenuItemRadio).aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    }),
                })
                .aria_label(spoken)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(self.from.len())
                .when(active == Some(index), |d| d.aria_active_descendant())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(10.))
                .h(dp(FROM_ROW))
                .px(dp(10.))
                .rounded(dp(8.))
                .cursor_pointer()
                .press(t)
                .when(active == Some(index), |d| d.bg(t.hover))
                .when(active == Some(index) && crate::ui::keyboard_focus(), |d| {
                    d.relative().child(crate::ui::focus_edge(t, 8.))
                })
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    this.hover_row(index, *hovered, cx)
                }))
                .on_click(cx.listener(move |this, _, window, cx| this.choose(index, window, cx)));
            let line = match row {
                FromRow::Account {
                    email,
                    initials,
                    photo,
                    on,
                } => line
                    .child(account_face(initials, email, photo.as_ref(), 18.))
                    .child(address(email))
                    .child(check(*on)),
                FromRow::Alias {
                    address: text,
                    name,
                    on,
                } => line
                    // Where the account has its photo: the addresses line up.
                    .child(div().flex_none().size(dp(18.)))
                    .child(address(text))
                    .when(!name.is_empty(), |d| {
                        d.child(
                            div()
                                .flex_none()
                                .max_w(dp(160.))
                                .truncate()
                                .text_color(t.text3)
                                .child(name.clone()),
                        )
                    })
                    .child(check(*on)),
                FromRow::Edit => line
                    .child(icon("settings", 16., t.text2))
                    .child(address(&t!("actions-menu-edit-addresses")))
                    .child(check(false)),
            };
            children.push(line.into_any_element());
        }
        div()
            .size_full()
            .p(dp(card_margin(self.inline)))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .p(dp(6.))
                    .rounded(dp(12.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(popup_shadows(t))
                    .children(children),
            )
    }
}

impl Render for MenuPopup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        let t = self.follow_theme();
        if !self.from.is_empty() {
            return self
                .draw_from(&t, cx)
                .id("menu-popup")
                .track_focus(&self.focus)
                .role(gpui::Role::Menu)
                .aria_label(self.menu.a11y_name(self.tags))
                .into_any_element();
        }
        if self.menu == Menu::Queue {
            return self
                .draw_queue(&t, window)
                .id("menu-popup")
                .track_focus(&self.focus)
                .role(gpui::Role::Dialog)
                .aria_label(self.menu.a11y_name(self.tags))
                .into_any_element();
        }
        if let Some(card) = &self.person {
            let name = card.person.label().to_string();
            return self
                .draw_person(card, &t, window, cx)
                .id("menu-popup")
                .track_focus(&self.focus)
                .role(gpui::Role::Dialog)
                .aria_label(t!("reading-person-menu", name = name))
                .into_any_element();
        }
        let card = div()
            .flex()
            .flex_col()
            .size_full()
            .p(dp(6.))
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(popup_shadows(&t));
        let card = match &self.picker {
            Some(picker) => self.draw_picker(picker, card, &t, cx),
            None => card.children((0..self.items.len()).flat_map(|index| {
                let line = self.breaks.contains(&index).then(|| {
                    div()
                        .flex_none()
                        .my(dp((MENU_LINE - 1.) / 2.))
                        .h(dp(1.))
                        .bg(t.border)
                        .into_any_element()
                });
                let row = match &self.colors {
                    Some((row, picked, side)) if *row == index => {
                        self.color_row(index, picked.as_deref(), side, &t, cx)
                    }
                    _ => self.row(index, None, None, &t, cx).into_any_element(),
                };
                line.into_iter().chain([row])
            })),
        };
        div()
            .id("menu-popup")
            .debug_selector(|| "menu-popup".into())
            .track_focus(&self.focus)
            .role(gpui::Role::Menu)
            .aria_label(self.menu.a11y_name(self.tags))
            .size_full()
            .p(dp(card_margin(self.inline)))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .when(!self.arrows.is_empty(), |d| {
                d.on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                    let at = gpui::point(from_screen(e.position.x), from_screen(e.position.y));
                    this.pointer_moved(at, cx)
                }))
            })
            .child(card)
            .into_any_element()
    }
}

/// The light and dark switch in a message's ⋯ menu: a sun and a moon, the one in use on a
/// knob, no taller than a row's text.
fn appearance_switch(light: bool, t: &Theme) -> Div {
    let side = |name: &'static str, on: bool| {
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(dp(24.))
            .h(dp(16.))
            .rounded(dp(8.))
            .when(on, |d| d.bg(t.border_strong))
            .child(icon(name, 12., if on { t.text } else { t.text3 }))
    };
    div()
        .flex()
        .flex_none()
        .p(dp(1.))
        .rounded(dp(9.))
        .bg(t.hover)
        .child(side("sun", light))
        .child(side("moon", !light))
}

impl MenuPopup {
    /// The row of item `index`: its icon and label (or `name`), and `after` it: a label's
    /// fold arrow, or the labels it is in.
    /// A sender in the picker whose name or address is cut short (or left out for room):
    /// both said whole, "name · address", when its row is pointed at.
    fn whole_on_hover(
        &self,
        row: Stateful<Div>,
        label: &labels::PickLabel,
        shown: &str,
        left: f32,
        t: &Theme,
        cx: &App,
    ) -> Stateful<Div> {
        if label.note.is_empty() {
            return row;
        }
        let note_whole = left > 0. && sidebar::fit_at(&label.note, left, 13., cx) == label.note;
        if shown == label.own && note_whole {
            return row;
        }
        row.tooltip(tip(t.dark, format!("{} · {}", label.own, label.note), ""))
    }

    fn row(
        &self,
        index: usize,
        name: Option<String>,
        after: Option<AnyElement>,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (icon_name, label, tint) = &self.items[index];
        // A screen reader is told the item's whole name, not the one cut to the row.
        let spoken = label.clone();
        let label = name.map_or_else(|| label.clone(), SharedString::from);
        let enabled = self.enabled;
        let hover = t.hover;
        let numbers_off = self.templates() && self.searching(cx);
        let key = (self.keys.get(index))
            .filter(|k| !k.is_empty() && !numbers_off)
            .cloned();
        let switch = self
            .switch
            .filter(|(row, _)| *row == index)
            .map(|(_, light)| light);
        let tick = self.ticks.get(index).copied();
        div()
            .id(("menu-item", index))
            .role(if tick.is_some() {
                gpui::Role::MenuItemCheckBox
            } else {
                gpui::Role::MenuItem
            })
            .when_some(tick, |d, tick| {
                d.aria_toggled(match tick {
                    Tick::None => gpui::Toggled::False,
                    Tick::Some => gpui::Toggled::Mixed,
                    Tick::All => gpui::Toggled::True,
                })
            })
            .aria_label(spoken)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.items.len())
            .when_some(key, |d, key| d.aria_keyshortcuts(key))
            .when_some(switch, |d, light| {
                d.aria_value(if light {
                    t!("menu-appearance-light")
                } else {
                    t!("menu-appearance-dark")
                })
            })
            .when(self.arrows.contains(&index), |d| {
                d.aria_expanded(self.sub_shown == Some(index) && self.active == Some(index))
            })
            // The lit item is said as focused, unless the menu it opened beside this one
            // is showing: that one's lit item claims it then (one claim a frame).
            .when(
                enabled && self.active == Some(index) && self.sub_shown != Some(index),
                |d| match &self.picker {
                    // The search beside the labels has the keyboard (a combobox).
                    Some(picker) => {
                        d.aria_active_descendant_of(&picker.search.read(cx).focus_handle(cx))
                    }
                    None => d.aria_active_descendant(),
                },
            )
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(10.))
            .px(dp(10.))
            .py(dp(7.))
            .rounded(dp(8.))
            .child(icon(icon_name, 16., *tint))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .flex()
                    .items_center()
                    .gap(dp(4.))
                    .child(div().min_w(dp(0.)).truncate().child(label))
                    .children(after),
            )
            .children(tick.and_then(|tick| match tick {
                Tick::None => None,
                Tick::Some => Some(icon("minus", 15., t.text3)),
                Tick::All => Some(icon("done", 15., t.violet)),
            }))
            .children(
                self.trail
                    .get(index)
                    .filter(|n| !n.is_empty() && !numbers_off)
                    .map(|n| mono(n.clone(), t.text3).text_size(dp(12.))),
            )
            .children(
                self.switch
                    .filter(|(row, _)| *row == index)
                    .map(|(_, light)| appearance_switch(light, t)),
            )
            .when(self.arrows.contains(&index), |d| {
                d.child(sidebar::fold_chevron(
                    icon("down", 14., t.text3),
                    false,
                    None,
                ))
            })
            .when(!enabled, |d| d.text_color(t.text3).aria_disabled(true))
            .when(enabled && self.active == Some(index), |d| d.bg(hover))
            .when(
                enabled && self.active == Some(index) && crate::ui::keyboard_focus(),
                |d| d.relative().child(crate::ui::focus_edge(t, 8.)),
            )
            .when(enabled, |d| {
                d.cursor_pointer()
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        this.hover_row(index, *hovered, cx)
                    }))
                    .press(t)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.choose(index, window, cx)),
                    )
            })
    }

    /// Labels and Move to with labels: the search, the labels (a tree, or flat by their
    /// whole names while searching) scrolling under it, then the rest.
    fn draw_picker(&self, picker: &Picker, card: Div, t: &Theme, cx: &mut Context<Self>) -> Div {
        let query = picker.search.read(cx).text();
        let searching = !query.trim().is_empty();
        let line = || div().flex_none().my(dp(4.)).h(dp(1.)).bg(t.border);
        // The label `item` folding or unfolding now: its number.
        let moving = |item: &usize| {
            picker
                .folding
                .get(item)
                .filter(|(at, _)| at.elapsed() < sidebar::FOLD)
                .map(|(_, n)| *n)
        };
        // Those that show, and those growing in or shrinking away under a label folding
        // or unfolding now (shrinking only when that fold alone hides it).
        let shown: Vec<(&PickLabel, Option<(bool, usize)>)> = if searching {
            pick_rows(&picker.tree, &picker.open, &query)
                .into_iter()
                .map(|l| (l, None))
                .collect()
        } else {
            picker
                .tree
                .iter()
                .filter_map(|l| {
                    let hidden: Vec<&usize> = l
                        .above
                        .iter()
                        .filter(|a| !picker.open.contains(a))
                        .collect();
                    match hidden.as_slice() {
                        [] => Some((l, l.above.iter().find_map(moving).map(|n| (true, n)))),
                        [by] => moving(by).map(|n| (l, Some((false, n)))),
                        _ => None,
                    }
                })
                .collect()
        };
        let chrome = MENU_ROW_CHROME + if self.ticks.is_empty() { 0. } else { TICK_ROOM };
        let labels = shown
            .into_iter()
            .map(|(label, folding)| {
                let item = label.item;
                let arrow = (label.parent && !searching).then(|| {
                    let bright = t.text2;
                    div()
                        .id(("pick-fold", item))
                        .flex_none()
                        // Bigger than the arrow, to be easy to hit.
                        .p(dp(4.))
                        .m(dp(-4.))
                        .cursor_pointer()
                        .child(sidebar::fold_chevron(
                            icon("down", sidebar::FOLD_ARROW, t.text3)
                                .hover(move |s| s.text_color(bright)),
                            picker.open.contains(&item),
                            moving(&item).map(|n| ("pick-arrow", n)),
                        ))
                        // Not a click on the row, which picks it.
                        .own_press()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_open(item, cx)
                        }))
                        .into_any_element()
                });
                // Cut to the row's room: text in a scrolling list is not cut off by itself.
                let fit = |text: &str, room: f32| sidebar::fit_at(text, room, 13., cx);
                if searching {
                    // Its own name, then the labels it is in, dimmed and cut off first.
                    let room = picker.width - chrome;
                    let path = label.whole.strip_suffix(&label.own).unwrap_or_default();
                    let path = path.trim_end_matches('/');
                    let left = room - text_width(&label.own, 13., crate::theme::SANS, cx) - 4.;
                    let path = if label.note.is_empty() {
                        path
                    } else {
                        &label.note
                    };
                    let within = (!path.is_empty() && left > 0.).then(|| {
                        div()
                            .text_color(t.text3)
                            .child(fit(path, left))
                            .into_any_element()
                    });
                    let name = fit(&label.own, room);
                    self.row(item, Some(name.clone()), within, t, cx)
                        .map(|d| self.whole_on_hover(d, label, &name, left, t, cx))
                        .into_any_element()
                } else {
                    // Its own part of the name, in from the label it is under.
                    let room = picker.width
                        - chrome
                        - sidebar::LABEL_INDENT * label.depth as f32
                        - if label.parent {
                            sidebar::FOLD_ARROW + 4.
                        } else {
                            0.
                        };
                    // One inside the inbox, at the top: the inbox after its name, dimmed, as
                    // the labels one is in show while searching.
                    let path = label.whole.strip_suffix(&label.own).unwrap_or_default();
                    let path = path.trim_end_matches('/');
                    let left = room - text_width(&label.own, 13., crate::theme::SANS, cx) - 4.;
                    let (path, shown) = if label.note.is_empty() {
                        (path, label.inbox)
                    } else {
                        (label.note.as_str(), true)
                    };
                    let within = (shown && !path.is_empty() && left > 0.).then(|| {
                        div()
                            .text_color(t.text3)
                            .child(fit(path, left))
                            .into_any_element()
                    });
                    let after = match (arrow, within) {
                        (Some(arrow), Some(within)) => Some(
                            div()
                                .flex()
                                .items_center()
                                .gap(dp(4.))
                                .child(arrow)
                                .child(within)
                                .into_any_element(),
                        ),
                        (arrow, within) => arrow.or(within),
                    };
                    let name = fit(&label.own, room);
                    let row = self
                        .row(item, Some(name.clone()), after, t, cx)
                        .map(|d| self.whole_on_hover(d, label, &name, left, t, cx))
                        // As the sidebar's tree: how deep, and whether its labels show.
                        .aria_label(label.own.clone())
                        .aria_level(label.depth + 1)
                        .when(label.parent, |d| {
                            d.aria_expanded(picker.open.contains(&item))
                        })
                        .pl(dp(10. + sidebar::LABEL_INDENT * label.depth as f32))
                        .into_any_element();
                    match folding {
                        Some((open, n)) => sidebar::folding_row(
                            row,
                            ("pick-fold-row", n * 1000 + item),
                            open,
                            MENU_ROW,
                        ),
                        None => row,
                    }
                }
            })
            .collect::<Vec<_>>();
        // Writing help's languages: what was typed, as a language of its own.
        let free = picker.free_row(cx).map(|item| {
            let typed = query.split_whitespace().collect::<Vec<_>>().join(" ");
            let name = t!("ai-menu-translate-typed", language = typed).to_string();
            let room = picker.width - MENU_ROW_CHROME;
            self.row(
                item,
                Some(sidebar::fit_at(&name, room, 13., cx)),
                None,
                t,
                cx,
            )
            .aria_label(name)
        });
        card.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(10.))
                .px(dp(10.))
                .h(dp(MENU_ROW))
                .child(icon("search", 16., t.text3))
                .child(div().flex_1().child(picker.search.clone())),
        )
        .child(line())
        .child(
            div()
                .id("pick-labels")
                .flex()
                .flex_col()
                .flex_none()
                .h(dp(MENU_ROW * picker.tree.len().min(PICK_ROWS) as f32))
                .overflow_y_scroll()
                .track_scroll(&picker.scroll)
                .when(labels.is_empty() && free.is_none(), |d| {
                    d.child(
                        div()
                            .px(dp(10.))
                            .py(dp(7.))
                            .text_color(t.text3)
                            .child(t!("actions-menu-no-matches")),
                    )
                })
                .children(labels)
                .children(free),
        )
        .child(crate::scrollbars::bar(t, &picker.scroll))
        .when(picker.rest < self.items.len(), |d| d.child(line()))
        .children((picker.rest..self.items.len()).map(|index| self.row(index, None, None, t, cx)))
    }
}

impl Nimbra {
    /// Where Move to can send the open or picked conversations: each of `labels` (their
    /// account's), the inbox from a mailbox they are out of it in, and Spam.
    pub(super) fn move_choices(&self, labels: &[mail::Label]) -> Vec<MoveTarget> {
        let mut targets: Vec<MoveTarget> = labels
            .iter()
            .map(|l| MoveTarget::Label(l.id.clone()))
            .collect();
        // Not where the mail is: a shared mailbox's Inbox or Spam is one too.
        let shared = self.shared_role(self.mailbox);
        if matches!(
            self.mailbox.base(),
            View::Done
                | View::Spam
                | View::Trash
                | View::Label(_)
                | View::Starred
                | View::Important
                | View::AllMail
                | View::Search
        ) && shared != Some(keyboard::Role::Inbox)
        {
            targets.push(MoveTarget::Inbox);
        }
        if self.mailbox.base() != View::Spam
            && shared != Some(keyboard::Role::Spam)
            && !self.is_demo()
        {
            targets.push(MoveTarget::Spam);
        }
        targets
    }

    /// Opens a toolbar menu as a small borderless window of its own, placed under the
    /// button. A separate window floats above the email's native web view, so the menu can
    /// overlap the email without moving or hiding it.
    pub(super) fn toggle_menu(&mut self, menu: Menu, window: &mut Window, cx: &mut Context<Self>) {
        // A person's card goes under the name, in the window showing it: from another that
        // has the keyboard (Settings), in the main one.
        if matches!(menu, Menu::Person(_))
            && window.root::<Nimbra>().flatten().is_none()
            && window.root::<MessageWindow>().flatten().is_none()
        {
            if let Some(main) = crate::main_window(cx) {
                cx.defer(move |cx| {
                    main.update(cx, |this, window, cx| this.toggle_menu(menu, window, cx))
                        .ok();
                });
            }
            return;
        }
        // A scheduled message has no labels or folder to change.
        if self.in_scheduled()
            && matches!(
                menu,
                Menu::Labels | Menu::MoveTo | Menu::More | Menu::Message(_)
            )
        {
            return;
        }
        if menu == Menu::Quick && !self.quick_ready() {
            return;
        }
        let just_dismissed = self.menu_dismissed.take().is_some_and(|(closed, at)| {
            closed == menu && at.elapsed() < Duration::from_millis(400)
        });
        // Beside a row's menu, which stays.
        let beside = self.sub_at.take();
        let sub = beside.is_some();
        self.row_picker = beside.is_some();
        if sub {
            let keys = self.sub_keys;
            self.close_sub(cx);
            self.sub_keys = keys;
        } else {
            self.close_menu_window(cx);
        }
        if just_dismissed && beside.is_none() {
            return;
        }
        if matches!(
            menu,
            Menu::More | Menu::Message(_) | Menu::Row(_) | Menu::Person(_) | Menu::ReplyWith
        ) {
            self.more_from = Some(window.window_handle());
            // A message window shows its own design or the reader on its own: it says
            // which (`MessageWindow::on_thread`), from inside its own update.
            if window.root::<MessageWindow>().flatten().is_none() {
                self.more_original = None;
            }
        }
        self.menu_for = match menu {
            Menu::Row(index) => Some(self.meant_for(&self.row_menu_rows(index))),
            Menu::Labels
            | Menu::MoveTo
            | Menu::Quick
            | Menu::ReplyWith
            | Menu::RowCategory
            | Menu::More
            | Menu::Message(_) => Some(self.meant_for(&self.targets())),
            _ => None,
        };
        self.menu_message = match menu {
            Menu::Message(at) | Menu::AvatarColor(at) => {
                self.message_header_at(at).map(|header| header.key)
            }
            _ => None,
        };
        // The labels of the threads' own account (in every account's mailboxes, maybe not
        // the one shown), or none when they are from several.
        let targets_account = self.targets_account();
        // Only those of the shared mailbox they are in, or the account's own (`in_scope`).
        let mut account_labels: Vec<mail::Label> = targets_account
            .as_deref()
            .map(|account| self.target_labels(account))
            .unwrap_or_default();
        // A group's rows are not picked, and the sheet a new one is made in acts on those.
        let new_label = offers_new_label(&account_labels)
            && !self.menu_for.as_ref().is_some_and(|meant| meant.group);
        // On Proton Mail Bridge, and on an IMAP account that keeps tags, Label lists only
        // its labels or tags: one of its folders would move the mail, as Move to does.
        let tags_beside = targets_account
            .as_deref()
            .is_some_and(|account| self.keeps_tags(account));
        if menu == Menu::Labels && (crate::keyboard::on_bridge(&account_labels) || tags_beside) {
            account_labels.retain(crate::keyboard::is_tag);
        }
        // A shared mailbox's Inbox and Spam are Move to's own Inbox and Spam there.
        if menu == Menu::MoveTo {
            account_labels.retain(|l| !moved_to_as_built_in(l));
        }
        self.menu_labels = match menu {
            Menu::Labels => account_labels.clone(),
            Menu::Label(index) => self.labels.get(index).cloned().into_iter().collect(),
            _ => Vec::new(),
        };
        self.menu_every_label = match menu {
            Menu::EveryLabel(index) => self.every_labels.get(index).cloned(),
            _ => None,
        };
        let t = self.theme();
        // Each in its own colour, by where it is among the account's labels (Bridge's
        // folders are left out of Label above).
        let lt = t.label_icons();
        let tints: Vec<Hsla> = account_labels
            .iter()
            .enumerate()
            .map(|(index, label)| match targets_account.as_deref() {
                Some(account) => {
                    let at = self
                        .labels_of(account)
                        .iter()
                        .position(|l| l.id == label.id)
                        .unwrap_or(index);
                    self.label_tint(&lt, account, at)
                }
                None => lt.label_tint(None, index),
            })
            .collect();
        // Labels and Move to list the labels as the sidebar's tree, each in the colour of
        // the one at the top of its branch, then what is not a label.
        let tree = pick_tree(&account_labels, &t!("app-view-inbox"));
        let mut tops: Vec<usize> = (0..account_labels.len()).collect();
        for label in &tree {
            if let Some(&top) = label.above.first() {
                tops[label.item] = top;
            }
        }
        // Proton Mail Bridge's folders as folders and its labels as labels, in either menu.
        let label_item = |icon_name: &'static str, index: usize, name: &str| {
            let tint = tints[tops[index]];
            let icon_name = match account_labels.get(index) {
                Some(l) if crate::keyboard::is_tag(l) => "tag",
                Some(l) if l.proton == Some(crate::keyboard::Proton::Folders) => "folder",
                _ => icon_name,
            };
            (icon_name, SharedString::from(name.to_string()), tint)
        };
        let mut nowhere = false;
        let mut arrows = Vec::new();
        let mut breaks = Vec::new();
        // Words at the right of each item (Files' counts).
        let mut trail: Vec<SharedString> = Vec::new();
        let mut switch = None;
        let mut colors = None;
        let mut template_tree = Vec::new();
        let items: Vec<(&'static str, SharedString, Hsla)> = match menu {
            Menu::Labels if self.is_demo() => {
                vec![("tag", t!("actions-menu-labels-need-account"), t.text3)]
            }
            Menu::Labels if targets_account.is_none() => {
                vec![("tag", t!("actions-menu-one-account"), t.text3)]
            }
            Menu::Labels => account_labels
                .iter()
                .enumerate()
                .map(|(index, label)| label_item("tag", index, &label.name))
                .chain(new_label.then(|| ("tag", t!("actions-menu-create-new"), t.text2)))
                .collect(),
            Menu::MoveTo => {
                let targets = self.move_choices(&account_labels);
                let mut items = targets
                    .iter()
                    .enumerate()
                    .map(|(index, target)| match target {
                        MoveTarget::Inbox => ("inbox", t!("actions-menu-inbox"), t.text2),
                        MoveTarget::Spam => ("ban", t!("actions-menu-spam"), t.text2),
                        MoveTarget::Label(_) => {
                            label_item("folder", index, &account_labels[index].name)
                        }
                    })
                    .collect::<Vec<_>>();
                self.move_targets = targets;
                // Into a label made for it (after `move_targets`), as `offers_new_label`.
                if targets_account.is_some() && !self.is_demo() && new_label {
                    items.push(("folder", t!("actions-menu-create-new"), t.text2));
                }
                // Then each other account that can take them: its folders are picked in
                // the bar (`open_palette_into`).
                let others = match targets_account.as_deref() {
                    Some(own) if !self.in_drafts() => self.across_accounts(own),
                    _ => Vec::new(),
                };
                if !others.is_empty() {
                    breaks.push(items.len());
                }
                self.move_accounts = (items.len(), others.clone());
                for id in others {
                    let address = self.email_of(&id).unwrap_or(id);
                    let label = t!("palette-across-menu-account", account = address.as_str());
                    items.push(("folder-input", label, t.text2));
                }
                nowhere = items.is_empty();
                if nowhere {
                    vec![("folder", t!("actions-menu-nowhere"), t.text3)]
                } else {
                    items
                }
            }
            Menu::Quick => {
                let actions = crate::quick_actions::current();
                self.menu_quick = actions.iter().map(|a| a.id.clone()).collect();
                breaks.push(actions.len());
                let actions = actions.into_iter().map(|a| ("zap", a.name.into(), t.text2));
                let edit = ("settings", t!("quick-menu-edit"), t.text2);
                actions.chain([edit]).collect()
            }
            // Drawn from `accounts` below, with their photos.
            Menu::From => Vec::new(),
            // Drawn from the queue (`queue.rs`).
            Menu::Queue => Vec::new(),
            // Drawn from the card (`person_card.rs`).
            Menu::Person(_) => Vec::new(),
            Menu::FileKinds => {
                let (items, counts) = self.file_kind_items(&t);
                breaks = vec![1];
                trail = counts;
                items
            }
            Menu::FileSenders => {
                let (items, counts) = self.file_sender_items(&t);
                trail = counts;
                items
            }
            Menu::SubscriptionMailbox => {
                let (items, counts) = self.subscription_mailbox_items(&t);
                trail = counts;
                items
            }
            Menu::Copy => vec![("copy", t!("actions-menu-copy"), t.text2)],
            Menu::Ai(page) => {
                self.ai_menu_window = Some(window.window_handle());
                self.ai_menu_items(page, &t, cx)
            }
            Menu::Email => self.email_menu_items(&t),
            Menu::Image => super::image_menu::ImageAct::ALL
                .map(|act| (act.icon(), act.label(), t.text2))
                .to_vec(),
            // The one the sender goes to has a tick (the one that holds the category they
            // were put in): Automatic when none was picked.
            Menu::Category(at) => {
                let (choices, picked) = match self.category_sender(at) {
                    Some((address, client)) => {
                        let account = self.account_of(&self.mails[self.selected]);
                        self.category_choices(&address, account, &client)
                    }
                    None => (Vec::new(), None),
                };
                self.category_items(&choices, picked, &t)
            }
            Menu::RowCategory => match &self.row_category {
                Some((sender, client)) => {
                    let (choices, picked) =
                        self.category_choices(&sender.address, &sender.account, client);
                    self.category_items(&choices, picked, &t)
                }
                None => Vec::new(),
            },
            // The one it is has a tick.
            Menu::Answer => {
                let now = self.compose.as_ref().and_then(|c| c.answer_kind());
                let kinds = self.compose.as_ref().map(|c| c.answer_kinds());
                kinds
                    .unwrap_or_default()
                    .into_iter()
                    .map(|kind| {
                        let (icon, label) = super::composer::answer_label(kind);
                        if now == Some(kind) {
                            ("done", label, t.text)
                        } else {
                            (icon, label, t.text2)
                        }
                    })
                    .collect()
            }
            Menu::Signature => {
                let from = self.compose_from().unwrap_or_default();
                let current = self
                    .compose
                    .as_ref()
                    .and_then(|c| c.signature.as_ref().map(|(id, _)| id.clone()));
                let mut choices: Vec<SignatureChoice> = self
                    .settings
                    .signatures_of(&from)
                    .map(|s| SignatureChoice::Use(s.id.clone()))
                    .collect();
                if self.compose_signature_edited()
                    && let Some(id) = current.clone()
                {
                    choices.push(SignatureChoice::Reset(id));
                }
                choices.push(SignatureChoice::None);
                choices.push(SignatureChoice::Edit);
                let items = choices
                    .iter()
                    .map(|choice| match choice {
                        SignatureChoice::Use(id) => {
                            let name = self
                                .settings
                                .signature(id)
                                .map(|s| s.name.clone())
                                .unwrap_or_default();
                            let name = short(&signature_name(&name), 40);
                            if current.as_deref() == Some(id.as_str()) {
                                ("done", name, t.text)
                            } else {
                                ("draft", name, t.text2)
                            }
                        }
                        SignatureChoice::Reset(_) => {
                            ("reload", t!("actions-menu-reset-signature"), t.text2)
                        }
                        SignatureChoice::None if current.is_none() => {
                            ("done", t!("actions-menu-no-signature"), t.text)
                        }
                        SignatureChoice::None => ("x", t!("actions-menu-no-signature"), t.text2),
                        SignatureChoice::Edit => {
                            ("list", t!("actions-menu-edit-signatures"), t.text2)
                        }
                    })
                    .collect();
                self.signature_choices = choices;
                items
            }
            Menu::Templates | Menu::ReplyWith => {
                let (items, tree) = self.template_items(menu, &t, cx);
                trail = (1..=tree.len().min(9))
                    .map(|n| n.to_string().into())
                    .collect();
                template_tree = tree;
                items
            }
            // Edit, make one inside, move, delete (`keyboard_menus::SideAction`).
            Menu::Label(_) | Menu::EveryLabel(_) => self
                .side_actions(menu)
                .into_iter()
                .map(|action| self.side_item(menu, action, &t))
                .collect(),
            Menu::Smart(_) => vec![
                ("pencil", t!("smart-edit"), t.text2),
                ("trash", t!("smart-delete"), t.rose),
            ],
            // Each hidden one to show again, then them all, then Settings.
            Menu::Hidden(section) => {
                let mut items: Vec<_> = self
                    .sidebar_now()
                    .hidden_rows(section)
                    .into_iter()
                    .map(|row| {
                        (
                            "eye",
                            t!(
                                "actions-menu-show-mailbox",
                                name = self.listed_title(row).to_string()
                            ),
                            t.text2,
                        )
                    })
                    .collect();
                items.push(("eye", t!("actions-menu-show-all-hidden"), t.text2));
                items.push(("settings", t!("actions-menu-sidebar-settings"), t.text2));
                items
            }
            // Hide or show, move, Reset order, then Empty (Trash and Spam).
            Menu::Mailbox(_) | Menu::Subscriptions => self
                .side_actions(menu)
                .into_iter()
                .map(|action| self.side_item(menu, action, &t))
                .collect(),
            Menu::More => {
                let menu = self.more_menu();
                self.more_actions = menu.iter().map(|(action, _, _)| *action).collect();
                menu.into_iter()
                    .map(|(_, icon, label)| (icon, label, t.text2))
                    .collect()
            }
            // Its one row: the colours.
            Menu::AvatarColor(at) => {
                colors = Some((0, self.avatar_color_at(at), Default::default()));
                vec![("palette", t!("actions-menu-avatar-color"), t.text2)]
            }
            // Its colours, then its page in Settings.
            Menu::Account => {
                let picked = self
                    .account_ref(&self.menu_account)
                    .and_then(|account| account.color.clone());
                colors = Some((0, picked, Default::default()));
                vec![
                    ("palette", t!("settings-account-color"), t.text2),
                    ("pencil", t!("settings-account-edit"), t.text2),
                ]
            }
            Menu::Message(index) => {
                let menu = self.message_menu(index);
                self.message_actions = menu.iter().map(|(action, _, _)| *action).collect();
                let actions = &self.message_actions;
                breaks = (1..actions.len())
                    .filter(|&i| actions[i].group() != actions[i - 1].group())
                    .collect();
                switch = actions
                    .iter()
                    .position(|a| *a == MessageAction::ToggleLight)
                    .map(|row| (row, self.light_shown.contains(&self.message_key_at(index))));
                menu.into_iter()
                    .map(|(_, icon, label)| (icon, label, t.text2))
                    .collect()
            }
            Menu::Row(index) if self.group_at(index).is_some() => {
                let rows = self.row_menu_rows(index);
                let tags = self.rows_keep_tags(&rows);
                let actions = self.group_menu(&rows);
                let items = actions
                    .iter()
                    .map(|action| {
                        let (name, label) = match action {
                            RowAction::Label => ("tag", label_menu_words(tags)),
                            _ => action.label(),
                        };
                        (name, label, t.text2)
                    })
                    .collect();
                arrows = (0..actions.len())
                    .filter(|&i| actions[i].opens().is_some())
                    .collect();
                self.row_actions = actions;
                items
            }
            Menu::Row(index) => {
                let rows = self.row_menu_rows(index);
                let Some(mails) = rows
                    .iter()
                    .map(|i| self.mails.get(*i))
                    .collect::<Option<Vec<_>>>()
                else {
                    return;
                };
                let tags = self.rows_keep_tags(&rows);
                let many = rows.len() > 1;
                // In the inbox; elsewhere (not Done, Spam or Trash, which offer Move to inbox)
                // while the thread is still in its inbox.
                let archivable = inbox_like(self.mailbox)
                    || (self.done_change().is_none()
                        && rows.iter().all(|i| self.can_mark_done(*i)));
                // For several, as their toolbar's buttons and the keys do.
                let mut actions = Vec::new();
                // Read or unread, and Done: for mail received, not for a draft.
                if !self.in_drafts() {
                    actions.push(if mails.iter().all(|m| m.unread) {
                        RowAction::MarkRead
                    } else {
                        RowAction::MarkUnread
                    });
                }
                actions.push(if mails.iter().all(|m| m.starred) {
                    RowAction::Unstar
                } else {
                    RowAction::Star
                });
                if archivable && !self.in_drafts() {
                    actions.push(RowAction::Done);
                }
                if matches!(self.mailbox.base(), View::Done | View::Trash | View::Spam) {
                    actions.push(RowAction::MoveToInbox);
                }
                // Where it goes, then mail like it. As the reading toolbar has them: Labels
                // only where labels are not folders.
                if !self.in_scheduled() {
                    actions.push(RowAction::MoveTo);
                    let mut accounts = mails.iter().map(|m| self.account_of(m));
                    let first = accounts.next().unwrap_or(self.account_id.as_str());
                    if !(accounts.all(|a| a == first) && self.only_folders(first)) {
                        actions.push(RowAction::Label);
                    }
                }
                let category = (!many).then(|| self.row_category_of(index)).flatten();
                if category.is_some() {
                    actions.push(RowAction::Category);
                }
                if self.quick_button() {
                    actions.push(RowAction::Quick);
                }
                if !many && self.can_color_mail(index) {
                    actions.push(RowAction::Color);
                }
                if !self.in_drafts() && !self.in_scheduled() {
                    let on = mails.iter().all(|m| self.is_later(m));
                    actions.push(RowAction::ReplyLater(on));
                }
                if !many {
                    let noted = self.note_of(&self.mails[index]).is_some();
                    actions.push(RowAction::Note(noted));
                }
                // Outlook's Find Related, for one thread: what it would search is said.
                let person = (!many)
                    .then(|| {
                        let mail = &self.mails[index];
                        let own = self.own_addresses(self.account_of(mail));
                        super::finder::related_person(&mail.row, &own).map(str::to_string)
                    })
                    .flatten();
                if person.is_some() {
                    actions.push(RowAction::Find(super::finder::Related::From));
                    actions.push(RowAction::Find(super::finder::Related::With));
                }
                if !many
                    && self
                        .related_query_at(index, super::finder::Related::Subject)
                        .is_some()
                {
                    actions.push(RowAction::Find(super::finder::Related::Subject));
                }
                if !many && !self.is_demo() && self.gmail_at(index) {
                    actions.push(RowAction::OpenInGmail);
                }
                if !many && self.mails[index].message_id().is_some() {
                    actions.push(RowAction::CopyLink);
                }
                // What takes it away last, away from the harmless ones (the ⋯ menus' order).
                if self.reports_spam() {
                    actions.push(RowAction::ReportSpam);
                }
                if self.mailbox.base() == View::Trash {
                    actions.push(RowAction::DeleteForever);
                } else if self.mailbox.base() == View::Drafts {
                    actions.push(RowAction::DiscardDraft);
                } else {
                    actions.push(RowAction::Trash);
                }
                let items = actions
                    .iter()
                    .map(|action| {
                        let (name, label) = match (action, &person) {
                            (RowAction::Find(super::finder::Related::From), Some(address)) => (
                                related_icon(super::finder::Related::From),
                                t!(
                                    "actions-menu-find-from",
                                    address = super::finder::shown_address(address)
                                ),
                            ),
                            (RowAction::Find(super::finder::Related::With), Some(address)) => (
                                related_icon(super::finder::Related::With),
                                t!(
                                    "actions-menu-find-with",
                                    address = super::finder::shown_address(address)
                                ),
                            ),
                            (RowAction::Label, _) => ("tag", label_menu_words(tags)),
                            _ => action.label(),
                        };
                        (name, label, t.text2)
                    })
                    .collect();
                arrows = (0..actions.len())
                    .filter(|&i| actions[i].opens().is_some())
                    .collect();
                self.row_category = category;
                self.row_actions = actions;
                items
            }
        };
        // The composer's From: every account (or the sample's one), as in Settings ›
        // Composing, each with its aliases. Kept as they are now: what a pick means does
        // not move if Settings change while the menu is open.
        let from_rows: Vec<FromRow> = if menu == Menu::From {
            let account_now = self.compose_from().unwrap_or_default();
            let alias_now = self
                .compose
                .as_ref()
                .and_then(|c| c.from.as_ref().map(|p| p.address.clone()));
            let accounts: Vec<(String, String, Vec<crate::settings::Alias>)> = self
                .signature_accounts()
                .into_iter()
                // Never from an account turned off, nor (with Spaces) from one of another
                // Space than the one shown, unless the message is from it already.
                .filter(|(id, _)| !self.settings.is_off(id))
                .filter(|(id, _)| {
                    !self.spaces_shown()
                        || *id == account_now
                        || self.settings.space_of(id) == self.settings.active_space_id()
                })
                .map(|(id, email)| {
                    let aliases = self
                        .account_ref(&id)
                        .map(|a| a.aliases.clone())
                        .unwrap_or_default();
                    (id, email, aliases)
                })
                .collect();
            let choices = from_choices(&accounts);
            let rows = choices
                .iter()
                .map(|choice| match choice {
                    FromChoice::Address { account, alias } => {
                        let on = *account == account_now
                            && match (alias, &alias_now) {
                                (None, None) => true,
                                (Some(alias), Some(now)) => alias.address.eq_ignore_ascii_case(now),
                                _ => false,
                            };
                        match alias {
                            Some(alias) => FromRow::Alias {
                                address: alias.address.clone(),
                                name: alias.name.clone(),
                                on,
                            },
                            None => {
                                let email = accounts
                                    .iter()
                                    .find(|(id, _, _)| id == account)
                                    .map(|(_, email, _)| email.clone())
                                    .unwrap_or_default();
                                FromRow::Account {
                                    initials: crate::data::account_initials_of(
                                        &self.settings.accounts,
                                        &email,
                                    ),
                                    email,
                                    photo: self.photos.get(account).cloned(),
                                    on,
                                }
                            }
                        }
                    }
                    FromChoice::Edit => FromRow::Edit,
                })
                .collect();
            self.from_choices = choices;
            rows
        } else {
            Vec::new()
        };
        let enabled = !(menu == Menu::Labels && self.is_demo()) && !nowhere;
        let tags = menu == Menu::Labels && self.targets_keep_tags();
        // The labels the menu lists first, as a tree with a search.
        let picking = if let Menu::Ai(super::ai_compose::AiPage::Translate(_)) = menu {
            // Writing help's languages, with the row for a typed one last.
            Some((self.ai_language_tree(), items.len(), Some(items.len() - 1)))
        } else if matches!(menu, Menu::Templates | Menu::ReplyWith) {
            // The templates, searched, then Save as template and Manage templates.
            let rest = template_tree.len();
            (rest > 0).then_some((template_tree, rest, None))
        } else if menu == Menu::FileSenders {
            // Files' senders, to search.
            Some((self.file_sender_tree(), items.len(), None))
        } else if menu == Menu::SubscriptionMailbox {
            // Many mailboxes, to search.
            (self.subscription_mailbox_tree()).map(|tree| (tree, items.len(), None))
        } else {
            (matches!(menu, Menu::Labels | Menu::MoveTo) && enabled && !tree.is_empty())
                .then_some((tree, account_labels.len(), None))
        };
        // Label ticks the labels the threads already have.
        let ticks = if menu == Menu::Labels && picking.is_some() {
            self.label_ticks()
        } else {
            Vec::new()
        };

        // Where the menu goes, in window coordinates: under its button, and within what the
        // window draws (`csd::content_area`).
        let area = crate::csd::content_area(window);
        let (area_left, area_top) = (from_screen(area.left()), from_screen(area.top()));
        let (area_right, area_bottom) = (from_screen(area.right()), from_screen(area.bottom()));
        let (pane_left, pane_top) = self.reader_at();
        let (pane_left, pane_top) = (area_left + pane_left, area_top + pane_top);
        // Addresses can be longer than the usual menu: From grows to fit its longest one,
        // so it keeps the same space on its right as on its left.
        let mut person = self
            .person_card
            .clone()
            .filter(|_| matches!(menu, Menu::Person(_)));
        // A person's card fits under the name it is of, listing fewer where it must.
        if let Some(card) = &mut person {
            card.room = Some(self.person_card_room(menu, card.least(), window, cx));
            if let Some(own) = &mut self.person_card {
                own.room = card.room;
            }
        }
        let width = if menu == Menu::Queue {
            super::queue::QUEUE_WIDTH
        } else if person.is_some() {
            super::person_card::CARD_WIDTH
        } else if colors.is_some() {
            super::space_menu::COLOR_STRIP + 2. * (6. + 1.)
        } else if menu == Menu::From {
            let longest = from_rows
                .iter()
                .map(|row| match row {
                    FromRow::Account { email, .. } => {
                        text_width(email, 13., crate::theme::SANS, cx)
                    }
                    FromRow::Alias { address, name, .. } => {
                        let name = if name.is_empty() {
                            0.
                        } else {
                            text_width(name, 13., crate::theme::SANS, cx).min(160.) + 10.
                        };
                        text_width(address, 13., crate::theme::SANS, cx) + name
                    }
                    FromRow::Edit => text_width(
                        &t!("actions-menu-edit-addresses"),
                        13.,
                        crate::theme::SANS,
                        cx,
                    ),
                })
                .fold(0., f32::max);
            MENU_WIDTH.max((longest + FROM_ROW_CHROME).ceil())
        } else {
            // Any other grows to fit its longest item too (Send later's times, a long
            // signature's name), rather than cutting it off.
            let longest = items
                .iter()
                .enumerate()
                .map(|(i, (_, label, _))| {
                    text_width(label, 13., crate::theme::SANS, cx)
                        + trail.get(i).map_or(0., |n| {
                            if n.is_empty() {
                                0.
                            } else {
                                12. + text_width(n, 12., crate::theme::MONO, cx)
                            }
                        })
                })
                .fold(0., f32::max);
            let tick = if ticks.is_empty() { 0. } else { TICK_ROOM };
            let width = MENU_WIDTH.max((longest + MENU_ROW_CHROME + tick).ceil());
            // A label's whole name can be long: the picker cuts it off.
            if picking.is_some() {
                width.min(PICK_WIDTH)
            } else {
                width
            }
        };
        let height = if let Some((tree, rest, _)) = &picking {
            // Its search, the labels it shows before scrolling, and the rest after a line.
            let lines = if *rest < items.len() { 2. } else { 1. };
            (1 + tree.len().min(PICK_ROWS) + items.len() - rest) as f32 * MENU_ROW
                + lines * 9.
                + 14.
        } else if menu == Menu::Queue {
            self.queue_rows().height()
        } else if let Some(card) = &person {
            card.height()
        } else if menu == Menu::From {
            let dividers = (0..from_rows.len())
                .filter(|&i| divider_before(&from_rows, i))
                .count();
            from_rows.len() as f32 * FROM_ROW + dividers as f32 * FROM_DIVIDER + 2. * (1. + 6.)
        } else {
            let colors = if colors.is_some() {
                super::space_menu::COLOR_ROW - MENU_ROW
            } else {
                0.
            };
            items.len() as f32 * MENU_ROW + breaks.len() as f32 * MENU_LINE + colors + 14.
        };
        let anchored = self
            .menu_anchors
            .borrow()
            .get(&(window.window_handle().window_id(), menu))
            .copied();
        let (left, top) = match menu {
            // Under its button, wherever the toolbar has it: Label and Move to start at the
            // button's left edge, ⋯ (at the far right) ends at its right one.
            // Opened from a row's menu, where that was (below).
            Menu::Labels | Menu::MoveTo | Menu::Quick | Menu::ReplyWith if beside.is_none() => {
                match anchored {
                    Some((left, bottom, _)) => (left, bottom + 4.),
                    None => (pane_left + 150., pane_top + 50.),
                }
            }
            // Under Files' chips, from their left edge.
            Menu::FileKinds | Menu::FileSenders => match anchored {
                Some((left, bottom, _)) => (left, bottom + 4.),
                None => (pane_left, area_top + 50.),
            },
            // Under its button, at the page's right.
            Menu::SubscriptionMailbox => match anchored {
                Some((_, bottom, right)) => (right - width, bottom + 4.),
                None => (area_right - 20. - width, area_top + 50.),
            },
            // Under the list header's pill, from its left edge.
            Menu::Queue => match anchored {
                Some((left, bottom, _)) => (left, bottom + 6.),
                None => (pane_left, area_top + 50.),
            },
            // Under the avatar, from its left edge.
            Menu::AvatarColor(_) => match anchored {
                Some((left, bottom, _)) => (left, bottom + 4.),
                None => (pane_left + 60., pane_top + 120.),
            },
            // Under the name, their words in line.
            Menu::Person(_) => {
                let left = match anchored {
                    Some((left, ..)) => left - super::person_card::SIDE,
                    None => pane_left + 60.,
                };
                (left, self.person_card_top(menu, height, window, cx))
            }
            // Over it with no room under it: a message's can be low in the window.
            Menu::More | Menu::Message(_) => match anchored {
                Some((_, bottom, right)) => (
                    right - width,
                    drop_top(bottom, 30., 4., height, menu_room(window, cx)),
                ),
                None => (area_right - 20. - width, pane_top + 50.),
            },
            // Above the composer's Templates button, from its left edge.
            Menu::Templates => (
                self.menu_at
                    .0
                    .min(area_right - width - 8.)
                    .max(area_left + 8.),
                (self.menu_at.1 - height - 6.).max(area_top + 8.),
            ),
            // Under the composer's From button, its photos over the button's.
            Menu::From => {
                let (left, bottom) = self.from_anchor.get();
                (left - FROM_ROW_INSET + FROM_PHOTO_INSET, bottom + 4.)
            }
            // Under the signature chip or handle, flipping above it when near the bottom.
            Menu::Signature => (
                self.menu_at.0.min(area_right - width - 8.),
                drop_top(self.menu_at.1, 24., 4., height, menu_room(window, cx)),
            ),
            // At the pointer, nudged back inside the window if it would hang over an edge.
            Menu::Row(_)
            | Menu::Labels
            | Menu::MoveTo
            | Menu::Quick
            | Menu::ReplyWith
            | Menu::Label(_)
            | Menu::EveryLabel(_)
            | Menu::Smart(_)
            | Menu::Mailbox(_)
            | Menu::Subscriptions
            | Menu::Account
            | Menu::Hidden(_)
            | Menu::Answer
            | Menu::Category(_)
            | Menu::RowCategory
            | Menu::Copy
            | Menu::Email
            | Menu::Image
            | Menu::Ai(_) => (
                self.menu_at.0.min(area_right - width - 8.),
                self.menu_at.1.min(area_bottom - height - 8.),
            ),
        };
        // Beside the row's menu, its search level with the row: on its right, or on its
        // left where the window has no room.
        let (left, top) = match beside {
            Some((menu_left, menu_right, row_top)) => (
                if menu_right + 2. + width <= area_right - 8. {
                    menu_right + 2.
                } else {
                    (menu_left - 2. - width).max(area_left + 8.)
                },
                (row_top - 7.)
                    .min(area_bottom - height - 8.)
                    .max(area_top + 8.),
            ),
            None => (left, top),
        };
        if matches!(menu, Menu::Row(_)) {
            self.row_box = (left, top, width);
        }
        // A menu under its button stays inside the window, however narrow.
        let left = if matches!(
            menu,
            Menu::Labels
                | Menu::MoveTo
                | Menu::Quick
                | Menu::ReplyWith
                | Menu::More
                | Menu::Message(_)
                | Menu::Queue
                | Menu::FileKinds
                | Menu::FileSenders
                | Menu::SubscriptionMailbox
                | Menu::AvatarColor(_)
                | Menu::Person(_)
        ) && beside.is_none()
        {
            left.min(area_right - width - 8.).max(area_left + 8.)
        } else {
            left
        };
        let origin = window.bounds().origin;
        let bounds = gpui::Bounds::new(
            gpui::point(
                origin.x + to_screen(left - MENU_MARGIN),
                origin.y + to_screen(top - MENU_MARGIN),
            ),
            gpui::size(
                to_screen(width + 2. * MENU_MARGIN),
                to_screen(height + 2. * MENU_MARGIN),
            ),
        );
        let owner = cx.weak_entity();
        let owner_entity = cx.entity();
        let dark = self.dark;
        let display_id = crate::popup::display_of(window, cx);
        let queue_rows = (menu == Menu::Queue).then(|| self.queue_rows());
        // A row's menu: the keys of what its items do, for a screen reader.
        // None on a group's: they do nothing on its row.
        let item_keys: Vec<SharedString> = if matches!(menu, Menu::Row(_))
            && !self.menu_for.as_ref().is_some_and(|meant| meant.group)
        {
            self.row_actions.iter().map(|a| a.key()).collect()
        } else if menu == Menu::Quick {
            let keys = crate::quick_actions::current().into_iter().map(|a| {
                crate::quick_actions::key_of(&a)
                    .map(|key| crate::shortcuts::glyph(&key).into())
                    .unwrap_or_default()
            });
            keys.collect()
        } else if matches!(menu, Menu::Templates | Menu::ReplyWith) {
            trail.clone()
        } else {
            Vec::new()
        };
        // In the main window itself on Linux (`NOTICES_IN_WINDOW`): a pop-up window's round
        // corners showed the desktop's blur behind them, and a scaled screen put it apart
        // from what opened it.
        let inline = drawn_in_window();
        // Beside a row's menu in the same window, opened by the pointer: its search leaves
        // the keyboard where it is, with the row's menu, until it is clicked.
        let search_focus = !(inline && sub) || self.sub_keys;
        // A window of its own that takes the keyboard (`popup::open`'s `focus`, below): the
        // menu itself holds the focus there, so a screen reader hears its lit item.
        let takes_keys = !inline && (!sub || self.sub_keys);
        let build = move |window: &mut Window, cx: &mut App| {
            cx.new(|cx| {
                // Closes on any click outside it (`popup::close_on_outside_click`); drawn in
                // the main window, the window watches (`watch_inline_menu`).
                if !inline {
                    crate::popup::close_on_outside_click(
                        window,
                        cx,
                        MENU_MARGIN,
                        MenuPopup::pressed_outside,
                    );
                }
                // Actions shows the queue as it moves: told after each change of the owner
                // (never read from it as it is drawn, `queue`).
                if menu == Menu::Queue {
                    cx.observe(&owner_entity, |this: &mut MenuPopup, owner, cx| {
                        let rows = owner.read(cx).queue_rows();
                        if this.queue.as_ref() != Some(&rows) {
                            this.queue = Some(rows);
                            cx.notify();
                        }
                    })
                    .detach();
                }
                // A person's card is filled as their mail is read, as Actions is.
                if matches!(menu, Menu::Person(_)) {
                    cx.observe(&owner_entity, |this: &mut MenuPopup, owner, cx| {
                        let told = owner.read(cx).person_card.as_ref();
                        if let (Some(told), Some(card)) = (told, &this.person)
                            && told.same_opening(card)
                            && told.told != card.told
                        {
                            // Fewer may be listed now: the keys stay on what they were on.
                            this.active = this.active.and_then(|at| told.press_now(card, at));
                            this.person = Some(told.clone());
                            cx.notify();
                        }
                    })
                    .detach();
                }
                let picker = picking.map(|(tree, rest, free)| {
                    let t = Theme::of(dark);
                    let placeholder = if free.is_some() {
                        t!("ai-language-search")
                    } else if matches!(menu, Menu::Templates | Menu::ReplyWith) {
                        t!("compose-templates-search")
                    } else {
                        t!("actions-menu-search")
                    };
                    let search = cx.new(|cx| {
                        crate::input::TextInput::new(cx, &placeholder, t.faint, t.violet)
                    });
                    if search_focus {
                        window.focus(&search.focus_handle(cx), cx);
                    }
                    let _typing = cx.subscribe(&search, |this: &mut MenuPopup, _, event, cx| {
                        if matches!(event, InputEvent::Changed) {
                            this.searched(cx);
                        }
                    });
                    // Label opens the labels that hold one the threads have, so each tick
                    // shows.
                    let open = tree
                        .iter()
                        .filter(|l| ticks.get(l.item).is_some_and(|t| *t != Tick::None))
                        .flat_map(|l| l.above.iter().copied())
                        .collect();
                    Picker {
                        tree,
                        rest,
                        search,
                        open,
                        folding: HashMap::new(),
                        folds: 0,
                        scroll: gpui::ScrollHandle::new(),
                        width,
                        free,
                        _typing,
                    }
                });
                let focus = cx.focus_handle();
                if takes_keys && picker.is_none() {
                    window.focus(&focus, cx);
                }
                MenuPopup {
                    inline,
                    focus,
                    picker,
                    ticks: ticks.clone(),
                    queue: queue_rows,
                    person: person.clone(),
                    person_pick: None,
                    person_copied: None,
                    person_turn: (false, None),
                    person_turns: 0,
                    owner,
                    menu,
                    tags,
                    items,
                    from: from_rows,
                    enabled,
                    dark,
                    was_active: false,
                    opened: std::time::Instant::now(),
                    active: None,
                    arrows: arrows.clone(),
                    breaks,
                    trail,
                    switch,
                    colors,
                    sub,
                    keys: item_keys,
                    sub_shown: None,
                    pointer: None,
                    last: None,
                    pending: None,
                    _keys: {
                        let own = window.window_handle();
                        let this = cx.weak_entity();
                        cx.intercept_keystrokes(move |event, window, cx| {
                            let key = &event.keystroke;
                            // In the menu's own window (it has the keyboard, and is busy
                            // with this key) or another one of the app's.
                            let taken = if window.window_handle() == own {
                                this.update(cx, |this, cx| this.key_down(key, window, cx))
                                    .unwrap_or(false)
                            } else {
                                own.update(cx, |_, window, cx| {
                                    let taken = this
                                        .update(cx, |this, cx| this.key_down(key, window, cx))
                                        .unwrap_or(false);
                                    // A search takes what is typed wherever it lands: on a
                                    // Mac the window it opened from can keep the keyboard
                                    // (the ⋯ menu closing as it opens hands it back).
                                    taken
                                        || (this
                                            .read_with(cx, |this, _| this.picker.is_some())
                                            .unwrap_or(false)
                                            && !key.modifiers.control
                                            && !key.modifiers.platform
                                            && window.dispatch_keystroke(key.clone(), cx))
                                })
                                .unwrap_or(false)
                            };
                            if taken {
                                cx.stop_propagation();
                            }
                        })
                    },
                    // Losing focus (switching apps with the keyboard, say) closes it too.
                    _activation: cx.observe_window_activation(
                        window,
                        |this: &mut MenuPopup, window, cx| {
                            if window.is_window_active() {
                                this.was_active = true;
                            } else if this.was_active
                                && this.opened.elapsed() > Duration::from_millis(500)
                                && closes_unfocused(this.sub, this.has_sub(false, cx))
                            {
                                // Focus moving away right as the menu opens is part of
                                // the click that opened it, not a reason to close.
                                this.dismiss(window, cx);
                            }
                        },
                    ),
                }
            })
        };
        if inline && sub {
            // Beside the row's menu, in the same window: the row's menu keeps the keyboard
            // unless a click or a key opened it, and watches presses for both.
            let view = build(window, cx);
            self.sub_inline = Some((
                menu,
                view,
                (left, top, width, height),
                window.window_handle(),
            ));
            // In the window's points, as the row menu's pointer is, for `aiming`.
            self.sub_box = (left, top, width, height);
            cx.notify();
            return;
        }
        if inline {
            let before = window.focused(cx);
            let view = build(window, cx);
            // The search over labels takes the keyboard: it goes back when the menu goes.
            self.menu_focus_back =
                before.filter(|before| window.focused(cx).as_ref() != Some(before));
            self.menu_inline = Some((
                view.clone(),
                (left, top, width, height),
                window.window_handle(),
            ));
            self.watch_inline_menu(view, window, cx);
            cx.notify();
            return;
        }
        // Opened by the pointer, the keyboard stays with the row's menu.
        let opened = crate::popup::open(cx, bounds, display_id, takes_keys, true, build);
        match opened {
            Ok(handle) if sub => {
                self.sub_window = Some((menu, handle));
                // In the row menu's window's points, for `aiming`.
                let (row_left, row_top, _) = self.row_box;
                self.sub_box = (
                    left - row_left + MENU_MARGIN,
                    top - row_top + MENU_MARGIN,
                    width,
                    height,
                );
            }
            Ok(handle) => self.menu_window = Some(handle),
            // No pop-up windows here: fall back to the menu drawn inside the pane.
            Err(_) => self.show_drawn_menu(menu, cx),
        }
    }

    pub(super) fn close_menu_window(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.menu_window.take() {
            // Lit no more as it fades: a row's submenu due to open (`light`) stays shut.
            handle
                .update(cx, |popup, _, _| {
                    popup.active = None;
                    popup.pending = None;
                })
                .ok();
            remove_popup(handle, cx);
        }
        self.close_sub(cx);
        self.drop_inline_menu(cx);
    }

    /// The menu beside a row's menu goes (`row_sub`).
    pub(super) fn close_sub(&mut self, cx: &mut Context<Self>) {
        let was_open = self.sub_menu().is_some();
        if let Some((_, handle)) = self.sub_window.take() {
            remove_popup(handle, cx);
        }
        if self.sub_inline.take().is_some() {
            cx.notify();
        }
        self.sub_keys = false;
        if was_open {
            self.sub_closed(cx);
        }
    }

    /// The row's menu is told its submenu went: its item is no longer said as expanded,
    /// and its lit item claims the screen reader's focus again. After what is busy now,
    /// which may be the row's menu itself.
    fn sub_closed(&self, cx: &mut Context<Self>) {
        let inline = self.menu_inline.as_ref().map(|m| m.0.clone());
        let window = self.menu_window;
        cx.defer(move |cx| {
            let forget = |popup: &mut MenuPopup, cx: &mut Context<MenuPopup>| {
                if popup.sub_shown.take().is_some() {
                    cx.notify();
                }
            };
            if let Some(popup) = inline {
                popup.update(cx, forget);
            } else if let Some(handle) = window {
                handle.update(cx, |popup, _, cx| forget(popup, cx)).ok();
            }
        });
    }

    /// The menu open beside a row's menu, in a window of its own or drawn beside it.
    pub(super) fn sub_menu(&self) -> Option<Menu> {
        self.sub_window
            .map(|(menu, _)| menu)
            .or(self.sub_inline.as_ref().map(|(menu, ..)| *menu))
    }

    /// A menu open, in a window of its own or drawn in the main one.
    pub(super) fn menu_open(&self) -> bool {
        self.menu_window.is_some() || self.menu_inline.is_some()
    }

    /// Whether an open menu has the keys pressed in `window`: one drawn there (a Space's or
    /// Home's, in the main one), or a pop-up that takes those of every window. A Space
    /// deleted in Settings leaves its menu set, with nothing drawn (`space_menu_view`).
    #[cfg(target_os = "linux")]
    pub(super) fn menu_has_keys(&self, window: &Window, cx: &App) -> bool {
        let main = matches!(window.root::<Nimbra>(), Some(Some(_)));
        let space = self
            .space_menu
            .as_ref()
            .is_some_and(|menu| self.settings.spaces.iter().any(|s| s.id == menu.id));
        crate::popup::has_keys(cx)
            || !self.inline_menu_in(window.window_handle()).is_empty()
            || main && (space || self.home_menu.is_some())
    }

    /// Actions is the menu open.
    pub(super) fn queue_open(&self, cx: &App) -> bool {
        self.is_open(Menu::Queue, cx)
    }

    /// `menu` is the one open, in a window of its own or drawn in the main one.
    pub(super) fn is_open(&self, menu: Menu, cx: &App) -> bool {
        let shown = match (&self.menu_window, &self.menu_inline) {
            (Some(handle), _) => handle.read(cx).ok().map(|popup| popup.menu),
            (None, Some((view, ..))) => Some(view.read(cx).menu),
            (None, None) => None,
        };
        shown == Some(menu)
    }

    /// The menu drawn in the main window goes, and the keyboard back to where it was.
    pub(super) fn drop_inline_menu(&mut self, cx: &mut Context<Self>) {
        self.sub_inline = None;
        if self.menu_inline.take().is_some() {
            if let Some(back) = self.menu_focus_back.take() {
                self.pending_focus = Some(back);
            }
            cx.notify();
        }
    }

    /// How tall a person's card can be under the name it is of (`menu`), down to its floor
    /// (`menu_room`): then it lists fewer. Where not even its `least` fits there, up to the
    /// room's top over the name, when that is more (`person_card_top`).
    fn person_card_room(&self, menu: Menu, least: f32, window: &Window, cx: &App) -> f32 {
        let bottom = self
            .menu_anchors
            .borrow()
            .get(&(window.window_handle().window_id(), menu))
            .map_or(120., |(_, bottom, _)| *bottom);
        let (start, end) = menu_room(window, cx);
        let under = end - 8. - (bottom + 6.);
        let over = bottom - super::reading::HEADER_LINE - 6. - (start + 8.);
        if under < least {
            under.max(over)
        } else {
            under
        }
    }

    /// Where a person's card this tall starts in `window`: under the name it is of (`menu`),
    /// over it where its room (`menu_room`) ends too soon, and as low as it goes where it has
    /// room for neither.
    fn person_card_top(&self, menu: Menu, height: f32, window: &Window, cx: &App) -> f32 {
        let bottom = self
            .menu_anchors
            .borrow()
            .get(&(window.window_handle().window_id(), menu))
            .map_or(120., |(_, bottom, _)| *bottom);
        let room = menu_room(window, cx);
        drop_top(bottom, super::reading::HEADER_LINE, 6., height, room)
    }

    /// Closes the menu drawn in the main window on a press anywhere outside it, as a pop-up
    /// window's does (`popup::close_on_outside_click`): also over an email or the editor,
    /// native views whose clicks never reach the app.
    fn watch_inline_menu(
        &mut self,
        view: gpui::Entity<MenuPopup>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.spawn_in(window, async move |this, cx| {
            let mut armed = false;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(30))
                    .await;
                if !crate::blur::mouse_down() {
                    armed = true;
                }
                let open = this.update_in(cx, |this, window, cx| {
                    let Some((shown, (x, y, w, h), _)) = &this.menu_inline else {
                        return false;
                    };
                    if shown != &view {
                        return false;
                    }
                    let (x, mut y, w, mut h) = (*x, *y, *w, *h);
                    // Actions grows and shrinks with the queue, a person's card with what
                    // is read.
                    let menu = view.read(cx).menu;
                    let now = match (menu, &this.person_card) {
                        (Menu::Queue, _) => Some(this.queue_rows().height()),
                        (Menu::Person(_), Some(card)) => Some(card.height()),
                        _ => None,
                    };
                    if let Some(now) = now.filter(|now| *now != h) {
                        h = now;
                        // The card may no longer fit where it opened.
                        if matches!(menu, Menu::Person(_)) {
                            y = this.person_card_top(menu, h, window, cx);
                        }
                        if let Some((_, bounds, _)) = &mut this.menu_inline {
                            (bounds.1, bounds.3) = (y, h);
                            cx.notify();
                        }
                    }
                    let in_sub = this
                        .sub_inline
                        .as_ref()
                        .is_some_and(|(.., bounds, _)| !pressed_outside(window, *bounds));
                    if armed && pressed_outside(window, (x, y, w, h)) && !in_sub {
                        this.menu_dismissed = Some((menu, std::time::Instant::now()));
                        this.drop_inline_menu(cx);
                        return false;
                    }
                    true
                });
                if !matches!(open, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Where the menu drawn in `window` is (`menu_inline`), design points: the window that
    /// opened it, the main one or a message window.
    pub(super) fn inline_menu_in(&self, window: gpui::AnyWindowHandle) -> Vec<Bounds4> {
        self.menu_inline
            .as_ref()
            .filter(|(_, _, opened_in)| *opened_in == window)
            .map(|(_, bounds, _)| *bounds)
            .into_iter()
            .chain(
                self.sub_inline
                    .as_ref()
                    .filter(|(.., opened_in)| *opened_in == window)
                    .map(|(_, _, bounds, _)| *bounds),
            )
            .collect()
    }

    /// The menu drawn in `window` (`menu_inline`), and the one beside it (`sub_inline`),
    /// over everything else: only in the window that opened it, so one opened in a message
    /// window is not drawn over the main one.
    pub(super) fn inline_menu_view(
        &self,
        window: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let (view, (x, y, w, h), opened_in) = self.menu_inline.clone()?;
        if opened_in != window {
            return None;
        }
        let menu = view.read(cx).menu;
        let sub = self
            .sub_inline
            .clone()
            .filter(|(.., opened_in)| *opened_in == window);
        let sub_bounds = sub.as_ref().map(|(_, _, bounds, _)| *bounds);
        // Drawn from the content's corner, in from the window's where the app draws its frame.
        let margin = crate::csd::margin(window);
        let (margin_x, margin_y) = (from_screen(margin.x), from_screen(margin.y));
        let card = |(x, y, w, h): Bounds4| {
            div()
                .absolute()
                .left(dp(x - margin_x))
                .top(dp(y - margin_y))
                .w(dp(w))
                .h(dp(h))
                .occlude()
        };
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(
                    card((x, y, w, h))
                        .on_mouse_down_out(cx.listener(
                            move |this, event: &gpui::MouseDownEvent, _, cx| {
                                // A press in the menu beside it is that menu's.
                                let at =
                                    (from_screen(event.position.x), from_screen(event.position.y));
                                if sub_bounds.is_some_and(|b| inside(at, b)) {
                                    return;
                                }
                                this.menu_dismissed = Some((menu, std::time::Instant::now()));
                                this.drop_inline_menu(cx);
                            },
                        ))
                        .child(view),
                )
                .children(sub.map(|(_, view, bounds, _)| card(bounds).child(view)))
                .into_any_element(),
        )
    }

    /// The ⋯ menu's items, in order: what the toolbar leaves out.
    pub(super) fn more_menu(&self) -> Vec<(MoreAction, &'static str, SharedString)> {
        let demo = self.is_demo();
        // Several picked: what is done to all of them at once (`toggle_unread`'s way).
        if self.picked.len() >= 2 {
            let mut items = Vec::new();
            let targets = self.targets();
            if !self.in_drafts() && targets.iter().all(|i| self.sent_last(*i)) {
                items.push(remind_item());
            }
            if !self.in_drafts() && !self.in_scheduled() && !targets.is_empty() {
                let on = targets.iter().all(|&i| self.is_later(&self.mails[i]));
                let label = if on {
                    t!("reply-later-remove")
                } else {
                    t!("reply-later-title")
                };
                items.push((MoreAction::ReplyLater, "reply", label));
            }
            if !demo && !self.in_drafts() && self.mailbox.base() != View::Spam {
                items.push((MoreAction::Spam, "ban", t!("actions-menu-report-spam")));
            }
            return items;
        }
        let html = self.open_mail().is_some_and(|m| m.has_html());
        let draft = self.mailbox.base() == View::Drafts && !demo;
        let mut items = Vec::new();
        // First, where there is an original to show (not a draft, not plain text): the
        // switch between the email's own design and the reader.
        if html && !draft {
            let label = if self.more_original.unwrap_or(self.original) {
                t!("actions-menu-reader-view")
            } else {
                t!("actions-menu-original")
            };
            items.push((MoreAction::ToggleOriginal, "eye", label));
        }
        items.push((
            MoreAction::Find,
            "search",
            t!("shortcuts-action-find-in-message"),
        ));
        // In the reader, where the conversation has images: hiding or showing them there.
        if let Some(mail) = self.open_mail()
            && !self.original_on()
            && super::reading::has_images(&mail)
        {
            let label = if self.reader_images_shown(&self.original_thread(&mail)) {
                t!("reading-hide-images")
            } else {
                t!("reading-show-images")
            };
            items.push((MoreAction::ToggleImages, "image", label));
        }
        // Writing help on the conversation, where it has been fetched (not a draft's).
        // Only while it's on: off, nothing of it shows. Translate is each message's own.
        if !draft
            && crate::ai::settings::load().ready()
            && self.mails.get(self.selected).is_some_and(|m| m.loaded)
        {
            items.push((MoreAction::AiSummarize, "sparkles", t!("ai-menu-summarize")));
            items.push((
                MoreAction::AiTranslate,
                "languages",
                t!("actions-menu-translate"),
            ));
        }
        // Snooze is on the toolbar; the reminder is here, for a conversation waiting on an
        // answer to your own message (not a draft's).
        if !draft && self.sent_last(self.selected) {
            items.push(remind_item());
        }
        if !self.in_drafts()
            && !self.in_scheduled()
            && let Some(mail) = self.mails.get(self.selected)
        {
            let label = if self.is_later(mail) {
                t!("reply-later-remove")
            } else {
                t!("reply-later-title")
            };
            items.push((MoreAction::ReplyLater, "reply", label));
        }
        // Its note, in a card under the subject (`note_card.rs`).
        if let Some(mail) = self.mails.get(self.selected) {
            let label = if self.note_of(mail).is_some() {
                t!("notes-edit")
            } else {
                t!("notes-add")
            };
            items.push((MoreAction::Note, "sticky-note", label));
        }
        if self.row_category_of(self.selected).is_some() {
            items.push((
                MoreAction::Category,
                "inbox",
                t!("actions-menu-always-show-in"),
            ));
        }
        // The whole conversation; each message prints alone from its own ⋯.
        let conversation = self
            .mails
            .get(self.selected)
            .is_some_and(|m| !m.earlier.is_empty());
        let print = if conversation {
            t!("actions-menu-print-conversation")
        } else {
            t!("actions-menu-print")
        };
        items.push((MoreAction::Print, "printer", print));
        if !demo && self.gmail_at(self.selected) {
            items.push((
                MoreAction::OpenInGmail,
                "link",
                t!("actions-menu-open-in-gmail"),
            ));
        }
        // Last, as it takes the conversation away. Not in Spam, where the reader's own
        // banner says Not spam.
        if !demo && !draft && self.mailbox.base() != View::Spam {
            items.push((MoreAction::Spam, "ban", t!("actions-menu-report-spam")));
        }
        items
    }

    /// A message's own ⋯ menu's items, in order (`at` its place in the reader).
    pub(super) fn message_menu(
        &self,
        at: usize,
    ) -> Vec<(MessageAction, &'static str, SharedString)> {
        let demo = self.is_demo();
        let Some(mail) = self.mails.get(self.selected) else {
            return Vec::new();
        };
        let Some(header) = self.message_header_at(at) else {
            return Vec::new();
        };
        // A draft, in Drafts or in its conversation elsewhere: written, not yet sent.
        let is_draft = self.draft_message(mail) == Some(at);
        let draft = is_draft || (self.mailbox.base() == View::Drafts && !demo);
        let mut items: Vec<_> = self
            .message_answers
            .iter()
            .map(|&kind| {
                let (icon, label) = super::composer::answer_label(kind);
                (MessageAction::Answer(kind), icon, label)
            })
            .collect();
        // In groups (`MessageAction::group`), each under a line: what keeps or passes it on,
        // how it reads, what is seldom wanted, then what removes it last, away from the
        // harmless ones.
        if is_draft {
            items.push((MessageAction::EditDraft, "pencil", t!("reading-edit-draft")));
        }
        if !draft {
            items.push((
                MessageAction::MarkUnreadFromHere,
                "mail-dot",
                t!("actions-menu-mark-unread-from-here"),
            ));
            items.push((
                MessageAction::ForwardAsAttachment,
                "forward",
                t!("actions-menu-forward-attachment"),
            ));
        }
        if !draft && crate::ai::settings::load().ready() && mail.loaded {
            items.push((
                MessageAction::AiSummarize,
                "sparkles",
                t!("ai-menu-summarize"),
            ));
            items.push((
                MessageAction::AiTranslate,
                "languages",
                t!("actions-menu-translate"),
            ));
        }
        items.push((
            MessageAction::TextSize,
            "text-size",
            t!("reading-text-size"),
        ));
        // In the dark theme, where its email shows in its own design: a switch between
        // that one email light, as its sender made it, and dark.
        if self.dark && self.more_original.unwrap_or(self.original) && self.message_html_at(at) {
            items.push((
                MessageAction::ToggleLight,
                "sun-moon",
                t!("actions-menu-appearance"),
            ));
        }
        items.push((MessageAction::Print, "printer", t!("actions-menu-print")));
        // As Save all under its attachments, which it has two or more of.
        if header.attachments.len() > 1 {
            items.push((
                MessageAction::SaveAll,
                "download",
                t!("actions-menu-save-all-attachments"),
            ));
        }
        if !draft {
            if nimbra_core::links::message_link(&header.message_id).is_some() {
                items.push((
                    MessageAction::CopyLink,
                    "link",
                    t!("actions-menu-copy-nimbra-link"),
                ));
            }
            if !demo && !header.key.is_empty() {
                items.push((
                    MessageAction::ViewSource,
                    "file-code",
                    t!("actions-menu-view-source"),
                ));
            }
        }
        // Pushed just above Block, the other item about the sender.
        let person = self.opens_person(mail, &header).then(|| {
            let name = short(header.from.label(), 32);
            (
                MessageAction::Person,
                "user-clock",
                t!("reading-person-menu", name = name),
            )
        });
        if self.category_sender(at).is_some() {
            items.push((
                MessageAction::Category,
                "inbox",
                t!("actions-menu-always-show-in"),
            ));
        }
        // Someone else's: no blocking yourself.
        let address = header.from.address.trim().to_lowercase();
        if !demo && mail::is_address(&address) && !self.shown_owns(&address) {
            let name = short(header.from.label(), 32);
            let blocked = self.sender_blocked(self.selected)
                && self
                    .message_header_at(0)
                    .unwrap_or_default()
                    .from
                    .address
                    .trim()
                    .eq_ignore_ascii_case(&address);
            let label = if blocked {
                t!("actions-menu-unblock-name", name = name)
            } else {
                t!("actions-menu-block-name", name = name)
            };
            items.push((
                MessageAction::Filter,
                "funnel",
                t!("actions-menu-filter-like-this"),
            ));
            items.extend(person);
            items.push((MessageAction::Block, "user-x", label));
        } else {
            items.extend(person);
        }
        // Last. With others beside it, this one alone, out of a bin (there the conversation
        // goes, as the toolbar's Delete); a lone message is its conversation.
        let in_bin = matches!(self.mailbox.base(), View::Trash | View::Spam);
        // A lone draft outside Drafts is its conversation: deleted as one (`delete_message`).
        // One beside another draft goes to Trash: only that is sure to be the one picked.
        let discards = !mail.earlier.is_empty() && self.discards(mail, at);
        if is_draft && (self.mailbox.base() == View::Drafts || discards) {
            items.push((
                MessageAction::DiscardDraft,
                "trash",
                t!("reading-discard-draft"),
            ));
        } else if is_draft && (mail.earlier.is_empty() || !header.key.is_empty()) {
            items.push((
                MessageAction::Delete,
                "trash",
                t!("actions-menu-delete-message"),
            ));
        } else if !draft && !in_bin && header.bin == Some(mail::Bin::Trash) {
            // One deleted alone, shown with the others ("Show"): back among them.
            items.push((
                MessageAction::Restore,
                "reload",
                t!("actions-menu-restore-message"),
            ));
        } else if !draft && (mail.earlier.is_empty() || !in_bin) {
            items.push((
                MessageAction::Delete,
                "trash",
                t!("actions-menu-delete-message"),
            ));
        }
        items
    }

    /// The inbox categories of the open conversation's account (`menu_categories`).
    fn category_style(&self) -> nimbra_core::settings::CategoryStyle {
        let open = self.mails.get(self.selected);
        self.category_style_of(open.map_or("", |mail| self.account_of(mail)))
    }

    /// The inbox categories of `account`.
    fn category_style_of(&self, account: &str) -> nimbra_core::settings::CategoryStyle {
        self.account_ref(account)
            .map_or(nimbra_core::settings::CategoryStyle::Off, |a| {
                self.settings.categories(a)
            })
    }

    /// The sender of the message at `at`, whose inbox category can be picked, and the
    /// connection that keeps it: someone else, on an account whose inbox Nimbra sorts
    /// (`gmail_sorting::sorts`; on Gmail, the choice moves their mail there on Gmail too).
    fn category_sender(&self, at: usize) -> Option<(String, Arc<mail::Client>)> {
        let account = self.account_of(self.mails.get(self.selected)?);
        self.category_sender_of(&self.message_header_at(at)?.from.address, account)
    }

    /// The same for `address`, on `account`.
    pub(super) fn category_sender_of(
        &self,
        address: &str,
        account: &str,
    ) -> Option<(String, Arc<mail::Client>)> {
        let sorted = self
            .account_ref(account)
            .is_some_and(|a| crate::gmail_sorting::sorts(&self.settings, a));
        let address = address.trim().to_lowercase();
        if self.is_demo() || !sorted || !mail::is_address(&address) || self.shown_owns(&address) {
            return None;
        }
        Some((address, self.client_for(Some(account))?))
    }

    /// What "Always show in…" offers for `address`: Automatic (`None`), then the categories
    /// with their mailboxes, as `account` sorts its inbox (`menu_categories`); and the one
    /// their mail goes to now.
    pub(super) fn category_choices(
        &self,
        address: &str,
        account: &str,
        client: &Arc<mail::Client>,
    ) -> (
        Vec<Option<(nimbra_core::sorting::Category, View)>>,
        Option<usize>,
    ) {
        let chosen = client.chosen_category(address);
        let choices: Vec<_> = std::iter::once(None)
            .chain(
                menu_categories(self.category_style_of(account))
                    .iter()
                    .copied()
                    .map(Some),
            )
            .collect();
        let picked = match chosen {
            None => Some(0),
            Some(c) => choices.iter().position(|choice| {
                choice.is_some_and(|(_, view)| {
                    view.holds(&["INBOX".into(), c.label().into()], None) == Some(true)
                })
            }),
        };
        (choices, picked)
    }

    /// The choices of `category_choices` as a menu's items, the one picked with a tick.
    fn category_items(
        &self,
        choices: &[Option<(nimbra_core::sorting::Category, View)>],
        picked: Option<usize>,
        t: &Theme,
    ) -> Vec<(&'static str, SharedString, Hsla)> {
        choices
            .iter()
            .enumerate()
            .map(|(i, choice)| {
                let (icon, label) = match choice {
                    None => ("sparkles", t!("actions-menu-category-automatic")),
                    Some((_, view)) => (super::sidebar::category_icon(*view), self.title(*view)),
                };
                if picked == Some(i) {
                    ("done", label, t.text)
                } else {
                    (icon, label, t.text2)
                }
            })
            .collect()
    }

    /// Whose mail the row's menu, or the toolbar's ⋯, puts in a category: the sender of the latest message of the
    /// thread at `index`, when `category_sender_of` has a connection for them.
    fn row_category_of(&self, index: usize) -> Option<(Sender, Arc<mail::Client>)> {
        if self.in_drafts() || self.in_scheduled() {
            return None;
        }
        let mail = self.mails.get(index)?;
        let account = self.account_of(mail).to_string();
        let from = crate::data::latest_writer(mail)?;
        let (address, client) = self.category_sender_of(&from.address, &account)?;
        let name = short(from.label(), 32);
        Some((
            Sender {
                address,
                name,
                account,
            },
            client,
        ))
    }

    /// Opens `menu`, a sender's categories, under the ⋯ that `from` opened from.
    fn open_category_menu(
        &mut self,
        from: Menu,
        menu: Menu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let area = crate::csd::content_area(window);
        let least = from_screen(area.left()) + 8.;
        let anchored = self
            .menu_anchors
            .borrow()
            .get(&(window.window_handle().window_id(), from))
            .copied();
        self.menu_at = match anchored {
            Some((_, bottom, right)) => ((right - MENU_WIDTH).max(least), bottom + 4.),
            None => (
                (from_screen(area.right()) - MENU_WIDTH - 24.).max(least),
                from_screen(area.top()) + 56.,
            ),
        };
        self.toggle_menu(menu, window, cx);
    }

    /// Puts the sender of the message at `at` in a category (`put_sender_in`).
    fn choose_category(
        &mut self,
        at: usize,
        category: Option<nimbra_core::sorting::Category>,
        cx: &mut Context<Self>,
    ) {
        let Some((address, client)) = self.category_sender(at) else {
            return;
        };
        let name = self
            .message_header_at(at)
            .map(|header| short(header.from.label(), 32))
            .unwrap_or_else(|| address.clone().into());
        let account = self.account_of(&self.mails[self.selected]).to_string();
        let sender = Sender {
            address,
            name,
            account,
        };
        self.put_sender_in(sender, client, category, cx);
    }

    /// Puts a sender's mail in a category (`None`: back to Automatic) and says so, with
    /// Undo. Not on Gmail, where their threads are moved on the server too: going back to
    /// Automatic leaves those where they are, so Undo would not be true.
    fn put_sender_in(
        &mut self,
        sender: Sender,
        client: Arc<mail::Client>,
        category: Option<nimbra_core::sorting::Category>,
        cx: &mut Context<Self>,
    ) {
        // A choice still to be made (`sort_sender`) is where their mail goes already.
        let waiting = self
            .person_sorts
            .iter()
            .find(|(who, of, _)| *who == sender.address && Arc::ptr_eq(of, &client))
            .map(|(_, _, to)| *to);
        let before = waiting.unwrap_or_else(|| client.chosen_category(&sender.address));
        if before == category {
            return;
        }
        let view = category.and_then(|category| {
            menu_categories(self.category_style_of(&sender.account))
                .iter()
                .find(|(of, _)| *of == category)
        });
        let name = sender.name.clone();
        let says = match view {
            Some((_, view)) => t!(
                "actions-menu-category-put",
                name = name,
                category = self.title(*view)
            ),
            None => t!("actions-menu-category-put-automatic", name = name),
        };
        let gmail = self
            .account_ref(&sender.account)
            .is_some_and(|a| a.kind() == nimbra_core::accounts::Kind::Gmail);
        if gmail {
            self.notice = Some(says);
        } else {
            self.offer_undo(says, cx);
            // After the pill: offering it forgets what Z did before.
            self.undo_category = Some(CategoryPut {
                address: sender.address.clone(),
                account: sender.account,
                client: client.clone(),
                before,
            });
        }
        self.sort_sender(sender.address, client, category, cx);
    }

    /// Z after a sender was put in a category: their mail goes where it went before.
    pub(super) fn undo_category_put(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(put) = self.undo_category.take() else {
            return false;
        };
        self.sort_sender(put.address, put.client, put.before, cx);
        true
    }

    /// The sender at `address` was put in a category, on `client`: their mail is listed
    /// again where it goes now, the open mailbox and the counts checked.
    pub(super) fn sender_sorted(
        &mut self,
        address: &str,
        client: &Arc<mail::Client>,
        cx: &mut Context<Self>,
    ) {
        let accounts: Vec<String> = self
            .settings
            .accounts
            .iter()
            .filter(|a| {
                self.client_for(Some(&a.id))
                    .is_some_and(|of| Arc::ptr_eq(&of, client))
            })
            .map(|a| a.id.clone())
            .collect();
        for account in accounts {
            self.pending
                .sorted_anew(&account, address, &super::mailbox::SPLIT_TABS);
        }
        self.reload(cx);
    }

    /// Whether the latest message of the thread in that row is your own: a reply to it is
    /// what a reminder waits for.
    pub(super) fn sent_last(&self, row: usize) -> bool {
        self.mails.get(row).is_some_and(|mail| {
            let from = crate::data::latest_writer(mail).map_or("", |from| from.address.trim());
            let account = self.account_of(mail);
            !from.is_empty()
                && (from.eq_ignore_ascii_case(account)
                    || self.account_ref(account).is_some_and(|a| a.owns(from)))
        })
    }

    /// Runs `act` in the window the ⋯ menu was opened from (the main one or a message
    /// window), once the menu has closed: for what places something under the reader.
    pub(super) fn in_menu_host(
        &mut self,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(handle) = self.more_from else {
            return;
        };
        let this = cx.entity().downgrade();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| act(this, window, cx))
                })
                .ok();
        });
    }

    /// That message's email light in the dark theme, or dark again, from the switch in its
    /// ⋯ menu, which stays open to compare.
    pub(super) fn toggle_light(&mut self, at: usize, cx: &mut Context<Self>) {
        self.in_menu_host(cx, move |this, window, cx| {
            let key = this.message_key_at(at);
            if !this.light_shown.remove(&key) {
                this.light_shown.insert(key);
            }
            // A message window's emails are synced as it draws.
            window.refresh();
            cx.notify();
        })
    }

    pub(super) fn menu_choice(&mut self, menu: Menu, index: usize, cx: &mut Context<Self>) {
        // Chosen beside a row's menu, which goes too; chosen in that menu, the one beside
        // it goes.
        if self.sub_menu() == Some(menu) {
            self.sub_window = None;
            self.sub_inline = None;
            self.close_menu_window(cx);
        } else {
            self.menu_window = None;
            self.close_sub(cx);
        }
        self.drop_inline_menu(cx);
        self.menu = None;
        // Whatever a menu shows may have moved or gone while it was open (new mail, a label
        // made elsewhere): nothing here trusts a position from when it opened.
        let meant = self.menu_for.clone();
        // From a row's menu: picked rows (it was one of them) act as the picked ones; a row
        // alone acts as itself, as the menu's other actions do, leaving what is open and
        // picked as it is (`aside`). New label is made in a sheet, after this: for it the
        // row becomes the open one, as a drag's does.
        if matches!(menu, Menu::Labels | Menu::MoveTo | Menu::Quick)
            && std::mem::take(&mut self.row_picker)
        {
            let threads = meant.as_ref().map_or(&[][..], |m| &m.threads[..]);
            let rows: Vec<usize> = threads
                .iter()
                .filter_map(|(key, account)| self.row_of(key, account))
                .filter(|i| !self.done[*i])
                .collect();
            if rows.is_empty() || rows.len() != threads.len() {
                return self.list_changed(cx);
            }
            let new_label = match menu {
                Menu::Labels => index == self.menu_labels.len(),
                // And another account's row: its folder is picked next, for the open one.
                Menu::MoveTo => index >= self.move_targets.len(),
                _ => false,
            };
            let group = meant.as_ref().is_some_and(|m| m.group);
            if new_label || (rows.len() >= 2 && !group) {
                self.act_on(&rows, cx);
            } else {
                self.targets_for = Some(rows);
            }
        }
        self.chosen(menu, index, meant, cx);
        self.targets_for = None;
    }

    /// `menu_choice`, once the menus are closed and what it is for is known.
    fn chosen(
        &mut self,
        menu: Menu,
        index: usize,
        meant: Option<MeantFor>,
        cx: &mut Context<Self>,
    ) {
        if matches!(
            menu,
            Menu::Labels
                | Menu::MoveTo
                | Menu::Quick
                | Menu::ReplyWith
                | Menu::More
                | Menu::Message(_)
        ) && !self.still_meant(&meant, cx)
        {
            return;
        }
        let menu = match menu {
            Menu::Message(at) => match self.menu_message_at(at) {
                Some(at) => Menu::Message(at),
                None => return self.list_changed(cx),
            },
            menu => menu,
        };
        match (menu, index) {
            // From several accounts, the menu only said to pick from one.
            (Menu::Labels, _) if self.targets_account().is_none() => {}
            (Menu::Labels, index) if index == self.menu_labels.len() => {
                self.open_new_label(false, "", cx)
            }
            (Menu::Labels, index) => {
                let id = self.menu_labels.get(index).map(|l| l.id.clone());
                let account = self.targets_account().unwrap_or_default();
                match id.filter(|id| self.labels_of(&account).iter().any(|l| &l.id == id)) {
                    Some(id) => self.apply_label(id, cx),
                    None => self.list_changed(cx),
                }
            }
            (
                Menu::Label(_) | Menu::EveryLabel(_) | Menu::Mailbox(_) | Menu::Subscriptions,
                index,
            ) => {
                if let Some(action) = self.side_actions(menu).get(index).copied() {
                    self.run_side_action(menu, action, cx);
                }
            }
            (Menu::Smart(at), index) => {
                if let Some(mailbox) = crate::smart_mailboxes::all().into_iter().nth(at) {
                    match index {
                        0 => self.open_smart_sheet(Some(mailbox.id), cx),
                        _ => self.delete_smart(&mailbox.id, cx),
                    }
                }
            }
            (Menu::Account, 1) => self.open_account_page(self.menu_account.clone(), cx),
            (Menu::MoveTo, index)
                if index >= self.move_accounts.0 && !self.move_accounts.1.is_empty() =>
            {
                let account = self
                    .move_accounts
                    .1
                    .get(index - self.move_accounts.0)
                    .cloned();
                if let Some(account) = account
                    && !self.open_palette_into(&account, cx)
                    && !self.takes_across(&account)
                {
                    self.notice = Some(t!("list-drag-other-account"));
                    cx.notify();
                }
            }
            (Menu::MoveTo, index) if index == self.move_targets.len() => {
                self.open_new_label(true, "", cx)
            }
            (Menu::MoveTo, index) => {
                if let Some(target) = self.move_targets.get(index).cloned() {
                    self.move_selected(target, cx);
                }
            }
            (Menu::Quick, index) if index == self.menu_quick.len() => {
                self.open_settings_on(Some(settings_window::Tab::Shortcuts), None, cx)
            }
            (Menu::Quick, index) => {
                if let Some(id) = self.menu_quick.get(index).cloned() {
                    self.run_quick_action(&id, cx);
                }
            }
            (Menu::Hidden(section), index) => {
                let hidden = self.sidebar_now().hidden_rows(section);
                if let Some(row) = hidden.get(index) {
                    self.set_hidden(*row, false, cx);
                } else if index == hidden.len() {
                    self.show_hidden_in(section, cx);
                } else {
                    self.open_settings_on(Some(settings_window::Tab::Appearance), None, cx);
                }
            }
            (Menu::More, index) => match self.more_actions.get(index).copied() {
                Some(MoreAction::ToggleOriginal) => {
                    match self.more_from.and_then(|h| h.downcast::<MessageWindow>()) {
                        Some(host) => cx.defer(move |cx| {
                            host.update(cx, |host, _, cx| host.toggle_original(cx)).ok();
                        }),
                        None => self.toggle_original(cx),
                    }
                }
                Some(MoreAction::Find) => {
                    match self.more_from.and_then(|h| h.downcast::<MessageWindow>()) {
                        Some(host) => cx.defer(move |cx| {
                            host.update(cx, |host, window, cx| host.find_in_mail(window, cx))
                                .ok();
                        }),
                        None => self.find_in_mail(cx),
                    }
                }
                Some(MoreAction::ToggleImages) => self.flip_open_images(cx),
                Some(MoreAction::Note) => {
                    match self.more_from.and_then(|h| h.downcast::<MessageWindow>()) {
                        Some(host) => cx.defer(move |cx| {
                            host.update(cx, |host, _, cx| host.edit_note(cx)).ok();
                        }),
                        None => self.edit_open_note(cx),
                    }
                }
                Some(MoreAction::Remind) => self.open_remind_menu(cx),
                Some(MoreAction::ReplyLater) => self.toggle_later(cx),
                Some(MoreAction::Category) => {
                    self.row_category = self.row_category_of(self.selected);
                    if self.row_category.is_some() {
                        self.in_menu_host(cx, |this, window, cx| {
                            this.open_category_menu(Menu::More, Menu::RowCategory, window, cx)
                        })
                    }
                }
                Some(MoreAction::Print) => {
                    self.print_selected(crate::print::Scope::Conversation, cx)
                }
                Some(MoreAction::OpenInGmail) => self.open_in_gmail(cx),
                Some(MoreAction::Spam) => self.remove_selected(mail::Change::Spam, cx),
                Some(MoreAction::AiSummarize) => {
                    self.ai_message = None;
                    self.ai_summarize(self.more_from, cx)
                }
                Some(MoreAction::AiTranslate) => {
                    self.ai_message = None;
                    self.in_menu_host(cx, |this, window, cx| {
                        this.ai_translate_menu_under(Some(Menu::More), window, cx)
                    })
                }
                None => {}
            },
            (Menu::Message(at), index) => match self.message_actions.get(index).copied() {
                Some(MessageAction::Answer(kind)) => self
                    .in_menu_host(cx, move |this, window, cx| {
                        this.answer_message(kind, at, window, cx)
                    }),
                Some(MessageAction::EditDraft) => {
                    // From a message window: in a window of its own, not under that one.
                    let in_window = self
                        .more_from
                        .is_some_and(|h| h.downcast::<MessageWindow>().is_some());
                    self.edit_message(at, in_window, cx)
                }
                Some(MessageAction::Delete) => self.delete_message(at, cx),
                Some(MessageAction::DiscardDraft) => self.discard_message(at, cx),
                Some(MessageAction::Restore) => self.restore_message(at, cx),
                Some(MessageAction::MarkUnreadFromHere) => self.mark_unread_from(at, cx),
                Some(MessageAction::Filter) => {
                    let address = self
                        .message_header_at(at)
                        .map(|h| h.from.address.trim().to_lowercase())
                        .unwrap_or_default();
                    let account = self
                        .mails
                        .get(self.selected)
                        .map(|mail| self.account_of(mail).to_string());
                    if let Some(account) = account.filter(|_| !address.is_empty()) {
                        self.open_new_filter(account, format!("from:{address}"), cx);
                    }
                }
                Some(MessageAction::Block) => {
                    let from = self.message_header_at(at).map(|h| h.from);
                    self.toggle_block_from(from, cx)
                }
                Some(MessageAction::ToggleLight) => self.toggle_light(at, cx),
                Some(MessageAction::TextSize) => self.in_menu_host(cx, move |this, window, cx| {
                    this.toggle_text_size(at, window, cx)
                }),
                Some(MessageAction::AiSummarize) => {
                    self.ai_message = Some(at);
                    self.ai_summarize(self.more_from, cx)
                }
                Some(MessageAction::AiTranslate) => {
                    self.ai_message = Some(at);
                    self.in_menu_host(cx, move |this, window, cx| {
                        this.ai_translate_menu_under(Some(Menu::Message(at)), window, cx)
                    })
                }
                Some(MessageAction::ForwardAsAttachment) => {
                    self.forward_message_as_attachment(at, cx)
                }
                Some(MessageAction::ViewSource) => {
                    let host = self
                        .more_from
                        .filter(|h| h.downcast::<MessageWindow>().is_some());
                    self.view_message_source(at, host, cx)
                }
                Some(MessageAction::CopyLink) => {
                    if let Some(header) = self.message_header_at(at) {
                        self.copy_message_link(&header.message_id, cx);
                    }
                }
                Some(MessageAction::Print) => {
                    self.print_chosen(crate::print::Scope::Message, Some(at), cx)
                }
                Some(MessageAction::SaveAll) => {
                    if let Some(header) = self.message_header_at(at) {
                        let account = self.open_mail().and_then(|m| m.account.clone());
                        let host = self
                            .more_from
                            .filter(|h| h.downcast::<MessageWindow>().is_some());
                        self.save_message_files(&header.attachments, account.as_deref(), host, cx)
                    }
                }
                Some(MessageAction::Person) => {
                    self.in_menu_host(cx, move |this, window, cx| this.open_person(at, window, cx))
                }
                Some(MessageAction::Category) => self.in_menu_host(cx, move |this, window, cx| {
                    this.open_category_menu(Menu::Message(at), Menu::Category(at), window, cx)
                }),
                None => {}
            },
            // Automatic, then the categories the menu showed (`menu_categories`).
            (Menu::Category(at), index) => {
                let category = index
                    .checked_sub(1)
                    .and_then(|i| menu_categories(self.category_style()).get(i))
                    .map(|(category, _)| *category);
                self.choose_category(at, category, cx)
            }
            (Menu::RowCategory, index) => {
                let Some((sender, client)) = self.row_category.take() else {
                    return;
                };
                let (choices, _) = self.category_choices(&sender.address, &sender.account, &client);
                if let Some(choice) = choices.get(index) {
                    let category = choice.map(|(category, _)| category);
                    self.put_sender_in(sender, client, category, cx);
                }
            }
            // The same list the menu showed (`toggle_menu`).
            (Menu::From, index) => match self.from_choices.get(index).cloned() {
                Some(FromChoice::Address { account, alias }) => {
                    self.set_compose_account(account, alias, cx)
                }
                Some(FromChoice::Edit) => {
                    let from = self.compose_from().unwrap_or_default();
                    self.open_settings_on(Some(settings_window::Tab::Composing), Some(from), cx);
                }
                None => {}
            },
            (Menu::Copy, _) => {
                if let Some((place, window)) = self.copy_from.take() {
                    self.copy_picked(place, window, cx);
                }
            }
            #[cfg(target_os = "linux")]
            (Menu::Email, index) => {
                if let Some(menu) = self.email_menu.take()
                    && let Some(item) = menu.items.get(index)
                {
                    menu.pick(item, cx);
                }
            }
            (Menu::Image, index) => {
                if let Some(image) = self.image_menu.take()
                    && let Some(act) = super::image_menu::ImageAct::ALL.get(index)
                {
                    self.image_picked(image, *act, cx);
                }
            }
            // Only Linux draws emails itself and opens this menu.
            #[cfg(not(target_os = "linux"))]
            (Menu::Email, _) => {}
            (Menu::Ai(_), index) => self.ai_menu_choice(index, cx),
            (Menu::Answer, index) => {
                let kinds = self.compose.as_ref().map(|c| c.answer_kinds());
                if let Some(kind) = kinds.and_then(|k| k.get(index).copied()) {
                    self.switch_answer(kind, cx);
                }
            }
            (Menu::Templates, index) => self.template_chosen(index, cx),
            (Menu::ReplyWith, index) => self.reply_with(index, cx),
            (Menu::Signature, index) => match self.signature_choices.get(index).cloned() {
                Some(SignatureChoice::Use(id) | SignatureChoice::Reset(id)) => {
                    self.set_compose_signature(Some(id), cx)
                }
                Some(SignatureChoice::None) => self.set_compose_signature(None, cx),
                Some(SignatureChoice::Edit) => {
                    let from = self.compose_from().unwrap_or_default();
                    self.open_settings_on(Some(settings_window::Tab::Composing), Some(from), cx);
                }
                None => {}
            },
            (Menu::Row(_), index) => {
                let Some(action) = self.row_actions.get(index).copied() else {
                    return;
                };
                let Some(meant) = meant else { return };
                // Its actions are those of the mailbox it was opened in.
                if meant.mailbox != self.mailbox {
                    self.list_changed(cx);
                    return;
                }
                // They open a menu beside it instead (`row_sub`).
                if action.opens().is_some() {
                    return;
                }
                if meant.group {
                    return self.group_action(action, &meant, cx);
                }
                if meant.threads.len() > 1 {
                    return self.picked_action(action, cx);
                }
                if let Some((key, account)) = meant.threads.first()
                    && let Some(row) = self.row_to_act_on(key, account, cx)
                {
                    self.row_action(row, action, cx);
                }
            }
            // Actions has no items: its rows have buttons of their own; nor the colours,
            // whose swatches pick (`MenuPopup::pick_color`).
            (Menu::Queue | Menu::AvatarColor(_) | Menu::Account | Menu::Person(_), _) => {}
            (Menu::FileKinds | Menu::FileSenders, index) => self.pick_file_filter(menu, index, cx),
            (Menu::SubscriptionMailbox, index) => self.pick_subscription_mailbox(index, cx),
        }
    }

    fn show_drawn_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        let just_dismissed = self.menu_dismissed.take().is_some_and(|(closed, at)| {
            closed == menu && at.elapsed() < Duration::from_millis(400)
        });
        self.menu = if self.menu == Some(menu) || just_dismissed {
            None
        } else {
            Some(menu)
        };
        cx.notify();
    }

    /// Opens the right-click menu of an email the app draws, where it was clicked.
    #[cfg(target_os = "linux")]
    pub(super) fn open_email_menu(
        &mut self,
        menu: crate::webview::menu::EmailMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_at = (from_screen(menu.at.x), from_screen(menu.at.y));
        // A second right-click opens it again, never just closes it.
        self.menu_dismissed = None;
        self.email_menu = Some(menu);
        self.toggle_menu(Menu::Email, window, cx);
    }

    /// The items of an email's menu (`open_email_menu`), as the menu shows them.
    fn email_menu_items(&self, t: &Theme) -> Vec<(&'static str, SharedString, Hsla)> {
        #[cfg(target_os = "linux")]
        if let Some(menu) = &self.email_menu {
            use crate::webview::menu::EmailMenuItem;
            return menu
                .items
                .iter()
                .map(|item| match item {
                    EmailMenuItem::OpenLink(_) => {
                        ("external", t!("actions-menu-open-link"), t.text2)
                    }
                    EmailMenuItem::CopyLink(_) => ("link", t!("actions-menu-copy-link"), t.text2),
                    // A spelling suggestion: the word itself.
                    EmailMenuItem::Guess(_, word) => {
                        ("done", SharedString::from(word.clone()), t.text)
                    }
                    EmailMenuItem::Cut => ("scissors", t!("menu-edit-cut"), t.text2),
                    EmailMenuItem::Image(act, _) => (act.icon(), act.label(), t.text2),
                    EmailMenuItem::Copy => ("copy", t!("actions-menu-copy"), t.text2),
                    EmailMenuItem::Paste => ("clipboard-paste", t!("menu-edit-paste"), t.text2),
                    EmailMenuItem::SelectAll => {
                        ("file-text", t!("shortcuts-action-select-all"), t.text2)
                    }
                })
                .collect();
        }
        let _ = t;
        Vec::new()
    }

    /// Opens the right-click menu for a row of the list.
    pub(super) fn open_row_menu(
        &mut self,
        index: usize,
        at: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_at = (from_screen(at.x), from_screen(at.y));
        // A second right-click should always open the menu again, never just close it.
        self.menu_dismissed = None;
        self.toggle_menu(Menu::Row(index), window, cx);
    }

    /// What a row's right-click menu acts on: a group's conversations on its row, or every
    /// picked one when it is one of them.
    fn row_menu_rows(&self, index: usize) -> Vec<usize> {
        if let Some(group) = self.group_at(index) {
            group.rows
        } else if self.picked.len() > 1 && self.picked.contains(&index) {
            self.targets()
        } else {
            vec![index]
        }
    }

    /// Move to, Label or the quick actions beside a row's menu, for the row's threads, when
    /// its row `index` is; any other row closes it. `keys`: opened by a click or a key, it
    /// takes the keyboard.
    pub(super) fn row_sub(&mut self, index: usize, keys: bool, cx: &mut Context<Self>) {
        let Some(menu) = self.row_actions.get(index).and_then(|a| a.opens()) else {
            return self.close_sub(cx);
        };
        if self.sub_menu() == Some(menu) {
            self.sub_keys |= keys;
            return;
        }
        let Some(meant) = self.menu_for.clone() else {
            return;
        };
        let rows: Vec<usize> = meant
            .threads
            .iter()
            .filter_map(|(key, account)| self.row_of(key, account))
            .collect();
        let Some(host) = self.more_from.filter(|_| rows.len() == meant.threads.len()) else {
            return self.list_changed(cx);
        };
        let (left, top, width) = self.row_box;
        let row_top = top + 7. + index as f32 * MENU_ROW;
        // After what is busy now (the row menu's click), in the window it was in.
        let this = cx.weak_entity();
        cx.defer(move |cx| {
            host.update(cx, |_, window, cx| {
                this.update(cx, |n, cx| {
                    // The row's menu closed meanwhile: nothing opens beside it.
                    if !n.menu_open() {
                        return;
                    }
                    n.sub_at = Some((left, left + width, row_top));
                    n.sub_keys = keys;
                    n.targets_for = Some(rows);
                    n.toggle_menu(menu, window, cx);
                    n.targets_for = None;
                })
            })
            .ok();
        });
    }

    /// Runs one action from a picked row's right-click menu on all of them.
    fn picked_action(&mut self, action: RowAction, cx: &mut Context<Self>) {
        match action {
            RowAction::MarkRead | RowAction::MarkUnread => self.toggle_unread(cx),
            RowAction::Star | RowAction::Unstar => self.toggle_star(cx),
            RowAction::Done | RowAction::MoveToInbox => self.mark_done(cx),
            RowAction::Trash | RowAction::DeleteForever | RowAction::DiscardDraft => self.trash(cx),
            RowAction::ReportSpam => self.remove_selected(mail::Change::Spam, cx),
            RowAction::ReplyLater(_) => self.toggle_later(cx),
            // Offered for one thread only; the pickers open from `menu_choice`.
            RowAction::OpenInGmail
            | RowAction::CopyLink
            | RowAction::Color
            | RowAction::Note(_)
            | RowAction::Find(_)
            | RowAction::MoveTo
            | RowAction::Label
            | RowAction::Category
            | RowAction::Quick => {}
        }
    }

    /// Runs one action from a row's right-click menu on that row.
    pub(super) fn row_action(&mut self, row: usize, action: RowAction, cx: &mut Context<Self>) {
        match action {
            RowAction::MarkRead => self.set_unread(row, false, cx),
            RowAction::MarkUnread => self.set_unread(row, true, cx),
            RowAction::Star | RowAction::Unstar => {
                let starred = action == RowAction::Star;
                self.set_row_starred(row, starred, cx);
                self.move_icons(Act::Star, &[row], cx);
            }
            RowAction::Done
            | RowAction::MoveToInbox
            | RowAction::Trash
            | RowAction::DeleteForever
            | RowAction::DiscardDraft
            | RowAction::ReportSpam => {
                // That row alone. Only if it is the open one does the next open, as with E;
                // any other leaves what is open as it is, and nothing else is marked read.
                let open = row == self.selected && self.picked.len() < 2;
                match action {
                    RowAction::Trash | RowAction::DeleteForever | RowAction::DiscardDraft => {
                        if self.trash_thread(row, cx) && open && self.mailbox.base() != View::Trash
                        {
                            self.move_icons(Act::Trash, &[row], cx);
                        }
                    }
                    RowAction::ReportSpam => self.remove_thread(row, mail::Change::Spam, cx),
                    _ => {
                        if self.done_thread(row, cx) && open {
                            self.move_icons(Act::Done, &[row], cx);
                        }
                    }
                }
                if open && self.done[row] {
                    self.open_selected(cx);
                }
            }
            RowAction::OpenInGmail => self.open_in_gmail_at(row, cx),
            RowAction::CopyLink => {
                let id = self.mails.get(row).and_then(|m| m.message_id());
                if let Some(id) = id.map(str::to_string) {
                    self.copy_message_link(&id, cx);
                }
            }
            RowAction::Find(related) => self.find_related(row, related, cx),
            RowAction::Color => self.color_mail(row, Some(self.menu_at), cx),
            RowAction::Note(_) => self.edit_note(row, cx),
            RowAction::ReplyLater(_) => self.toggle_later_of(&[row], cx),
            // Opened from `menu_choice`.
            RowAction::MoveTo | RowAction::Label | RowAction::Category | RowAction::Quick => {}
        }
        cx.notify();
    }

    /// Shows the "Undo" pill at the bottom centre of the window for a few seconds.
    pub(super) fn offer_undo(&mut self, label: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.offer_undo_for(label, None, cx);
    }

    /// `offer_undo`, for the message being sent by the composer `sending` names (its
    /// serial), with a bar that fills for its countdown (and the pill shown as long), as
    /// the update's progress bar does: the time left to take it back.
    pub(super) fn offer_undo_for(
        &mut self,
        label: impl Into<SharedString>,
        sending: Option<(u64, Duration)>,
        cx: &mut Context<Self>,
    ) {
        // A bulk action this command began: the pill follows it.
        if sending.is_none()
            && let Some(job) = self.jobs.fresh.take()
        {
            self.open_undo(label.into(), None, Some(job), true, cx);
            return;
        }
        self.open_undo(label.into(), sending, None, true, cx);
        // An action this command begins after it shows in it (`toast_job`).
        if sending.is_none() {
            self.undo_free = true;
            let this = cx.weak_entity();
            cx.defer(move |cx| {
                this.update(cx, |this, _| this.undo_free = false).ok();
            });
        }
    }

    /// A bulk action began (`begin_job`): the Undo pill this command offered, before or
    /// after, shows its progress, with Cancel. Without one (read, star), a pill of its own,
    /// without Undo, once the command is over.
    pub(super) fn toast_job(&mut self, job: u64, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.undo_free) {
            self.open_undo(SharedString::default(), None, Some(job), true, cx);
            return;
        }
        self.jobs.fresh = Some(job);
        let this = cx.weak_entity();
        cx.defer(move |cx| {
            this.update(cx, |this, cx| {
                if this.jobs.fresh == Some(job) {
                    this.jobs.fresh = None;
                    this.open_undo(SharedString::default(), None, Some(job), false, cx);
                }
            })
            .ok();
        });
    }

    /// The Undo pill, for `offer_undo_for`, or for a bulk action (`job`).
    fn open_undo(
        &mut self,
        label: SharedString,
        sending: Option<(u64, Duration)>,
        job: Option<u64>,
        can_undo: bool,
        cx: &mut Context<Self>,
    ) {
        // A new pill is for what it says: a message deleted before it is not undone, nor one
        // put away for another (`replace_compose`).
        self.undo_message = None;
        self.undo_discard = None;
        self.replaced = None;
        let countdown = sending.map(|(_, countdown)| countdown);
        // Something else to undo now: Z no longer schedules a cancelled message again.
        self.undo_unscheduled = None;
        self.undo_answered = None;
        self.undo_category = None;
        // A message being sent stays until it is sent (`show_sent`); this is in case it
        // never says.
        // An action's stays while it runs, and a few seconds after (`keep_undo`).
        // A thread action's stands still under the pointer: the owner's clock puts it away
        // (`notices`), this only in case it never does.
        let shown = match (countdown, job) {
            (Some(c), _) => c + Duration::from_secs(60),
            (None, _) => Duration::from_secs(15 * 60),
        };
        // An action's says the longest of what it will say: how far it is, and what it did.
        let widest = match job.and_then(|job| self.jobs.get(job)) {
            Some(job) => super::queue::widest_line(job),
            None => label.to_string(),
        };
        let width = undo_width(
            &widest,
            &t!("actions-menu-undo"),
            job.is_some().then(|| t!("queue-cancel")).as_deref(),
            countdown.is_some(),
            cx,
        );
        let size = (width, undo_height(countdown.is_some()));
        self.close_undo(cx);
        // What it says, for the main window to say when it is a pop-up (`undo_echo`); not
        // an action's, whose progress would be said at every step.
        self.undo_said = job.is_none().then(|| label.clone());
        // Over the message window it was done in, when it was (a reply discarded there):
        // a notice of the main window would bring the main window in front of it.
        let over = self
            .desk_at
            .and_then(|key| self.window_frames.get(&key).copied());
        // On the display of the window it is placed by: a message window may be on another
        // screen than the main one.
        let Some((frame, display)) =
            over.or_else(|| self.frame.map(|f| (self.popup_frame(f, cx), self.display)))
        else {
            return;
        };
        let lift = if over.is_some() {
            0.
        } else {
            self.update_lift()
        };
        let origin = gpui::point(
            frame.origin.x + (frame.size.width - to_screen(size.0)) / 2. - to_screen(MENU_MARGIN),
            frame.origin.y + frame.size.height
                - to_screen(size.1 + 24. + lift)
                - to_screen(MENU_MARGIN),
        );
        let owner = cx.weak_entity();
        let toast = job
            .and_then(|job| self.jobs.get(job))
            .map(super::queue::Toast::of);
        // Keyboard focus stays in the main window, so ⌘Z still reaches it. Over a message
        // window it is a pop-up still: only the main window draws notices itself.
        let opened = open_notice(
            cx,
            over.is_none().then_some((size, 24. + lift)),
            gpui::Bounds::new(
                origin,
                gpui::size(
                    to_screen(size.0 + 2. * MENU_MARGIN),
                    to_screen(size.1 + 2. * MENU_MARGIN),
                ),
            ),
            display,
            // Comes in smoothly, and stays with its window.
            |window| {
                if over.is_some() {
                    crate::popup::enter_over_key(window);
                } else {
                    crate::popup::enter(window, true);
                }
            },
            |window, cx| {
                let live = window.is_none();
                cx.new(|cx| {
                    // A window of its own goes away by itself too, so it can never be left
                    // behind.
                    if let Some(window) = window {
                        cx.spawn_in(window, async move |_, cx| {
                            cx.background_executor().timer(shown).await;
                            cx.update(|window, _| crate::popup::leave(window)).ok();
                            cx.background_executor()
                                .timer(std::time::Duration::from_secs_f64(crate::popup::FADE))
                                .await;
                            cx.update(|window, _| window.remove_window()).ok();
                        })
                        .detach();
                    }
                    // Following the action as it moves: told after each change of the owner
                    // (never read from it as it is drawn, `queue`).
                    if let (Some(id), Some(owner)) = (job, owner.upgrade()) {
                        cx.observe(&owner, move |this: &mut UndoToast, owner, cx| {
                            let queue = owner.read(cx).jobs.get(id).map(super::queue::Toast::of);
                            if queue.is_some() && this.queue != queue {
                                this.queue = queue;
                                cx.notify();
                            }
                        })
                        .detach();
                    }
                    UndoToast {
                        owner,
                        label,
                        countdown,
                        can_undo,
                        sent: None,
                        send_now: false,
                        job,
                        keyless: false,
                        queue: toast,
                        live,
                    }
                })
            },
        );
        let Some(floating) = opened else {
            return;
        };
        self.undo_window = Some(floating);
        // A notice already up is in its place: shown again with the next frame, above it.
        if over.is_none() && self.notice_window.is_some() {
            self.notice_shown = None;
        }
        if over.is_none() {
            self.standing_shown.clear();
        }
        cx.notify();
        self.undo_sending = sending.map(|(serial, _)| serial);
        self.undo_discarded = None;
        self.undo_gen += 1;
        self.undo_clock = NoticeClock::default();
        if countdown.is_none() && job.is_none() {
            self.start_notice_clock(Slot::Undo, false, notices::UNDO_SHOWN, cx);
            return;
        }
        let shown_gen = self.undo_gen;
        // An action's goes a few seconds after it is over, not while it runs.
        let shown = if job.is_some() {
            Duration::from_secs(6)
        } else {
            shown
        };
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(shown).await;
                let over = this.update(cx, |this, cx| {
                    if this.undo_gen != shown_gen {
                        return true;
                    }
                    let going = job.and_then(|job| this.jobs.get(job)).is_some_and(|job| {
                        job.ended
                            .is_none_or(|at| at.elapsed() < Duration::from_secs(6))
                    });
                    if going {
                        return false;
                    }
                    this.close_undo(cx);
                    true
                });
                if !matches!(over, Ok(false)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Shows the current message in a small window at the bottom centre, above the email
    /// (a native view that would cover anything drawn in the main window). It goes away by
    /// itself after a few seconds, longer for longer messages, held while the pointer is
    /// over it; a failure or one with a button stays until put away (`notices`).
    pub(super) fn sync_notice_window(&mut self, toast: Option<Toast>, cx: &mut Context<Self>) {
        if let Some(floating) = self.notice_window.take() {
            floating.remove(cx);
            cx.notify();
        }
        // The time to read it counts only while it is on screen.
        self.notice_gen += 1;
        let Some(toast) = toast else {
            return;
        };
        // Long enough to read it (`notices`); a failure, or one with a button to act on,
        // stays until it is put away. Undo of a deleted note goes as Undo send does (its
        // default, "5 s", when that is off).
        let said = self
            .notice_shown
            .clone()
            .unwrap_or_else(|| toast.text.clone());
        let failed = self.is_failure(&said);
        let undoes = matches!(toast.action, Some(NoticeAction::RestoreNote(..)));
        let keep = failed || toast.action.is_some() && !undoes;
        let shown_for = if undoes {
            Duration::from_secs(match self.settings.undo_send {
                0 => 6,
                s => s.into(),
            })
        } else {
            reading_time(&said)
        };
        // Above the failures that stay.
        let standing = self.standing.iter();
        let under: f32 = standing
            .filter_map(|(_, floating)| Some(floating.read(cx)?.toast.height + 10.))
            .sum();
        let Some(floating) = self.open_notice_toast(said, toast, failed, under, false, cx) else {
            return;
        };
        self.notice_window = Some(floating);
        cx.notify();
        self.start_notice_clock(Slot::Main, keep, shown_for, cx);
    }

    /// Shows the failures that stay under the newer notice (`standing_failures`), the
    /// oldest at the bottom, each in a small window as the notice's own.
    pub(super) fn sync_standing(
        &mut self,
        failures: Vec<(SharedString, Toast)>,
        cx: &mut Context<Self>,
    ) {
        for (_, floating) in std::mem::take(&mut self.standing) {
            floating.remove(cx);
        }
        let mut under = 0.;
        for (text, toast) in failures {
            let height = toast.height;
            let opened = self.open_notice_toast(text.clone(), toast, true, under, true, cx);
            if let Some(floating) = opened {
                self.standing.push((text, floating));
                under += height + 10.;
            }
        }
        cx.notify();
    }

    /// Opens the notice `about` at the bottom centre of the main window, `under` it what
    /// other notices take there.
    fn open_notice_toast(
        &self,
        about: SharedString,
        toast: Toast,
        failed: bool,
        under: f32,
        standing: bool,
        cx: &mut Context<Self>,
    ) -> Option<Floating<NoticeToast>> {
        let frame = self.popup_frame(self.frame?, cx);
        let (width, height) = (toast.width, toast.height);
        // With where its button is on the keyboard, for a screen reader.
        let said = self.notice_spoken(&about);
        // Above the Undo pill when that is showing too.
        let pill = self.undo_window.as_ref();
        let pill = pill.map_or(0., |_| undo_height(self.undo_sending.is_some()) + 10.);
        let lift = pill + self.update_lift() + under;
        let origin = gpui::point(
            frame.origin.x + (frame.size.width - to_screen(width)) / 2. - to_screen(MENU_MARGIN),
            frame.origin.y + frame.size.height
                - to_screen(height + 24. + lift)
                - to_screen(MENU_MARGIN),
        );
        let owner = cx.weak_entity();
        open_notice(
            cx,
            Some(((width, height), 24. + lift)),
            gpui::Bounds::new(
                origin,
                gpui::size(
                    to_screen(width + 2. * MENU_MARGIN),
                    to_screen(height + 2. * MENU_MARGIN),
                ),
            ),
            self.display,
            // Comes in smoothly, and stays with the main window.
            |window| crate::popup::enter(window, true),
            |window, cx| {
                cx.new(|_| NoticeToast {
                    owner,
                    toast,
                    over: false,
                    about,
                    said,
                    standing,
                    failed,
                    live: window.is_none(),
                })
            },
        )
    }

    /// Says `text` in the window something was asked in: over the message window
    /// `shown_in` while it is open (`window_notice`), else at the bottom of the main window.
    pub(super) fn say_in(
        &mut self,
        shown_in: Option<gpui::AnyWindowHandle>,
        text: impl Into<SharedString>,
    ) {
        let text = text.into();
        let open = shown_in.filter(|over| {
            self.message_windows
                .iter()
                .any(|handle| gpui::AnyWindowHandle::from(*handle) == *over)
        });
        match open {
            Some(over) => self.window_notice = Some((over, text)),
            None => self.notice = Some(text),
        }
    }

    /// Shows the notice of a message window (`window_notice`) as that window draws, in a
    /// pop-up at its bottom centre: the main window may be behind it, and a window that
    /// is covered does not draw. Only while Nimbra is the app in use, as the main window's.
    pub(super) fn sync_window_notice(&mut self, window: &Window, cx: &mut Context<Self>) {
        let here = window.window_handle();
        let wanted = self
            .window_notice
            .clone()
            .filter(|(over, _)| *over == here && crate::integration::app_is_active());
        let shown_here = self
            .window_notice_shown
            .as_ref()
            .is_some_and(|(over, _)| *over == here);
        if wanted == self.window_notice_shown || (wanted.is_none() && !shown_here) {
            return;
        }
        self.window_notice_shown = wanted.clone();
        let room = from_screen(window.bounds().size.width);
        let toast = wanted.map(|(_, text)| {
            let dismiss = t!("actions-menu-dismiss");
            Toast::with_action(&text, None, &dismiss, room, window.text_system())
        });
        cx.spawn(async move |this, cx| {
            this.update(cx, |this, cx| this.place_window_notice(here, toast, cx))
                .ok();
        })
        .detach();
    }

    /// `sync_notice_window` for a message window's notice: over `over`, in a pop-up of its
    /// own on every system (as the Undo pill there), gone by itself after a few seconds
    /// unless it reports a failure (`notices`).
    fn place_window_notice(
        &mut self,
        over: gpui::AnyWindowHandle,
        toast: Option<Toast>,
        cx: &mut Context<Self>,
    ) {
        if let Some(floating) = self.window_notice_popup.take() {
            floating.remove(cx);
            cx.notify();
        }
        self.window_notice_gen += 1;
        let (Some(toast), Some(&(frame, display))) = (toast, self.window_frames.get(&over)) else {
            return;
        };
        let (width, height) = (toast.width, toast.height);
        // As the main window's (`notices`): a failure stays until it is put away.
        let said = self
            .window_notice_shown
            .as_ref()
            .map_or_else(|| toast.text.clone(), |(_, text)| text.clone());
        let failed = self.is_failure(&said);
        let shown_for = reading_time(&said);
        let origin = gpui::point(
            frame.origin.x + (frame.size.width - to_screen(width)) / 2. - to_screen(MENU_MARGIN),
            frame.origin.y + frame.size.height - to_screen(height + 24.) - to_screen(MENU_MARGIN),
        );
        let owner = cx.weak_entity();
        let opened = open_notice(
            cx,
            None,
            gpui::Bounds::new(
                origin,
                gpui::size(
                    to_screen(width + 2. * MENU_MARGIN),
                    to_screen(height + 2. * MENU_MARGIN),
                ),
            ),
            display,
            crate::popup::enter_over_key,
            |_, cx| {
                cx.new(|_| NoticeToast {
                    owner,
                    toast,
                    over: true,
                    about: said.clone(),
                    said,
                    standing: false,
                    failed,
                    // Always a pop-up: said from the message window (`window_notice_echo`).
                    live: false,
                })
            },
        );
        let Some(floating) = opened else {
            return;
        };
        self.window_notice_popup = Some(floating);
        cx.notify();
        self.start_notice_clock(Slot::OverWindow, failed, shown_for, cx);
    }

    /// Puts away the notice over a message window (`window_notice`): its time is up, or
    /// Dismiss.
    pub(super) fn close_window_notice(&mut self, cx: &mut Context<Self>) {
        if let Some((_, text)) = self.window_notice.take() {
            self.put_away(&text);
        }
        self.window_notice_shown = None;
        self.window_notice_gen += 1;
        if let Some(floating) = self.window_notice_popup.take() {
            floating.remove(cx);
        }
        cx.notify();
    }

    /// The notices drawn in the main window (`NOTICES_IN_WINDOW`), each with where it sits in
    /// a window of `viewport` (design points): the bottom centre of the mail area, as their
    /// windows are placed elsewhere (`popup_frame`).
    pub(super) fn inline_notices(&self, viewport: (f32, f32)) -> Vec<(Bounds4, gpui::AnyView)> {
        let left = if self.sidebar_open { self.side_w() } else { 0. };
        // Not over the Ask panel, whose field is at the bottom.
        let viewport = (viewport.0 - self.ask_room(), viewport.1);
        let place = |floating: &dyn Fn(&Self) -> Option<(Bounds4, gpui::AnyView)>| floating(self);
        let standing = self
            .standing
            .iter()
            .filter_map(|(_, f)| Some((f.inline_bounds(viewport, left)?, f.inline_view()?)));
        [
            place(&|this| {
                let f = this.update_window.as_ref()?;
                Some((f.inline_bounds(viewport, left)?, f.inline_view()?))
            }),
            place(&|this| {
                let f = this.undo_window.as_ref()?;
                Some((f.inline_bounds(viewport, left)?, f.inline_view()?))
            }),
            place(&|this| {
                let f = this.notice_window.as_ref()?;
                Some((f.inline_bounds(viewport, left)?, f.inline_view()?))
            }),
        ]
        .into_iter()
        .flatten()
        .chain(standing)
        .collect()
    }

    /// What the main window draws over the emails and the editor, native views that would
    /// hide it, to be cut out of them (design points): its notices and its menu (a message
    /// window's menu is cut out of its own, `inline_menu_in`).
    pub(super) fn notches(&self, viewport: (f32, f32)) -> Vec<Bounds4> {
        self.inline_notices(viewport)
            .into_iter()
            .map(|(bounds, _)| bounds)
            .chain(
                crate::MAIN_WINDOW
                    .with(|main| main.get())
                    .into_iter()
                    .flat_map(|main| self.inline_menu_in(main)),
            )
            .collect()
    }

    /// Draws the notices of `inline_notices` over everything else in the main window.
    pub(super) fn inline_notice_views(&self, viewport: (f32, f32)) -> Vec<gpui::AnyElement> {
        self.inline_notices(viewport)
            .into_iter()
            .map(|((x, y, w, h), view)| {
                div()
                    .absolute()
                    .left(dp(x))
                    .top(dp(y))
                    .w(dp(w))
                    .h(dp(h))
                    // Clicks on it are its own, not the list's or the email's under it.
                    .occlude()
                    .child(view)
                    .into_any_element()
            })
            // Said from here when they are in pop-ups of their own (`notice_echo`).
            .chain(self.notice_echo())
            .chain(self.undo_echo())
            .collect()
    }

    /// The part of the main window (`frame`) the bottom popups centre in: the mail, right
    /// of the sidebar while it is fixed; the whole window while it hides. Only what is on
    /// the screen, above the taskbar, on Windows: a window reaching past the bottom of a
    /// small screen would have put them out of sight.
    pub(super) fn popup_frame(
        &self,
        frame: gpui::Bounds<gpui::Pixels>,
        cx: &App,
    ) -> gpui::Bounds<gpui::Pixels> {
        let frame = if self.sidebar_open {
            let side = to_screen(self.side_w());
            gpui::Bounds::new(
                gpui::point(frame.origin.x + side, frame.origin.y),
                gpui::size(frame.size.width - side, frame.size.height),
            )
        } else {
            frame
        };
        let frame = gpui::Bounds::new(
            frame.origin,
            gpui::size(
                frame.size.width - to_screen(self.ask_room()),
                frame.size.height,
            ),
        );
        if !cfg!(target_os = "windows") {
            return frame;
        }
        // GPUI's display bounds are true screen places only on Windows.
        let screen = self
            .display
            .and_then(|id| cx.find_display(id))
            .map(|display| display.visible_bounds());
        match screen.map(|screen| frame.intersect(&screen)) {
            Some(seen) if seen.size.width > gpui::px(0.) && seen.size.height > gpui::px(0.) => seen,
            _ => frame,
        }
    }

    /// Shows `progress` in its window at the bottom of the main window (`placed`: its frame
    /// and look), or closes that window when there is nothing to show. The window is placed
    /// again when the main window moves or changes look, and otherwise only redrawn.
    pub(super) fn sync_update_window(
        &mut self,
        progress: Option<Pill>,
        placed: Option<UpdatePlace>,
        cx: &mut Context<Self>,
    ) {
        let (Some(progress), Some(place)) = (progress, placed) else {
            if let Some(floating) = self.update_window.take() {
                floating.remove(cx);
                cx.notify();
            }
            self.update_window_for = None;
            return;
        };
        if let Some(floating) = &self.update_window
            && UpdatePlace::holds(self.update_window_for, placed)
        {
            let redrawn = floating.update(cx, |pill, cx| {
                pill.show(progress.clone(), cx);
            });
            if redrawn.is_some() {
                return;
            }
        }
        if let Some(floating) = self.update_window.take() {
            floating.remove(cx);
        }
        let owner = cx.weak_entity();
        let UpdatePlace {
            frame,
            dark,
            size: (width, height),
        } = place;
        let origin = gpui::point(
            frame.origin.x + (frame.size.width - to_screen(width)) / 2. - to_screen(MENU_MARGIN),
            frame.origin.y + frame.size.height - to_screen(height + 24.) - to_screen(MENU_MARGIN),
        );
        // Keyboard focus stays in the main window.
        let opened = open_notice(
            cx,
            Some(((width, height), 24.)),
            gpui::Bounds::new(
                origin,
                gpui::size(
                    to_screen(width + 2. * MENU_MARGIN),
                    to_screen(height + 2. * MENU_MARGIN),
                ),
            ),
            self.display,
            // Comes in smoothly, and stays with the main window.
            |window| crate::popup::enter(window, true),
            |window, cx| {
                let inline = window.is_none();
                cx.new(|_| UpdatePill::new(owner, progress, dark, inline))
            },
        );
        self.update_window_for = opened.as_ref().and(placed);
        self.update_window = opened;
        cx.notify();
    }

    /// How far the pop-ups at the bottom of the window (Undo, notices) move up to clear an
    /// update's progress. Not at all once the update is done: its notice then takes the
    /// progress's place while that window is still on its way out.
    fn update_lift(&self) -> f32 {
        let shows = self.update_progress.is_some()
            || self.first_sync_pill().is_some()
            || self.cooldown_pill().is_some();
        match (shows, &self.update_window_for) {
            (true, Some(place)) if self.update_window.is_some() => place.size.1 + 10.,
            _ => 0.,
        }
    }

    pub(super) fn close_undo(&mut self, cx: &mut Context<Self>) {
        self.undo_sending = None;
        self.undo_discarded = None;
        if let Some(floating) = self.undo_window.take() {
            floating.remove(cx);
            cx.notify();
        }
    }

    /// Changes the pill of the message composer `serial` is sending, if it is on screen
    /// (not another message's, sent after it).
    pub(super) fn update_sending_toast(
        &mut self,
        serial: u64,
        change: impl FnOnce(&mut UndoToast),
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(floating) = self
            .undo_window
            .as_ref()
            .filter(|_| self.undo_sending == Some(serial))
        else {
            return false;
        };
        floating
            .update(cx, |toast, cx| {
                change(toast);
                cx.notify();
            })
            .is_some()
    }

    /// The message composer `serial` sent went: its pill says "Sent" in place of a notice
    /// of its own, then goes by itself. False when its pill is not the one shown (the
    /// caller says it another way).
    pub(super) fn show_sent(&mut self, serial: u64, cx: &mut Context<Self>) -> bool {
        const SHOWN: Duration = Duration::from_millis(2800);
        let said = self.update_sending_toast(
            serial,
            |toast| {
                toast.can_undo = false;
                toast.sent = Some(t!("actions-menu-sent"));
            },
            cx,
        );
        if !said {
            return false;
        }
        self.undo_said = Some(t!("actions-menu-sent"));
        let shown_gen = self.undo_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SHOWN).await;
            this.update(cx, |this, cx| {
                if this.undo_gen == shown_gen {
                    this.close_undo(cx);
                }
            })
            .ok();
        })
        .detach();
        true
    }

    /// The Labels or More menu, dropped under its toolbar button.
    pub(super) fn menu_view(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let menu = self.menu?;
        let hover = t.hover;
        let item = move |id: usize, icon_name: &str, label: SharedString, tint: Hsla| {
            div()
                .id(("menu-item", id))
                .role(gpui::Role::MenuItem)
                .aria_label(label.clone())
                .press(t)
                .flex()
                .items_center()
                .gap(dp(10.))
                .px(dp(10.))
                .py(dp(7.))
                .rounded(dp(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(icon(icon_name, 16., tint))
                .child(div().flex_1().child(label))
        };
        let panel = div()
            .id("menu")
            .role(gpui::Role::Menu)
            .aria_label(menu.a11y_name(self.targets_keep_tags()))
            .absolute()
            .top(dp(50.))
            .flex()
            .flex_col()
            .min_w(dp(220.))
            .p(dp(6.))
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(t.shadow, 14., 36., -6.)])
            .occlude()
            // Any click outside the menu closes it.
            .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                this.menu = None;
                this.menu_dismissed = Some((menu, std::time::Instant::now()));
                cx.notify();
            }));
        Some(match menu {
            // These menus only exist as pop-up windows.
            Menu::Row(_)
            | Menu::MoveTo
            | Menu::Quick
            | Menu::Label(_)
            | Menu::EveryLabel(_)
            | Menu::Smart(_)
            | Menu::From
            | Menu::Signature
            | Menu::Templates
            | Menu::ReplyWith
            | Menu::Answer
            | Menu::Category(_)
            | Menu::RowCategory
            | Menu::Copy
            | Menu::Email
            | Menu::Image
            | Menu::Ai(_)
            | Menu::Mailbox(_)
            | Menu::Subscriptions
            | Menu::Account
            | Menu::Hidden(_)
            | Menu::Queue
            | Menu::FileKinds
            | Menu::FileSenders
            | Menu::SubscriptionMailbox
            | Menu::AvatarColor(_)
            | Menu::Person(_) => {
                return None;
            }
            Menu::Labels => panel
                .left(dp(150.))
                .when(self.menu_labels.is_empty(), |d| {
                    d.child(div().px(dp(10.)).py(dp(7.)).text_color(t.text3).child(
                        if self.is_demo() {
                            t!("actions-menu-labels-need-account")
                        } else if self.targets_keep_tags() {
                            t!("actions-menu-no-tags")
                        } else {
                            t!("actions-menu-no-labels")
                        },
                    ))
                })
                // The labels `toggle_menu` gave it (on Proton Mail Bridge, not its folders),
                // so a row picks the label it shows (`menu_choice`).
                .children(
                    self.menu_labels
                        .iter()
                        .enumerate()
                        .take(12)
                        .map(|(index, label)| {
                            let at = self
                                .labels
                                .iter()
                                .position(|l| l.id == label.id)
                                .unwrap_or(index);
                            item(
                                index,
                                "tag",
                                short(&self.label_shown(&self.account_id, &label.name), 28),
                                self.label_tint(&t.label_icons(), &self.account_id, at),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.menu_choice(Menu::Labels, index, cx),
                            ))
                        }),
                ),
            Menu::Message(at) => {
                panel
                    .right(dp(20.))
                    .children(self.message_menu(at).into_iter().enumerate().map(
                        |(index, (_, icon, label))| {
                            item(index, icon, label, t.text2).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.menu_choice(Menu::Message(at), index, cx)
                                },
                            ))
                        },
                    ))
            }
            Menu::More => {
                panel
                    .right(dp(20.))
                    .children(self.more_menu().into_iter().enumerate().map(
                        |(index, (_, icon, label))| {
                            item(index, icon, label, t.text2).on_click(cx.listener(
                                move |this, _, _, cx| this.menu_choice(Menu::More, index, cx),
                            ))
                        },
                    ))
            }
        })
    }
}

#[cfg(test)]
thread_local! {
    /// Tests of the Mac's and Windows' way: menus and notices in windows of their own, not
    /// drawn in the main window (`drawn_in_window`). Off, a test takes Linux's way.
    pub(super) static OWN_WINDOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the main window's menus and notices are drawn in it, not in pop-up windows of
/// their own: on Linux (`NOTICES_IN_WINDOW`). A test says which way it takes
/// (`OWN_WINDOW`), whatever it runs on, so it tests the same thing on every platform.
fn drawn_in_window() -> bool {
    #[cfg(test)]
    {
        !OWN_WINDOW.get()
    }
    #[cfg(not(test))]
    {
        NOTICES_IN_WINDOW
    }
}

/// Whether `at` is in `bounds` (design points).
fn inside((x, y): (f32, f32), (left, top, width, height): Bounds4) -> bool {
    (left..=left + width).contains(&x) && (top..=top + height).contains(&y)
}

/// A mouse button is down away from `menu` (design points in `window`), anywhere on the
/// screen: over the app, over a native view in it, or past the window.
fn pressed_outside(window: &Window, menu: Bounds4) -> bool {
    #[cfg(target_os = "linux")]
    {
        let Some((x, y, true)) = crate::x11::pointer() else {
            return false;
        };
        let Some((left, top, _, _)) = crate::x11::frame(window) else {
            return false;
        };
        // X11 pixels to design points.
        let per_point = window.scale_factor() * crate::ui::zoom();
        let (x, y) = ((x - left) as f32 / per_point, (y - top) as f32 / per_point);
        let (mx, my, mw, mh) = menu;
        !(mx..=mx + mw).contains(&x) || !(my..=my + mh).contains(&y)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (window, menu);
        false
    }
}

/// The ⋯ menu's way to Snooze's "Only if nobody replies", which opens the menu of times.
fn remind_item() -> (MoreAction, &'static str, SharedString) {
    (
        MoreAction::Remind,
        "bell",
        t!("actions-menu-remind-if-no-reply"),
    )
}

/// A signature's name as shown: one without a name still has something to click.
pub(super) fn signature_name(name: &str) -> SharedString {
    if name.trim().is_empty() {
        t!("actions-menu-untitled-signature")
    } else {
        SharedString::from(name.to_string())
    }
}

/// Where what drops from a button ending at `bottom` starts, `height` tall and `gap` from
/// it, in the room from `start` to `end`: under it, over it with no room there, and as low
/// as it goes where there is room for neither.
pub(super) fn drop_top(
    bottom: f32,
    button_height: f32,
    gap: f32,
    height: f32,
    (start, end): (f32, f32),
) -> f32 {
    let (first, last) = (start + 8., end - 8. - height);
    let over = bottom - button_height - gap - height;
    let top = match bottom + gap {
        under if under <= last => under,
        // The button itself can be past the end.
        _ if over >= first => over.min(last),
        _ => last,
    };
    top.max(first)
}

/// From where to where a menu or a person's card may be in `window`, down it: all of it, or
/// for one in a window of its own the screen, which the main window can hang below. On Linux
/// the Text size card, always a window of its own, keeps to `window` as the menus do.
pub(super) fn menu_room(window: &Window, cx: &App) -> (f32, f32) {
    let screen = (!drawn_in_window())
        .then(|| crate::popup::display_of(window, cx))
        .flatten()
        .and_then(|id| cx.find_display(id));
    let Some(screen) = screen.map(|display| display.visible_bounds()) else {
        let area = crate::csd::content_area(window);
        return (from_screen(area.top()), from_screen(area.bottom()));
    };
    let top = window.bounds().origin.y;
    (
        from_screen(screen.top() - top),
        from_screen(screen.bottom() - top),
    )
}

/// The categories "Always show in…" offers after Automatic in an account's `style`, each
/// with its mailbox: People, Notifications (a list's mail) and Newsletters; or Important
/// (one-off system mail) and Other.
fn menu_categories(
    style: nimbra_core::settings::CategoryStyle,
) -> &'static [(nimbra_core::sorting::Category, View)] {
    use nimbra_core::sorting::Category;
    match style {
        nimbra_core::settings::CategoryStyle::ImportantOther => &[
            (Category::Updates, View::Priority),
            (Category::Forums, View::Other),
        ],
        _ => &[
            (Category::Primary, View::Primary),
            (Category::Forums, View::Updates),
            (Category::Promotions, View::Promotions),
        ],
    }
}

#[cfg(test)]
#[path = "menus_tests.rs"]
mod window_tests;

#[cfg(test)]
#[path = "overlays_a11y_tests.rs"]
mod a11y_window_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn the_bottom_card_stays_when_the_window_only_moves() {
        let place = |x: f32, width: f32, dark: bool| super::UpdatePlace {
            frame: gpui::Bounds::new(
                gpui::point(gpui::px(x), gpui::px(40.)),
                gpui::size(gpui::px(width), gpui::px(800.)),
            ),
            dark,
            size: (320., 64.),
        };
        let held = |a, b| super::UpdatePlace::holds(a, b);
        assert!(held(
            Some(place(0., 1200., true)),
            Some(place(300., 1200., true))
        ));
        assert!(!held(
            Some(place(0., 1200., true)),
            Some(place(0., 900., true))
        ));
        assert!(!held(
            Some(place(0., 1200., true)),
            Some(place(0., 1200., false))
        ));
        assert!(!held(None, Some(place(0., 1200., true))));
        assert!(!held(Some(place(0., 1200., true)), None));
        assert!(held(None, None));
    }

    use super::*;
    use crate::settings::{Alias, AliasSource};

    fn alias(address: &str, name: &str) -> Alias {
        Alias {
            address: address.into(),
            name: name.into(),
            source: AliasSource::Typed,
            ..Alias::default()
        }
    }

    #[test]
    fn from_lists_each_account_then_its_aliases_then_edit() {
        let accounts = vec![
            (
                "a".to_string(),
                "mira@northwind.studio".to_string(),
                vec![
                    alias("launch@northwind.studio", "Northwind Launch"),
                    alias("hello@northwind.studio", ""),
                ],
            ),
            ("b".to_string(), "mira.kovac@gmail.com".to_string(), vec![]),
        ];
        let choices = from_choices(&accounts);
        let address = |account: &str, alias: Option<(&str, &str)>| FromChoice::Address {
            account: account.into(),
            alias: alias.map(|(address, name)| mail::Person {
                name: name.into(),
                address: address.into(),
            }),
        };
        assert_eq!(
            choices,
            [
                address("a", None),
                address("a", Some(("launch@northwind.studio", "Northwind Launch"))),
                address("a", Some(("hello@northwind.studio", ""))),
                address("b", None),
                FromChoice::Edit,
            ]
        );
        // A hairline before each account but the first, and before Edit.
        let rows: Vec<FromRow> = choices
            .iter()
            .map(|choice| match choice {
                FromChoice::Address { alias: None, .. } => FromRow::Account {
                    email: String::new(),
                    initials: String::new(),
                    photo: None,
                    on: false,
                },
                FromChoice::Address { alias: Some(_), .. } => FromRow::Alias {
                    address: String::new(),
                    name: String::new(),
                    on: false,
                },
                FromChoice::Edit => FromRow::Edit,
            })
            .collect();
        let dividers: Vec<usize> = (0..rows.len())
            .filter(|&i| divider_before(&rows, i))
            .collect();
        assert_eq!(dividers, [3, 4]);
    }

    #[test]
    fn a_rows_menu_stays_while_its_submenu_has_the_keyboard() {
        // The pointer opened the submenu, then a click in it took the keyboard.
        assert!(!closes_unfocused(false, true));
        // Alone, or the submenu itself: they close.
        assert!(closes_unfocused(false, false));
        assert!(closes_unfocused(true, true));
    }
}

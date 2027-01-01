//! The composer: writing a message (new, reply, forward or a draft), floating over the mail,
//! under the conversation it answers or in a window of its own. Its state, its fields and editor, saving it as a draft,
//! and how it is drawn. Sending is in `outgoing.rs`.

use super::*;

/// A point or a size, in window points.
type Xy = (f32, f32);

/// Where something is drawn (x, y, width, height), in window points.
type Area = (f32, f32, f32, f32);

/// What a click on one of an attachment chip's buttons does.
type OnClick = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>;

/// The attachment row's fold: how tall its chips are when every line shows, as last laid
/// out, and the open or fold under way (the height it started from, since when, and whether
/// it is folding). The composer is drawn from `&self`, so these are cells.
#[derive(Default)]
pub(super) struct FilesFold {
    full: std::cell::Cell<f32>,
    moving: std::cell::Cell<Option<(f32, std::time::Instant, bool)>>,
    /// Where the open row is scrolled to, for its fades.
    scroll: gpui::ScrollHandle,
    /// Where it was scrolled to when it began to fold (px, negative down the list): the fold
    /// takes it back to the top on the same curve, so it settles on the first line.
    scroll_from: std::cell::Cell<f32>,
}

/// One line of attachment chips: as tall as a chip.
const FILES_LINE: f32 = 28.;

/// The most the attachment row opens to: three lines and half of the next, which says
/// there is more to scroll to.
const FILES_MAX: f32 = FILES_LINE * 3.5 + 8. * 3.;

/// The space over and under the attachment row's chips.
const FILES_PAD: f32 = 12.;

/// The open composer: two single-line fields and a body made of one field per line.
pub(super) struct Composer {
    /// Tells composers apart while one is still finishing in the background.
    pub(super) serial: u64,
    pub(super) to: Entity<TextInput>,
    pub(super) cc: Entity<TextInput>,
    pub(super) bcc: Entity<TextInput>,
    /// The Cc and Bcc fields are shown (after "Cc Bcc" is pressed, or when they have text).
    pub(super) show_cc: bool,
    /// A reply's To, Cc and Bcc (and From, with a single address) are one row that names
    /// who it goes to.
    pub(super) folded: bool,
    /// The folded recipients row, which Tab stops on while folded.
    pub(super) recipients_pill: FocusHandle,
    /// The fold / unfold arrow on a reply, which Tab stops on.
    pub(super) fold_pill: FocusHandle,
    /// The "Cc Bcc" button.
    pub(super) cc_pill: FocusHandle,
    /// A reply's or forward's Reply / Reply all / Forward switch, which Tab stops on too.
    pub(super) answer_pill: FocusHandle,
    /// Where that switch is, in its window: left and bottom, for its menu opened from the
    /// keyboard.
    pub(super) answer_anchor: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    /// The From account button, a Tab stop when there is an account to change to.
    pub(super) from_focus: FocusHandle,
    /// Finished addresses in To, Cc and Bcc, shown as pills; the fields hold only what is
    /// still being typed.
    pub(super) chips: [Vec<String>; 3],
    /// The addresses Always Bcc put in Bcc for the account it is from (`apply_always_bcc`),
    /// taken out again when From changes to another account.
    pub(super) always_bcc: Vec<String>,
    /// Where a recipient's pill dragged over another's would go: that pill's slot and
    /// place, and the place before which it goes in that slot.
    pub(super) recipient_mark: Option<(usize, usize, usize)>,
    /// Address suggestions under a recipient field.
    pub(super) suggest: Option<Suggest>,
    /// Files picked or dropped in.
    pub(super) files: Vec<mail::OutgoingFile>,
    /// Signed and/or encrypted with the account's S/MIME certificate.
    pub(super) protection: crate::smime::Protection,
    /// The attachment row shows every line of chips, not only the first.
    pub(super) files_open: bool,
    pub(super) files_fold: std::rc::Rc<FilesFold>,
    /// Files already in Gmail: attached to the draft being edited, or to the message being
    /// forwarded. Only the account they are in can read them.
    pub(super) kept: Vec<mail::Attachment>,
    /// The account From is changing to (and the alias of it picked, if one was), while
    /// `kept` is read from the one it is leaving (see `Nimbra::set_compose_account`).
    pub(super) moving_to: Option<(String, Option<mail::Person>)>,
    /// When it is to be sent, from a scheduled draft whose From changed: kept until it is
    /// saved in its new account.
    pub(super) moved_time: Option<i64>,
    /// Counts edits; the draft is saved a moment after the last one.
    pub(super) edits: u64,
    /// The edit count the saved draft has.
    pub(super) saved_edits: u64,
    /// Its last save did not reach its server: kept on this computer, as `local_job`, and
    /// saved again until the server has it (`local_drafts.rs`).
    pub(super) local: bool,
    /// Its draft as this computer has it on disk, and the edit count that has.
    pub(super) local_job: Option<Arc<Job>>,
    pub(super) local_edits: u64,
    /// What to do once the draft is saved.
    pub(super) after_save: Option<After>,
    /// Written in the formatted editor (a web view) rather than the plain line fields.
    pub(super) rich: bool,
    /// The editor's content, as HTML and as plain text.
    pub(super) html: String,
    pub(super) text: String,
    /// `text` as a screen reader is given it (the body's value): made as it is drawn while
    /// one listens, then shared until the text changes, so a frame only counts a reference.
    pub(super) spoken: std::cell::RefCell<Option<SharedString>>,
    /// A screen reader listens in the window it is drawn in (`sync_editor` notes it before
    /// each draw): what only one needs is built only then.
    pub(super) listening: bool,
    /// Inline pasted or reopened draft images keyed by placeholder id (`nimbra-img:<id>`).
    pub(super) inline_images: HashMap<String, crate::paste_media::InlineImage>,
    /// The signature under what is written, kept apart from it: its id (empty for one a
    /// draft was saved with that Settings no longer has) and its cleaned HTML. `None`: no
    /// signature. Only a formatted message has one.
    pub(super) signature: Option<(String, String)>,
    /// The signature changed and the editor still shows the old one.
    pub(super) show_signature: bool,
    /// "Save as template" asks for a name over the composer (`templates.rs`).
    pub(super) template_ask: Option<super::templates::TemplateAsk>,
    /// Content still to be put into the editor.
    pub(super) load: Option<String>,
    /// Whether the message holds what only the editor page can edit (a table, exact sizes),
    /// decided once for what is loaded, never while it is written (`editor_native`).
    #[cfg(target_os = "linux")]
    pub(super) needs_page: Option<bool>,
    /// A template to put in once the editor page made for it has the message.
    #[cfg(target_os = "linux")]
    pub(super) template_next: Option<String>,
    /// Bold, italic, underline, bullets, numbers at the cursor.
    pub(super) format: [bool; 8],
    /// Send (`None`) or Send later (at that time) found something missing: what, shown in the
    /// reminder above the buttons.
    pub(super) forgot: Option<(Forgot, Option<i64>)>,
    /// Send anyway was chosen in that reminder, for the attachment or for the subject: the
    /// next send doesn't ask about it again.
    pub(super) attach_checked: bool,
    pub(super) subject_checked: bool,
    /// Send (`Some(None)`) or Send later (at that time) found variables still to fill in
    /// (`template_variables.rs`), and the reminder above the buttons asks about them.
    pub(super) ask_unfilled: Option<Option<i64>>,
    /// The variables Send anyway let through in that reminder.
    pub(super) sent_unfilled: Vec<String>,
    /// A reply whose message asks for replies somewhere new (`scam::replies_elsewhere`):
    /// its sender, and where it asks replies to go. Said above the buttons while that
    /// address is in To, with a button to reply to the sender instead.
    pub(super) reply_note: Option<(mail::Person, String)>,
    /// That message is warned about in red (`scam`): its sender is no better to reply to,
    /// so there is no such button, and the note is red too and says so.
    pub(super) reply_warned: bool,
    /// Put the keyboard in the message body once the editor shows it.
    pub(super) focus_body: bool,
    pub(super) subject: Entity<TextInput>,
    pub(super) lines: Vec<Entity<TextInput>>,
    pub(super) reply: Option<mail::ReplyTo>,
    /// The message a reply answers (`Source::key`): Reply on it again leaves the reply as
    /// it is. None for a forward.
    pub(super) answering: Option<MessageKey>,
    /// A reply's recipients as Reply and as Reply all fill them in, where the two differ:
    /// the switch between them (`switch_reply`). A forward has it too, for its switch to
    /// offer Reply all.
    pub(super) answer: Option<ReplyChoice>,
    /// The message a reply or forward from the reader answers, which its switch fills it in
    /// from again as another kind of answer (`switch_answer`). None for a new message, a
    /// draft and a forward as an attachment.
    pub(super) answered: Option<Source>,
    /// The conversation a reply or forward answers, by account then thread id: marked done
    /// once it is sent when Settings › Composing says so.
    pub(super) answers: Option<(String, String)>,
    /// A reply's own account and its thread there, once From changed: a reply written from
    /// another account has no thread in it (only its reply headers), and has it again when
    /// From changes back.
    pub(super) reply_home: Option<(String, String)>,
    /// The rows in Drafts it left as its From changed, by thread and account: one is its own
    /// again when From changes back.
    pub(super) left_rows: Vec<ThreadKey>,
    /// The Gmail draft being edited, if this message was saved or opened from Drafts.
    pub(super) draft_id: Option<String>,
    /// The user decided to keep this as a draft: opened from Drafts, or saved with Save
    /// draft (the button, the close question or ⌘S). Closing it then saves without asking;
    /// a draft is deleted with its Delete or Discard buttons. A new message that was only
    /// saved in the background (typing paused) has not been decided on, and still asks.
    pub(super) keep_draft: bool,
    /// Opened from an assistant's conversation: the user may be typing there still, so it
    /// takes no key before they click or Tab into it.
    pub(super) for_assistant: bool,
    /// The thread its row has in Drafts, to show its edits there at once when it is saved;
    /// `listed_new`: a row made up for it until Drafts is listed again (a new draft).
    pub(super) listed_as: Option<String>,
    pub(super) listed_new: bool,
    /// The thread its last save put it in, as Gmail answered (`SavedDraft`): what Drafts
    /// lists it under from then on.
    pub(super) saved_thread: Option<String>,
    /// The messages its saves made, by the provider's id (`SavedDraft::message_id`: Gmail's
    /// message id, an IMAP server's Message-ID header): its
    /// conversation leaves them out while it is open, waits to be sent or is on its way, so
    /// a copy saved before the last edits never shows as if it were the message
    /// (`Nimbra::leave_out_own_drafts`).
    pub(super) saved_messages: Vec<String>,
    /// The ids its draft had before its last save: IMAP gives it another at each one.
    pub(super) past_drafts: Vec<String>,
    /// The threads its draft was in before its last save, likewise (`draft_thread`).
    pub(super) past_threads: Vec<String>,
    /// When it was last known to be in Drafts, in milliseconds since 1970 (opened, or saved
    /// here): a draft gone since then that was sent at or after it went out elsewhere.
    pub(super) in_drafts_at: i64,
    /// When Drafts was last asked whether it still has the draft (`recheck_drafts`).
    pub(super) checked_at: i64,
    /// The message under the composer is about a failed save, and goes with the next one
    /// that works.
    pub(super) save_failed: bool,
    /// Sent, with its time to undo over: it goes once the save that is running ends.
    pub(super) going: bool,
    /// How many times sending it was put off for the save of its draft (`finish_parked`).
    pub(super) put_off: u32,
    /// That it waits for the network was said.
    pub(super) said_waiting: bool,
    /// The account it is written from, when not the one shown (a reply in All inboxes).
    pub(super) account: Option<String>,
    /// The alias of that account it is sent from, with its name (`settings::Alias`);
    /// `None` for the account's own address.
    pub(super) from: Option<mail::Person>,
    /// From was picked by hand in this composer (`set_compose_account`): a switch to a
    /// reply keeps it, instead of the address the message was sent to (`reply_from`).
    pub(super) from_picked: bool,
    /// The earlier message a draft quotes or forwards. Kept out of the editor behind a
    /// "…" toggle and added back when the message is saved or sent.
    pub(super) quoted: Option<String>,
    /// A saved draft's own quote block, as it was in its HTML (`editor::draft_parts`): sent
    /// as it is under what was written, so saving again never rebuilds or repeats it.
    pub(super) quoted_html: Option<String>,
    pub(super) show_quoted: bool,
    pub(super) saving: bool,
    /// What the last save left in Gmail, set by the thread that saved it (for quitting).
    pub(super) saved_as: SavedAs,
    /// The last save succeeded (shown in the footer).
    pub(super) saved: bool,
    /// Fills a window of its own instead of floating over the mail.
    pub(super) full: bool,
    /// The cursor the editor's space shows while the pointer is over a button of its page
    /// ("•••", the signature's handle) or a picture's corner (`EditorEvent::Pointer`).
    pub(super) pointing: Option<gpui::CursorStyle>,
    /// A reply's conversation, under which it is written in the main window's reading
    /// pane while that conversation is open (`Nimbra::compose_docked`); `docked`: it is
    /// there, not floating (the pop-out button).
    pub(super) dock_on: Option<ThreadKey>,
    pub(super) docked: bool,
    /// The message it answers: docked, it is written under it (`Nimbra::reply_place`).
    pub(super) answers_at: Option<reading::Answered>,
    /// The draft it opened from a conversation, as the message shown there: written in its
    /// place (`Nimbra::draft_written`).
    pub(super) writes: Option<reading::Answered>,
    /// Written there, it is to be scrolled into view once drawn (`reveal_in`).
    pub(super) reveal: std::rc::Rc<std::cell::Cell<bool>>,
    /// Where the docked composer was last drawn, for the Send later menu to open by its
    /// button.
    pub(super) dock_rect: std::rc::Rc<std::cell::Cell<Option<Area>>>,
    /// How wide its row of buttons was last drawn (0 before it is): Send later's and
    /// Send's shortcuts show only when they fit (`foot_needs`).
    pub(super) foot_width: std::rc::Rc<std::cell::Cell<f32>>,
    /// Docked, the conversation's column it keeps to: its width and side padding, as last
    /// drawn, for the editor's text to line up with the fields (`compose_view`).
    pub(super) dock_column: std::cell::Cell<Option<(f32, f32)>>,
    /// Top-left corner of the floating card; `None` until it is first laid out, centred.
    pub(super) position: Option<(f32, f32)>,
    pub(super) size: (f32, f32),
    /// An in-progress move or resize: what, where the mouse started, and the card's
    /// position and size at that moment.
    pub(super) grab: Option<(Grab, Xy, Xy, Xy)>,
    pub(super) sending: bool,
    pub(super) error: Option<SharedString>,
    /// OpenPGP: the recipients `error` says have no key to encrypt to, and how far finding
    /// theirs went (`openpgp_keys`'s Find key).
    pub(super) missing_keys: WantedKeys,
    /// The message window it was discarded in, for Undo to bring it back there.
    pub(super) discarded_in: Option<gpui::AnyWindowHandle>,
    /// Writing help on it: the selection, and the card above the message (`ai_compose.rs`).
    pub(super) ai: super::ai_compose::ComposeAi,
    /// Its rows of buttons the arrows walk (the toolbar, the files, the footer).
    pub(super) bars: Bars,
    pub(super) _subscriptions: Vec<gpui::Subscription>,
}

/// An answer asked for before its message was here (`Nimbra::awaits_text`).
pub(super) struct AnswerOnLoad {
    thread: ThreadKey,
    /// Which message it answers: the latest one, when none was read yet.
    message: Option<MessageKey>,
    kind: ComposeKind,
    /// The message window it is asked for in; none in the main window.
    pub(super) here: Option<gpui::AnyWindowHandle>,
    /// The template it starts with (`Nimbra::answer_with`).
    template: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum ComposeKind {
    New,
    Reply,
    ReplyAll,
    Forward,
    /// A forward with the message as it arrived attached as a `.eml`, nothing quoted.
    ForwardAsAttachment,
}

impl ComposeKind {
    fn forwards(self) -> bool {
        matches!(
            self,
            ComposeKind::Forward | ComposeKind::ForwardAsAttachment
        )
    }

    /// What an answer of this kind is to the engine (a new message is none: `Reply`).
    pub(super) fn answer(self) -> nimbra_core::composing::Answer {
        use nimbra_core::composing::Answer;
        match self {
            ComposeKind::Forward => Answer::Forward,
            ComposeKind::ForwardAsAttachment => Answer::ForwardAsAttachment,
            ComposeKind::ReplyAll => Answer::ReplyAll,
            ComposeKind::New | ComposeKind::Reply => Answer::Reply,
        }
    }
}

/// What the mouse is doing to the floating composer.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Grab {
    Move,
    /// Resizing from an edge or corner: which way each side moves (-1 the left or top
    /// edge, 1 the right or bottom one, 0 that axis stays).
    Resize(i8, i8),
}

pub(super) const COMPOSER_MIN: (f32, f32) = (460., 320.);

/// How wide the row of buttons under the message must be to show Send later and Send, with
/// their shortcuts (`keys`: Send later's, if it has one) or without: its padding, the
/// paperclip, `switches` and the bin, the two buttons, and the 8pt gaps between them and
/// what it says.
fn foot_needs(switches: usize, keys: Option<Option<&str>>, icons: f32, side: f32, cx: &App) -> f32 {
    use super::reading::{button_width, key_width};
    let key = |key: Option<&str>| key.map_or(0., |key| key_width(key, cx));
    let later = button_width(&t!("compose-send-later"), cx) + key(keys.flatten());
    let send = button_width(&t!("compose-send"), cx) + key(keys.map(|_| "⌘↵"));
    let items = 6 + switches;
    icons + side + 30. * (3 + switches) as f32 + later + send + 8. * (items - 1) as f32
}

/// A docked composer narrower than this has Reply and Cc Bcc under the recipients.
const NARROW_DOCK: f32 = 420.;

/// The least the row of buttons leaves for what it says, to show its shortcuts too.
const FOOT_STATUS: f32 = 40.;

/// The room a field's label has, in design points: as wide as the widest of them, in a longer
/// language, so no word is broken and the fields still line up.
fn label_column(cx: &App) -> f32 {
    [
        t!("compose-from"),
        t!("compose-to"),
        t!("compose-cc"),
        t!("compose-bcc"),
        t!("compose-subject"),
    ]
    .iter()
    .map(|label| (text_width(label, 13., crate::theme::SANS, cx) + 1.).ceil())
    .fold(56., f32::max)
}

/// Scrolls `scroll` as little as brings `bounds`, something in it, into view: all of it
/// where it fits, else its top.
fn reveal_in(scroll: &gpui::ScrollHandle, bounds: gpui::Bounds<gpui::Pixels>, window: &mut Window) {
    let view = scroll.bounds();
    let above = bounds.origin.y - view.origin.y;
    let below = bounds.bottom() - view.bottom();
    let shift = if above < gpui::px(0.) {
        above
    } else {
        below.min(above).max(gpui::px(0.))
    };
    if shift != gpui::px(0.) {
        let mut offset = scroll.offset();
        offset.y -= shift;
        scroll.set_offset(offset);
        window.refresh();
    }
}

/// The least the body keeps to write in, however short the card: From to Subject scroll
/// before it gets less.
const BODY_MIN: f32 = 64.;

/// What the editor's page was last styled for: dark, full page, the colours (custom ones
/// change without the set changing), and docked, the column it keeps to (width, side
/// padding).
pub(super) type EditorLook = (bool, bool, [Hsla; 10], Option<(f32, f32)>, f32);

/// A recipient's pill dragged from one of To, Cc and Bcc (`from`, its slot) to another.
#[derive(Clone)]
pub(super) struct DraggedRecipient {
    from: usize,
    address: String,
    /// Its pill, which its card is.
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedRecipient {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        _: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        let t = Theme::of(self.dark);
        crate::glide::lifted((self.look)(), None, 12., pose.lift, &t)
    }
}

/// A recipient's pill: their picture and address (the field adds its ×).
fn recipient_pill(t: &Theme, face: AnyElement, address: &str) -> Div {
    div()
        .flex()
        .items_center()
        // Never wider than its field's room: a long address ends in … rather than running
        // under what sits beside the field (Reply, Cc Bcc).
        .max_w_full()
        .min_w(dp(0.))
        .gap(dp(4.))
        .pl(dp(2.))
        // Its × has the same room on its right as over and under it.
        .pr(dp(2.))
        .py(dp(1.))
        .rounded_full()
        .bg(t.hover)
        .border_1()
        .border_color(t.border_strong)
        // Its own colour: its card, dragged over everything, has no field to take it from.
        .text_color(t.text)
        .text_size(dp(13.))
        .child(div().flex_none().mr(dp(1.)).child(face))
        .child(
            div()
                .min_w(dp(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(short(address, 34)),
        )
}

/// Moves `address` from recipient slot `from` to `to` (0 To, 1 Cc, 2 Bcc), before the
/// pill at `at` there (counted before the move) or, from another slot, at the end, unless
/// that slot has it already. False when nothing changes.
fn move_chip(
    chips: &mut [Vec<String>; 3],
    from: usize,
    address: &str,
    to: usize,
    at: Option<usize>,
) -> bool {
    if from > 2 || to > 2 {
        return false;
    }
    let Some(was) = chips[from]
        .iter()
        .position(|c| c.eq_ignore_ascii_case(address))
    else {
        return false;
    };
    let mut at = match at {
        Some(at) => at.min(chips[to].len()),
        // Dropped in its own field on no place: it stays where it is.
        None if from == to => return false,
        None => chips[to].len(),
    };
    if from == to {
        if at == was || at == was + 1 {
            return false;
        }
        if at > was {
            at -= 1;
        }
    }
    let chip = chips[from].remove(was);
    if from == to || !chips[to].iter().any(|c| c.eq_ignore_ascii_case(&chip)) {
        chips[to].insert(at, chip);
    }
    true
}

/// How tall a docked composer is in a window this tall: at least its fields, a few lines
/// and its footer, and never so tall that the conversation above it has no room.
fn dock_height(height: f32, window: f32) -> f32 {
    height.min(window - 240.).max(300.)
}

/// Address suggestions for one recipient field.
pub(super) struct Suggest {
    pub(super) field: Field,
    pub(super) people: Vec<mail::Person>,
    pub(super) selected: usize,
}

/// Something to do once a composer's draft is saved.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum After {
    /// Send it at this time (milliseconds since the epoch).
    Schedule(i64),
}

/// How the ids of rows made up for new drafts start (`show_in_drafts`): never a
/// provider's thread id.
pub(super) const MADE_UP: &str = "nimbra-draft-";

/// Whether two subjects are the same as shown: no subject at all and Gmail's
/// "(no subject)" are one.
fn same_subject(a: &str, b: &str) -> bool {
    let plain = |s: &str| {
        let s = s.trim();
        if s.eq_ignore_ascii_case("(no subject)") {
            String::new()
        } else {
            s.to_string()
        }
    };
    plain(a) == plain(b)
}

/// Moves the rows of thread `old` of `account` (rows name their account when it is not
/// `shown`) to thread `new`, in place. One of them, as it is now.
fn rethread<'a>(
    rows: impl Iterator<Item = &'a mut Mail>,
    shown: &str,
    account: &str,
    old: &str,
    new: &str,
) -> Option<Mail> {
    let mut moved = None;
    for mail in rows
        .filter(|m| m.id.as_deref() == Some(old))
        .filter(|m| m.account.as_deref().unwrap_or(shown) == account)
    {
        mail.id = Some(new.to_string());
        moved.get_or_insert_with(|| mail.clone());
    }
    moved
}

/// Whether a row's thread id is one made up for a new draft: never sent to the provider.
pub(super) fn made_up(id: &str) -> bool {
    id.starts_with(MADE_UP)
}

/// How the Message-ID of a draft's row in Drafts starts while it shows its composer's
/// content instead of the server's (`show_in_drafts`): never a real one.
const STANDS_IN: &str = "nimbra-stands-in:";

/// Whether this message is a draft's row in Drafts showing what its composer had when it
/// was closed or saved (`show_in_drafts`), not yet read from the server: read once its save
/// is answered (`load_selected`), never kept as it is (`outgoing::kept_row`).
pub(super) fn stands_in(header: &crate::data::Header) -> bool {
    header.message_id.starts_with(STANDS_IN)
}

/// How many hand-overs of a view standing in are kept for the reader's next frame
/// (`Nimbra::stood_in`).
const STOOD_IN: usize = 8;

/// Gmail gave a draft that was just saved a new message, so asking for it by what was
/// listed can be answered "not found" for a moment.
#[derive(Debug)]
pub(super) struct StillSaving;

impl std::fmt::Display for StillSaving {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!("compose-still-saving"))
    }
}

impl std::error::Error for StillSaving {}

/// A draft asked for right after a save: `call`, and once more after `wait` if the answer
/// was "not found" (`gone`), as its new message may not have been listed yet. Not found
/// twice, it is `StillSaving` rather than the server's own words. Blocking.
pub(super) fn once_more<T>(
    mut call: impl FnMut() -> anyhow::Result<T>,
    gone: impl Fn(&anyhow::Error) -> bool,
    wait: impl FnOnce(),
) -> anyhow::Result<T> {
    match call() {
        Err(error) if gone(&error) => {
            wait();
            call().map_err(|error| {
                if gone(&error) {
                    StillSaving.into()
                } else {
                    error
                }
            })
        }
        answer => answer,
    }
}

/// How long a draft fetched ahead is opened as it is.
const READY_FOR_MS: i64 = 60_000;

/// Whether a draft fetched ahead at `at` is still opened as it is. The clock on the wall: a
/// computer that slept did not hear of a change.
fn ready_still(at: i64) -> bool {
    (0..READY_FOR_MS).contains(&(now_ms() - at))
}

/// Whether one message of `mail`'s conversation is a draft. The drafts of messages still
/// being written are not among them (`leave_out_own_drafts`).
fn shows_one_draft(mail: &Mail) -> bool {
    let headers = std::iter::once(&mail.header).chain(mail.earlier.iter().map(|e| &e.header));
    headers.filter(|h| h.draft && h.bin.is_none()).count() == 1
}

/// How many drafts saved this session are opened by their id (`saved_drafts`).
const SAVED_DRAFTS_KEPT: usize = 256;

/// How long a draft asked for just after a save waits before it is asked for again.
/// The tests' servers are in memory: what they have not now, they will not have later.
const ONCE_MORE_AFTER: Duration = Duration::from_millis(if cfg!(test) { 0 } else { 1500 });

/// Reply or Reply all, for a reply being written (`Composer::answer`).
pub(super) struct ReplyChoice {
    /// The addresses Reply all fills in, by field (To, Cc, Bcc).
    all: [Vec<String>; 3],
    /// It is a reply to all now.
    pub(super) to_all: bool,
    /// The addresses Reply all put in that the message did not have: going back to Reply
    /// takes out these alone, never one typed in.
    added: Vec<String>,
}

impl ReplyChoice {
    /// The choice for a reply that Reply and Reply all fill in with `reply` and `all`; none
    /// where they fill in the same addresses.
    fn new(reply: [Vec<String>; 3], all: [Vec<String>; 3], to_all: bool) -> Option<Self> {
        let has = |list: &[Vec<String>; 3], address: &str| {
            list.iter()
                .flatten()
                .any(|a| a.eq_ignore_ascii_case(address))
        };
        let more: Vec<String> = all
            .iter()
            .flatten()
            .filter(|a| !has(&reply, a))
            .cloned()
            .collect();
        if more.is_empty() && reply.iter().flatten().all(|a| has(&all, a)) {
            return None;
        }
        Some(ReplyChoice {
            all,
            to_all,
            added: if to_all { more } else { Vec::new() },
        })
    }
}

/// The icon and name of a kind of answer, on the composer's switch and in its menu.
pub(super) fn answer_label(kind: ComposeKind) -> (&'static str, SharedString) {
    match kind {
        ComposeKind::ReplyAll => ("reply-all", t!("compose-answer-reply-all")),
        ComposeKind::Forward => ("forward", t!("compose-answer-forward")),
        _ => ("reply", t!("compose-answer-reply")),
    }
}

/// A message put away for another one opened in its window (`replace_compose`).
pub(super) struct Replaced {
    pub(super) serial: u64,
    /// Its window: `None` for the main window.
    desk: Option<gpui::AnyWindowHandle>,
    /// Its composer, once closing let it go (saved, and not kept for Edit draft).
    pub(super) kept: Option<Composer>,
}

/// A draft to list in Drafts as it was written here, before its server lists it
/// (`Nimbra::list_draft`).
pub(super) struct ListedDraft {
    pub(super) serial: u64,
    /// Its row there, and whether that is made up for it.
    pub(super) id: String,
    pub(super) account: String,
    pub(super) new: bool,
    /// A reply shown in its conversation as well.
    pub(super) in_conversation: bool,
    /// Saved already, with nothing more to save.
    pub(super) confirmed: bool,
    /// The files on it that its server has.
    pub(super) kept: Vec<mail::Attachment>,
}

/// What Close does with a composer's message (`close_compose`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum OnClose {
    /// Edits not saved yet: saved to Drafts now.
    Save,
    /// Saved already as typing paused: shown in Drafts now.
    Show,
    /// A draft from Drafts, its edits saved since it opened: its row there brought up to date.
    Update,
    /// A draft saved before and erased since: discarded, with Undo. Saved empty, it would
    /// stay in Drafts with nothing in it; not saved, with the text that was erased.
    Discard,
    /// Nothing to keep: a message as it opened (a reply's or forward's filled-in fields, a
    /// draft as it is in Drafts), or one emptied again.
    Drop,
}

/// A composer that is off screen but still has work to finish.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Parked {
    /// Closed; kept until its last edits are saved.
    Closing,
    /// Sent, waiting out the undo delay.
    Sending,
    /// Being sent now; brought back if sending fails.
    InFlight,
    /// Discarded, waiting out the undo delay before its draft is deleted.
    Discarded,
}

/// Who has a draft here (`Nimbra::draft_holder`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum DraftHolder {
    /// A composer open in this window; `None`: the main one.
    Window(Option<gpui::AnyWindowHandle>),
    /// A composer closed or discarded whose last save, or delete, is not over.
    Closed,
    /// A message sent from it: waiting out Undo or for the connection, or on its way.
    Sending,
}

/// The window of a composer already open comes forward; `None`, the main one, is where it
/// was asked for.
fn bring_forward(window: Option<gpui::AnyWindowHandle>, cx: &mut App) {
    if let Some(window) = window {
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, _| window.activate_window())
                .ok();
        });
    }
}

impl Composer {
    pub(super) fn input(&self, field: Field) -> Option<Entity<TextInput>> {
        match field {
            Field::To => Some(self.to.clone()),
            Field::Cc => Some(self.cc.clone()),
            Field::Bcc => Some(self.bcc.clone()),
            Field::Subject => Some(self.subject.clone()),
            Field::Line(index) => self.lines.get(index).cloned(),
        }
    }

    /// Whether Cc and Bcc are both empty, so that hiding them hides nobody.
    fn cc_empty(&self, cx: &App) -> bool {
        self.chips[1].is_empty()
            && self.chips[2].is_empty()
            && self.cc.read(cx).text().trim().is_empty()
            && self.bcc.read(cx).text().trim().is_empty()
    }

    /// Where a recipient field keeps its pills.
    pub(super) fn slot(field: Field) -> Option<usize> {
        match field {
            Field::To => Some(0),
            Field::Cc => Some(1),
            Field::Bcc => Some(2),
            _ => None,
        }
    }

    /// A recipient field's pills and typed text, as one comma-separated list.
    pub(super) fn recipients(&self, field: Field, cx: &App) -> String {
        let (Some(slot), Some(input)) = (Self::slot(field), self.input(field)) else {
            return String::new();
        };
        let typed = input.read(cx).text();
        self.chips[slot]
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(typed.trim()).filter(|t| !t.is_empty()))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Turns the finished addresses typed in a recipient field into pills. `all` also takes
    /// the part after the last comma (on Tab, Enter, or when filled in by the app). Anything
    /// that is not a valid address stays as text, to be corrected.
    pub(super) fn chipify(&mut self, field: Field, all: bool, cx: &mut App) {
        let (Some(slot), Some(input)) = (Self::slot(field), self.input(field)) else {
            return;
        };
        let text = input.read(cx).text();
        let mut parts: Vec<&str> = text.split([',', ';']).collect();
        let last = if all { "" } else { parts.pop().unwrap_or("") };
        let mut keep: Vec<String> = Vec::new();
        for part in parts {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match mail::addresses(part) {
                Ok(found) if !found.is_empty() => {
                    for address in found {
                        if !self.chips[slot]
                            .iter()
                            .any(|c| c.eq_ignore_ascii_case(&address))
                        {
                            self.chips[slot].push(address);
                        }
                    }
                }
                _ => keep.push(part.to_string()),
            }
        }
        let mut rest = keep.join(", ");
        if !last.trim().is_empty() {
            if !rest.is_empty() {
                rest.push_str(", ");
            }
            rest.push_str(last.trim_start());
        }
        if rest != text {
            input.update(cx, |input, cx| input.set(rest, usize::MAX, cx));
        }
        self.sync_placeholder(field, cx);
    }

    /// Adds who the message is not to yet, as a pill or still typed: `lists` for To, Cc and
    /// Bcc. Cc and Bcc show when one of them gets someone. Returns who it added.
    pub(super) fn add_recipients(&mut self, lists: [&[String]; 3], cx: &mut App) -> Vec<String> {
        let fields = [Field::To, Field::Cc, Field::Bcc];
        // Turn valid typed addresses into pills first so newly added recipients land after
        // what the user already typed (and `{{to_*}}` variables keep the typed first person).
        for field in fields {
            self.chipify(field, true, cx);
        }
        let mut present: std::collections::HashSet<String> = fields
            .iter()
            .flat_map(|field| {
                self.recipients(*field, cx)
                    .split([',', ';'])
                    .map(|a| mail::address_of(a.trim()).to_lowercase())
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut added = Vec::new();
        for (slot, list) in lists.into_iter().enumerate() {
            for address in list {
                let bare = mail::address_of(address.trim());
                if bare.is_empty() {
                    continue;
                }
                if present.insert(bare.to_lowercase()) {
                    self.chips[slot].push(bare.clone());
                    self.show_cc |= slot > 0;
                    added.push(bare);
                }
            }
        }
        if !added.is_empty() {
            self.folded = false;
        }
        for field in fields {
            self.sync_placeholder(field, cx);
        }
        added
    }

    /// Whether this composer is a reply whose address fields can fold into one row.
    pub(super) fn can_fold(&self) -> bool {
        self.reply.is_some()
            || matches!(
                self.answer_kind(),
                Some(ComposeKind::Reply | ComposeKind::ReplyAll)
            )
    }

    /// The To field's hint shows only while it has no pills.
    pub(super) fn sync_placeholder(&self, field: Field, cx: &mut App) {
        if let (Field::To, Some(input)) = (field, self.input(field)) {
            let hint = if self.chips[0].is_empty() {
                "name@example.com"
            } else {
                ""
            };
            input.update(cx, |input, cx| input.set_placeholder(hint, cx));
        }
    }

    /// The signature's HTML, when the message has one.
    pub(super) fn signature_html(&self) -> Option<&str> {
        self.signature
            .as_ref()
            .map(|(_, html)| html.as_str())
            .filter(|_| self.rich)
    }

    /// The thread its draft is in, as far as it knows: where a message sent from it
    /// elsewhere shows up.
    pub(super) fn draft_thread(&self) -> Option<String> {
        self.saved_thread
            .clone()
            .or_else(|| self.listed_as.clone().filter(|_| !self.listed_new))
            .or_else(|| self.reply.as_ref().map(|r| r.thread_id.clone()))
            .filter(|t| !t.is_empty())
    }

    /// Whether the draft `id` is its own, as it is now or as it was before its last saves.
    pub(super) fn has_draft(&self, id: &str) -> bool {
        self.draft_id.as_deref() == Some(id) || self.past_drafts.iter().any(|past| past == id)
    }

    /// Total bytes already used by attachments and referenced inline images.
    pub(super) fn used_attachment_bytes(&self) -> u64 {
        self.files
            .iter()
            .map(|f| f.bytes.len() as u64)
            .sum::<u64>()
            .saturating_add(self.kept.iter().map(|a| a.size).sum::<u64>())
            .saturating_add(crate::paste_media::referenced_image_bytes(
                &self.html,
                &self.inline_images,
            ))
    }

    /// The message as it would be saved or sent.
    pub(super) fn outgoing(&self, cx: &App) -> mail::Outgoing {
        let html = self.rich.then(|| {
            let written = crate::paste_media::expand_inline_images(&self.html, &self.inline_images);
            match &self.quoted_html {
                Some(quote) => {
                    crate::editor::message_html_quoting(&written, self.signature_html(), quote)
                }
                None => crate::editor::message_html(
                    &written,
                    self.signature_html(),
                    self.quoted.as_deref(),
                ),
            }
        });
        mail::Outgoing {
            to: self.recipients(Field::To, cx),
            cc: self.recipients(Field::Cc, cx),
            bcc: self.recipients(Field::Bcc, cx),
            subject: self.subject.read(cx).text(),
            body: self.body(cx),
            html,
            files: self.files.clone(),
            kept: self.kept.clone(),
            reply: self.reply.clone(),
            from: self.from.clone(),
            // Filled in as it goes (`sent_as`).
            reply_to: None,
            protection: self.protection,
        }
    }

    /// Asks before it goes when something was forgotten: true, with what it is kept for the
    /// reminder (`forgot`). Send anyway lets the next try through. `remind` is Settings ›
    /// Composing › Attachment reminder.
    pub(super) fn forgot_something(&mut self, remind: bool, at: Option<i64>, cx: &App) -> bool {
        self.forgot = if self.forgot_subject(cx) {
            Some((Forgot::Subject, at))
        } else {
            self.forgot_attachment(remind, cx)
                .map(|word| (Forgot::Attachment(word), at))
        };
        if self.forgot.is_none() {
            // It goes: should it come back (Undo), it is looked at anew.
            (self.attach_checked, self.subject_checked) = (false, false);
        }
        self.forgot.is_some()
    }

    /// A new message or a forward has no subject. A reply keeps the one of the message it
    /// answers, which may have none.
    fn forgot_subject(&self, cx: &App) -> bool {
        !self.subject_checked
            && self.reply.is_none()
            && self.subject.read(cx).text().trim().is_empty()
    }

    /// The word that mentions an attachment, when nothing is attached.
    fn forgot_attachment(&self, remind: bool, cx: &App) -> Option<String> {
        if self.attach_checked || !remind || !self.files.is_empty() || !self.kept.is_empty() {
            return None;
        }
        // Only what was typed: a signature or a quoted message that speaks of attachments
        // (a disclaimer) must not ask on every send.
        mentions_attachment(&self.typed(cx))
    }

    /// The reminder to show: gone once what was missing is there.
    fn still_forgot(&self, cx: &App) -> Option<(Forgot, Option<i64>)> {
        self.forgot.clone().filter(|(what, _)| match what {
            Forgot::Subject => self.forgot_subject(cx),
            Forgot::Attachment(_) => self.files.is_empty() && self.kept.is_empty(),
        })
    }

    /// Which answer it is, for its switch: Reply, Reply all or Forward. None for one with
    /// no switch (`answered`).
    pub(super) fn answer_kind(&self) -> Option<ComposeKind> {
        self.answered.as_ref()?;
        Some(if self.answering.is_none() {
            ComposeKind::Forward
        } else if self.answer.as_ref().is_some_and(|a| a.to_all) {
            ComposeKind::ReplyAll
        } else {
            ComposeKind::Reply
        })
    }

    /// What its switch offers: Reply all only where it goes to more people than Reply.
    pub(super) fn answer_kinds(&self) -> Vec<ComposeKind> {
        let mut kinds = vec![ComposeKind::Reply];
        if self.answer.is_some() {
            kinds.push(ComposeKind::ReplyAll);
        }
        kinds.push(ComposeKind::Forward);
        kinds
    }

    /// The quote block as it is sent (`outgoing`), which the editor shows and edits.
    pub(super) fn quote_block(&self) -> Option<String> {
        self.quoted_html.clone().or_else(|| {
            let html = crate::editor::message_html("", None, self.quoted.as_deref());
            crate::editor::draft_parts(&html).map(|(_, quote)| quote)
        })
    }

    /// Anything typed, pasted or attached.
    pub(super) fn has_content(&self, cx: &App) -> bool {
        (self.rich
            && (!self.text.trim().is_empty() || crate::paste_media::has_inline_images(&self.html)))
            || self.chips.iter().any(|c| !c.is_empty())
            || !self.files.is_empty()
            || !self.kept.is_empty()
            || [&self.to, &self.cc, &self.bcc, &self.subject]
                .iter()
                // The plain lines only where they are what is written: beside the editor
                // they keep the text a draft opened with (`edit_draft`), erased or not.
                .chain(
                    self.lines
                        .iter()
                        .filter(|_| !self.rich)
                        .collect::<Vec<_>>()
                        .iter(),
                )
                .any(|input| !input.read(cx).text().trim().is_empty())
    }

    pub(super) fn dirty(&self) -> bool {
        self.edits != self.saved_edits
    }

    /// Its server has it, or its account is gone: nothing of it is kept on this computer.
    pub(super) fn forget_local(&mut self) {
        self.local = false;
        self.drop_local_copy();
    }

    /// Lets go of the copy of its draft on this computer: sent or discarded, which Undo can
    /// still take back (`unpark` writes it down again). The job stays known while a save of
    /// it is on its way, whose answer is this composer's (`local_went`).
    pub(super) fn drop_local_copy(&mut self) {
        if let Some(job) = &self.local_job {
            job.forget();
        }
        if !self.saving {
            self.local_job = None;
        }
    }

    /// Whether what is written, all of it, is on this computer's disk for want of its server.
    fn saved_locally(&self) -> bool {
        self.local
            && self.local_edits == self.edits
            && self.local_job.as_ref().is_some_and(|job| job.kept())
    }

    /// The conversation it was opened in, a draft written in its place there.
    fn written_in(&self) -> Option<ThreadKey> {
        self.dock_on.clone().filter(|_| self.writes.is_some())
    }

    /// What Close does with it: the one rule for whether closing keeps it in Drafts.
    pub(super) fn on_close(&self, cx: &App) -> OnClose {
        let erased = self.dirty() && !self.sending && !self.has_content(cx);
        if erased && (self.draft_id.is_some() || self.saving || self.local_job.is_some()) {
            OnClose::Discard
        } else if self.saving || (self.dirty() && self.has_content(cx)) {
            OnClose::Save
        } else if self.draft_id.is_some() && self.listed_as.is_none() {
            OnClose::Show
        } else if self.draft_id.is_some()
            && self.saved_edits > 0
            && !self.listed_new
            && self.listed_as.is_some()
        {
            OnClose::Update
        } else {
            OnClose::Drop
        }
    }

    /// A save or send failed as the forwarded message is no longer on the server
    /// (`mail::ForwardedGone`): the files read from there are taken off, all of them, as
    /// the error does not say which one is gone. Then it saves and sends without them, and
    /// it says why. False when there were none to take off.
    pub(super) fn drop_forwarded_files(&mut self) -> bool {
        if self.kept.is_empty() {
            return false;
        }
        self.kept.clear();
        self.edits += 1;
        self.error = Some(t!("compose-forwarded-gone"));
        self.save_failed = false;
        true
    }

    /// What was typed, without the signature or the quoted earlier message.
    pub(super) fn typed(&self, cx: &App) -> String {
        if self.rich {
            self.text.trim_end().to_string()
        } else {
            self.lines
                .iter()
                .map(|line| line.read(cx).text())
                .collect::<Vec<_>>()
                .join("\n")
        }
    }

    /// Whether the message itself has words. The signature and the quoted message don't
    /// count, nor does a picture alone: writing help has nothing to change there yet.
    pub(super) fn written(&self, cx: &App) -> bool {
        !self.typed(cx).trim().is_empty()
    }

    /// The whole message text: the edited lines, the signature after the usual "-- "
    /// line, then the quoted earlier message.
    pub(super) fn body(&self, cx: &App) -> String {
        let mut body = self.typed(cx);
        if let Some(signature) = self.signature_html() {
            let text = crate::signature::to_text(signature);
            if !text.is_empty() {
                body.push_str("\n\n-- \n");
                body.push_str(&text);
            }
        }
        if let Some(quoted) = &self.quoted {
            body.push_str("\n\n");
            body.push_str(quoted);
        }
        body
    }
}

/// Which composer field an event came from.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    To,
    Cc,
    Bcc,
    Subject,
    Line(usize),
}

actions!(
    compose_pill,
    [
        /// Tab on the "Cc Bcc" button (or From, or Reply / Reply all): the next place in the
        /// composer.
        PillNext,
        /// Shift-Tab on it: the place before.
        PillPrev,
        /// Space or Return on it: show Cc and Bcc and go into Cc (From and Reply / Reply
        /// all: open its menu).
        PillOpen,
        /// ← on a button of the toolbar, the files or the footer: the one before.
        BarLeft,
        /// →: the next one.
        BarRight,
        /// ⌫ or ⌦ on an attached file's button: the file comes off.
        BarRemove,
    ]
);

/// The composer's rows of buttons that are one Tab stop each, the arrows going along them
/// (as a toolbar does for a screen reader): Return or Space presses the one the keys are on,
/// as a click (GPUI clicks a focused element on either).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Bar {
    Toolbar,
    Files,
    Footer,
}

impl Bar {
    fn stop(self) -> Stop {
        match self {
            Bar::Toolbar => Stop::Toolbar,
            Bar::Files => Stop::Files,
            Bar::Footer => Stop::Footer,
        }
    }
}

/// Each bar's buttons, kept from one frame to the next: their focus handles by key, their
/// order as last drawn, and the one the keys were last on.
#[derive(Default)]
pub(super) struct Bars {
    handles: std::cell::RefCell<HashMap<(Bar, usize), FocusHandle>>,
    order: std::cell::RefCell<HashMap<Bar, Vec<usize>>>,
    lit: std::cell::RefCell<HashMap<Bar, usize>>,
}

impl Bars {
    /// A new frame: the bars are listed again as they are drawn.
    fn begin(&self) {
        self.order.borrow_mut().clear();
    }

    /// The button `key` of `bar`, drawn now: its focus handle.
    fn drawn(&self, bar: Bar, key: usize, cx: &App) -> FocusHandle {
        self.order.borrow_mut().entry(bar).or_default().push(key);
        self.handles
            .borrow_mut()
            .entry((bar, key))
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }

    /// Whether `bar` has a button now.
    pub(super) fn has(&self, bar: Bar) -> bool {
        self.order
            .borrow()
            .get(&bar)
            .is_some_and(|keys| !keys.is_empty())
    }

    /// The button of `bar` the keys go to: the one they were last on, or its first.
    fn lit_handle(&self, bar: Bar) -> Option<FocusHandle> {
        let order = self.order.borrow();
        let keys = order.get(&bar)?;
        let lit = self.lit.borrow().get(&bar).copied();
        let key = lit.filter(|k| keys.contains(k)).or(keys.first().copied())?;
        self.handles.borrow().get(&(bar, key)).cloned()
    }

    /// Whether one of `bar`'s buttons has the focus.
    fn holds(&self, bar: Bar, window: &Window) -> bool {
        self.handles
            .borrow()
            .iter()
            .any(|((b, _), handle)| *b == bar && handle.is_focused(window))
    }

    /// The focus handle of `bar`'s button `key`, once drawn.
    #[cfg(test)]
    pub(super) fn handle_of(&self, bar: Bar, key: usize) -> Option<FocusHandle> {
        self.handles.borrow().get(&(bar, key)).cloned()
    }

    /// The button `by` along from `key` in `bar` (round from the end), now lit.
    fn step(&self, bar: Bar, key: usize, by: isize) -> Option<FocusHandle> {
        let next = {
            let order = self.order.borrow();
            let keys = order.get(&bar)?;
            let at = keys.iter().position(|k| *k == key)? as isize;
            keys[(at + by).rem_euclid(keys.len() as isize) as usize]
        };
        self.lit.borrow_mut().insert(bar, next);
        self.handles.borrow().get(&(bar, next)).cloned()
    }
}

/// The keys of the composer's "Cc Bcc", Reply / Reply all and From buttons. In their own
/// context, the deepest there, so they win over the app's (Space pages the reader).
pub(crate) fn pill_bindings() -> Vec<gpui::KeyBinding> {
    let mut keys = Vec::new();
    for context in [Some("ComposePill"), Some("ComposeFrom")] {
        keys.extend([
            gpui::KeyBinding::new("tab", PillNext, context),
            gpui::KeyBinding::new("shift-tab", PillPrev, context),
            gpui::KeyBinding::new("space", PillOpen, context),
            gpui::KeyBinding::new("enter", PillOpen, context),
        ]);
    }
    // A row of buttons: Tab leaves it, the arrows go along it (Return and Space click).
    let bar = Some("ComposeBar");
    keys.extend([
        gpui::KeyBinding::new("tab", PillNext, bar),
        gpui::KeyBinding::new("shift-tab", PillPrev, bar),
        gpui::KeyBinding::new("left", BarLeft, bar),
        gpui::KeyBinding::new("right", BarRight, bar),
        gpui::KeyBinding::new("backspace", BarRemove, bar),
        gpui::KeyBinding::new("delete", BarRemove, bar),
    ]);
    // From is a pop-up button: ↑ and ↓ open its menu too, as on the Mac.
    keys.push(gpui::KeyBinding::new("down", PillOpen, Some("ComposeFrom")));
    keys.push(gpui::KeyBinding::new("up", PillOpen, Some("ComposeFrom")));
    keys
}

/// A place the keyboard can be in the composer, in the order Tab walks them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Stop {
    /// The From account button, when there is another account to send from.
    From,
    /// The folded recipients row, while a reply's address fields are folded.
    Recipients,
    To,
    /// The Reply / Reply all switch, on a reply that has one.
    Answer,
    /// The fold / unfold arrow on a reply.
    Fold,
    /// The "Cc Bcc" button, while the two fields are hidden. Tab goes past it (it has its own
    /// shortcut, `toggle-cc-bcc`), and on from it once a click has the keyboard there.
    ShowCc,
    Cc,
    Bcc,
    Subject,
    /// The formatting toolbar over the message: one stop, ← and → along its buttons.
    Toolbar,
    Body,
    /// The attached files' buttons: ← and → along them, ⌫ takes a file off.
    Files,
    /// The footer's buttons (Attach, Discard, Send later, Send): ← and → along them.
    Footer,
}

/// What the Tab order depends on.
#[derive(Clone, Copy, Default)]
pub(super) struct Places {
    /// From can change (more than one account).
    pub(super) from: bool,
    /// The reply's address fields are folded into one row.
    pub(super) folded: bool,
    /// The reply has a fold / unfold arrow.
    pub(super) fold: bool,
    /// The Cc and Bcc fields are shown.
    pub(super) cc: bool,
    /// The reply has a Reply / Reply all switch.
    pub(super) answer: bool,
    /// The formatting toolbar shows (a rich message), and files are attached: with the
    /// footer, rows of buttons Tab stops on (`Bar`).
    pub(super) toolbar: bool,
    /// The toolbar comes after the message, not before it: with Nimbra's own editor, Tab in
    /// Subject goes straight to the text.
    pub(super) toolbar_after: bool,
    pub(super) files: bool,
    pub(super) footer: bool,
}

impl Stop {
    /// Every place in order. `buttons` false leaves From and Reply / Reply all out:
    /// Return and the arrows go field to field.
    fn order(places: Places, buttons: bool) -> Vec<Stop> {
        let folded_buttons = buttons && places.folded;
        [
            (Stop::From, buttons && places.from),
            (Stop::Fold, buttons && places.fold && !places.folded),
            (Stop::Recipients, folded_buttons),
            (Stop::To, !folded_buttons),
            (Stop::Answer, buttons && places.answer),
            (Stop::Fold, buttons && places.fold && places.folded),
            (Stop::Cc, places.cc && !places.folded),
            (Stop::Bcc, places.cc && !places.folded),
            (Stop::Subject, true),
            (
                Stop::Toolbar,
                buttons && places.toolbar && !places.toolbar_after,
            ),
            (Stop::Body, true),
            (
                Stop::Toolbar,
                buttons && places.toolbar && places.toolbar_after,
            ),
            (Stop::Files, buttons && places.files),
            (Stop::Footer, buttons && places.footer),
        ]
        .into_iter()
        .filter_map(|(stop, shown)| shown.then_some(stop))
        .collect()
    }

    /// The place `by` steps from this one (1 next, -1 before), round from the end to the
    /// start. A place not in the order (the "Cc Bcc" button) counts
    /// from To.
    pub(super) fn step(self, places: Places, buttons: bool, by: isize) -> Stop {
        let order = Self::order(places, buttons);
        let at = order
            .iter()
            .position(|s| *s == self)
            .or_else(|| order.iter().position(|s| *s == Stop::To))
            .unwrap_or(0) as isize;
        let n = order.len() as isize;
        order[(at + by).rem_euclid(n) as usize]
    }

    fn of(field: Field) -> Stop {
        match field {
            Field::To => Stop::To,
            Field::Cc => Stop::Cc,
            Field::Bcc => Stop::Bcc,
            Field::Subject => Stop::Subject,
            Field::Line(_) => Stop::Body,
        }
    }
}

impl Nimbra {
    pub(super) fn new_field(
        &mut self,
        field: Field,
        placeholder: &str,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, gpui::Subscription) {
        let t = self.theme();
        let placeholder = placeholder.to_string();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(cx, &placeholder, t.faint, t.violet);
            // Named for a screen reader by its field (its placeholder is an example address,
            // or nothing): each plain line is the message's.
            if field == Field::Subject {
                input.set_hint(|| t!("compose-subject"));
            }
            input.set_label(match field {
                Field::To => t!("compose-to"),
                Field::Cc => t!("compose-cc"),
                Field::Bcc => t!("compose-bcc"),
                Field::Subject => t!("compose-subject"),
                Field::Line(_) => t!("compose-body-a11y"),
            });
            input
        });
        // Lines move around as the body is edited, so events look their line up by entity.
        let subscription = cx.subscribe(&input, move |this, input, event: &InputEvent, cx| {
            let field = match field {
                Field::Line(_) => this
                    .compose
                    .as_ref()
                    .and_then(|c| c.lines.iter().position(|line| *line == input))
                    .map(Field::Line),
                other => Some(other),
            };
            if let Some(field) = field {
                match event {
                    InputEvent::Changed => this.field_changed(field, cx),
                    InputEvent::Blur => this.field_left(field, &input, cx),
                    event => this.field_event(field, event, cx),
                }
            }
        });
        (input, subscription)
    }

    /// Opens the composer, empty or as a reply to the open thread.
    pub(super) fn open_compose(&mut self, kind: ComposeKind, cx: &mut Context<Self>) {
        // A scheduled message is the user's own: nothing to reply to or forward.
        if kind != ComposeKind::New && self.in_scheduled() {
            return;
        }
        self.leave_sidebar(cx);
        let source = self
            .open_mail()
            .filter(|_| !self.visible().is_empty())
            .map(|mail| Source::latest(&mail));
        self.open_compose_from(kind, source, cx);
    }

    /// Whether an answer is to wait for its message (`load_body`), which it quotes and is
    /// addressed from: a conversation opened a moment ago may still be on its way. It opens
    /// once the message is here (`answer_waiting`), in the window `here` or the main one.
    /// When it cannot come (offline), a reply goes without it; a forward never does.
    pub(super) fn awaits_text(
        &mut self,
        kind: ComposeKind,
        source: Option<&Source>,
        here: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) -> bool {
        self.answer_on_load = None;
        let answers = kind != ComposeKind::New;
        let Some(source) = source.filter(|source| answers && !source.loaded) else {
            return false;
        };
        let Some(id) = source.thread.clone().filter(|id| !made_up(id)) else {
            return false;
        };
        let account = source
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        let thread = (id.clone(), account.clone());
        if !kind.forwards() && self.body_failed.contains(&thread) {
            return false;
        }
        let known = !source.header.key.is_empty() || !source.header.message_id.is_empty();
        self.answer_on_load = Some(AnswerOnLoad {
            thread,
            message: known.then(|| source.key()),
            kind,
            here,
            template: self.answer_with.take(),
        });
        self.load_body(id, account, cx);
        true
    }

    /// Opens the answer that waited for `thread`'s message (`awaits_text`), now that it came,
    /// or could not. Not when another conversation is open since.
    pub(super) fn answer_waiting(&mut self, thread: &ThreadKey, cx: &mut Context<Self>) {
        let Some(answer) = self.answer_on_load.take_if(|a| a.thread == *thread) else {
            return;
        };
        let open = self.mails.get(self.selected).map(|m| self.thread_key(m));
        if answer.here.is_none() && open.as_ref() != Some(thread) {
            return;
        }
        let Some(mail) = self.row_or_cached(&thread.0, &thread.1) else {
            return;
        };
        let failed = self.body_failed.contains(thread);
        if !mail.loaded && !failed {
            self.answer_on_load = Some(answer);
            return;
        }
        if !mail.loaded && answer.kind.forwards() {
            return;
        }
        let source = std::iter::once(Source::latest(mail))
            .chain((0..mail.earlier.len()).filter_map(|k| Source::earlier(mail, k)))
            .find(|source| {
                answer
                    .message
                    .as_ref()
                    .is_none_or(|key| *key == source.key())
            });
        let Some(source) = source else {
            return;
        };
        self.answer_with = answer.template;
        match answer.here {
            Some(here) => self.reply_in_window(answer.kind, Some(source), here, cx),
            None => self.on_desk(None, cx, |this, cx| {
                this.open_compose_from(answer.kind, Some(source), cx)
            }),
        }
        // It may not have opened (a dialog is up): not for the next message, then.
        self.answer_with = None;
    }

    /// Opens the composer to reply to, reply to all on, or forward one message. A message
    /// already being written in this window is put away first, as Close does, with Undo to
    /// bring it back (`replace_compose`).
    pub(super) fn open_compose_from(
        &mut self,
        kind: ComposeKind,
        source: Option<Source>,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        // Not under a sheet or dialog (⌘N, the Dock): it would open beneath it. Nor while
        // "Save this draft?" waits for an answer.
        if self.palette || self.modal_open() || self.compose_ask {
            return;
        }
        if self.awaits_text(kind, source.as_ref(), None, cx) {
            return;
        }
        // A composer's own window holds its message alone: a new one is written in the main
        // window (⌘N or the Dock while that window has the keyboard).
        if self.compose_detached && self.desk_at.is_some() {
            self.on_desk(None, cx, |this, cx| {
                this.open_compose_from(kind, source, cx)
            });
            return;
        }
        if let Some(open) = &self.compose {
            // The message the open reply or forward already answers: it stays, as the
            // answer asked for (`switch_answer`).
            let answering =
                |source: &Source| open.answered.as_ref().map(Source::key) == Some(source.key());
            if matches!(
                kind,
                ComposeKind::Reply | ComposeKind::ReplyAll | ComposeKind::Forward
            ) && source.as_ref().is_some_and(answering)
            {
                // A template goes into the answer as it is, to whom it goes.
                if self.answer_with.is_none() {
                    self.switch_answer(kind, cx);
                }
                self.start_with_template(cx);
                return;
            }
            self.replace_compose(cx);
        }
        let (to, s1) = self.new_field(Field::To, "name@example.com", cx);
        let (subject, s2) = self.new_field(Field::Subject, &t!("compose-subject"), cx);
        let (line, s3) = self.new_field(Field::Line(0), &t!("compose-body-placeholder"), cx);
        line.update(cx, |line, _| {
            line.set_hint(|| t!("compose-body-placeholder"))
        });
        let (cc, s4) = self.new_field(Field::Cc, "", cx);
        let (bcc, s5) = self.new_field(Field::Bcc, "", cx);
        self.composer_serial += 1;
        let mut composer = Composer {
            serial: self.composer_serial,
            to,
            cc,
            bcc,
            show_cc: false,
            folded: false,
            recipients_pill: cx.focus_handle(),
            fold_pill: cx.focus_handle(),
            cc_pill: cx.focus_handle(),
            answer_pill: cx.focus_handle(),
            answer_anchor: Default::default(),
            from_focus: cx.focus_handle(),
            chips: Default::default(),
            always_bcc: Vec::new(),
            recipient_mark: None,
            suggest: None,
            files: Vec::new(),
            protection: Default::default(),
            files_open: false,
            files_fold: Default::default(),
            kept: Vec::new(),
            moving_to: None,
            moved_time: None,
            edits: 0,
            saved_edits: 0,
            local: false,
            local_job: None,
            local_edits: 0,
            after_save: None,
            rich: !self.editor_failed,
            html: String::new(),
            text: String::new(),
            spoken: Default::default(),
            listening: false,
            inline_images: HashMap::new(),
            signature: None,
            show_signature: true,
            template_ask: None,
            load: None,
            #[cfg(target_os = "linux")]
            needs_page: None,
            #[cfg(target_os = "linux")]
            template_next: None,
            format: [false; 8],
            forgot: None,
            attach_checked: false,
            subject_checked: false,
            ask_unfilled: None,
            sent_unfilled: Vec::new(),
            reply_note: None,
            reply_warned: false,
            focus_body: false,
            subject,
            lines: vec![line],
            reply: None,
            answering: None,
            answer: None,
            answered: None,
            answers: None,
            reply_home: None,
            full: false,
            pointing: None,
            // An answer goes under its conversation; a new message floats.
            dock_on: (kind != ComposeKind::New)
                .then(|| self.mails.get(self.selected).map(|m| self.thread_key(m)))
                .flatten(),
            // Under it, or floating, as the last reply was left (the pop-out button).
            docked: !self.composer_place.reply_floats,
            answers_at: None,
            writes: None,
            reveal: Default::default(),
            dock_rect: Default::default(),
            foot_width: Default::default(),
            dock_column: Default::default(),
            position: None,
            size: (720., 520.),
            grab: None,
            draft_id: None,
            keep_draft: false,
            for_assistant: false,
            listed_as: None,
            listed_new: false,
            saved_thread: None,
            saved_messages: Vec::new(),
            past_drafts: Vec::new(),
            past_threads: Vec::new(),
            left_rows: Vec::new(),
            in_drafts_at: now_ms(),
            checked_at: 0,
            save_failed: false,
            going: false,
            put_off: 0,
            said_waiting: false,
            // A new message is from the account shown; an answer from its message's
            // (preferring the copy's account directly addressed in To / delivered_to).
            account: if kind == ComposeKind::New {
                self.new_message_account()
            } else {
                source.as_ref().and_then(|s| {
                    if matches!(kind, ComposeKind::Reply | ComposeKind::ReplyAll)
                        && let Some(mail) = self.mails.get(self.selected)
                        && !mail.duplicates.is_empty()
                        && let Some(thread) = s.thread.as_deref()
                        && mail.matches_copy(
                            &self.account_id,
                            s.account.as_deref().unwrap_or(&self.account_id),
                            thread,
                        )
                    {
                        self.preferred_reply_account(mail, &s.header)
                    } else {
                        s.account.clone()
                    }
                })
            },
            from: None,
            from_picked: false,
            quoted: None,
            quoted_html: None,
            show_quoted: false,
            saving: false,
            saved_as: SavedAs::default(),
            saved: false,
            sending: false,
            error: None,
            missing_keys: WantedKeys::default(),
            discarded_in: None,
            ai: Default::default(),
            bars: Bars::default(),
            _subscriptions: vec![s1, s2, s3, s4, s5],
        };
        let mut focus = composer.to.read(cx).focus_handle(cx);
        // An answer to mail that came encrypted goes encrypted, as it came.
        let answers_encrypted = (kind != ComposeKind::New)
            .then_some(source.as_ref())
            .flatten()
            .filter(|source| {
                source.header.security.encryption == crate::smime::Encryption::Decrypted
            })
            .map(|source| source.header.security.scheme);
        if kind != ComposeKind::New
            && let Some(source) = source
        {
            composer.answers_at = Some(reading::Answered {
                nth: source.nth,
                key: source.header.key.clone(),
                message_id: source.header.message_id.clone(),
            });
            composer.answers = source.thread.clone().map(|thread| {
                let account = source
                    .account
                    .clone()
                    .unwrap_or_else(|| self.account_id.clone());
                (account, thread)
            });
            self.fill_answer(&mut composer, kind, &source, cx);
            if matches!(kind, ComposeKind::Reply | ComposeKind::ReplyAll) {
                composer.from = self.reply_from(&source);
                focus = composer.lines[0].read(cx).focus_handle(cx);
            }
            if kind != ComposeKind::ForwardAsAttachment {
                composer.answered = Some(source);
            }
        }
        // The editor starts empty; the signature of the address it is from is shown under
        // it. A new message starts from the account's default address (`default_from`).
        composer.load = Some("<div><br></div>".to_string());
        let account = composer
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        if kind == ComposeKind::New {
            composer.from = self.new_message_from(&account);
        }
        composer.signature = self.default_signature_for(&account, composer.from.as_ref());
        self.apply_always_bcc(&mut composer, &account, cx);
        if composer.rich
            && composer
                .lines
                .first()
                .is_some_and(|l| l.read(cx).focus_handle(cx) == focus)
        {
            composer.focus_body = true;
            focus = self.editor_focus.clone();
        }
        self.pending_focus = Some(focus);
        let home = composer
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        composer.protection = self.new_protection(&home);
        // In the standard it came in, when the account has it here.
        if let Some(scheme) = answers_encrypted.filter(|scheme| self.has_scheme(&home, *scheme)) {
            if composer.protection.scheme != scheme {
                composer.protection = crate::smime::Protection {
                    scheme,
                    ..Default::default()
                };
            }
            composer.protection.encrypt = true;
        }
        self.compose = Some(composer);
        // Shown in the window it is written in (`desk.rs`), floating there.
        self.compose_host = self.desk_at;
        self.compose_detached = false;
        self.start_with_template(cx);
        self.dock_opened();
        // Settings › Composing: in a window of its own from the start.
        if self.settings.compose_in_window {
            self.detach_compose(cx);
        }
        cx.notify();
    }

    /// Docked: half the window at most, with the message it answers in view just above it
    /// (a message window brings its own, `MessageWindow::render`).
    fn dock_opened(&mut self) {
        if !self.compose_docked() {
            return;
        }
        let window = self.compose_window_height();
        if let Some(composer) = &mut self.compose {
            composer.size.1 = composer.size.1.min(window / 2.);
        }
        if self.compose_host.is_none() {
            self.show_docked();
        }
    }

    /// The draft just opened from thread `thread` of `account` is written in its
    /// conversation, in its own place, as a reply is, when that is the one open with other
    /// messages in it. A draft on its own floats, as a new message does.
    /// `shown` is its message there (`shown_draft`).
    pub(super) fn dock_draft(&mut self, thread: &str, account: &str, shown: Option<Answered>) {
        // A reply kept on this computer may be listed under a row of its own.
        let answers = self.compose.as_ref().and_then(|c| c.answers.as_ref());
        let Some(mail) = self.mails.get(self.selected).filter(|m| {
            let its = |id: &str| {
                id == thread || answers.is_some_and(|(whose, on)| whose == account && on == id)
            };
            m.id.as_deref().is_some_and(its)
                && self.account_of(m) == account
                && !m.earlier.is_empty()
        }) else {
            return;
        };
        let Some(writes) = shown else {
            return;
        };
        let on = self.thread_key(mail);
        let Some(composer) = &mut self.compose else {
            return;
        };
        composer.writes = Some(writes);
        composer.dock_on = Some(on);
        self.dock_opened();
    }

    /// The message Edit draft opens in the open conversation (`draft_message`), asked before
    /// it opens: a reply put away for it is a later draft there.
    pub(super) fn shown_draft(&self) -> Option<Answered> {
        let mail = self.mails.get(self.selected)?;
        let place = self.draft_message(mail)?;
        Some(Answered::at(mail, place))
    }

    /// The docked reply in the reading pane in view: the end of the conversation just above
    /// it, or written in it, scrolled to (`reply_place`).
    fn show_docked(&mut self) {
        let inline = self
            .open_mail()
            .and_then(|m| self.reply_place(&m))
            .is_some();
        match &self.compose {
            Some(composer) if inline => composer.reveal.set(true),
            _ => self.reader_to_latest.set(true),
        }
    }

    /// Something is drawn over the composer's editor: "Save this draft?", or a sheet or
    /// dialog over the main window while the composer is in it (`modal_open`).
    pub(super) fn editor_covered(&self) -> bool {
        self.compose_ask
            || self
                .compose
                .as_ref()
                .is_some_and(|c| c.template_ask.is_some())
            || (self.compose_host.is_none() && self.modal_open())
    }

    /// Whether the message is edited in the app's own editor: the setting's choice, unless
    /// the message holds what that one would lose and the editor page can run.
    #[cfg(target_os = "linux")]
    fn editor_native(&mut self) -> bool {
        let native = self.settings.composer_editor == nimbra_core::settings::ComposerEditor::Native;
        let Some(composer) = self.compose.as_mut() else {
            return crate::editor::EditorView::wants_native(native, || true);
        };
        if !native {
            // Asked again if the setting changes back, about the message as it is then.
            composer.needs_page = None;
        }
        crate::editor::EditorView::wants_native(native, || {
            if composer.load.is_some() || composer.needs_page.is_none() {
                let html = composer.load.as_ref().unwrap_or(&composer.html);
                composer.needs_page = Some(
                    composer.template_next.is_some()
                        || composer.ai.suggestion.is_some()
                        || !crate::rich_editor::html::fits(html, false),
                );
            }
            composer.needs_page == Some(false)
        })
    }

    /// Whether the message is in the app's own editor, not the editor page.
    fn editor_is_native(&self) -> bool {
        #[cfg(target_os = "linux")]
        return self.editor.as_ref().is_some_and(|e| e.is_native());
        #[cfg(not(target_os = "linux"))]
        false
    }

    /// Whether an assistant's changes can be marked in a message: by the editor page, which
    /// then takes the app's own editor's place for it (`editor_native`).
    pub(super) fn page_for_suggestion(&self) -> bool {
        // The tests have no page, and say by `editor_failed` whether there is one.
        #[cfg(all(target_os = "linux", test))]
        return true;
        #[cfg(all(target_os = "linux", not(test)))]
        {
            use nimbra_core::settings::ComposerEditor;
            let native = self.settings.composer_editor == ComposerEditor::Native;
            !crate::editor::EditorView::wants_native(native, || false)
        }
        #[cfg(not(target_os = "linux"))]
        true
    }

    /// Creates, fills, shows or hides the message editor to match the composer.
    pub(super) fn sync_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Called before each draw of the window the composer is in.
        if let Some(composer) = &mut self.compose {
            composer.listening = window.is_a11y_active();
            // While a screen reader listens, the field (To, Cc or Bcc) whose suggestions
            // show is a combo box, expanded; otherwise a plain text field. (Nobody else
            // hears it: with none, nothing is done.)
            if composer.listening {
                for field in [Field::To, Field::Cc, Field::Bcc] {
                    let open = composer
                        .suggest
                        .as_ref()
                        .is_some_and(|s| s.field == field && !s.people.is_empty());
                    if let Some(input) = composer.input(field) {
                        input.update(cx, |input, cx| input.set_expanded(open.then_some(true), cx));
                    }
                }
            }
        }
        // The editor is a native view, drawn over everything GPUI draws and taking the
        // keyboard from it: under a question, a sheet or a dialog it steps aside, so that
        // shows whole and nothing typed there reaches the message.
        if self.editor_covered() || window.has_active_prompt() {
            if let Some(editor) = &self.editor {
                editor.set_visible(false);
                editor.blur();
            }
            self.editor_keys = false;
            return;
        }
        let Some(serial) = self.compose.as_ref().filter(|c| c.rich).map(|c| c.serial) else {
            if self.editor_shown.take().is_some()
                && let Some(editor) = &self.editor
            {
                editor.set_visible(false);
                editor.blur();
            }
            return;
        };
        // The composer moved to another window: the editor is made again there (its content
        // is kept in the composer and loaded once the new one is ready).
        // The setting changed, or the message needs the other kind: the editor is made again.
        #[cfg(target_os = "linux")]
        let native = self.editor_native();
        #[cfg(target_os = "linux")]
        let kind_changed = self
            .editor
            .as_ref()
            .is_some_and(|e| e.is_native() != native);
        #[cfg(not(target_os = "linux"))]
        let kind_changed = false;
        if self.editor.is_some()
            && (kind_changed || self.editor_window != Some(window.window_handle()))
        {
            if let Some(editor) = self.editor.take() {
                // It may still have the keyboard of the window it leaves (a native view):
                // given back there, or typing in that window's own fields goes nowhere.
                editor.set_visible(false);
                editor.blur();
            }
            self.editor_ready = false;
            self.editor_painted = false;
            self.editor_shown = None;
            self.editor_theme = None;
            self.editor_keys = false;
        }
        if self.editor.is_none() && !self.editor_failed {
            self.editor_window = Some(window.window_handle());
            let (events, mut incoming) = futures::channel::mpsc::unbounded();
            // Its events are its window's composer's (`desk.rs`).
            let desk = self.desk_at;
            #[cfg(not(target_os = "linux"))]
            let native =
                self.settings.composer_editor == nimbra_core::settings::ComposerEditor::Native;
            match crate::editor::EditorView::new(window, events, native) {
                Some(view) => {
                    self.editor = Some(std::rc::Rc::new(view));
                    cx.spawn(async move |this, cx| {
                        use futures::StreamExt as _;
                        while let Some(event) = incoming.next().await {
                            if this
                                .update(cx, |this, cx| {
                                    this.on_desk(desk, cx, |this, cx| this.editor_event(event, cx))
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                    })
                    .detach();
                }
                None => self.editor_failed = true,
            }
        }
        let Some(editor) = self.editor.clone().filter(|_| !self.editor_failed) else {
            // No editor here: fall back to the plain fields, which hold the same text.
            if let Some(composer) = &mut self.compose {
                composer.rich = false;
                // The keyboard it was given goes to the first plain line instead.
                if self.editor_focus.is_focused(window)
                    && let Some(line) = composer.lines.first()
                {
                    let line = line.read(cx).focus_handle(cx);
                    self.apply_focus(&line, window, cx);
                }
            }
            return;
        };
        if !self.editor_ready {
            return;
        }
        // Focus moved from the editor to one of the app's own fields (a click, Tab, ↑):
        // the web view must also give up the keyboard, or typing would still go there.
        // Not to a formatting button pressed with the mouse: the press gives it the focus,
        // and the web view would lose its cursor with the keyboard (a Mac's does), so the
        // button's command would act at the message's start. Tab into the toolbar takes
        // the keyboard itself (`focus_stop`).
        let focused = self.editor_focus.is_focused(window)
            || (self.editor_keys
                && self
                    .compose
                    .as_ref()
                    .is_some_and(|c| c.bars.holds(Bar::Toolbar, window)));
        if self.editor_keys && !focused {
            editor.blur();
        }
        self.editor_keys = focused;
        let t = self.theme();
        let full = self.compose.as_ref().is_some_and(|c| c.full);
        let column = self
            .compose
            .as_ref()
            .filter(|_| self.compose_docked())
            .and_then(|c| c.dock_column.get());
        // What is written shows at the mail text size, as emails read do (⌘+ and ⌘- change
        // it here too); only the view is zoomed, the message sent is the same.
        let zoom = crate::webview::zoom_for(self.settings.reader_text);
        // The proofread's bar has a primary button of the app's own (`ui::primary_fill`).
        let (from, to) = crate::theme::primary_button();
        let look = (
            self.dark,
            full,
            [
                t.raised,
                t.text,
                t.text3,
                t.violet,
                t.border_strong,
                t.shadow,
                t.mint,
                t.error,
                gpui::rgb(from).into(),
                gpui::rgb(to).into(),
            ],
            column,
            zoom,
        );
        if self.editor_theme != Some(look) {
            let css = |color: Hsla| {
                let c = color.to_rgb();
                format!(
                    "rgba({},{},{},{:.3})",
                    (c.r * 255.).round(),
                    (c.g * 255.).round(),
                    (c.b * 255.).round(),
                    c.a
                )
            };
            // The page's margins and column are CSS pixels, which the zoom enlarges: they
            // are given at 1/zoom so they stay in line with the fields above.
            let px = |points: f32| format!("{}px", points / zoom);
            editor.set_zoom(zoom);
            editor.theme(serde_json::json!({
                "--bg": css(t.raised),
                "--text": css(t.text),
                "--dim": css(t.text3),
                "--accent": css(t.violet),
                "--link": css(t.link()),
                "--line": css(t.border_strong),
                "--shadow": css(t.shadow),
                "--mint": css(t.mint),
                "--rose": css(t.error),
                "--primary": format!("linear-gradient(90deg, #{from:06x}, #{to:06x})"),
                "--onprimary": css(crate::theme::primary_words()),
                "--max": match column {
                    _ if full => px(860.),
                    Some((width, _)) => px(width),
                    None => "none".to_string(),
                },
                "--pad": px(if full { 24. } else { 14. }),
                "--side": px(column.map_or(20., |(_, side)| side)),
            }));
            self.editor_theme = Some(look);
        }
        let shown = self.editor_shown;
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let focus = std::mem::take(&mut composer.focus_body);
        if shown != Some(serial) || composer.load.is_some() {
            let raw = composer
                .load
                .take()
                .unwrap_or_else(|| composer.html.clone());
            // Debug builds: a new message starts with the file NIMBRA_GOLDEN_LOAD names, as a
            // draft reopened would (tools/composer-golden).
            #[cfg(debug_assertions)]
            let raw = {
                // No serial yet: u64::MAX is never one.
                static LOADED: std::sync::atomic::AtomicU64 =
                    std::sync::atomic::AtomicU64::new(u64::MAX);
                match std::env::var_os("NIMBRA_GOLDEN_LOAD") {
                    Some(path)
                        if LOADED.swap(serial, std::sync::atomic::Ordering::Relaxed) != serial =>
                    {
                        std::fs::read_to_string(&path).unwrap_or_else(|e| {
                            eprintln!("NIMBRA_GOLDEN_LOAD {}: {e}", path.display());
                            raw
                        })
                    }
                    _ => raw,
                }
            };
            let html = crate::paste_media::ingest_data_images(&raw, &mut composer.inline_images);
            composer.ai.reviewing = false;
            editor.allow_images(true);
            editor.clear_images();
            for (id, img) in &composer.inline_images {
                editor.put_image(id, &img.data_uri);
            }
            #[cfg(target_os = "linux")]
            let template = composer.template_next.take();
            #[cfg(not(target_os = "linux"))]
            let template: Option<String> = None;
            editor.load(
                serial,
                &html,
                &composer.quote_block().unwrap_or_default(),
                // With no caret in it yet, a template goes in at the message's end.
                focus && template.is_none(),
            );
            if let Some(template) = template {
                editor.insert_template(&template);
                if focus {
                    editor.focus();
                }
            }
            composer.show_signature = true;
            self.editor_shown = Some(serial);
        } else if focus {
            editor.focus();
        }
        if std::mem::take(&mut composer.show_signature) {
            let shown = composer
                .signature
                .as_ref()
                .map(|(_, html)| crate::signature::for_display(html))
                .unwrap_or_default();
            let saved = composer
                .signature
                .as_ref()
                .and_then(|(id, _)| self.settings.signature(id));
            let name = saved
                .map(|s| super::menus::signature_name(&s.name))
                .unwrap_or_default();
            let edited = composer
                .signature
                .as_ref()
                .is_some_and(|(_, html)| saved.is_some_and(|s| &s.html != html));
            editor.signature(&shown, &name, edited);
            // Pictures not downloaded yet: shown once they are.
            let sources = composer
                .signature
                .as_ref()
                .map(|(_, html)| crate::signature::image_sources(html))
                .unwrap_or_default();
            let this = cx.entity().downgrade();
            let serial = composer.serial;
            crate::signature_images::ensure(sources, cx, move |arrived, cx| {
                if !arrived {
                    return;
                }
                this.update(cx, |this, cx| {
                    if let Some(composer) = this.composer_mut(serial) {
                        composer.show_signature = true;
                    }
                    cx.notify();
                })
                .ok();
            });
        }
        editor.set_opaque(self.editor_painted);
        editor.set_visible(true);
    }

    pub(super) fn editor_event(
        &mut self,
        event: crate::editor::EditorEvent,
        cx: &mut Context<Self>,
    ) {
        use crate::editor::EditorEvent;
        match event {
            EditorEvent::Ready => {
                // A new page has no pointer over its buttons yet.
                if let Some(composer) = &mut self.compose {
                    composer.pointing = None;
                }
                self.editor_ready = true;
                self.editor_painted = false;
                self.editor_shown = None;
                self.editor_theme = None;
            }
            EditorEvent::SignatureEdited { session, html } => {
                let on_screen = self.compose.as_ref().is_some_and(|c| c.serial == session);
                let Some(composer) = self.composer_mut(session) else {
                    return;
                };
                let Some((_, kept)) = &mut composer.signature else {
                    return;
                };
                let html = edited_signature(&html, kept);
                if *kept != html {
                    *kept = html;
                    if on_screen {
                        self.composer_changed(cx);
                    }
                }
            }
            EditorEvent::Quoted {
                session,
                html,
                text,
            } => {
                let on_screen = self.compose.as_ref().is_some_and(|c| c.serial == session);
                let Some(composer) = self.composer_mut(session) else {
                    return;
                };
                // Sent as edited, its HTML kept; all of it deleted sends none.
                composer.quoted = edited_quote(&text);
                composer.quoted_html = composer.quoted.as_ref().map(|_| quote_block(html));
                if on_screen {
                    self.composer_changed(cx);
                }
            }
            EditorEvent::OpenLink(url) => cx.open_url(&url),
            EditorEvent::Pointer(on) => {
                if let Some(composer) = &mut self.compose
                    && composer.pointing != on
                {
                    composer.pointing = on;
                    cx.notify();
                }
            }
            EditorEvent::Painted => {
                if !self.editor_painted {
                    self.editor_painted = true;
                    cx.notify();
                }
            }
            EditorEvent::Content {
                session,
                html,
                text,
                edited,
            } => {
                let on_screen = self.compose.as_ref().is_some_and(|c| c.serial == session);
                let Some(composer) = self.composer_mut(session) else {
                    return;
                };
                let html =
                    crate::paste_media::ingest_data_images(&html, &mut composer.inline_images);
                let differs = composer.html != html;
                // Debug builds: what the editor gave, as the composer keeps and sends it, in
                // the file NIMBRA_GOLDEN_DUMP names (tools/composer-golden).
                #[cfg(debug_assertions)]
                if let Some(path) = std::env::var_os("NIMBRA_GOLDEN_DUMP")
                    && let Err(e) = std::fs::write(&path, &html)
                {
                    eprintln!("NIMBRA_GOLDEN_DUMP {}: {e}", path.display());
                }
                composer.html = html;
                composer.spoken.take();
                composer.text = text;
                if edited && differs && on_screen {
                    if let Some(composer) = &mut self.compose {
                        composer.suggest = None;
                    }
                    self.composer_changed(cx);
                }
                // The page has the message: an assistant's changes can be marked in it.
                if !edited {
                    self.on_serial(session, cx, |this, cx| this.start_suggestion(cx));
                }
            }
            EditorEvent::Format { session, state } => {
                if let Some(composer) = self.compose.as_mut().filter(|c| c.serial == session) {
                    composer.format = state;
                }
            }
            // Covered, it never takes the keyboard from what covers it.
            EditorEvent::Focused if self.editor_covered() => {
                if let Some(editor) = &self.editor {
                    editor.blur();
                }
            }
            EditorEvent::Focused => {
                if let Some(composer) = &mut self.compose {
                    composer.suggest = None;
                }
                self.pending_focus = Some(self.editor_focus.clone());
            }
            EditorEvent::Up => self.focus_field(Field::Subject, None, cx),
            // Only Settings' signature editor asks for it (`tab_leaves`).
            EditorEvent::Down => {}
            // Writing help's card goes first, then, from the app's own editor, the notice (as
            // from the other fields), then the message.
            EditorEvent::Escape => {
                let native = self.editor_is_native();
                if !self.review_discard(cx) && !(native && self.dismiss_notice(cx)) {
                    self.request_close_compose(cx)
                }
            }
            EditorEvent::Selection { session, text } => {
                if let Some(composer) = self.composer_mut(session) {
                    composer.ai.selection = text;
                }
            }
            EditorEvent::Ai => self.ai_menu_from_editor(cx),
            EditorEvent::Proofread { session, asks } => {
                self.on_serial(session, cx, |this, cx| this.proofread_asks(asks, cx));
            }
            // The message's own scroll is the page's: nothing around it scrolls.
            EditorEvent::Overscroll(_) => {}
            EditorEvent::Send => self.send_mail(cx),
            EditorEvent::Attach => self.pick_files(cx),
            EditorEvent::ToggleCcBcc => self.toggle_cc(None, cx),
            EditorEvent::Discard => self.discard_compose(cx),
            // The menu opens in the window, which this event does not come with.
            EditorEvent::SendLater => {
                if let Some(handle) = self.editor_window {
                    let this = cx.entity().downgrade();
                    cx.defer(move |cx| {
                        handle
                            .update(cx, |_, window, cx| {
                                this.update(cx, |this, cx| this.open_send_later(window, cx))
                            })
                            .ok();
                    });
                }
            }
            EditorEvent::Save => self.save_draft(cx),
            EditorEvent::ToggleFull => self.toggle_compose_window(cx),
            EditorEvent::Dropped { paths, at } => {
                if let Some(editor) = &self.editor {
                    let at = editor.page_point(at);
                    let session = self.compose.as_ref().map_or(0, |c| c.serial);
                    self.take_files(session, paths, Some(at), cx);
                }
            }
            // The page asks: it cannot read the clipboard itself.
            EditorEvent::PastePlain => {
                let text = cx.read_from_clipboard().and_then(|item| item.text());
                if let (Some(text), Some(editor)) = (text, &self.editor) {
                    editor.insert_plain(&text);
                }
            }
            EditorEvent::Paste { session } => self.paste_into_composer(session, cx),
            EditorEvent::SignatureMenu { session, at } => {
                let composer = self.compose.as_ref().filter(|c| c.serial == session);
                let without = composer.map(|c| c.signature.is_none());
                match (without, self.signature_to_add()) {
                    // Add a signature: it is there at once, and its own menu has the others.
                    (Some(true), Some(id)) => self.set_compose_signature(Some(id), cx),
                    (Some(_), _) => self.open_signature_menu(at, cx),
                    (None, _) => {}
                }
            }
            // Only the signature editor in Settings edits source.
            EditorEvent::Source { .. } => {}
        }
        cx.notify();
    }

    /// The signature a message from `account` starts with, sent from `from` (one of its
    /// aliases; `None` for its own address): the alias's own when one was chosen, else the
    /// account's default.
    pub(super) fn default_signature_for(
        &self,
        account: &str,
        from: Option<&mail::Person>,
    ) -> Option<(String, String)> {
        self.settings
            .default_signature_from(account, from.map(|p| p.address.as_str()))
            .map(|s| (s.id.clone(), s.full_html()))
            .filter(|(_, html)| !html.trim().is_empty())
    }

    /// The signature Add a signature puts in the message: the default of the address it is
    /// from, or the only one its account has. `None`: there is a choice to make, or none yet.
    fn signature_to_add(&self) -> Option<String> {
        let account = self.compose_from()?;
        let from = self.compose.as_ref()?.from.as_ref();
        if let Some((id, _)) = self.default_signature_for(&account, from) {
            return Some(id);
        }
        let mut own = self.settings.signatures_of(&account);
        let only = own.next().filter(|_| own.next().is_none())?;
        (!only.full_html().trim().is_empty()).then(|| only.id.clone())
    }

    /// Who a new message from `account` is from: the address chosen in Settings, else the
    /// alias Gmail starts new mail from, or `None` for the account's own address.
    pub(super) fn new_message_from(&self, account: &str) -> Option<mail::Person> {
        self.account_ref(account)?.default_from()
    }

    /// Who a reply to `source` is from: the address its message was sent to, when that is
    /// one of the account's aliases; when it was sent to none of the account's addresses,
    /// the one Gmail starts new mail from.
    fn reply_from(&self, source: &Source) -> Option<mail::Person> {
        let account = source
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        let own = self.own_addresses(&account);
        match nimbra_core::composing::sent_to(&source.header, &own) {
            Some(address) => self.alias_from(&account, &address),
            None => self.new_message_from(&account),
        }
    }

    /// A recipient's face in their pill: typed here by the user, so their own address
    /// wears their picture. Drawn again for the pill's card while it is dragged.
    fn recipient_face(&self, person: &str) -> impl Fn() -> AnyElement + 'static {
        let held = nimbra_core::accounts::Held::OwnCopy;
        let initials = crate::data::initials(person);
        let (tone, initials) = self
            .own_look(person, held, &initials)
            .unwrap_or((crate::data::tone_of(person, person), initials));
        let shown = self.picture_held(person, held);
        move || super::pictures::face_of(shown.clone(), tone, &initials, 16.)
    }

    /// A recipient's pill dragged within To, Cc and Bcc dropped on one of them (slot `to`):
    /// it moves where its mark shows, or to the end, and Cc and Bcc show if it went to one
    /// of them.
    fn move_recipient(&mut self, dragged: &DraggedRecipient, to: usize, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        let at = composer
            .recipient_mark
            .take()
            .filter(|m| m.0 == to)
            .map(|m| m.2);
        if !move_chip(&mut composer.chips, dragged.from, &dragged.address, to, at) {
            return;
        }
        if to > 0 {
            composer.show_cc = true;
        }
        composer.sync_placeholder(Field::To, cx);
        self.composer_changed(cx);
        cx.notify();
    }

    /// The menu of the From account's signatures, under the handle above the signature
    /// (`at`, in the editor). It is a window of its own, opened once this update is over.
    fn open_signature_menu(&mut self, at: (f32, f32), cx: &mut Context<Self>) {
        let Some(handle) = self.editor_window else {
            return;
        };
        // The editor's origin and the page's place are window points (the page is not
        // zoomed with the interface); menus are placed in design points. At any interface
        // size but 100% the menu fell further right and down the further the card was
        // from the window's top left.
        let origin = self.editor_origin.get();
        let at = self
            .editor
            .as_ref()
            .map_or(at, |editor| editor.view_point(at));
        let zoom = crate::ui::zoom();
        self.menu_at = ((origin.0 + at.0) / zoom, (origin.1 + at.1) / zoom + 4.);
        cx.spawn(async move |this, cx| {
            cx.update_window(handle, |_, window, cx| {
                this.update(cx, |this, cx| this.toggle_menu(Menu::Signature, window, cx))
            })
            .ok();
        })
        .detach();
    }

    /// The composer's signature changes to `id` (or, with `None`, to none).
    pub(super) fn set_compose_signature(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        let signature = id.and_then(|id| {
            self.settings
                .signature(&id)
                .map(|s| (s.id.clone(), s.full_html()))
        });
        let Some(composer) = &mut self.compose else {
            return;
        };
        if composer.signature == signature {
            return;
        }
        composer.signature = signature;
        composer.show_signature = true;
        self.composer_changed(cx);
        cx.notify();
    }

    /// Starts moving or resizing the floating composer.
    fn grab_composer(&mut self, grab: Grab, event: &gpui::MouseDownEvent, cx: &mut Context<Self>) {
        // Docked, only its height changes (`drag_composer`): it needs no place of its own,
        // and one that opened docked has none (a message window's never floated).
        let docked = self.compose_docked();
        if let Some(composer) = &mut self.compose
            && let Some(position) = composer.position.or(docked.then_some((0., 0.)))
            && !composer.full
        {
            let mouse = (from_screen(event.position.x), from_screen(event.position.y));
            composer.grab = Some((grab, mouse, position, composer.size));
            cx.notify();
        }
    }

    /// Follows the mouse while the composer is grabbed, keeping it reachable on screen.
    pub(super) fn drag_composer(
        &mut self,
        event: &gpui::MouseMoveEvent,
        viewport: (f32, f32),
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left) {
            self.release_composer(cx);
            return;
        }
        let docked = self.compose_docked();
        let Some(composer) = &mut self.compose else {
            return;
        };
        let Some((grab, start, position, size)) = composer.grab else {
            return;
        };
        let dx = from_screen(event.position.x) - start.0;
        let dy = from_screen(event.position.y) - start.1;
        match grab {
            // Docked: the edge grabbed follows the mouse (`dock_height`), its top under the
            // conversation, its bottom in it.
            Grab::Resize(_, edge) if docked => {
                let height = dock_height(size.1, viewport.1) + f32::from(edge) * dy;
                composer.size.1 = dock_height(height, viewport.1);
            }
            Grab::Move => {
                composer.position = Some((
                    (position.0 + dx).clamp(80. - size.0, viewport.0 - 80.),
                    (position.1 + dy).clamp(0., viewport.1 - 60.),
                ));
            }
            Grab::Resize(hx, hy) => {
                // One axis: the far edge stays put, the grabbed one follows the mouse,
                // within the window and never below the smallest size.
                let axis =
                    |side: i8, start: f32, length: f32, delta: f32, room: f32, min: f32| match side
                    {
                        1 => (start, (length + delta).clamp(min, (room - start).max(min))),
                        -1 => {
                            let end = start + length;
                            let begin = (start + delta).clamp(0., end - min);
                            (begin, end - begin)
                        }
                        _ => (start, length),
                    };
                let (x, w) = axis(hx, position.0, size.0, dx, viewport.0, COMPOSER_MIN.0);
                let (y, h) = axis(hy, position.1, size.1, dy, viewport.1, COMPOSER_MIN.1);
                composer.position = Some((x, y));
                composer.size = (w, h);
            }
        }
        cx.notify();
    }

    /// The composer, shown in `window` when that is where it lives, with the
    /// composer's keys, the editor and the keyboard focus. None anywhere else.
    pub(super) fn hosted_compose(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let here = Some(window.window_handle());
        self.on_desk(here, cx, |this, cx| this.hosted_compose_here(window, cx))
    }

    /// Where the composer written in `window` floats there (x, y, width, height).
    pub(super) fn hosted_card(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(f32, f32, f32, f32)> {
        self.on_desk(Some(window.window_handle()), cx, |this, _| {
            let c = this.compose.as_ref().filter(|_| !this.compose_docked())?;
            let (x, y) = c.position?;
            Some((x, y, c.size.0, c.size.1))
        })
    }

    /// The title of `window`, a composer's own: what is being written there.
    pub(super) fn hosted_title(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        self.on_desk(Some(window.window_handle()), cx, |this, _| {
            this.compose.as_ref().map(|composer| {
                if composer.reply.is_some() {
                    t!("compose-reply")
                } else {
                    t!("compose-new-message")
                }
            })
        })
    }

    fn hosted_compose_here(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.compose.is_none() || self.compose_host != Some(window.window_handle()) {
            return None;
        }
        let size = crate::csd::content_size(window);
        let viewport = (from_screen(size.width), from_screen(size.height));
        let detached = self.compose_detached;
        let docked = self.compose_docked();
        if let Some(composer) = &mut self.compose {
            // A window of its own is all composer; elsewhere it floats as in the main window,
            // or docks under the conversation as there.
            if detached {
                composer.full = true;
            } else if !docked && composer.position.is_none() {
                // In the bottom-right corner, sized to fit the window with a margin.
                const MARGIN: f32 = 20.;
                composer.size = (
                    composer
                        .size
                        .0
                        .min(620.)
                        .min(viewport.0 - 2. * MARGIN)
                        .max(COMPOSER_MIN.0),
                    composer.size.1.min(viewport.1 - 92.).max(COMPOSER_MIN.1),
                );
                composer.position = Some((
                    (viewport.0 - composer.size.0 - MARGIN).max(0.),
                    (viewport.1 - composer.size.1 - MARGIN).max(0.),
                ));
            }
        }
        if let Some(focus) = self.pending_focus.take() {
            // The question takes the keyboard: remember where it was, for Cancel.
            if focus == self.ask_focus {
                self.ask_return = window
                    .focused(cx)
                    .filter(|focused| *focused != self.ask_focus);
            }
            self.apply_focus(&focus, window, cx);
        }
        self.sync_editor(window, cx);
        // Nothing to suggest any more (one was picked, the text cleared): the suggestions'
        // window goes, as the main window's composer's does (`Nimbra::render`). That one
        // only closes it while the main window has the keyboard, so a composer in a window
        // of its own closes its own.
        let here = window.window_handle();
        if self.suggest_window.is_some()
            && self.desk_focus == Some(here)
            && !self
                .compose
                .as_ref()
                .is_some_and(|c| c.suggest.as_ref().is_some_and(|s| !s.people.is_empty()))
        {
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| {
                    this.on_desk(Some(here), cx, |this, cx| this.sync_suggestions(cx))
                })
                .ok();
            })
            .detach();
        }
        let t = self.theme();
        // Docked, it is laid out under the conversation (`MessageWindow::render`), across
        // the window, its rows as far in as the emails' as in the main window's pane.
        let (holder, dock) = if docked {
            (
                div().flex_none().w_full(),
                Some((viewport.0, super::reading::ORIGINAL_SIDE)),
            )
        } else {
            (div().absolute().inset_0(), None)
        };
        Some(
            holder
                // Its own keys, and none of the answers' (`shortcuts::ANSWERING`).
                // While Save as template asks for a name, only the question's.
                .key_context(if self.naming_template() {
                    crate::shortcuts::MODAL
                } else {
                    "Composer ComposeCard"
                })
                .on_action(cx.listener(|this, _: &SendMail, _, cx| this.send_mail(cx)))
                .on_action(cx.listener(|this, _: &SaveDraft, _, cx| this.save_draft(cx)))
                .on_action(cx.listener(|this, _: &AttachFiles, _, cx| this.pick_files(cx)))
                .on_action(
                    cx.listener(|this, _: &ToggleCcBcc, window, cx| {
                        this.toggle_cc(Some(window), cx)
                    }),
                )
                // The Discard button's key (`keyboard_menus`).
                .on_action(
                    cx.listener(|this, _: &super::keyboard_menus::DiscardDraft, _, cx| {
                        this.discard_compose(cx)
                    }),
                )
                .on_action(
                    cx.listener(|this, _: &AiCompose, window, cx| this.toggle_ai_menu(window, cx)),
                )
                .on_action(cx.listener(|this, _: &SendLaterMenu, window, cx| {
                    this.open_send_later(window, cx)
                }))
                .on_action(cx.listener(|this, _: &ToggleFullCompose, window, cx| {
                    let here = Some(window.window_handle());
                    this.on_desk(here, cx, |this, cx| this.toggle_compose_window(cx))
                }))
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| {
                    if this
                        .compose
                        .as_ref()
                        .is_some_and(|c| c.template_ask.is_some())
                    {
                        this.answer_template(false, cx);
                    } else if let Some(composer) = this.compose.as_mut()
                        && composer.suggest.take().is_some()
                    {
                        cx.notify();
                    } else if this.review_discard(cx) {
                    } else {
                        this.request_close_compose(cx);
                    }
                }))
                .child(self.compose_view(&t, viewport, dock, false, cx))
                .into_any_element(),
        )
    }

    /// How tall the reply docked in `window` is, while one is (design points).
    pub(super) fn hosted_dock_height(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<f32> {
        let viewport = from_screen(crate::csd::content_size(window).height);
        self.on_desk(Some(window.window_handle()), cx, |this, _| {
            let composer = this.compose.as_ref().filter(|_| this.compose_docked())?;
            Some(dock_height(composer.size.1, viewport))
        })
    }

    /// The height of the window the composer is written in (design points).
    fn compose_window_height(&self) -> f32 {
        let frame = match self.compose_host {
            None => self.frame,
            Some(host) => self.window_frames.get(&host).map(|(frame, _)| *frame),
        };
        frame.map_or(0., |f| from_screen(f.size.height))
    }

    /// The composer is gone, by whatever way it closed (Esc, ×, ⌘W, Save draft, Discard,
    /// Send, Send later): a window of its own closes with it, and the editor, a native view
    /// that a window no longer drawing the composer would leave showing, is hidden and let
    /// go of. In the main window or a message window it is hidden as before.
    pub(super) fn composer_gone(&mut self, cx: &mut Context<Self>) {
        if self.compose.is_some() {
            return;
        }
        self.compose_ask = false;
        if let Some(editor) = &self.editor {
            editor.set_visible(false);
            editor.blur();
        }
        self.editor_shown = None;
        self.keep_up(cx);
        let detached = std::mem::take(&mut self.compose_detached);
        let Some(host) = self.compose_host.take() else {
            return;
        };
        if !detached {
            return;
        }
        // Its editor lived in that window: the next composer makes one where it opens.
        if self.editor_window == Some(host) {
            self.editor = None;
            self.editor_window = None;
            self.editor_ready = false;
            self.editor_painted = false;
            self.editor_theme = None;
            self.editor_keys = false;
        }
        // The window it came from takes the keyboard back, so its keys work without a
        // click: the main window if that one has closed meanwhile.
        let home = self
            .compose_home
            .take()
            .filter(|home| cx.windows().contains(home))
            .or_else(|| crate::MAIN_WINDOW.with(|main| main.get()));
        cx.defer(move |cx| {
            host.update(cx, |_, window, _| window.remove_window()).ok();
            if let Some(home) = home {
                home.update(cx, |_, window, _| window.activate_window())
                    .ok();
            }
        });
    }

    /// Moves the composer into a window of its own.
    pub(super) fn detach_compose(&mut self, cx: &mut Context<Self>) {
        let Some(serial) = self
            .compose
            .as_ref()
            .filter(|_| !self.compose_detached)
            .map(|c| c.serial)
        else {
            return;
        };
        let owner = cx.entity();
        self.compose_home = self.compose_host;
        cx.defer(move |cx| {
            // Over the main window, on its display.
            let (display_id, bounds) =
                crate::popup::over_main_window(crate::ui::window_size((820., 700.), cx), cx);
            let me = owner.clone();
            let opened = cx.open_window_sync(
                gpui::WindowOptions {
                    window_min_size: Some(crate::ui::window_size((520., 420.), cx)),
                    ..crate::ui::app_window(
                        t!("compose-new-message"),
                        gpui::WindowBounds::Windowed(bounds),
                        display_id,
                        18.,
                    )
                },
                |window, cx| {
                    let guard = owner.clone();
                    window.on_window_should_close(cx, move |window, cx| {
                        let handle = window.window_handle();
                        guard.update(cx, |n, cx| n.may_close_window(handle, cx))
                    });
                    // The composer's desk moves here (`desk.rs`).
                    let key = Some(window.window_handle());
                    owner.update(cx, |n, cx| n.watch_desk(window, key, cx));
                    cx.new(|cx| ComposeWindow {
                        _observe: cx.observe(&owner, |_, _, cx| cx.notify()),
                        owner,
                        shown: false,
                    })
                },
            );
            if let Ok(handle) = opened {
                let handle: gpui::AnyWindowHandle = handle.into();
                // In front of the window it came from, which still has the keyboard.
                handle
                    .update(cx, |_, window, _| window.activate_window())
                    .ok();
                me.update(cx, |n, cx| {
                    n.on_serial(serial, cx, |n, cx| {
                        n.compose_host = Some(handle);
                        n.compose_detached = true;
                        let home = n.compose_home;
                        n.move_desk(Some(handle));
                        // With someone to write to (a reply, a draft), on in its text (the
                        // editor, or the plain text's first line, as `open_compose_from` does);
                        // else in To.
                        if let Some(composer) = &mut n.compose {
                            let addressed = !composer.recipients(Field::To, cx).is_empty();
                            n.pending_focus = Some(if !addressed {
                                composer.to.read(cx).focus_handle(cx)
                            } else if composer.rich {
                                composer.focus_body = true;
                                n.editor_focus.clone()
                            } else if let Some(line) = composer.lines.first() {
                                line.read(cx).focus_handle(cx)
                            } else {
                                composer.to.read(cx).focus_handle(cx)
                            });
                        }
                        // The main window it left gives the keyboard back to its own view: its
                        // focus was in the composer's fields, which live on (a closed draft
                        // keeps them), so once this window closed its shortcuts matched
                        // nothing until it lost the keyboard and took it again.
                        if home.is_none() {
                            n.on_desk(None, cx, |n, _| {
                                n.pending_focus = Some(n.focus.clone());
                            });
                        }
                    });
                    cx.notify();
                });
            }
        });
    }

    /// The composer into a window of its own, or back from one (⌘⇧F, the editor's too).
    pub(super) fn toggle_compose_window(&mut self, cx: &mut Context<Self>) {
        // The editor is made again there, without what takes a change back.
        if self.review_first() {
            return;
        }
        if self.compose_detached {
            self.attach_compose(cx);
        } else {
            self.detach_compose(cx);
        }
    }

    /// Puts a composer in a window of its own back where it came from (the main window if
    /// that message window has closed), floating in its corner. Its window then closes.
    fn attach_compose(&mut self, cx: &mut Context<Self>) {
        if !self.compose_detached || self.compose.is_none() {
            return;
        }
        let home = self.compose_home.filter(|home| cx.windows().contains(home));
        // That window has a message of its own being written: this one stays here.
        if self.desk_busy(home) {
            self.notice = Some(t!("compose-desk-busy"));
            cx.notify();
            return;
        }
        self.compose_home = None;
        self.compose_host = home;
        self.compose_detached = false;
        self.move_desk(home);
        if let Some(composer) = &mut self.compose {
            composer.full = false;
            composer.position = None;
            composer.grab = None;
            // Folded, To is not drawn: the keyboard goes to the message.
            self.pending_focus = Some(if !composer.folded {
                composer.to.read(cx).focus_handle(cx)
            } else if let Some(line) = composer.lines.first().filter(|_| !composer.rich) {
                line.read(cx).focus_handle(cx)
            } else {
                composer.focus_body = true;
                self.editor_focus.clone()
            });
        }
        if let Some(home) = home {
            cx.defer(move |cx| {
                home.update(cx, |_, window, _| window.activate_window())
                    .ok();
            });
        } else {
            crate::show_main_window(cx);
        }
        cx.notify();
    }

    /// A reply shows under its conversation, the mail above it still readable: in the main
    /// window while that conversation is the one open, and in the message window it is
    /// written in. Elsewhere (another one opened, the list in its place, a window of its
    /// own) it floats as a new message does.
    pub(super) fn compose_docked(&self) -> bool {
        self.compose.as_ref().is_some_and(|c| c.docked) && self.dock_here()
    }

    /// How far up the reading pane the link pill sits: 8 px over its bottom, or over a reply
    /// docked there, so the pill never covers the composer's buttons and status. One written
    /// in the conversation (`reply_place`) scrolls with it, leaving the bottom free.
    pub(super) fn link_peek_bottom(&self) -> f32 {
        let inline = self
            .mails
            .get(self.selected)
            .is_some_and(|m| self.reply_place(m).is_some());
        let docked = self
            .compose
            .as_ref()
            .filter(|_| self.compose_docked() && !inline)
            .map_or(0., |composer| {
                dock_height(composer.size.1, self.compose_window_height())
            });
        docked + 8.
    }

    /// The composer is a reply under whose conversation it can be docked: open in the main
    /// window's reading pane, or written in a message window, which shows only that one.
    fn dock_here(&self) -> bool {
        let Some(composer) = &self.compose else {
            return false;
        };
        if self.compose_host.is_some() {
            return !self.compose_detached && composer.dock_on.is_some();
        }
        matches!(self.status, Status::Demo | Status::Ready)
            && !self.list_fills()
            && self.picked.len() < 2
            && self.visible().contains(&self.selected)
            && composer.dock_on.as_ref().is_some_and(|key| {
                self.mails
                    .get(self.selected)
                    .is_some_and(|m| self.thread_key(m) == *key)
            })
    }

    /// Pops a docked reply out to float, or docks it under its conversation again.
    /// The next reply opens as this one is left.
    fn toggle_dock(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        composer.docked = !composer.docked;
        composer.grab = None;
        let docked = composer.docked;
        if docked {
            // A message window brings its own (`MessageWindow::render`).
            if self.compose_host.is_none() {
                self.show_docked();
            }
        } else {
            // Placed again as it floats: where the card was last left (`Nimbra::render`).
            composer.position = None;
        }
        self.keep_composer_place(
            crate::composer_place::ComposerPlace {
                reply_floats: !docked,
                ..self.composer_place
            },
            cx,
        );
        cx.notify();
    }

    /// Lets go of the composer; a card floating in the main window is kept where it was
    /// left, for the next one there.
    pub(super) fn release_composer(&mut self, cx: &mut Context<Self>) {
        let docked = self.compose_docked();
        let elsewhere = self.compose_host.is_some();
        let Some(composer) = &mut self.compose else {
            return;
        };
        if composer.grab.take().is_none() {
            return;
        }
        cx.notify();
        if docked || elsewhere || composer.full {
            return;
        }
        if let Some((x, y)) = composer.position {
            let card = Some((x, y, composer.size.0, composer.size.1));
            self.keep_composer_place(
                crate::composer_place::ComposerPlace {
                    card,
                    ..self.composer_place
                },
                cx,
            );
        }
    }

    /// Where the composer opens from now on (`composer_place.rs`).
    fn keep_composer_place(
        &mut self,
        place: crate::composer_place::ComposerPlace,
        cx: &mut Context<Self>,
    ) {
        if place != self.composer_place {
            self.composer_place = place;
            cx.background_spawn(async move { crate::composer_place::save(place) })
                .detach();
        }
    }

    /// Opens the draft behind a row of the Drafts mailbox in the composer, from the row's
    /// own account (every account's Drafts mixes them); `in_window`: in a window of its own
    /// (a double-click on the row), as a detached composer is. A message being written here
    /// is put away for it, as for any other that opens (`replace_compose`).
    pub(super) fn open_draft(&mut self, index: usize, in_window: bool, cx: &mut Context<Self>) {
        let Some(mail) = self.mails.get(index) else {
            return;
        };
        let account = self.account_of(mail).to_string();
        let Some(thread_id) = mail.id.clone() else {
            return;
        };
        let shown = self.account_id.as_str();
        let written = self.compose.as_ref().is_some_and(|c| {
            c.listed_as == mail.id && c.account.as_deref().unwrap_or(shown) == account
        });
        // Open here already; or something over the window waits for an answer first.
        let asked = self.palette || self.modal_open() || self.compose_ask;
        if self.compose.is_some() && (asked || (written && self.in_drafts())) {
            return;
        }
        // Beside the draft being written in a conversation, the one pressed is another.
        if !written && self.draft_saving(mail) {
            // Closed on it, its last edits still on their way: that composer comes back,
            // with them, its save going on (`composer_saved`). Any other waits for its save.
            if let Some(serial) = self.closing_on(mail) {
                self.bring_back(serial, in_window, cx);
            }
            return;
        }
        // Already open in another window: that one comes forward, so two composers never
        // save over one draft.
        if let Some(window) = self.draft_open_in(mail) {
            bring_forward(window, cx);
            return;
        }
        // Kept on this computer, its server without it (or with an earlier version): made
        // from that. A reply is found from its conversation too.
        if let Some(at) = self.local_to_edit(mail) {
            self.open_local(at, in_window, cx);
            return;
        }
        // A row made up for a draft written here: its own composer comes back.
        if made_up(&thread_id) {
            self.reopen_made_up(&thread_id, in_window, cx);
            return;
        }
        if self.client_at(index).is_none() {
            return;
        }
        self.notice = None;
        // Fetched ahead as its row was opened (`prefetch_draft`): the composer opens now.
        let key = (message_window::key_of(mail), account.clone());
        // Left ready long ago, it may have changed elsewhere since, and be saved over there:
        // asked for again.
        if let Some((draft, at)) = self.drafts_ready.remove(&key)
            && (ready_still(at) || (self.in_drafts() && self.no_network))
        {
            self.draft_wanted = None;
            self.know_only_draft(index, &account, &draft.id);
            self.open_fetched_draft(draft, account, thread_id, in_window, cx);
            return;
        }
        // On its way (or fetched now): opened as soon as it is here, with the loading line
        // under the toolbar meanwhile. Pressing again changes nothing.
        self.draft_wanted = Some((key.clone(), in_window, self.desk_serial(None)));
        if !self.drafts_fetching.contains(&key) {
            self.prefetch_draft(index, cx);
        }
        cx.notify();
    }

    /// A made-up row trashed: its draft is deleted through the composer that wrote it,
    /// once a save running for it is over.
    pub(super) fn trash_made_up(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.trash_local_now(id, cx) {
            return;
        }
        let composer = match self.closed_drafts.iter().position(|(i, _)| i == id) {
            Some(pos) => Some(self.closed_drafts.remove(pos).1),
            None => self
                .parked
                .iter()
                .position(|(kind, c)| {
                    matches!(kind, Parked::Closing) && c.listed_as.as_deref() == Some(id)
                })
                .map(|pos| self.parked.remove(pos).1),
        };
        let Some(composer) = composer else {
            return;
        };
        let serial = composer.serial;
        self.parked.push((Parked::Discarded, composer));
        self.finish_parked_later(serial, Duration::ZERO, cx);
    }

    /// Takes out of a fresh listing the rows made up for new drafts that Gmail lists now
    /// (same account, subject and first recipient, saved about then), and points what
    /// stood for them (their composer, a closed one kept for Edit draft, a hidden discard)
    /// at Gmail's row.
    pub(super) fn drop_made_up_listed(&mut self, fresh: &mut Vec<Mail>) {
        if self.mailbox.base() != View::Drafts {
            return;
        }
        let shown = self.account_id.clone();
        let account_of = |m: &Mail| m.account.clone().unwrap_or_else(|| shown.clone());
        // The thread Gmail said a made-up row's draft was saved in, from its composer.
        let saved_in = |id: &str| {
            self.compose
                .iter()
                .chain(self.parked.iter().map(|(_, c)| c))
                .chain(self.closed_drafts.iter().map(|(_, c)| c))
                .find(|c| c.listed_as.as_deref() == Some(id))
                .and_then(|c| c.saved_thread.clone())
        };
        let mut replaced: Vec<(String, String, String)> = Vec::new();
        // One the server never had is not in what it lists, however like it a row there is.
        let never_saved = |m: &Mail| {
            self.local_drafts.iter().any(|d| {
                Some(&d.row) == m.id.as_ref()
                    && d.job.account == account_of(m)
                    && d.job.mail().0.is_none()
            })
        };
        for made in fresh
            .iter()
            .filter(|m| m.id.as_deref().is_some_and(made_up) && !never_saved(m))
        {
            let account = account_of(made);
            let listed = |m: &&Mail| {
                m.id.as_deref().is_some_and(|id| !made_up(id)) && account_of(m) == account
            };
            // Its own thread when Gmail lists it; otherwise the row most like it.
            let exact = saved_in(made.id.as_deref().unwrap_or_default()).and_then(|thread| {
                fresh
                    .iter()
                    .filter(listed)
                    .find(|m| m.id.as_deref() == Some(thread.as_str()))
            });
            let real = exact.or_else(|| {
                fresh
                    .iter()
                    .filter(listed)
                    .filter(|m| same_subject(&m.subject, &made.subject))
                    .filter(|m| {
                        m.sender_address
                            .trim()
                            .eq_ignore_ascii_case(made.sender_address.trim())
                    })
                    .filter(|m| m.timestamp_ms >= made.timestamp_ms - 120_000)
                    .max_by_key(|m| m.timestamp_ms)
            });
            if let (Some(real), Some(id)) = (real.and_then(|m| m.id.clone()), made.id.clone()) {
                replaced.push((id, real, account));
            }
        }
        if replaced.is_empty() {
            return;
        }
        fresh.retain(|m| {
            !m.id
                .as_deref()
                .is_some_and(|id| replaced.iter().any(|(made, _, _)| made == id))
        });
        for (made, real, account) in replaced {
            self.pending.forget(View::Drafts, &account, &made);
            let point = |c: &mut Composer| {
                if c.listed_as.as_deref() == Some(made.as_str()) {
                    c.listed_as = Some(real.clone());
                    c.listed_new = false;
                }
            };
            if let Some(c) = &mut self.compose {
                point(c);
            }
            for (_, c) in &mut self.parked {
                point(c);
            }
            for (id, c) in &mut self.closed_drafts {
                point(c);
                if *id == made {
                    *id = real.clone();
                }
            }
            for d in &mut self.local_drafts {
                if d.row == made && d.job.account == account {
                    d.row = real.clone();
                    d.made_up = false;
                }
            }
            if let Some(deleted) = self.hidden_drafts.remove(&(made.clone(), account.clone())) {
                self.hidden_drafts.insert((real.clone(), account), deleted);
            }
        }
    }

    /// Edit draft on a made-up row: its composer, still saving or closed since.
    fn reopen_made_up(&mut self, id: &str, in_window: bool, cx: &mut Context<Self>) {
        let parked = self
            .parked
            .iter()
            .find(|(kind, c)| matches!(kind, Parked::Closing) && c.listed_as.as_deref() == Some(id))
            .map(|(_, c)| c.serial);
        let serial = match parked {
            Some(serial) => serial,
            None => {
                let Some(pos) = self.closed_drafts.iter().position(|(i, _)| i == id) else {
                    // Gone with an earlier listing: Drafts shows its real row.
                    self.refresh(cx);
                    return;
                };
                let (_, composer) = self.closed_drafts.remove(pos);
                let serial = composer.serial;
                self.parked.push((Parked::Closing, composer));
                serial
            }
        };
        self.bring_back(serial, in_window, cx);
    }

    /// The composer closed on the draft in this row of Drafts whose last edits are still
    /// being saved (`Parked::Closing`), by its serial: Edit draft brings it back
    /// (`bring_back`) rather than wait for that save.
    pub(super) fn closing_on(&self, mail: &Mail) -> Option<u64> {
        let id = mail.id.as_deref()?;
        let account = self.account_of(mail);
        let shown = self.account_id.as_str();
        self.parked
            .iter()
            .find(|(kind, c)| {
                *kind == Parked::Closing
                    && c.listed_as.as_deref() == Some(id)
                    && c.account.as_deref().unwrap_or(shown) == account
            })
            .map(|(_, c)| c.serial)
    }

    /// Edit draft on a row whose composer was closed and is kept (parked, or set aside):
    /// it comes back, `in_window` in a window of its own. A save it has on its way goes on,
    /// answered to it on screen (`composer_saved`).
    fn bring_back(&mut self, serial: u64, in_window: bool, cx: &mut Context<Self>) {
        self.replace_compose(cx);
        self.unpark(serial, cx);
        // Its row in Drafts was opened: a draft the user kept.
        if let Some(composer) = &mut self.compose {
            composer.keep_draft = true;
        }
        if in_window && self.compose.is_some() {
            self.detach_compose(cx);
        }
        cx.notify();
    }

    /// The composer with a draft fetched for its row in Drafts (thread `thread`).
    fn open_fetched_draft(
        &mut self,
        draft: mail::Draft,
        account: String,
        thread: String,
        in_window: bool,
        cx: &mut Context<Self>,
    ) {
        let draft_id = draft.id.clone();
        let shown = self.shown_draft();
        if !self.edit_draft(draft, Some(account.clone()), cx) {
            return;
        }
        if !in_window {
            self.dock_draft(&thread, &account, shown);
        }
        if let Some(composer) = &mut self.compose {
            composer.listed_as = Some(thread);
        }
        // Scheduled to send: editing it keeps its time (`draft_resaved`).
        self.opening_scheduled_draft(&account, &draft_id);
        if in_window {
            self.detach_compose(cx);
        }
    }

    /// Opens an assistant's draft from its conversation, in the main window: where it is
    /// listed as its row there opens it, else as a new message. The keyboard stays out of it
    /// (`Composer::for_assistant`). Whether it opened; never in place of a message being
    /// written (`draft_room`).
    pub(super) fn open_assistants_draft(
        &mut self,
        draft: mail::Draft,
        account: String,
        cx: &mut Context<Self>,
    ) -> bool {
        let id = draft.id.clone();
        let thread = draft.thread_id.clone();
        let listed = !thread.is_empty() && self.row_of(&thread, &account).is_some();
        self.on_desk(None, cx, |this, cx| {
            if listed {
                this.open_fetched_draft(draft, account, thread, false, cx);
            } else {
                this.edit_draft(draft, Some(account), cx);
            }
        });
        let opened = |c: &Composer| c.draft_id.as_deref() == Some(id.as_str());
        let Some(serial) = self.composers().find(|c| opened(c)).map(|c| c.serial) else {
            return false;
        };
        self.on_serial(serial, cx, |this, _| {
            if let Some(composer) = &mut this.compose {
                composer.for_assistant = true;
                composer.focus_body = false;
            }
            this.pending_focus = Some(this.focus.clone());
        });
        true
    }

    /// Whether the main window has room to open a draft: nothing being written there, and no
    /// question or sheet over it.
    pub(super) fn draft_room(&self) -> bool {
        !self.desk_busy(None) && !self.palette && !self.modal_open() && !self.compose_ask
    }

    /// A draft was saved: those fetched ahead may be older, the ones on their way too.
    pub(super) fn drafts_saved_over(&mut self) {
        // Which message each was is still known: asked for by its id from now on, should
        // what was just saved be another draft in its conversation.
        for ((thread, account), (draft, _)) in std::mem::take(&mut self.drafts_ready) {
            if let Some(row) = self.row_of(&thread, &account) {
                self.know_only_draft(row, &account, &draft.id);
            }
        }
        self.drafts_outdated.clone_from(&self.drafts_fetching);
    }

    /// Reads the conversation `on` again, open still, once the draft written in it is closed
    /// and saved: what it shows of that draft is from before.
    fn read_written(&mut self, on: ThreadKey, cx: &mut Context<Self>) {
        let open = self.mails.get(self.selected);
        if open.is_some_and(|m| self.thread_key(m) == on && !self.draft_saving(m)) {
            self.load_body(on.0, on.1, cx);
        }
    }

    /// Fetches ahead the draft in the open conversation, if it has one, in whichever mailbox
    /// (`prefetch_draft`).
    pub(super) fn prefetch_shown_draft(&mut self, cx: &mut Context<Self>) {
        let has = self.mails.get(self.selected).is_some_and(|m| {
            // One deleted to Trash leaves its label on the conversation.
            let its = || !m.loaded || self.draft_message(m).is_some();
            (self.in_drafts() || (crate::data::has_draft(m) && its()))
                && !crate::eml_files::is_file_mail(m)
                && !self.draft_saving(m)
        });
        if !has || self.is_demo() || self.in_scheduled() {
            return;
        }
        // Each click in the conversation comes here: not asked for while it is ready, nor
        // while it is being written.
        let ready = self.mails.get(self.selected).is_some_and(|m| {
            let key = (message_window::key_of(m), self.account_of(m).to_string());
            let fresh = |(_, at): &(mail::Draft, i64)| ready_still(*at);
            let written = self.composers().any(|c| {
                c.listed_as == m.id && c.account.as_ref().unwrap_or(&self.account_id) == &key.1
            });
            self.drafts_ready.get(&key).is_some_and(fresh) || written
        });
        if self.in_drafts() || !ready {
            self.prefetch_draft(self.selected, cx);
        }
    }

    /// The draft in the conversation `key` is not the one fetched ahead any more (changed
    /// elsewhere): that one is let go of, and the open conversation's fetched again.
    pub(super) fn draft_changed_in(&mut self, key: &ThreadKey, cx: &mut Context<Self>) {
        self.drafts_ready.remove(key);
        if self
            .mails
            .get(self.selected)
            .is_some_and(|m| self.thread_key(m) == *key)
        {
            self.prefetch_shown_draft(cx);
        }
    }

    /// Fetches the draft behind the row in Drafts at `index` in the background, so Edit
    /// draft (or a double-click) opens it at once. Each time the row is opened, as the draft
    /// may have changed elsewhere.
    pub(super) fn prefetch_draft(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(mail) = self.mails.get(index) else {
            return;
        };
        let key = (
            message_window::key_of(mail),
            self.account_of(mail).to_string(),
        );
        let (Some(client), Some(thread_id)) = (self.client_at(index), mail.id.clone()) else {
            return;
        };
        if made_up(&thread_id) {
            return; // its composer is here, not in Gmail
        }
        if !self.drafts_fetching.insert(key.clone()) {
            return; // already on its way
        }
        let generation = self.account_gen;
        let (checker, thread) = (client.clone(), thread_id.clone());
        // Saved here: asked for by its id, which a save keeps, as its thread may have just
        // changed. Not found by its id, it is gone.
        let by_id = self.saved_drafts.get(&key).cloned();
        // With another draft in its conversation, only by its own id: its thread, or the id
        // of the last one saved there, may be that other's.
        let known = self
            .draft_message(mail)
            .filter(|_| !self.only_draft(mail))
            .and_then(|at| self.known_draft(&Answered::at(mail, at), &key.1));
        let by_id = known.or(by_id);
        cx.spawn(async move |this, cx| {
            let asked_for = by_id.clone();
            let asked_by_id = by_id.is_some();
            let result = cx
                .background_executor()
                .spawn(async move {
                    match by_id {
                        Some(id) => client.draft(&id),
                        None => once_more(
                            // A row of one message (conversations off) names its thread.
                            || client.draft_for_thread(mail::thread_of_row(&thread_id)),
                            mail::is_gone,
                            || std::thread::sleep(ONCE_MORE_AFTER),
                        ),
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                this.drafts_fetching.remove(&key);
                if this.drafts_outdated.remove(&key) && this.account_gen == generation {
                    // Still wanted, or on screen: asked for again.
                    let wanted = this.draft_wanted.as_ref().is_some_and(|(k, ..)| *k == key);
                    match this.row_of(&thread, &key.1) {
                        Some(row) if wanted || row == this.selected => this.prefetch_draft(row, cx),
                        _ if wanted => this.draft_wanted = None,
                        _ => {}
                    }
                    cx.notify();
                    return;
                }
                let wanted = this
                    .draft_wanted
                    .as_ref()
                    .filter(|(k, ..)| *k == key)
                    .map(|(_, in_window, over)| (*in_window, *over));
                if wanted.is_some() {
                    this.draft_wanted = None;
                    cx.notify();
                }
                if this.account_gen != generation {
                    return;
                }
                if let Ok(draft) = &result
                    && let Some(row) = this.row_of(&thread, &key.1)
                {
                    this.know_only_draft(row, &key.1, &draft.id);
                }
                // In place of what was being written as it was asked for, not of a message
                // begun since.
                let room = |over| {
                    let open = this.desk_serial(None);
                    open.is_none() || open == over
                };
                let wanted_now = wanted.is_some_and(|(_, over)| room(over));
                match (result, wanted) {
                    // Opened from the main window's Drafts: in its composer (`desk.rs`).
                    (Ok(draft), Some((in_window, _))) if wanted_now => {
                        let (thread, account) = key;
                        this.on_desk(None, cx, |this, cx| {
                            this.open_fetched_draft(draft, account, thread, in_window, cx)
                        });
                    }
                    (Ok(draft), _) => {
                        this.drafts_ready.insert(key, (draft, now_ms()));
                    }
                    (Err(error), wanted) => {
                        // Sent, discarded or trashed where the change feed did not say:
                        // its row goes, rather than staying in Drafts with nothing behind it.
                        if error.is::<mail::DraftGone>() {
                            if asked_by_id {
                                this.saved_drafts.remove(&key);
                                this.known_drafts
                                    .retain(|_, id| Some(&*id) != asked_for.as_ref());
                            }
                            this.recheck_kept(&key.1, checker, thread, cx);
                        }
                        if wanted.is_some() {
                            this.fail(error, cx);
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The row in Drafts most like a draft written as `out` from `account`: same subject and
    /// first recipient, the newest. Only to hide it at once; Gmail's listing after the
    /// delete settles what is there.
    pub(super) fn draft_row_like(&self, account: &str, out: &mail::Outgoing) -> Option<String> {
        if self.mailbox.base() != View::Drafts {
            return None;
        }
        let first = out.to.split(',').next().unwrap_or_default().trim();
        let address = first
            .split_once('<')
            .map_or(first, |(_, rest)| rest.trim_end_matches('>'))
            .trim()
            .to_lowercase();
        let subject = out.subject.trim();
        self.mails
            .iter()
            .enumerate()
            .filter(|(i, _)| self.done.get(*i) != Some(&true))
            .map(|(_, m)| m)
            .filter(|m| self.account_of(m) == account)
            .filter(|m| m.id.as_deref().is_some_and(|id| !made_up(id)))
            .filter(|m| same_subject(&m.subject, subject))
            .filter(|m| m.sender_address.trim().to_lowercase() == address)
            .max_by_key(|m| m.timestamp_ms)
            .and_then(|m| m.id.clone())
    }

    /// Takes out of a conversation just read the drafts saved by a message still being
    /// written, waiting out Undo or on its way (`Composer::saved_messages`): Gmail keeps a
    /// draft in its conversation, and a copy saved before the last edits (a signature taken
    /// off, say) would show there as if it were the message. A conversation that is nothing
    /// but such a draft keeps it.
    pub(super) fn leave_out_own_drafts(&self, messages: &mut Vec<mail::Message>) {
        let saved: HashSet<&str> = self
            .composers()
            .chain(self.parked.iter().map(|(_, c)| c))
            .flat_map(|c| c.saved_messages.iter().map(String::as_str))
            .collect();
        // By its key where the provider names the message by it (Gmail), else by its
        // Message-ID (IMAP: the key is the folder's place for it, which a save does not say).
        let own = |m: &mail::Message| {
            m.own_copy && (saved.contains(m.key.as_str()) || saved.contains(m.message_id.as_str()))
        };
        if messages.iter().any(|m| !own(m)) {
            messages.retain(|m| !own(m));
        }
    }

    /// Takes out of `view`'s list (`shown`: the account of rows that name none) the drafts
    /// discarded or sent here, until a listing no longer has them. Only in Drafts: a reply's
    /// draft has its conversation's id, which every other mailbox lists for its messages.
    pub(super) fn leave_out_hidden_drafts(&self, view: View, shown: &str, mails: &mut Vec<Mail>) {
        if self.hidden_drafts.is_empty() || view.base() != View::Drafts {
            return;
        }
        mails.retain(|m| {
            let account = m.account.clone().unwrap_or_else(|| shown.to_string());
            m.id.clone()
                .is_none_or(|id| !self.hidden_drafts.contains_key(&(id, account)))
        });
    }

    /// The conversation `id` of `account`, in any list here that has it.
    fn listed_thread(&self, account: &str, id: &str) -> Option<&Mail> {
        self.mails
            .iter()
            .chain(self.cache.values().flatten())
            .find(|m| m.id.as_deref() == Some(id) && self.account_of(m) == account)
    }

    /// The draft `draft` of the row `id` in Drafts is gone, deleted or sent: the row is
    /// hidden until a listing no longer has it. One whose conversation has another draft,
    /// saved elsewhere since it was listed here, is that one's: shown again.
    pub(super) fn draft_row_gone(
        &mut self,
        account: &str,
        id: &str,
        draft: String,
        cx: &mut Context<Self>,
    ) {
        let key = (id.to_string(), account.to_string());
        let Some(deleted) = self.hidden_drafts.get_mut(&key) else {
            return;
        };
        *deleted = true;
        let Some(client) = self.client_for(Some(account)) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let thread = key.0.clone();
            let left = cx
                .background_executor()
                .spawn(async move { client.draft_for_thread(mail::thread_of_row(&thread)) })
                .await;
            if !left.is_ok_and(|left| left.id != draft) {
                return;
            }
            this.update(cx, |this, cx| {
                // Even when a listing came first, and the row is waited for no longer: it
                // was left out of that one, and would be of the next.
                let (id, account) = key;
                this.show_draft_row(Some(account.clone()), &id, true, cx);
                this.drafts_changed(&account, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Hides (or shows again) a discarded draft's row in Drafts while its delete waits out
    /// the undo delay; the listing after the delete has it gone for good. A row stands for
    /// its whole conversation: with another draft in it, it stays, and is still counted.
    pub(super) fn show_draft_row(
        &mut self,
        account: Option<String>,
        id: &str,
        show: bool,
        cx: &mut Context<Self>,
    ) {
        let shown = self.account_id.clone();
        let account = account.unwrap_or_else(|| shown.clone());
        let key = (id.to_string(), account.clone());
        let another = |m: &Mail| crate::tally::drafts_in(&m.message_labels, m.listed_in) > 1;
        if !show && self.listed_thread(&account, id).is_some_and(another) {
            return;
        }
        // Out of Drafts, or back: its count moves with it, and every list of Drafts kept
        // for a return (the account's, every account's) leaves it out until it is undone.
        let moved = if show {
            self.pending.forget(View::Drafts, &account, id);
            self.hidden_drafts.remove(&key).is_some()
        } else {
            self.pending.remove(View::Drafts, &account, id);
            self.hidden_drafts.insert(key, false).is_none()
        };
        if moved {
            let total = if show { 1 } else { -1 };
            self.shift_counts(&account, &[("DRAFT".to_string(), 0, total)]);
        }
        // Only Drafts lists the draft's row: elsewhere the same id is its conversation's
        // (a reply's draft), which stays (sent from Drafts, then the inbox opened).
        if self.mailbox.base() != View::Drafts {
            return;
        }
        let mut changed = false;
        for index in 0..self.mails.len() {
            let mail = &self.mails[index];
            if mail.id.as_deref() == Some(id)
                && self.account_of(mail) == account
                && !self.history.contains(&index)
            {
                self.done[index] = !show;
                changed = true;
            }
        }
        if !changed {
            return;
        }
        let visible = self.own_rows();
        if super::threads::settle_after_done(
            &self.done,
            &mut self.picked,
            &mut self.selected,
            &visible,
        ) {
            self.load_selected(cx);
        }
        cx.notify();
    }

    /// Shows a composer's draft in Drafts as it is being saved, before Gmail lists it: its
    /// row brought up to date, or for a new draft a row made up from it, until Drafts is
    /// listed again (`composer_saved`).
    pub(super) fn show_in_drafts(&mut self, serial: u64, cx: &mut Context<Self>) {
        let shown = self.account_id.clone();
        // Its row stands in anew, under the same key (`STANDS_IN`): a hand-over of when it
        // last did, not yet made, is not for this one.
        let standing = format!("<{STANDS_IN}{serial}>");
        self.stood_in
            .retain(|(old, new)| !old.contains(&standing) && !new.contains(&standing));
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        let account = composer.account.clone().unwrap_or_else(|| shown.clone());
        // Saved already, with nothing more to save: no save will come to take its made-up row
        // out of `pending` (`composer_saved`), so it is shown without, until the listing
        // asked for below has the real one.
        let confirmed = composer.draft_id.is_some() && !composer.dirty() && !composer.saving;
        let out = composer.outgoing(cx);
        // Saved before and listed by Gmail since: that row is the one to bring up to date.
        if composer.listed_as.is_none()
            && composer.draft_id.is_some()
            && let Some(id) = self.draft_row_like(&account, &out)
        {
            let Some(composer) = self.composer_mut(serial) else {
                return;
            };
            composer.listed_as = Some(id);
            composer.listed_new = false;
        }
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        let mut made_now = false;
        let id = match composer.listed_as.clone() {
            Some(id) => id,
            None => {
                composer.listed_new = true;
                made_now = true;
                let id = format!("{MADE_UP}{serial}");
                composer.listed_as = Some(id.clone());
                id
            }
        };
        // A new draft in Drafts: counted there as its row shows.
        if made_now {
            self.shift_counts(&account, &[("DRAFT".to_string(), 0, 1)]);
        }
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        let new = composer.listed_new;
        // A reply shown in its conversation is shown there (`show_on_its_way`), its row in
        // Drafts read again as before.
        let in_conversation = composer.answers.is_some() && composer.reply.is_some();
        let draft = ListedDraft {
            serial,
            id,
            account,
            new,
            in_conversation,
            confirmed,
            kept: composer.kept.clone(),
        };
        self.list_draft(draft, &out, cx);
    }

    /// Lists `draft`, written as `out`, in Drafts (`show_in_drafts`).
    pub(super) fn list_draft(
        &mut self,
        draft: ListedDraft,
        out: &mail::Outgoing,
        cx: &mut Context<Self>,
    ) {
        let ListedDraft {
            serial,
            id,
            account,
            new,
            in_conversation,
            confirmed,
            kept,
        } = draft;
        let shown = self.account_id.clone();
        // Written in the conversation on screen, which stays around it.
        let in_place = self
            .composer_mut(serial)
            .is_some_and(|c| c.writes.is_some())
            && self.mails.get(self.selected).is_some_and(|m| {
                m.id.as_deref() == Some(id.as_str()) && self.account_of(m) == account
            });
        let first = out.to.split(',').next().unwrap_or_default().trim();
        let (name, address) = match first.split_once('<') {
            Some((name, rest)) => (
                name.trim().trim_matches('"').trim(),
                rest.trim_end_matches('>').trim(),
            ),
            None => ("", first),
        };
        let snippet: String = out.body.split_whitespace().collect::<Vec<_>>().join(" ");
        let calendars: Vec<bool> = out
            .files
            .iter()
            .map(|f| (&f.name, &f.mime))
            .chain(out.kept.iter().map(|a| (&a.name, &a.mime)))
            .map(|(name, mime)| mail::is_invite_file(name, mime))
            .collect();
        let summary = mail::Summary {
            id: id.clone(),
            sender: if name.is_empty() { address } else { name }.to_string(),
            sender_address: address.to_string(),
            brand_domain: None,
            authenticity: mail::Authenticity::Unknown,
            proof: mail::Proof::Unread,
            subject: out.subject.trim().to_string(),
            snippet: snippet.chars().take(200).collect(),
            timestamp_ms: now_ms(),
            received_ms: None,
            arrived_ms: None,
            message_count: 1,
            unread: false,
            starred: false,
            labels: vec!["DRAFT".into()],
            message_labels: vec![vec!["DRAFT".into()]],
            senders: Vec::new(),
            // Whether it carries an invitation and other files, as Drafts will say once
            // Gmail has the draft (by the engine's rule, so the row does not change then).
            message_ids: Vec::new(),
            has_attachments: Some(calendars.contains(&false)),
            has_invite: Some(calendars.contains(&true)),
            people: Vec::new(),
            shapes: Vec::new(),
        };
        let mut row: Mail = nimbra_core::listing::Row::from_summary(summary).into();
        row.account = (account != shown).then(|| account.clone());
        // Its content as written, so a made-up row opens without asking Gmail.
        let me = self
            .signature_accounts()
            .into_iter()
            .find(|(a, _)| *a == account)
            .map(|(_, email)| email)
            .unwrap_or_else(|| self.account.to_string());
        let people = |list: &str| -> Vec<mail::Person> {
            list.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|one| match one.split_once('<') {
                    Some((name, rest)) => mail::Person {
                        name: name.trim().trim_matches('"').trim().to_string(),
                        address: rest.trim_end_matches('>').trim().to_string(),
                    },
                    None => mail::Person {
                        name: String::new(),
                        address: one.to_string(),
                    },
                })
                .collect()
        };
        row.header.from = mail::Person {
            name: String::new(),
            address: me,
        };
        row.header.to = people(&out.to);
        row.header.cc = people(&out.cc);
        row.header.date_ms = row.timestamp_ms;
        let paragraphs: Vec<String> = out
            .body
            .split("\n\n")
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        row.body = nimbra_core::rich::from_text(paragraphs).into();
        // The signature's own pictures as they are sent, not by the address they are kept under.
        row.html = out
            .html
            .as_deref()
            .map(|html| nimbra_core::signature_pictures::embed(html).as_ref().into());
        row.loaded = new;
        // Its row where it is listed now (on screen, or kept for a return): brought up to
        // date in place.
        let mut found = false;
        let here = self.mailbox;
        for (view, mail) in self
            .mails
            .iter_mut()
            .map(|m| (here, m))
            .chain(
                self.cache
                    .iter_mut()
                    .flat_map(|(view, list)| list.iter_mut().map(|m| (*view, m))),
            )
            .filter(|(_, m)| m.id.as_deref() == Some(id.as_str()))
            .filter(|(_, m)| m.account.as_deref().unwrap_or(&shown) == account)
        {
            mail.sender = row.sender.clone();
            // Gmail's row has its thread's subject ("Plan" for a reply "Re: Plan"), which its
            // next listing brings back: left as it is.
            if new {
                mail.subject = row.subject.clone();
            }
            mail.snippet = row.snippet.clone();
            // The draft is its newest message: only Drafts and Sent list it by that.
            mail.newest_ms = Some(row.timestamp_ms);
            mail.timestamp_ms = mail::shown_ms(view, row.timestamp_ms, mail.received_ms);
            mail.refresh_time();
            if new {
                mail.header = row.header.clone();
                mail.body = row.body.clone();
                mail.html = row.html.clone();
                mail.loaded = true;
            } else if view.base() == View::Drafts
                && !in_conversation
                && mail.earlier.is_empty()
                && mail.message_count <= 1
            {
                // The draft alone in its row in Drafts: shown as it was written at once, not
                // once a slow server has saved it and been asked for it again (its row does
                // not open meanwhile, `draft_saving`). Read then (`load_selected`), its
                // copy taking this one's place where the reader shows it.
                mail.subject = row.subject.clone();
                mail.header.message_id = format!("{STANDS_IN}{serial}");
                mail.header.to = row.header.to.clone();
                mail.header.cc = row.header.cc.clone();
                mail.header.bcc = people(&out.bcc);
                mail.header.date_ms = row.header.date_ms;
                mail.header.attachments = kept.clone();
                mail.body = row.body.clone();
                mail.html = row.html.clone();
                mail.loaded = true;
            } else if view != here || view.base() == View::Drafts || !in_place {
                // Gmail's row: its content is fetched again when it is opened. But written in
                // its conversation, which stays on screen around it, that is read again once
                // the composer closes (`read_written`).
                mail.loaded = false;
            }
            found = true;
        }
        if found && !new {
            cx.notify();
            return;
        }
        // Not listed yet: in Drafts now, as new mail is in the Inbox (`arrived`).
        self.pending.add(View::Drafts, &account, &row);
        let refresh_after = confirmed;
        for view in [View::Drafts, View::every(View::Drafts)] {
            if view == self.mailbox {
                continue;
            }
            if let Some(list) = self.cache.get_mut(&view) {
                self.pending.apply(
                    view,
                    &shown,
                    list,
                    false,
                    |_| false,
                    |m| m.account.clone().unwrap_or_else(|| shown.clone()),
                    |a| spaces::in_shown_space(&self.settings, a),
                );
            }
        }
        let here = self.mailbox == View::every(View::Drafts)
            || (self.mailbox == View::Drafts && account == shown);
        if !here || self.status != Status::Ready || found {
            if refresh_after {
                self.pending.forget(View::Drafts, &account, &id);
            }
            cx.notify();
            return;
        }
        let mut fresh = self.listed();
        self.pending.apply(
            self.mailbox,
            &shown,
            &mut fresh,
            false,
            |_| false,
            |m| m.account.clone().unwrap_or_else(|| shown.clone()),
            |a| spaces::in_shown_space(&self.settings, a),
        );
        let pending = std::mem::take(&mut self.pending);
        let said = self.said_now();
        self.install(fresh, cx);
        self.pending = pending;
        self.say_again(said);
        if refresh_after {
            self.pending.forget(View::Drafts, &account, &id);
            self.refresh(cx);
        }
        cx.notify();
    }

    /// Asks whether each open composer's draft is still in Drafts (one light request each,
    /// at most every `RECHECK_MS`): one sent or deleted elsewhere since says so, and what is
    /// written from then on is a new draft. A composer with unsaved edits finds out as it
    /// saves them (`save_or_redraft`).
    pub(super) fn recheck_drafts(&mut self, cx: &mut Context<Self>) {
        let now = now_ms();
        let due: Vec<_> = self
            .composers()
            .chain(self.parked.iter().map(|(_, c)| c))
            .filter(|c| {
                !c.saving && !c.sending && now - c.in_drafts_at.max(c.checked_at) >= RECHECK_MS
            })
            .filter_map(|c| {
                let id = c.draft_id.clone()?;
                Some((
                    c.serial,
                    id,
                    c.account.clone(),
                    c.draft_thread(),
                    c.in_drafts_at,
                ))
            })
            .collect();
        for (serial, id, account, thread, in_drafts_at) in due {
            let Some(client) = self.client_for(account.as_deref()) else {
                continue;
            };
            if let Some(composer) = self.composer_mut(serial) {
                // Not asked again while this one runs.
                composer.checked_at = now;
            }
            let asked = id.clone();
            cx.spawn(async move |this, cx| {
                let gone = cx
                    .background_executor()
                    .spawn(async move {
                        match client.draft_exists(&asked) {
                            Ok(true) => Ok(()),
                            Ok(false) => Err(thread.as_deref().is_some_and(|thread| {
                                client.sent_since(thread, in_drafts_at).unwrap_or(false)
                            })),
                            // Offline, or Gmail failing: asked again next time.
                            Err(_) => Ok(()),
                        }
                    })
                    .await;
                this.update(cx, |this, cx| {
                    let Some(composer) = this.composer_mut(serial) else {
                        return;
                    };
                    // Saved since (a new draft, or the same one again): that save knows.
                    if composer.saving || composer.draft_id.as_deref() != Some(id.as_str()) {
                        return;
                    }
                    let Err(sent) = gone else {
                        return;
                    };
                    composer.draft_id = None;
                    composer.saved_thread = None;
                    composer.saved = false;
                    composer.save_failed = true;
                    composer.error = Some(if sent {
                        SentElsewhere.to_string().into()
                    } else {
                        t!("compose-draft-deleted-elsewhere")
                    });
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// Whether a composer in another window has the draft behind this row of Drafts:
    /// `Some(that window)`, `Some(None)` for the main window.
    fn draft_open_in(&self, mail: &Mail) -> Option<Option<gpui::AnyWindowHandle>> {
        let id = mail.id.as_deref()?;
        let account = self.account_of(mail);
        let shown = self.account_id.as_str();
        self.desk_with(|c| {
            c.listed_as.as_deref() == Some(id) && c.account.as_deref().unwrap_or(shown) == account
        })
    }

    /// The draft in this row is being saved now (its composer open and saving, or closed
    /// and its last edits on their way): the row is drawn dimmed and does not open until
    /// the save is answered, as what it lists is about to change.
    pub(super) fn draft_saving(&self, mail: &Mail) -> bool {
        let Some(id) = mail.id.as_deref() else {
            return false;
        };
        let account = self.account_of(mail);
        let shown = self.account_id.as_str();
        let its = |c: &Composer| {
            c.listed_as.as_deref() == Some(id) && c.account.as_deref().unwrap_or(shown) == account
        };
        self.compose.iter().any(|c| its(c) && c.saving)
            || self
                .parked
                .iter()
                .any(|(kind, c)| its(c) && (c.saving || *kind == Parked::Closing))
    }

    /// The key the reader's email shows under now (`mail_views::message_key`) when the open
    /// row stands in for its draft (`stands_in`): before it changes (`stood_in_now`).
    pub(super) fn standing_in_key(&self) -> Option<String> {
        let mail = self.open_mail()?;
        stands_in(&mail.header)
            .then(|| crate::mail_views::message_key(&self.original_thread(&mail), &mail, 0))
    }

    /// The open row stood in for its draft, its email under `before` (`standing_in_key`),
    /// and has changed since: moved to the draft's new thread, or the server's copy in its
    /// place. Its view goes to its new key at the reader's next frame, so it goes on
    /// showing until the new page has loaded in it, instead of a view that starts blank.
    pub(super) fn stood_in_now(&mut self, before: Option<String>) {
        let Some(before) = before else {
            return;
        };
        let Some(now) = self
            .open_mail()
            .map(|mail| crate::mail_views::message_key(&self.original_thread(&mail), &mail, 0))
        else {
            return;
        };
        if now != before {
            self.stood_in.push((before, now));
            let old = self.stood_in.len().saturating_sub(STOOD_IN);
            self.stood_in.drain(..old);
        }
    }

    /// Whether the draft `id` of `account` is `composer`'s.
    fn is_draft_of(&self, composer: &Composer, account: &str, id: &str) -> bool {
        composer.account.as_deref().unwrap_or(&self.account_id) == account && composer.has_draft(id)
    }

    /// Lets go of the closed composers kept to come back (from a row made up in Drafts, or
    /// with Undo) that have the draft `id` of `account`: it opens anew, and one of them would
    /// be a second composer on it.
    fn drop_set_aside(&mut self, account: &str, id: &str) {
        let mut kept = std::mem::take(&mut self.closed_drafts);
        kept.retain(|(_, c)| !self.is_draft_of(c, account, id));
        self.closed_drafts = kept;
        if let Some(mut replaced) = self.replaced.take() {
            replaced.kept = replaced.kept.filter(|c| !self.is_draft_of(c, account, id));
            self.replaced = Some(replaced);
        }
    }

    /// Who has the draft `id` of `account` here, if anyone: a composer in a window first.
    pub(super) fn draft_holder(&self, account: &str, id: &str) -> Option<DraftHolder> {
        let its = |c: &Composer| self.is_draft_of(c, account, id);
        if self.compose.as_ref().is_some_and(its) {
            return Some(DraftHolder::Window(self.desk_at));
        }
        if let Some(window) = self.desk_with(its) {
            return Some(DraftHolder::Window(window));
        }
        let parked = self.parked.iter().find(|(_, c)| its(c));
        match parked.map(|(kind, _)| kind) {
            Some(Parked::Closing | Parked::Discarded) => Some(DraftHolder::Closed),
            Some(Parked::Sending | Parked::InFlight) => Some(DraftHolder::Sending),
            None => self
                .sends_draft(account, id)
                .then_some(DraftHolder::Sending),
        }
    }

    /// Opens `draft` in the composer, from `account` (whose draft it is; `None`: as a new
    /// message is), so it is saved and sent there again. A draft is in one composer at most,
    /// and in none once it is sent, or two would save over it and send it twice: its window
    /// comes forward instead, or it says it is being sent. False when no composer opens for
    /// it, also as a sheet or a question is over the window: what is written there stays.
    pub(super) fn edit_draft(
        &mut self,
        draft: mail::Draft,
        account: Option<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        let whose = account.clone().unwrap_or_else(|| self.account_id.clone());
        match self.draft_holder(&whose, &draft.id) {
            Some(DraftHolder::Window(window)) => {
                bring_forward(window, cx);
                return false;
            }
            Some(DraftHolder::Sending) => {
                self.tell(if self.goes_to_drafts(&whose, &draft.id) {
                    t!("sending-called-back", n = 1)
                } else {
                    t!("scheduling-being-sent")
                });
                cx.notify();
                return false;
            }
            Some(DraftHolder::Closed) => return false,
            None => {}
        }
        let before = self.compose.as_ref().map(|c| c.serial);
        self.open_compose(ComposeKind::New, cx);
        if self.compose.as_ref().map(|c| c.serial) == before {
            return false;
        }
        self.drop_set_aside(&whose, &draft.id);
        let Some(mut composer) = self.compose.take() else {
            return false;
        };
        // Opened from Drafts: the user kept it there. Its Bcc is the one it was saved with,
        // Always Bcc's included or taken out.
        composer.keep_draft = true;
        let added = std::mem::take(&mut composer.always_bcc);
        composer.chips[2].retain(|c| !added.iter().any(|a| a.eq_ignore_ascii_case(c)));
        composer.show_cc = false;
        if account.is_some() {
            composer.account = account;
        }
        // From one of the account's aliases, as it was saved; its own address otherwise
        // (or when the alias has gone from Settings since).
        let home = composer
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        composer.from = draft
            .from
            .as_ref()
            .and_then(|from| draft_alias(self.account_ref(&home), from));
        // As it was saved, even without the certificate here: sending then says so, rather
        // than letting a message meant to be encrypted go out in the clear.
        composer.protection = draft.protection;
        composer
            .to
            .update(cx, |input, cx| input.set(draft.to, usize::MAX, cx));
        composer
            .subject
            .update(cx, |input, cx| input.set(draft.subject, usize::MAX, cx));
        // One field per line of the part the user wrote.
        // (The plain fields have no signature apart: a draft's stays in its text there.)
        for (n, text) in draft.body.lines().enumerate() {
            let text = text.to_string();
            if n == 0 {
                composer.lines[0].update(cx, |input, cx| input.set(text, 0, cx));
            } else {
                let (line, subscription) = self.new_field(Field::Line(n), "", cx);
                line.update(cx, |input, cx| input.set(text, 0, cx));
                composer.lines.push(line);
                composer._subscriptions.push(subscription);
            }
        }
        composer.show_cc = !draft.cc.trim().is_empty() || !draft.bcc.trim().is_empty();
        let (cc, bcc) = (draft.cc, draft.bcc);
        composer
            .cc
            .update(cx, |input, cx| input.set(cc, usize::MAX, cx));
        composer
            .bcc
            .update(cx, |input, cx| input.set(bcc, usize::MAX, cx));
        for field in [Field::To, Field::Cc, Field::Bcc] {
            composer.chipify(field, true, cx);
        }
        // Those of its Bcc Always Bcc has for its account go if From changes account.
        composer.always_bcc = self
            .settings
            .always_bcc_of(&home)
            .iter()
            .filter(|a| composer.chips[2].iter().any(|c| c.eq_ignore_ascii_case(a)))
            .cloned()
            .collect();
        composer.kept = draft.attachments;
        // With a quote: what was written goes in the editor, and the draft's own quote block
        // stays as it is, to go back under it on every save.
        let mut quoted_html = None;
        let html = draft
            .html
            .as_deref()
            .and_then(|html| {
                if draft.quoted.is_some() {
                    let (own, quote) = crate::editor::draft_parts(html)?;
                    quoted_html = Some(quote);
                    Some(own)
                } else {
                    Some(html.to_string())
                }
            })
            .unwrap_or_else(|| crate::editor::text_to_html(&draft.body));
        // Saved with a signature of its own: it stays apart, as it was. A draft from
        // before (its signature in the text) or without one starts with none, so nothing
        // is added twice.
        let (html, signature) = crate::editor::split_signature(&html);
        let from = composer
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        // One that matches no saved signature was edited for this message: it counts as an
        // edit of the address's own signature, so it keeps a name and can be reset.
        let fallback = self
            .default_signature_for(&from, composer.from.as_ref())
            .map(|(id, _)| id);
        composer.signature = signature.map(|html| {
            // Its picture is a `data:` image again: the kept one it was.
            let html = crate::signature::from_message(&html);
            // As a saved one is written in Settings, which cleaning may write otherwise. One
            // of another account's is that one still: From changed under it.
            let own = self.settings.signatures_of(&from);
            own.chain(&self.settings.signatures)
                .map(|s| (s.id.clone(), s.full_html()))
                .find(|(_, saved)| *saved == html || crate::signature::clean(saved) == html)
                .unwrap_or_else(|| (fallback.unwrap_or_default(), html))
        });
        composer.show_signature = true;
        composer.load = Some(html);
        composer.focus_body = composer.rich;
        composer.draft_id = Some(draft.id);
        composer.quoted = draft.quoted;
        composer.quoted_html = quoted_html;
        // A reply's draft answers its conversation, as the reply it was written as: sent,
        // it shows there at once (`show_on_its_way`).
        composer.answers = draft
            .reply
            .as_ref()
            .filter(|r| !r.thread_id.is_empty())
            .map(|r| (home.clone(), r.thread_id.clone()));
        composer.reply = draft.reply;
        composer.folded = composer.reply.is_some()
            && !composer.chips[0].is_empty()
            && composer.always_bcc.is_empty();
        self.pending_focus = Some(if composer.rich {
            self.editor_focus.clone()
        } else {
            composer.lines[0].read(cx).focus_handle(cx)
        });
        self.compose = Some(composer);
        cx.notify();
        true
    }

    /// Saves the composer's contents to Gmail's Drafts without sending anything.
    /// ⌘S: saves the draft now.
    pub(super) fn save_draft(&mut self, cx: &mut Context<Self>) {
        if let Some(composer) = &mut self.compose {
            composer.keep_draft = true;
        }
        if let Some(serial) = self.compose.as_ref().map(|c| c.serial) {
            self.save_composer(serial, true, cx);
        }
    }

    /// The composer with this serial: open (in any window's desk) or parked.
    pub(super) fn composer_mut(&mut self, serial: u64) -> Option<&mut Composer> {
        if self.compose.as_ref().is_some_and(|c| c.serial == serial) {
            return self.compose.as_mut();
        }
        if self.desks.iter().any(|d| d.has_serial(serial)) {
            return self.desk_composer_mut(serial);
        }
        self.parked
            .iter_mut()
            .find(|(_, c)| c.serial == serial)
            .map(|(_, c)| c)
    }

    /// The composer holds words its draft doesn't have yet: they are saved with the user's
    /// next change, or when it closes.
    pub(super) fn composer_unsaved(&mut self) {
        if let Some(composer) = &mut self.compose {
            composer.edits += 1;
            composer.saved = false;
        }
    }

    /// Something in the composer changed: save the draft once typing pauses.
    pub(super) fn composer_changed(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        // An address Reply all added and the user took out is theirs if it comes back: Reply
        // leaves it then.
        if let Some(choice) = &mut composer.answer {
            let chips = &composer.chips;
            choice
                .added
                .retain(|a| chips.iter().flatten().any(|c| c.eq_ignore_ascii_case(a)));
        }
        composer.variables_changed(cx);
        composer.edits += 1;
        composer.saved = false;
        let (serial, edits) = (composer.serial, composer.edits);
        // Attachments and inline images make every save an upload, so those wait longer.
        let pause = if composer.files.is_empty()
            && composer.kept.is_empty()
            && !crate::paste_media::has_inline_images(&composer.html)
        {
            2500
        } else {
            10_000
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(pause))
                .await;
            this.update(cx, |this, cx| {
                // Still open (in whichever window) with no edit since.
                if this
                    .composers()
                    .any(|c| c.serial == serial && c.edits == edits)
                {
                    this.save_composer(serial, false, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Saves a composer's message as a Gmail draft (new, or over the one it has).
    /// `explicit` is ⌘S or a step that needs the draft (Send later); otherwise only unsaved
    /// edits with something in them are saved.
    pub(super) fn save_composer(&mut self, serial: u64, explicit: bool, cx: &mut Context<Self>) {
        let from = self.composer_mut(serial).and_then(|c| c.account.clone());
        let client = self.client_for(from.as_deref());
        let Some(client) = client else {
            let why = if self.is_demo() {
                t!("compose-sample-mode-drafts")
            } else {
                self.not_connected(from.as_deref().unwrap_or(&self.account_id))
            };
            if explicit && let Some(composer) = self.composer_mut(serial) {
                composer.error = Some(why);
                cx.notify();
            }
            return;
        };
        // Saved on purpose (⌘S, or closed to keep): in Drafts at once.
        let closing = self
            .parked
            .iter()
            .any(|(kind, c)| c.serial == serial && matches!(kind, Parked::Closing));
        if (explicit || closing) && self.composer_mut(serial).is_some_and(|c| !c.sending) {
            self.show_in_drafts(serial, cx);
        }
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        if composer.sending {
            return;
        }
        // Asked for while one runs: that one's answer saves again if it missed edits.
        if composer.saving {
            return;
        }
        if !explicit
            && composer.after_save.is_none()
            && (!composer.dirty() || !composer.has_content(cx))
        {
            return;
        }
        let outgoing = composer.outgoing(cx);
        let draft_id = composer.draft_id.clone();
        let edits = composer.edits;
        composer.saving = true;
        if explicit {
            composer.error = None;
        }
        let saved_as = composer.saved_as.clone();
        let thread = composer.draft_thread();
        let in_drafts_at = composer.in_drafts_at;
        // The account it saves to, should the composer's From change on the way.
        let saved_in = from.clone().unwrap_or_else(|| self.account_id.clone());
        let outgoing = sent_as(&self.settings.accounts, &saved_in, outgoing);
        let saving_client = client.clone();
        cx.notify();
        let working = self.saves.begin();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    let began = std::time::Instant::now();
                    let saved = save_or_redraft(
                        &*client,
                        draft_id.as_deref(),
                        thread.as_deref(),
                        in_drafts_at,
                        &outgoing,
                    );
                    super::outgoing::note_slow("saving a draft", began);
                    if let Ok(saved) = &saved {
                        *saved_as
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner) =
                            Some((saved.id.clone(), edits));
                    }
                    saved
                })
                .await;
            this.update(cx, |this, cx| {
                this.composer_saved(
                    serial,
                    edits,
                    explicit,
                    result,
                    (saved_in, saving_client),
                    cx,
                )
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn composer_saved(
        &mut self,
        serial: u64,
        edits: u64,
        explicit: bool,
        result: anyhow::Result<mail::SavedDraft>,
        (saved_in, saved_with): (String, Arc<mail::Client>),
        cx: &mut Context<Self>,
    ) {
        self.late_save_ended(serial, &result, &saved_in, &saved_with, cx);
        let result = match result {
            // The message being written goes with the account signed out, as its closed ones
            // do, and is kept for its Drafts (`fail`).
            Err(error) if self.shown_signed_out(&error) => {
                self.fail(error, cx);
                return;
            }
            other => other,
        };
        let kind = self
            .parked
            .iter()
            .find(|(_, c)| c.serial == serial)
            .map(|(k, _)| *k);
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        composer.saving = false;
        let shown = self.account_id.clone();
        // Not reached, it is kept on this computer where there is a store to keep it in.
        // What goes out at Send, or is discarded, is not; nor what needs the draft on its
        // server (Send later, a scheduled one moved to another account).
        let keeps = matches!(kind, None | Some(Parked::Closing)) && {
            let account = self
                .composer_mut(serial)
                .filter(|c| c.after_save.is_none() && c.moved_time.is_none())
                .map(|c| c.account.clone().unwrap_or(shown.clone()));
            account.is_some_and(|account| self.store_of(&account).is_some())
        };
        // Drafts' count asked for while it was saving may not have it yet.
        self.tally.touch(&saved_in);
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        let now_from = composer.account.clone().unwrap_or(shown);
        let previous = composer.draft_id.clone();
        let mut resaved: Option<String> = None;
        let mut moved: Option<(String, String)> = None;
        let mut elsewhere = false;
        let mut left = None;
        let mut dropped = false;
        let mut waits = None;
        let ok = match result {
            // Its From changed while this was saving: that draft is in the wrong account's
            // Drafts. Delete it there and save again from the account chosen.
            Ok(saved) if now_from != saved_in => {
                left = Some(saved.id);
                elsewhere = true;
                true
            }
            Ok(saved) => {
                // Gmail may have put it in another thread (a draft that is not a reply gets
                // a new one at every save): its row is listed under that one from now on.
                if !saved.thread_id.is_empty() {
                    if let Some(past) = composer.draft_thread()
                        && past != saved.thread_id
                    {
                        composer.past_threads.push(past);
                    }
                    composer.saved_thread = Some(saved.thread_id.clone());
                    if !composer.listed_new
                        && let Some(old) = composer.listed_as.clone()
                        && old != saved.thread_id
                    {
                        moved = Some((old, saved.thread_id.clone()));
                    }
                }
                if !saved.message_id.is_empty()
                    && !composer.saved_messages.contains(&saved.message_id)
                {
                    composer.saved_messages.push(saved.message_id.clone());
                }
                if let Some(past) = previous.clone().filter(|past| *past != saved.id) {
                    composer.past_drafts.push(past);
                }
                resaved = Some(saved.id.clone());
                composer.draft_id = Some(saved.id);
                composer.saved_edits = composer.saved_edits.max(edits);
                composer.saved = !composer.dirty();
                composer.in_drafts_at = now_ms();
                if std::mem::take(&mut composer.save_failed) {
                    composer.error = None;
                }
                composer.forget_local();
                true
            }
            // Sent from another device or Gmail on the web: never saved over again. What
            // is written from now on is a new draft.
            Err(error) if error.is::<SentElsewhere>() => {
                composer.draft_id = None;
                composer.saved_thread = None;
                composer.error = Some(SentElsewhere.to_string().into());
                composer.save_failed = true;
                composer.after_save = None;
                false
            }
            // The forwarded message is gone from the server: its files are taken off. It is
            // saved again without them, or, closing, comes back on screen to say so.
            Err(error) if error.is::<mail::ForwardedGone>() && composer.drop_forwarded_files() => {
                composer.after_save = None;
                dropped = true;
                false
            }
            // The server was not reached, or its answer never came: saved again until it has
            // it, and on this computer meanwhile.
            Err(error) if keeps && super::outgoing::draft_waits(&error) => {
                if std::mem::take(&mut composer.save_failed) {
                    composer.error = None;
                }
                composer.local = true;
                waits = Some(error);
                false
            }
            Err(error) => {
                // Said, and not saved again by itself. A copy on disk stays until it is
                // saved or discarded.
                composer.local = false;
                composer.error = Some(t!(
                    "compose-not-saved",
                    error = crate::app::error_text(&error)
                ));
                composer.save_failed = true;
                composer.after_save = None;
                false
            }
        };
        let moved_time = composer
            .moved_time
            .take_if(|_| resaved.is_some())
            .filter(|_| composer.after_save.is_none())
            .map(|at| (at, composer.subject.read(cx).text()));
        let known = composer
            .saved_thread
            .clone()
            .zip(composer.draft_id.clone())
            .filter(|_| ok);
        let message = composer.saved_messages.last().cloned();
        if let Some(id) = left {
            self.delete_moved_draft(id, None, saved_in.clone(), saved_with, cx);
        }
        // Back in the account it was moved out of, in the same conversation: its row there,
        // hidden as it left, is this draft's again.
        if let Some((thread, _)) = &known
            && matches!(kind, None | Some(Parked::Closing))
            && let Some(composer) = self.composer_mut(serial)
        {
            let key = (thread.clone(), now_from.clone());
            let before = composer.left_rows.len();
            composer.left_rows.retain(|left| *left != key);
            if composer.left_rows.len() < before {
                self.show_draft_row(Some(key.1), &key.0, true, cx);
            }
        }
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        // A new draft in a conversation whose last one went: its rows say Draft again.
        if ok && let Some(thread) = composer.draft_thread() {
            let thread = mail::thread_of_row(&thread).to_string();
            self.sent_drafts.remove(&(thread, now_from.clone()));
        }
        if let Some((old, new)) = &moved {
            let before = self.standing_in_key();
            self.redraft_row(&now_from, old, new, cx);
            self.stood_in_now(before);
        }
        if let Some((thread, draft_id)) = known {
            if let Some(message) = &message {
                self.know_draft(message, &now_from, &draft_id);
            }
            self.remember_saved_draft(&now_from, thread, draft_id);
        }
        if let Some(now) = &resaved {
            self.draft_resaved(&saved_in, previous.as_deref(), now, cx);
        }
        if let Some((now, (at_ms, subject))) = resaved.clone().zip(moved_time) {
            let item = Scheduled {
                draft_id: now,
                at_ms,
                subject,
                account: None,
            };
            self.put_waiting(&saved_in, None, Some(item), cx);
        }
        let Some(composer) = self.composer_mut(serial) else {
            return;
        };
        // Its row in Drafts opens again: on screen, it is read again as it is now.
        let row = composer.listed_as.clone();
        let written = composer.written_in();
        // Saved: its made-up row in Drafts goes with the next listing, which has the real
        // one (it shows until then).
        let made_up = if ok && composer.listed_new {
            composer.listed_as.clone().map(|id| (id, now_from.clone()))
        } else {
            None
        };
        // Saved again when there are edits this save did not have, or it went to the wrong
        // account (then whether or not it has edits: `explicit`). A save asked for while this one ran has nothing left to do
        // otherwise: asking for it would leave a composer closed meanwhile parked for good
        // (with nothing to save, `save_composer` saves nothing), its row in Drafts dimmed.
        let again = ok && (composer.dirty() || elsewhere);
        let after = if ok && !again {
            composer.after_save.take()
        } else {
            None
        };
        let mut refresh = explicit && ok;
        match (kind, after) {
            (Some(Parked::Closing), _) if waits.is_some() => {
                if let Some(error) = &waits {
                    self.wait_as_job(serial, error, cx);
                }
            }
            _ if waits.is_some() => {
                self.write_local(serial, cx);
                self.retry_local_later(cx);
            }
            (Some(_), Some(After::Schedule(at))) => {
                if let Some(pos) = self.parked.iter().position(|(_, c)| c.serial == serial) {
                    let (_, composer) = self.parked.remove(pos);
                    self.draft_kept(serial, composer.saved_messages.clone(), cx);
                    if let Some(draft_id) = composer.draft_id.clone() {
                        let subject = composer.subject.read(cx).text();
                        let item = Scheduled {
                            draft_id,
                            at_ms: at,
                            subject,
                            account: composer.account.clone(),
                        };
                        self.add_scheduled(item, Some(serial), cx);
                    } else {
                        self.later_unanswered(serial, cx);
                    }
                    refresh = true;
                }
            }
            // Back on screen with what went wrong. Closing it asks again (Save or Discard),
            // even for a draft kept before: saving the same way would only fail again.
            (Some(Parked::Closing), _) if !ok => {
                let mut why = None;
                if let Some(composer) = self.composer_mut(serial) {
                    composer.keep_draft = false;
                    why = composer.error.clone();
                }
                // No room for it while another message is open there.
                if self.compose.is_some() {
                    let why = why.unwrap_or_default();
                    self.say_needs_attention(serial, &why, cx);
                    self.keep_refused(serial, why, cx);
                    self.later_unanswered(serial, cx);
                } else {
                    self.unpark(serial, cx)
                }
            }
            (Some(Parked::Closing), _) if again => self.save_composer(serial, elsewhere, cx),
            (Some(Parked::Closing), _) => {
                if let Some(pos) = self.parked.iter().position(|(_, c)| c.serial == serial) {
                    let (_, composer) = self.parked.remove(pos);
                    self.draft_kept(serial, composer.saved_messages.clone(), cx);
                    // Its made-up row stays until Drafts is listed again: Edit draft there
                    // brings this composer back.
                    if let Some((id, _)) = &made_up {
                        self.closed_drafts.retain(|(i, _)| i != id);
                        self.closed_drafts.push((id.clone(), composer));
                        let excess = self.closed_drafts.len().saturating_sub(8);
                        self.closed_drafts.drain(..excess);
                    } else {
                        self.keep_replaced(composer);
                    }
                }
                refresh = true;
            }
            (None, _) if again || dropped => self.save_composer(serial, elsewhere, cx),
            _ => {}
        }
        if let Some((id, account)) = made_up {
            self.pending.forget(View::Drafts, &account, &id);
        }
        // Drafts fetched ahead may be older than what was just saved.
        if ok {
            self.drafts_saved_over();
        }
        if refresh {
            self.drafts_changed(&now_from, cx);
            self.recount_drafts_soon(&now_from, cx);
        }
        // The row was open while it saved, so its content was not asked for: now it is.
        if let Some(id) = row
            && self.mailbox.base() == View::Drafts
            && self
                .mails
                .get(self.selected)
                .is_some_and(|m| m.id.as_deref() == Some(id.as_str()) && !self.draft_saving(m))
        {
            self.load_selected(cx);
        } else if ok && self.compose.is_none() {
            if let Some(on) = written {
                self.read_written(on, cx);
            }
            // In its conversation, it opens again as fast.
            self.prefetch_shown_draft(cx);
        }
        cx.notify();
    }

    /// Whether the draft shown in `mail` is the only one its conversation has on the server,
    /// none written here being saved there.
    fn only_draft(&self, mail: &Mail) -> bool {
        let account = self.account_of(mail);
        let shown = self.account_id.as_str();
        shows_one_draft(mail)
            && !self
                .composers()
                .chain(self.parked.iter().map(|(_, c)| c))
                .filter(|c| c.draft_id.is_some() || c.saving)
                .any(|c| {
                    c.account.as_deref().unwrap_or(shown) == account && c.draft_thread() == mail.id
                })
    }

    /// `draft_id` is what the conversation at `row` was answered with: the id of the draft
    /// it shows, when that is the only one and no message written here has that id.
    fn know_only_draft(&mut self, row: usize, account: &str, draft_id: &str) {
        let Some(mail) = self.mails.get(row).filter(|m| shows_one_draft(m)) else {
            return;
        };
        let Some(at) = self.draft_message(mail) else {
            return;
        };
        if self.draft_holder(account, draft_id).is_some() {
            return;
        }
        let message = Answered::at(mail, at);
        self.know_draft(&message.key, account, draft_id);
        self.know_draft(&message.message_id, account, draft_id);
    }

    /// The id of the draft that is `message` of `account` (`known_drafts`).
    fn known_draft(&self, message: &Answered, account: &str) -> Option<String> {
        [&message.key, &message.message_id]
            .into_iter()
            .filter(|name| !name.is_empty())
            .find_map(|name| self.known_drafts.get(&(name.clone(), account.to_string())))
            .cloned()
    }

    fn know_draft(&mut self, message: &str, account: &str, draft_id: &str) {
        if message.is_empty() {
            return;
        }
        // A session's worth, as `saved_drafts`.
        if self.known_drafts.len() >= SAVED_DRAFTS_KEPT {
            self.known_drafts.clear();
        }
        let message = (message.to_string(), account.to_string());
        self.known_drafts.insert(message, draft_id.to_string());
    }

    /// A draft saved here is listed under its thread `thread` now: opened by its id from
    /// then on (`prefetch_draft`).
    fn remember_saved_draft(&mut self, account: &str, thread: String, draft_id: String) {
        self.saved_drafts
            .retain(|(_, a), id| !(a == account && *id == draft_id));
        // A session's worth: an old one only means a lookup by thread again.
        if self.saved_drafts.len() >= SAVED_DRAFTS_KEPT {
            self.saved_drafts.clear();
        }
        self.saved_drafts
            .insert((thread, account.to_string()), draft_id);
    }

    /// A save put the draft listed in Drafts as thread `old` (of `account`) in thread `new`:
    /// everything that knows its row by `old` (the row on screen and in every list kept for
    /// a return, what is pending for Drafts, the composers, a hidden discard, a fetch asked
    /// for) knows it by `new` now, so opening it finds the draft.
    fn redraft_row(&mut self, account: &str, old: &str, new: &str, cx: &mut Context<Self>) {
        let shown = self.account_id.clone();
        let lists = self
            .mails
            .iter_mut()
            .chain(self.cache.values_mut().flatten());
        let listed = rethread(lists, &shown, account, old, new);
        // Lists shown later (from the store, or listed before Gmail caught up) have it
        // under `new` and not under `old` too, until a listing agrees.
        self.pending.rename(View::Drafts, account, old, new);
        self.pending.remove(View::Drafts, account, old);
        if let Some(mut mail) = listed {
            mail.account = (account != shown).then(|| account.to_string());
            self.pending.add(View::Drafts, account, &mail);
        }
        let point = |c: &mut Composer| {
            if c.listed_as.as_deref() == Some(old)
                && c.account.as_deref().unwrap_or(&shown) == account
            {
                c.listed_as = Some(new.to_string());
            }
        };
        if let Some(c) = &mut self.compose {
            point(c);
        }
        for (_, c) in &mut self.parked {
            point(c);
        }
        for (_, c) in &mut self.closed_drafts {
            point(c);
        }
        let (was, now) = (
            (old.to_string(), account.to_string()),
            (new.to_string(), account.to_string()),
        );
        if let Some(deleted) = self.hidden_drafts.remove(&was) {
            self.hidden_drafts.insert(now.clone(), deleted);
        }
        self.saved_drafts.remove(&was);
        self.drafts_ready.remove(&was);
        if let Some((key, ..)) = &mut self.draft_wanted
            && *key == was
        {
            *key = now;
        }
        cx.notify();
    }

    /// Says what went wrong with the message of the parked composer `serial`.
    fn say_needs_attention(&mut self, serial: u64, why: &str, cx: &mut Context<Self>) {
        let Some((_, composer)) = self.parked.iter().find(|(_, c)| c.serial == serial) else {
            return;
        };
        let subject = composer.subject.read(cx).text();
        self.say_failure(t!(
            "compose-needs-attention",
            subject = short(&subject, 40),
            error = why.to_string()
        ));
    }

    /// Brings a parked composer back on screen (when nothing else is open there).
    pub(super) fn unpark(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(pos) = self.parked.iter().position(|(_, c)| c.serial == serial) else {
            return;
        };
        // Back: its timer no longer finishes it.
        self.parked_due.remove(&serial);
        // Open again, it is not shown in its conversation as sent or kept.
        self.drop_on_its_way(serial, cx);
        self.later_unanswered(serial, cx);
        // Taken back, perhaps to fill in what Send anyway let through: Send asks again.
        self.parked[pos].1.sent_unfilled.clear();
        // Back in the message window it was discarded in, while that is still open.
        if let Some(home) = self.parked[pos].1.discarded_in.take()
            && self.desk_at != Some(home)
            && self
                .message_windows
                .iter()
                .any(|w| gpui::AnyWindowHandle::from(*w) == home && w.read(cx).is_ok())
        {
            self.on_desk(Some(home), cx, |this, cx| this.unpark(serial, cx));
            return;
        }
        if self.parked[pos].0 == Parked::Discarded
            && let Some(id) = self.parked[pos].1.listed_as.clone()
        {
            let account = self.parked[pos].1.account.clone();
            self.show_draft_row(account, &id, true, cx);
        }
        if self.compose.is_some() {
            // Never let go of here: it is kept with the drafts on this computer.
            let why = self.parked[pos].1.error.clone().unwrap_or_default();
            self.say_needs_attention(serial, &why, cx);
            self.parked[pos].0 = Parked::Closing;
            self.keep_refused(serial, why, cx);
            return;
        }
        let (_, mut composer) = self.parked.remove(pos);
        // Undone: the copy Send or Discard let go of is written down again below.
        let local = composer.local && !composer.saving;
        composer.sending = false;
        (composer.going, composer.said_waiting) = (false, false);
        composer.put_off = 0;
        if composer.rich {
            composer.focus_body = true;
            self.pending_focus = Some(self.editor_focus.clone());
        } else if let Some(first) = composer.lines.first() {
            self.pending_focus = Some(first.read(cx).focus_handle(cx));
        }
        self.compose = Some(composer);
        // Shown in the window whose composer it is now (`desk.rs`).
        if self.compose_host.is_none() {
            self.compose_host = self.desk_at;
            self.compose_detached = false;
        }
        if local {
            self.write_local(serial, cx);
            self.retry_local_later(cx);
        }
        cx.notify();
    }

    /// Esc, ⌘W or a window's close button on the composer: asks whether to keep what was
    /// written as a draft or throw it away. An empty composer just closes; asked again
    /// (Esc while asking), it goes back to writing.
    pub(super) fn request_close_compose(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &self.compose else {
            return;
        };
        if self.compose_ask {
            // Hiding the editor (a native view with the keyboard) for the question makes
            // macOS send a cancel (Esc) straight after the click that asked: not an answer.
            if self
                .compose_ask_at
                .is_some_and(|at| at.elapsed() < Duration::from_millis(400))
            {
                return;
            }
            self.compose_ask = false;
            // Back to writing where you were: the field that had the keyboard (the
            // message's text when it was the editor, or nothing else was).
            let back = self
                .ask_return
                .take()
                .unwrap_or_else(|| self.editor_focus.clone());
            if back == self.editor_focus
                && let Some(composer) = &mut self.compose
            {
                composer.focus_body = composer.rich;
            }
            self.pending_focus = Some(back);
        } else if composer.keep_draft {
            // A draft the user already chose to keep: closing saves it, no question.
            self.close_compose(cx);
            return;
        } else if composer.has_content(cx) {
            self.compose_ask = true;
            if let Some(composer) = &mut self.compose {
                composer.suggest = None;
            }
            self.sync_suggestions(cx);
            self.compose_ask_at = Some(std::time::Instant::now());
            self.pending_focus = Some(self.ask_focus.clone());
        } else {
            self.close_compose(cx);
            return;
        }
        cx.notify();
    }

    /// A window's close button or ⌘W: a composer with something in it, shown in that
    /// window, asks first (false keeps the window open).
    pub(super) fn may_close_window(
        &mut self,
        window: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> bool {
        self.on_desk(Some(window), cx, |this, cx| this.may_close_here(window, cx))
    }

    fn may_close_here(&mut self, window: gpui::AnyWindowHandle, cx: &mut Context<Self>) -> bool {
        let here = self.compose.is_some() && self.compose_host == Some(window);
        if here && self.compose.as_ref().is_some_and(|c| c.keep_draft) {
            // Kept as a draft already: saved as the window closes, no question.
            self.close_compose(cx);
            return true;
        }
        if here && self.compose.as_ref().is_some_and(|c| c.has_content(cx)) {
            if !self.compose_ask {
                self.compose_ask = true;
                if let Some(composer) = &mut self.compose {
                    // One question at a time: this one would be under it.
                    composer.template_ask = None;
                    composer.suggest = None;
                }
                self.sync_suggestions(cx);
                self.compose_ask_at = Some(std::time::Instant::now());
                self.pending_focus = Some(self.ask_focus.clone());
                cx.notify();
            }
            return false;
        }
        if here {
            // Closed as the in-app button closes it: its editor, a native view inside this
            // window, goes first. Left in it, the window took it down underneath GTK, which
            // ended the app on Linux.
            self.close_compose(cx);
        }
        true
    }

    /// The answer to "Save this draft?".
    fn answer_close_compose(&mut self, save: bool, cx: &mut Context<Self>) {
        self.compose_ask = false;
        self.ask_return = None;
        if save {
            if let Some(composer) = &mut self.compose {
                composer.keep_draft = true;
            }
            self.close_compose(cx);
        } else {
            self.discard_compose(cx);
        }
    }

    /// Closes the composer. Its last edits are still saved to Drafts.
    pub(super) fn close_compose(&mut self, cx: &mut Context<Self>) {
        self.end_later_run();
        self.compose_ask = false;
        self.pending_focus = Some(self.focus.clone());
        if self
            .compose
            .as_ref()
            .is_some_and(|c| c.on_close(cx) == OnClose::Discard)
        {
            self.discard_compose(cx);
            return;
        }
        let Some(mut composer) = self.compose.take() else {
            return;
        };
        self.composer_gone(cx);
        composer.suggest = None;
        composer.template_ask = None;
        let serial = composer.serial;
        match composer.on_close(cx) {
            OnClose::Save => {
                // Saved through its own account's connection, which need not be the
                // account shown. Without one yet (just after launch), it waits parked and is
                // saved once that account connects (`save_waiting_drafts`).
                let connected = self.client_for(composer.account.as_deref()).is_some();
                // A reply's draft shows in its conversation at once, not once it is saved
                // and read again (`draft_kept`); gone again if the save fails.
                self.show_on_its_way(&composer, true, cx);
                self.parked.push((Parked::Closing, composer));
                if connected {
                    self.save_composer(serial, false, cx);
                }
            }
            // Saved already (as typing paused): in Drafts now all the same, its composer
            // kept for Edit draft on that row until Drafts is listed again.
            OnClose::Show => {
                let account = composer.account.clone();
                // Left out of its conversation while it was open (`leave_out_own_drafts`).
                let saved = composer.saved_messages.clone();
                self.show_on_its_way(&composer, true, cx);
                self.draft_kept(serial, saved, cx);
                self.parked.push((Parked::Closing, composer));
                self.show_in_drafts(serial, cx);
                if let Some(pos) = self.parked.iter().position(|(_, c)| c.serial == serial) {
                    let (_, composer) = self.parked.remove(pos);
                    if let Some(id) = composer.listed_as.clone() {
                        self.closed_drafts.retain(|(i, _)| *i != id);
                        self.closed_drafts.push((id, composer));
                        let excess = self.closed_drafts.len().saturating_sub(8);
                        self.closed_drafts.drain(..excess);
                    }
                }
                let account = account.unwrap_or_else(|| self.account_id.clone());
                if !self.in_drafts() {
                    self.drafts_changed(&account, cx);
                }
                self.recount_drafts_soon(&account, cx);
            }
            // A draft from Drafts, its edits saved as typing paused: its row there still
            // has what it had when it was opened. Brought up to date, and read again.
            OnClose::Update => {
                let account = composer.account.clone();
                let written = composer.written_in();
                self.parked.push((Parked::Closing, composer));
                self.show_in_drafts(serial, cx);
                if let Some(pos) = self.parked.iter().position(|(_, c)| c.serial == serial) {
                    let (_, composer) = self.parked.remove(pos);
                    self.keep_replaced(composer);
                }
                if self.in_drafts() {
                    self.load_selected(cx);
                } else if let Some(on) = written {
                    self.read_written(on, cx);
                }
                let account = account.unwrap_or_else(|| self.account_id.clone());
                self.drafts_changed(&account, cx);
            }
            // Discarded above, before it was taken.
            OnClose::Discard | OnClose::Drop => {}
        }
        cx.notify();
    }

    /// Fills `composer` in as a `kind` answer to `source`: its subject, and a reply's
    /// recipients and reply headers or a forward's files, with the message quoted under it.
    fn fill_answer(
        &self,
        composer: &mut Composer,
        kind: ComposeKind,
        source: &Source,
        cx: &mut Context<Self>,
    ) {
        use nimbra_core::composing;
        let reply = matches!(kind, ComposeKind::Reply | ComposeKind::ReplyAll);
        composer.answering = reply.then(|| source.key());
        composer.reply_note = None;
        // Who "me" is: every address of the account the message is in (in All inboxes,
        // not necessarily the one shown), its own and its aliases.
        let account = source
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        let own = self.own_addresses(&account);
        let answer = |answer, quoting: bool| {
            composing::answer(
                answer,
                &composing::Source {
                    subject: &source.subject,
                    sender: &source.sender,
                    header: &source.header,
                    body: if quoting { &source.body } else { &[] },
                    html: source.html.as_deref().filter(|_| quoting),
                    reply_to: source.reply_to.clone(),
                    fallback_to: source.fallback_to.clone(),
                    fallback_all: &source.fallback_all,
                },
                &own,
                &long_date(source.header.date_ms),
                quoting && self.settings.quote_replies,
            )
        };
        let answered = answer(kind.answer(), true);
        composer
            .subject
            .update(cx, |input, cx| input.set(answered.subject, usize::MAX, cx));
        // The message is quoted below, folded behind "•••": as its HTML when it has some
        // (`message_html_quoting`), else as text. A forward's goes as it was, and its files
        // go along: read from Gmail when it is saved or sent, and shown as chips, each with
        // a button to leave it out. Forwarded as an attachment, nothing is quoted: its one
        // file is the message as it arrived (`.eml`), read the same way.
        composer.quoted = answered.quoted;
        composer.quoted_html = answered.quoted_html;
        if kind == ComposeKind::ForwardAsAttachment {
            composer.kept = answered.kept;
            return;
        }
        // Who Reply and Reply all fill in, for the switch between them: only the
        // recipients are wanted, so nothing of the message goes in.
        let bare = |list: &[String]| -> Vec<String> {
            list.iter()
                .flat_map(|a| mail::addresses(a).unwrap_or_default())
                .collect()
        };
        let recipients = |kind: ComposeKind| {
            let other = answer(kind.answer(), false);
            [&other.to, &other.cc, &other.bcc].map(|l| bare(l))
        };
        composer.answer = ReplyChoice::new(
            recipients(ComposeKind::Reply),
            recipients(ComposeKind::ReplyAll),
            kind == ComposeKind::ReplyAll,
        );
        if !reply {
            composer.kept = answered.kept;
            return;
        }
        // Each address in the field it was in (reply-all keeps Cc on Cc, and on my own
        // message Bcc on Bcc), with the Cc and Bcc row open when either has one.
        composer.show_cc |= !answered.cc.is_empty() || !answered.bcc.is_empty();
        for (field, list) in [
            (Field::To, &answered.to),
            (Field::Cc, &answered.cc),
            (Field::Bcc, &answered.bcc),
        ] {
            if list.is_empty() {
                continue;
            }
            let text = list.join(", ");
            if let Some(input) = composer.input(field) {
                input.update(cx, |input, cx| input.set(text, usize::MAX, cx));
            }
            composer.chipify(field, true, cx);
        }
        composer.folded = !composer.chips[0].is_empty();
        composer.reply = answered.reply;
        let senders = self.scam_senders(&account);
        let input = nimbra_core::scam::Input::of_header(&source.header, &[]);
        composer.reply_note = nimbra_core::scam::replies_elsewhere(&input, &senders)
            .filter(|_| !self.in_drafts())
            .map(|address| (source.header.from.clone(), address));
        composer.reply_warned = composer.reply_note.is_some() && {
            // As the reader checks it: one the user answered before is less of a stranger.
            let id = &source.header.message_id;
            let headers = |m: &Mail| {
                let earlier = m.earlier.iter().map(|e| e.header.clone());
                std::iter::once(m.header.clone())
                    .chain(earlier)
                    .collect::<Vec<_>>()
            };
            let thread = self
                .mails
                .iter()
                .find(|m| {
                    let mut ids =
                        std::iter::once(&m.header).chain(m.earlier.iter().map(|e| &e.header));
                    !id.is_empty() && ids.any(|h| h.message_id == *id)
                })
                .map(headers)
                .unwrap_or_default();
            let mine = thread.iter().filter(|h| self.scam_own(&account, h));
            let input = nimbra_core::scam::Input {
                answered: nimbra_core::scam::answered(&source.header.from.address, mine),
                subject: &source.subject,
                html: source.html.as_deref(),
                ..nimbra_core::scam::Input::of_header(&source.header, &source.body)
            };
            nimbra_core::scam::check(&input, &senders)
                .is_some_and(|v| v.level == nimbra_core::scam::Level::Strong)
        };
    }

    /// The reply goes to its message's sender (`to`) in place of where the message asked
    /// replies to go (`Composer::reply_note`).
    pub(super) fn reply_to_sender_instead(&mut self, to: &str, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        let Some((_, elsewhere)) = composer.reply_note.take() else {
            return;
        };
        let kept: Vec<String> = composer
            .recipients(Field::To, cx)
            .split(',')
            .map(str::trim)
            .filter(|a| !a.is_empty() && !a.to_lowercase().contains(&elsewhere))
            .map(str::to_string)
            .chain(std::iter::once(to.to_string()))
            .collect();
        if let Some(slot) = Composer::slot(Field::To) {
            composer.chips[slot].clear();
        }
        if let Some(input) = composer.input(Field::To) {
            input.update(cx, |input, cx| input.set(kept.join(", "), usize::MAX, cx));
        }
        composer.chipify(Field::To, true, cx);
        cx.notify();
    }

    /// Makes the reply or forward being written the `kind` of answer its switch picked, or
    /// Reply, Reply all or Forward on the message it answers. What was written, the files
    /// added and the signature stay. Between Reply and Reply all only recipients change
    /// (`switch_reply`); to or from Forward it is filled in again as that answer
    /// (`fill_answer`): a forward goes to no one yet and takes the message's files, a reply
    /// leaves them and goes to whom it answers.
    pub(super) fn switch_answer(&mut self, kind: ComposeKind, cx: &mut Context<Self>) {
        let Some(now) = self.compose.as_ref().and_then(Composer::answer_kind) else {
            return;
        };
        if now == kind {
            return;
        }
        if now != ComposeKind::Forward && kind != ComposeKind::Forward {
            self.switch_reply(kind == ComposeKind::ReplyAll, cx);
            return;
        }
        let Some(mut composer) = self.compose.take() else {
            return;
        };
        let Some(source) = composer.answered.take() else {
            self.compose = Some(composer);
            return;
        };
        // A reply is from the address its message was sent to, as one opened as a reply is,
        // unless From was picked in this composer. A forward keeps its From.
        let from = (kind != ComposeKind::Forward && !composer.from_picked)
            .then(|| self.reply_from(&source));
        let fields = [Field::To, Field::Cc, Field::Bcc];
        for field in fields {
            if let Some(input) = composer.input(field) {
                input.update(cx, |input, cx| input.set(String::new(), 0, cx));
            }
        }
        composer.chips = Default::default();
        composer.always_bcc.clear();
        composer.show_cc = false;
        composer.kept.clear();
        composer.reply = None;
        composer.answer = None;
        self.fill_answer(&mut composer, kind, &source, cx);
        // The keyboard may be in one of the fields: only a reply just opened folds them.
        composer.folded = false;
        let account = composer
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        self.apply_always_bcc(&mut composer, &account, cx);
        composer.answered = Some(source);
        // The editor shows the new quote under what was written.
        composer.load = Some(composer.html.clone());
        for field in fields {
            composer.sync_placeholder(field, cx);
        }
        self.compose = Some(composer);
        // With the signature of the address it is now from, as when From changes.
        if let Some(from) = from
            && let Some(composer) = &mut self.compose
            && composer.from != from
        {
            composer.from = from;
            let account = self.compose_from().unwrap_or_default();
            self.change_signature_to_from(&account);
        }
        self.composer_changed(cx);
        cx.notify();
    }

    /// Makes the reply being written a reply to all (`to_all`) or a reply again, from its
    /// switch or from Reply all and Reply on the message it answers. The message stays as it
    /// is: Reply all adds who it fills in that the message is not to yet, each in its field;
    /// Reply takes out only those, wherever they were moved since.
    pub(super) fn switch_reply(&mut self, to_all: bool, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        let Some(mut choice) = composer.answer.take() else {
            return;
        };
        let mut focus_to = false;
        if choice.to_all != to_all {
            let fields = [Field::To, Field::Cc, Field::Bcc];
            if to_all {
                let added = composer.add_recipients(choice.all.each_ref().map(Vec::as_slice), cx);
                choice.added.extend(added);
                if !composer.chips[1].is_empty() || !composer.chips[2].is_empty() {
                    composer.show_cc = true;
                }
            } else {
                let added = std::mem::take(&mut choice.added);
                for chips in &mut composer.chips {
                    chips.retain(|c| !added.iter().any(|a| a.eq_ignore_ascii_case(c)));
                }
                if composer.folded && composer.chips[0].is_empty() {
                    composer.folded = false;
                    focus_to = true;
                }
            }
            choice.to_all = to_all;
            for field in fields {
                composer.sync_placeholder(field, cx);
            }
            composer.answer = Some(choice);
            self.composer_changed(cx);
        } else {
            composer.answer = Some(choice);
        }
        if focus_to {
            self.focus_field(Field::To, None, cx);
        } else {
            cx.notify();
        }
    }

    /// Puts the message being written here away for another one about to open in its place,
    /// as Close does: saved to Drafts, an empty one dropped. One with something in it comes
    /// back with Undo while the pill shows (`undo_replaced`).
    pub(super) fn replace_compose(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &self.compose else {
            return;
        };
        let serial = composer.serial;
        // "Draft saved" and Undo only for what Close keeps in Drafts: one it drops (a reply
        // or forward as it opened, a draft as it is in Drafts) has nothing to bring back.
        let does = composer.on_close(cx);
        let worth = does != OnClose::Drop;
        // Known before it closes, so a composer that closing lets go is kept (`keep_replaced`).
        self.replaced = worth.then_some(Replaced {
            serial,
            desk: self.desk_at,
            kept: None,
        });
        self.close_compose(cx);
        let Some(replaced) = self.replaced.take() else {
            return;
        };
        let said = if does == OnClose::Discard {
            t!("compose-draft-discarded")
        } else {
            t!("compose-draft-saved")
        };
        self.offer_undo(said, cx);
        // The message opening in its place takes ⌘Z for its own text.
        if let Some(pill) = &self.undo_window {
            pill.update(cx, |pill, cx| {
                pill.keyless = true;
                cx.notify();
            });
        }
        self.replaced = Some(replaced);
        // As long as the pill shows.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UNDO_DELAY).await;
            this.update(cx, |this, _| {
                if this.replaced.as_ref().is_some_and(|r| r.serial == serial) {
                    this.replaced = None;
                }
            })
            .ok();
        })
        .detach();
    }

    /// A closed composer that is let go: kept instead while Undo can bring it back
    /// (`replace_compose`).
    pub(super) fn keep_replaced(&mut self, composer: Composer) {
        if let Some(replaced) = &mut self.replaced
            && replaced.serial == composer.serial
        {
            replaced.kept = Some(composer);
        }
    }

    /// Undo after `replace_compose`: the message that took its place is put away in turn,
    /// as Close does, and the one it replaced is back in its window, as it was.
    pub(super) fn undo_replaced(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(replaced) = self.replaced.take() else {
            return false;
        };
        // Its window has closed since: it stays in Drafts.
        if replaced
            .desk
            .is_some_and(|window| !cx.windows().contains(&window))
        {
            return false;
        }
        let Replaced { serial, desk, kept } = replaced;
        // Nothing left to bring back (no longer among Drafts' composers): Undo does
        // nothing, and the message that took its place stays.
        let there = kept.is_some()
            || self.parked.iter().any(|(_, c)| c.serial == serial)
            || self.closed_drafts.iter().any(|(_, c)| c.serial == serial);
        if !there {
            return true;
        }
        self.on_desk(desk, cx, move |this, cx| {
            if this.compose.is_some() {
                this.close_compose(cx);
            }
            if let Some(composer) = kept {
                this.parked.push((Parked::Closing, composer));
                this.take_back_local(serial);
            } else if let Some(pos) = this
                .closed_drafts
                .iter()
                .position(|(_, c)| c.serial == serial)
            {
                let (_, composer) = this.closed_drafts.remove(pos);
                this.parked.push((Parked::Closing, composer));
            }
            this.unpark(serial, cx);
        });
        true
    }

    /// Saves the closed composers that waited for their account's connection: closed with
    /// edits while it had none (`close_compose`).
    pub(super) fn save_waiting_drafts(&mut self, cx: &mut Context<Self>) {
        let waiting: Vec<u64> = self
            .parked
            .iter()
            .filter(|(kind, c)| {
                *kind == Parked::Closing
                    && !c.saving
                    && !c.sending
                    && c.dirty()
                    && c.has_content(cx)
                    && self.client_for(c.account.as_deref()).is_some()
            })
            .map(|(_, c)| c.serial)
            .collect();
        for serial in waiting {
            self.save_composer(serial, false, cx);
        }
    }

    /// Whether row `mail` of Drafts is the draft open in the composer here.
    pub(super) fn composes_row(&self, mail: &Mail) -> bool {
        let row = mail.id.as_deref();
        row.is_some()
            && self.compose.as_ref().is_some_and(|c| {
                c.account.as_deref().unwrap_or(&self.account_id) == self.account_of(mail)
                    && (c.listed_as.as_deref() == row || c.saved_thread.as_deref() == row)
            })
    }

    /// The Discard button: closes the composer and deletes its draft, unless undone.
    pub(super) fn discard_compose(&mut self, cx: &mut Context<Self>) {
        self.end_later_run();
        self.compose_ask = false;
        self.pending_focus = Some(self.focus.clone());
        // A reply in a message window comes back there on Undo (not one in a window of its
        // own, which closes with it).
        let host = self.compose_host.filter(|_| !self.compose_detached);
        let Some(mut composer) = self.compose.take() else {
            return;
        };
        composer.discarded_in = host;
        self.composer_gone(cx);
        composer.suggest = None;
        // Not left on disk, or the next launch would bring it back.
        composer.drop_local_copy();
        if !composer.has_content(cx) && composer.draft_id.is_none() && !composer.saving {
            cx.notify();
            return;
        }
        let serial = composer.serial;
        // Its row, when it is not the one the composer knows (a made-up row replaced by
        // Gmail's own since, or a draft saved as typing paused and listed after).
        let account = composer
            .account
            .clone()
            .unwrap_or_else(|| self.account_id.clone());
        let known = composer.listed_as.as_deref().is_some_and(|id| {
            self.mails
                .iter()
                .any(|m| m.id.as_deref() == Some(id) && self.account_of(m) == account)
        });
        if !known && composer.draft_id.is_some() {
            let out = composer.outgoing(cx);
            if let Some(id) = self.draft_row_like(&account, &out) {
                composer.listed_new = false;
                composer.listed_as = Some(id);
            }
        }
        // Out of Drafts now; Undo puts it back.
        if let Some(id) = composer.listed_as.clone() {
            let account = composer.account.clone();
            if composer.listed_new {
                let account = account.clone().unwrap_or_else(|| self.account_id.clone());
                self.pending.forget(View::Drafts, &account, &id);
            }
            self.show_draft_row(account, &id, false, cx);
        }
        self.parked.push((Parked::Discarded, composer));
        self.offer_undo(t!("compose-draft-discarded"), cx);
        self.undo_discarded = Some(serial);
        self.finish_parked_later(serial, UNDO_DELAY, cx);
        cx.notify();
    }

    /// Finishes a parked composer after `delay` (`finish_parked`).
    pub(super) fn finish_parked_later(
        &mut self,
        serial: u64,
        delay: Duration,
        cx: &mut Context<Self>,
    ) {
        // Only the latest timer of a composer finishes it: one brought back with Undo and
        // parked again (sent again) keeps its full delay, whatever the first timer says.
        self.parked_timer += 1;
        let timer = self.parked_timer;
        self.parked_due.insert(serial, timer);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |this, cx| {
                if this.parked_due.get(&serial) == Some(&timer) {
                    this.parked_due.remove(&serial);
                    this.finish_parked(serial, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether a message can go while its draft is still being saved. Over a draft it has,
    /// only where it is sent as it was written (IMAP, Microsoft) and needs no file of that
    /// draft: elsewhere a late save could put older text in what is sent (Gmail sends the
    /// draft as it is then), or take away the draft being sent. A scheduled one moved to
    /// another account would be put on the schedule again; one called back is to be saved
    /// over its draft; and one kept on this computer is taken out from there.
    fn can_go_unsaved(&self, composer: &Composer) -> bool {
        let account = composer.account.as_deref().unwrap_or(&self.account_id);
        let sent_as_written = || {
            use nimbra_core::accounts::Kind;
            let mut accounts = self.settings.accounts.iter();
            accounts
                .find(|a| a.id == account)
                .is_some_and(|a| matches!(a.kind(), Kind::Imap | Kind::Microsoft))
        };
        (composer.draft_id.is_none() || composer.kept.is_empty() && sent_as_written())
            && composer.moved_time.is_none()
            && !composer.local
            && self
                .sends
                .iter()
                .any(|job| job.composer == Some(composer.serial) && job.stage() != Stage::Writing)
    }

    /// The undo delay of a sent or discarded message is over: send it, or delete its draft.
    pub(super) fn finish_parked(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(pos) = self.parked.iter().position(|(_, c)| c.serial == serial) else {
            return; // undone
        };
        if self.parked[pos].1.saving {
            // Wait for the draft save that is running, so nothing is left behind. A message
            // being sent waits only so long: a save on a connection gone quiet can take
            // minutes. Its draft is taken out once that save ends (`late_save_ended`), so
            // only where nothing else hangs on it (`can_go_unsaved`).
            let sending = self.parked[pos].0 == Parked::Sending;
            if sending {
                self.going_out_soon(pos, cx);
                self.parked[pos].1.put_off += 1;
            }
            let goes = sending
                && !self.no_network
                && self.parked[pos].1.put_off > PUT_OFF_MOST
                && self.can_go_unsaved(&self.parked[pos].1);
            if !goes {
                self.finish_parked_later(serial, PUT_OFF, cx);
                return;
            }
        }
        match self.parked[pos].0 {
            Parked::Sending => {
                let (_, composer) = self.parked.remove(pos);
                // Sent now: a schedule it had is over.
                if let Some(id) = composer.draft_id.clone() {
                    let account = composer.account.clone().unwrap_or(self.account_id.clone());
                    self.draft_used(&account, &id, cx);
                }
                // On its way: Undo can't stop it any more, and the pill waits for "Sent".
                self.update_sending_toast(serial, |toast| toast.can_undo = false, cx);
                self.dispatch(composer, cx);
            }
            Parked::Discarded => {
                let (_, composer) = self.parked.remove(pos);
                // Deleted: nothing is left to send at its time.
                if let Some(id) = composer.draft_id.clone() {
                    let account = composer.account.clone().unwrap_or(self.account_id.clone());
                    self.draft_used(&account, &id, cx);
                }
                let (listed, account) = (composer.listed_as.clone(), composer.account.clone());
                if let (Some(id), Some(client)) = (
                    composer.draft_id.clone(),
                    self.client_for(composer.account.as_deref()),
                ) {
                    // Out of the conversation it was opened in, before the server's answer.
                    let out_of = composer.dock_on.clone().zip(composer.writes.as_ref());
                    let taken = out_of.and_then(|(on, writes)| {
                        let header = writes.header();
                        let taken = self.take_message(&on, &header, None, cx)?;
                        Some((on, header, taken))
                    });
                    let working = self.writes.begin();
                    cx.spawn(async move |this, cx| {
                        let gone = id.clone();
                        let result = cx
                            .background_executor()
                            .spawn(async move {
                                let _working = working;
                                client.delete_draft(&id)
                            })
                            .await;
                        this.update(cx, |this, cx| {
                            // A count asked for while it was on its way may still have it.
                            let whose = account.clone().unwrap_or_else(|| this.account_id.clone());
                            this.tally.touch(&whose);
                            this.recount_drafts_soon(&whose, cx);
                            // Already gone from the server: deleted all the same.
                            let result = match result {
                                Err(error) if mail::is_gone(&error) => Ok(()),
                                other => other,
                            };
                            match result {
                                Err(error) => {
                                    this.say_failure(t!(
                                        "compose-not-deleted",
                                        error = error.to_string()
                                    ));
                                    // Back in Drafts, and in its conversation.
                                    if let Some(id) = &listed {
                                        this.show_draft_row(account.clone(), id, true, cx);
                                    }
                                    if let Some((on, header, taken)) = taken {
                                        this.take_message(&on, &header, Some(taken), cx);
                                    }
                                }
                                Ok(()) => {
                                    // Gone from Gmail: hidden until a listing agrees.
                                    if let Some(id) = &listed
                                        && this
                                            .hidden_drafts
                                            .contains_key(&(id.clone(), whose.clone()))
                                    {
                                        this.draft_row_gone(&whose, id, gone, cx);
                                        for list in this.cache.values_mut() {
                                            list.retain(|m| m.id.as_deref() != Some(id.as_str()));
                                        }
                                    }
                                }
                            }
                            this.drafts_changed(&whose, cx);
                            cx.notify();
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Parked::Closing | Parked::InFlight => {}
        }
        // Inbox Zero offers Z only until now.
        cx.notify();
    }

    /// A recipient field or the message changed.
    pub(super) fn field_changed(&mut self, field: Field, cx: &mut Context<Self>) {
        // A comma (or semicolon) finishes an address: it becomes a pill.
        if let Some(composer) = &mut self.compose
            && Composer::slot(field).is_some()
            && composer
                .input(field)
                .is_some_and(|input| input.read(cx).text().contains([',', ';']))
        {
            composer.chipify(field, false, cx);
        }
        let suggest = match field {
            Field::To | Field::Cc | Field::Bcc => self
                .compose
                .as_ref()
                .and_then(|c| c.input(field))
                .and_then(|input| {
                    let text = input.read(cx).text();
                    let token = text
                        .rsplit([',', ';'])
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_lowercase();
                    if token.is_empty() {
                        return None;
                    }
                    // Typed in the field, or already a pill in To, Cc or Bcc.
                    let present: Vec<String> = text
                        .split([',', ';'])
                        .map(|p| p.trim().to_lowercase())
                        .chain(
                            self.compose
                                .iter()
                                .flat_map(|c| c.chips.iter().flatten())
                                .map(|chip| mail::address_of(chip).to_lowercase()),
                        )
                        .collect();
                    let people = self.match_contacts(&token, &present);
                    (!people.is_empty()).then_some(Suggest {
                        field,
                        people,
                        selected: 0,
                    })
                }),
            _ => None,
        };
        if let Some(composer) = &mut self.compose {
            composer.suggest = suggest;
        }
        self.composer_changed(cx);
        cx.notify();
    }

    /// The people whose name, address or domain starts with `token`, best first: from
    /// what each account's connection learnt of the people it writes with (`contacts.rs`),
    /// the account the message is written from counting double, from Apple Contacts while
    /// it is on (first, with the name saved there), and from the mail open on screen. Never
    /// the user's own addresses, nor anyone already in the field. Memory only.
    pub(super) fn match_contacts(&self, token: &str, present: &[String]) -> Vec<mail::Person> {
        let from = self
            .compose
            .as_ref()
            .and_then(|c| c.account.clone())
            .unwrap_or_else(|| self.account_id.clone());
        let mine: Vec<String> = self
            .settings
            .accounts
            .iter()
            .flat_map(|a| a.addresses())
            .map(str::to_lowercase)
            .chain(std::iter::once(self.account.to_lowercase()))
            .filter(|a| !a.is_empty())
            .collect();
        let connections = self
            .connection
            .iter()
            .map(|c| (self.account_id.as_str(), c))
            .chain(self.others.iter().map(|(id, c)| (id.as_str(), c)));
        let books = connections
            .filter_map(|(account, client)| client.contacts().map(|book| (account, book.as_ref())));
        // The mail on screen (and the sample mail, which no connection has).
        let seen = self
            .mails
            .iter()
            .chain(self.cache.values().flatten())
            .flat_map(|mail| mail.cast.senders.iter().chain(&mail.cast.recipients));
        // Apple Contacts, while it is on: they count for more and give the name shown.
        let saved = crate::system_contacts::matches(token, crate::contacts::SHOWN * 4);
        crate::contacts::rank_with(token, &from, saved, books, seen, &mine, present)
    }

    /// Puts the chosen suggestion in place of what was being typed.
    pub(super) fn accept_suggestion(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        let Some(suggest) = composer.suggest.take() else {
            return;
        };
        let (Some(person), Some(input)) = (
            suggest
                .people
                .get(index.unwrap_or(suggest.selected))
                .cloned(),
            composer.input(suggest.field),
        ) else {
            return;
        };
        let text = input.read(cx).text();
        let cut = text.rfind([',', ';']).unwrap_or(0);
        let head = text[..cut].trim().to_string();
        input.update(cx, |input, cx| input.set(head, usize::MAX, cx));
        if let Some(slot) = Composer::slot(suggest.field)
            && !composer.chips[slot]
                .iter()
                .any(|c| c.eq_ignore_ascii_case(&person.address))
        {
            composer.chips[slot].push(person.address.clone());
        }
        composer.sync_placeholder(suggest.field, cx);
        self.pending_focus = Some(input.read(cx).focus_handle(cx));
        self.composer_changed(cx);
        cx.notify();
    }

    fn move_suggestion(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(suggest) = self.compose.as_mut().and_then(|c| c.suggest.as_mut()) {
            let len = suggest.people.len() as isize;
            suggest.selected = (suggest.selected as isize + delta).rem_euclid(len) as usize;
            cx.notify();
        }
    }

    /// Opens the file picker to attach files.
    pub(super) fn pick_files(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t!("compose-attach")),
        });
        let shown_in = cx.active_window();
        cx.spawn(async move |this, cx| {
            let picked = crate::picker::answer(picked.await);
            this.update(cx, |this, cx| match picked {
                Ok(Some(paths)) => this.attach_files(paths, cx),
                Ok(None) => {}
                Err(said) => {
                    this.say_failure_in(shown_in, said);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// A paste the editor handed over because the clipboard holds pictures or files:
    /// pictures go inline, other copied files are attached. Reading and converting happen
    /// on the background executor. When the clipboard turns out to hold neither (text with
    /// a picture of it beside, see `paste_media::is_text_paste`), the editor pastes it as
    /// it pastes any text.
    fn paste_into_composer(&mut self, session: u64, cx: &mut Context<Self>) {
        use crate::paste_media::{self as media, ClipboardMedia};
        let Some(composer) = self.compose.as_ref().filter(|c| c.serial == session) else {
            return;
        };
        let used = composer.used_attachment_bytes();
        match media::read_clipboard(cx) {
            Some(ClipboardMedia::Files(paths)) => self.take_files(session, paths, None, cx),
            Some(ClipboardMedia::Image(bytes)) => {
                cx.spawn(async move |this, cx| {
                    let prepared = cx
                        .background_executor()
                        .spawn(async move {
                            media::prepare_pasted_image(&bytes, used).map(|img| vec![img])
                        })
                        .await;
                    this.update(cx, |this, cx| {
                        this.apply_pasted_images(session, prepared, None, cx);
                    })
                    .ok();
                })
                .detach();
            }
            None => {
                if let Some(editor) = &self.editor {
                    editor.paste_fallback();
                }
            }
        }
    }

    /// Files pasted, or dropped on the message (`at`, in the editor's page): pictures go
    /// in there, other files are attached. Reading and converting happen on the background
    /// executor.
    pub(super) fn take_files(
        &mut self,
        session: u64,
        paths: Vec<std::path::PathBuf>,
        at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        let Some(composer) = self.compose.as_ref().filter(|c| c.serial == session) else {
            return;
        };
        let used = composer.used_attachment_bytes();
        cx.spawn(async move |this, cx| {
            let prepared = cx
                .background_executor()
                .spawn(async move { crate::paste_media::prepare_pasted_files(paths, used) })
                .await;
            // On its own desk: the keyboard may be in another window meanwhile (the main
            // window, files dragged from there), whose desk is in use.
            this.update(cx, |this, cx| {
                this.on_serial(session, cx, |this, cx| {
                    this.take_prepared(session, prepared, at, cx)
                })
            })
            .ok();
        })
        .detach();
    }

    /// `take_files`' files once read: pictures in at `at`, the rest attached.
    fn take_prepared(
        &mut self,
        session: u64,
        prepared: Result<crate::paste_media::PastedFiles, crate::paste_media::PasteError>,
        at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        match prepared {
            Ok(pasted) => {
                self.apply_pasted_images(session, Ok(pasted.images), at, cx);
                if !pasted.attach.is_empty()
                    && self.compose.as_ref().is_some_and(|c| c.serial == session)
                {
                    self.attach_files(pasted.attach, cx);
                }
            }
            Err(error) => self.apply_pasted_images(session, Err(error), at, cx),
        }
    }

    /// Inserts prepared pictures at the editor's cursor, or the first where it was dropped
    /// (`at`) and the rest after it, or shows why they were not.
    fn apply_pasted_images(
        &mut self,
        session: u64,
        result: Result<Vec<crate::paste_media::InlineImage>, crate::paste_media::PasteError>,
        mut at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        let Some(composer) = self.compose.as_mut().filter(|c| c.serial == session) else {
            return;
        };
        match result {
            Ok(images) => {
                composer.error = None;
                for img in images {
                    if let Some(editor) = &self.editor {
                        editor.insert_image(&img.id, &img.data_uri, at.take(), img.name.as_deref());
                    }
                    composer.inline_images.insert(img.id.clone(), img);
                }
            }
            Err(error) => composer.error = Some(error.message()),
        }
        cx.notify();
    }

    /// Reads picked or dropped files into the composer, within Gmail's 25 MB limit.
    pub(super) fn attach_files(&mut self, paths: Vec<std::path::PathBuf>, cx: &mut Context<Self>) {
        let Some(composer) = &self.compose else {
            return;
        };
        let serial = composer.serial;
        let used = composer.used_attachment_bytes();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let mut files = Vec::new();
                    let mut total = used;
                    for path in paths.into_iter().take(20) {
                        let meta = std::fs::metadata(&path)?;
                        if !meta.is_file() {
                            anyhow::bail!("{}", t!("compose-no-folders"));
                        }
                        total += meta.len();
                        if total > mail::ATTACHMENT_LIMIT {
                            anyhow::bail!("{}", t!("compose-too-large"));
                        }
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        let bytes = std::fs::read(&path)?;
                        files.push(mail::OutgoingFile {
                            mime: mail::mime_for(&name).into(),
                            name: mail::safe_file_name(&name),
                            bytes,
                        });
                    }
                    anyhow::Ok(files)
                })
                .await;
            this.update(cx, |this, cx| {
                let Some(composer) = this.composer_mut(serial) else {
                    return;
                };
                match result {
                    Ok(files) => {
                        composer.files.extend(files);
                        composer.error = None;
                    }
                    Err(error) => composer.error = Some(error.to_string().into()),
                }
                this.on_serial(serial, cx, |this, cx| this.composer_changed(cx));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A screen reader's press on the From or the answer pill (they act on mouse down, so
    /// GPUI offers no Click of its own): its menu opens or closes, under it.
    fn open_pill_menu(&mut self, menu: Menu, window: &mut Window, cx: &mut Context<Self>) {
        if menu == Menu::Answer
            && let Some(composer) = &self.compose
        {
            let (left, bottom) = composer.answer_anchor.get();
            self.menu_at = (left, bottom + 4.);
        }
        self.toggle_menu(menu, window, cx);
    }

    pub(super) fn focus_field(
        &mut self,
        field: Field,
        cursor: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let Some(composer) = &self.compose else {
            return;
        };
        if composer.rich && matches!(field, Field::Line(_)) {
            if let Some(editor) = &self.editor {
                editor.focus();
            }
            self.pending_focus = Some(self.editor_focus.clone());
            cx.notify();
            return;
        }
        if let Some(editor) = &self.editor {
            editor.blur();
        }
        let Some(input) = composer.input(field) else {
            return;
        };
        if let Some(composer) = &mut self.compose {
            if composer.suggest.as_ref().is_some_and(|s| s.field != field) {
                composer.suggest = None;
            }
            // A folded field cannot take the keyboard.
            composer.folded &= Composer::slot(field).is_none();
        }
        if let Some(cursor) = cursor {
            input.update(cx, |input, cx| {
                let text = input.text();
                input.set(text, cursor, cx)
            });
        }
        self.pending_focus = Some(input.read(cx).focus_handle(cx));
        cx.notify();
    }

    /// The keyboard to `stop`: a field, the body, From, Reply / Reply all or the "Cc Bcc"
    /// button.
    pub(super) fn focus_stop(&mut self, stop: Stop, cx: &mut Context<Self>) {
        let field = match stop {
            Stop::To => Field::To,
            Stop::Cc => Field::Cc,
            Stop::Bcc => Field::Bcc,
            Stop::Subject => Field::Subject,
            Stop::Body => Field::Line(0),
            Stop::Toolbar | Stop::Files | Stop::Footer => {
                let bar = match stop {
                    Stop::Toolbar => Bar::Toolbar,
                    Stop::Files => Bar::Files,
                    _ => Bar::Footer,
                };
                if let Some(editor) = &self.editor {
                    editor.blur();
                }
                // Given up here, not kept for a button pressed with the mouse (`sync_editor`).
                self.editor_keys = false;
                let Some(composer) = &mut self.compose else {
                    return;
                };
                composer.suggest = None;
                if let Some(handle) = composer.bars.lit_handle(bar) {
                    crate::ui::set_keyboard_focus(true);
                    self.pending_focus = Some(handle);
                }
                cx.notify();
                return;
            }
            Stop::From | Stop::Recipients | Stop::Answer | Stop::Fold | Stop::ShowCc => {
                if let Some(editor) = &self.editor {
                    editor.blur();
                }
                let Some(composer) = &mut self.compose else {
                    return;
                };
                composer.suggest = None;
                let button = match stop {
                    Stop::From => &composer.from_focus,
                    Stop::Recipients => {
                        crate::ui::set_keyboard_focus(true);
                        &composer.recipients_pill
                    }
                    Stop::Answer => &composer.answer_pill,
                    Stop::Fold => {
                        crate::ui::set_keyboard_focus(true);
                        &composer.fold_pill
                    }
                    _ => &composer.cc_pill,
                };
                self.pending_focus = Some(button.clone());
                cx.notify();
                return;
            }
        };
        self.focus_field(field, None, cx)
    }

    /// From `from`, `by` places along the composer's Tab order (1 next, -1 before);
    /// `buttons` false skips From and the Reply / Reply all button, for Return and the
    /// arrows.
    pub(super) fn step_stop(
        &mut self,
        from: Stop,
        by: isize,
        buttons: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(composer) = &self.compose else {
            return;
        };
        let places = Places {
            from: self.can_change_from(),
            folded: composer.folded,
            fold: composer.can_fold(),
            cc: composer.show_cc && !composer.folded,
            answer: composer.answered.is_some(),
            toolbar: composer.rich && composer.bars.has(Bar::Toolbar),
            // Nimbra's own editor is on Linux only.
            #[cfg(target_os = "linux")]
            toolbar_after: self.editor.as_ref().is_some_and(|e| e.is_native()),
            #[cfg(not(target_os = "linux"))]
            toolbar_after: false,
            files: composer.bars.has(Bar::Files),
            footer: composer.bars.has(Bar::Footer),
        };
        self.focus_stop(from.step(places, buttons, by), cx)
    }

    /// `el`, the button `key` of `bar`: a Tab stop of the composer whose arrows go along
    /// the bar, with the focus colour's ring while the keyboard is on it.
    fn bar_item(
        &self,
        el: Stateful<Div>,
        bar: Bar,
        key: usize,
        t: &Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let Some(composer) = &self.compose else {
            return el;
        };
        let handle = composer.bars.drawn(bar, key, cx);
        el.track_focus(&handle)
            .key_context("ComposeBar")
            .child(super::keyboard_menus::focus_ring(
                handle.clone(),
                7.,
                t.focus,
            ))
            .on_action(cx.listener(move |this, _: &BarLeft, window, cx| {
                this.step_bar(bar, key, -1, window, cx)
            }))
            .on_action(cx.listener(move |this, _: &BarRight, window, cx| {
                this.step_bar(bar, key, 1, window, cx)
            }))
            .on_action(
                cx.listener(move |this, _: &PillNext, _, cx| {
                    this.step_stop(bar.stop(), 1, true, cx)
                }),
            )
            .on_action(cx.listener(move |this, _: &PillPrev, _, cx| {
                this.step_stop(bar.stop(), -1, true, cx)
            }))
            .when(bar == Bar::Files, |d| {
                d.on_action(cx.listener(move |this, _: &BarRemove, _, cx| {
                    this.remove_attachment(key / 2, cx);
                    // The keys stay on the files while there are any.
                    this.focus_stop(Stop::Files, cx);
                }))
            })
    }

    /// ← or → on a bar's button `key`: the one beside it takes the keys.
    fn step_bar(
        &mut self,
        bar: Bar,
        key: usize,
        by: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(handle) = self
            .compose
            .as_ref()
            .and_then(|c| c.bars.step(bar, key, by))
        else {
            return;
        };
        crate::ui::set_keyboard_focus(true);
        window.focus(&handle, cx);
        cx.notify();
    }

    /// Takes the attached file `chip` off (its × or ⌫ on it): the files picked, then from
    /// 1000 those kept from the message answered or forwarded.
    pub(super) fn remove_attachment(&mut self, chip: usize, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        let removed = if chip >= 1000 {
            let i = chip - 1000;
            (i < composer.kept.len()).then(|| {
                composer.kept.remove(i);
            })
        } else {
            (chip < composer.files.len()).then(|| {
                composer.files.remove(chip);
            })
        };
        if removed.is_some() {
            self.composer_changed(cx);
            cx.notify();
        }
    }

    /// Send later's menu, as its button opens it (the keys only open it: nothing is sent
    /// until a time in it is picked).
    pub(super) fn open_send_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.compose.is_some() && self.snooze_window.is_none() {
            self.open_send_later_menu(window, cx)
        }
    }

    /// The shortcut for Cc and Bcc: shows them, or hides them again. With something in
    /// either they stay, and the keyboard goes to Cc: nobody is written to unseen. Hidden,
    /// the keyboard goes to To if it was in one of them, and stays where it was otherwise
    /// (in the message's editor, which reports the key without a `window`).
    pub(super) fn toggle_cc(&mut self, window: Option<&Window>, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        if composer.folded || !composer.show_cc || !composer.cc_empty(cx) {
            return self.open_cc(cx);
        }
        let inside = window.is_some_and(|window| {
            [&composer.cc, &composer.bcc]
                .iter()
                .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
        });
        composer.show_cc = false;
        if inside {
            self.focus_field(Field::To, None, cx)
        }
        cx.notify();
    }

    /// "Cc Bcc" pressed: the two fields show, with the keyboard in Cc.
    pub(super) fn open_cc(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        composer.show_cc = true;
        // What was typed in To becomes a pill, as when Tab or Return leaves it.
        composer.chipify(Field::To, true, cx);
        self.focus_field(Field::Cc, None, cx)
    }

    /// The keyboard left `input` by a click elsewhere: in a recipients' field, what was typed
    /// becomes a pill, as Tab makes it. Not while a suggestion is offered for it (the click
    /// may be on one), nor when it is Nimbra that was left, perhaps to look the rest up.
    fn field_left(&mut self, field: Field, input: &Entity<TextInput>, cx: &mut Context<Self>) {
        if cx.active_window().is_none() {
            return;
        }
        let Some(composer) = &mut self.compose else {
            return;
        };
        // Another window's composer may be the one at hand.
        if composer.input(field).as_ref() != Some(input)
            || composer.suggest.as_ref().is_some_and(|s| s.field == field)
        {
            return;
        }
        composer.chipify(field, true, cx);
        cx.notify();
    }

    /// Enter, arrows, Tab and Backspace-at-start make the separate fields behave like one
    /// form with a multi-line body. Tab and Shift-Tab walk every place in order (`Stop`);
    /// Return and the arrows go field to field.
    fn field_event(&mut self, field: Field, event: &InputEvent, cx: &mut Context<Self>) {
        let Some(line_count) = self.compose.as_ref().map(|c| c.lines.len()) else {
            return;
        };
        let suggesting = self
            .compose
            .as_ref()
            .and_then(|c| c.suggest.as_ref())
            .is_some_and(|s| s.field == field);
        let stop = Stop::of(field);
        match (field, event) {
            (_, InputEvent::Enter | InputEvent::Tab) if suggesting => {
                self.accept_suggestion(None, cx)
            }
            (_, InputEvent::Down) if suggesting => self.move_suggestion(1, cx),
            (_, InputEvent::Up) if suggesting => self.move_suggestion(-1, cx),
            // Backspace in an empty recipient field takes the last pill back as text.
            (Field::To | Field::Cc | Field::Bcc, InputEvent::BackspaceAtStart) => {
                if let Some(composer) = &mut self.compose
                    && let (Some(slot), Some(input)) =
                        (Composer::slot(field), composer.input(field))
                    && input.read(cx).text().is_empty()
                    && let Some(address) = composer.chips[slot].pop()
                {
                    input.update(cx, |input, cx| input.set(address, usize::MAX, cx));
                    composer.sync_placeholder(field, cx);
                    self.composer_changed(cx);
                    cx.notify();
                }
            }
            // Leaving a recipient field, what was typed there becomes a pill.
            (
                Field::To | Field::Cc | Field::Bcc,
                InputEvent::Enter | InputEvent::Tab | InputEvent::BackTab | InputEvent::Down,
            ) => {
                if let Some(composer) = &mut self.compose {
                    composer.chipify(field, true, cx);
                }
                match event {
                    InputEvent::Tab => self.step_stop(stop, 1, true, cx),
                    InputEvent::BackTab => self.step_stop(stop, -1, true, cx),
                    _ => self.step_stop(stop, 1, false, cx),
                }
            }
            (Field::Cc | Field::Bcc | Field::Subject, InputEvent::Up) => {
                self.step_stop(stop, -1, false, cx)
            }
            (Field::Subject, InputEvent::Enter | InputEvent::Down) => {
                self.step_stop(stop, 1, false, cx)
            }
            (Field::Subject, InputEvent::Tab) => self.step_stop(stop, 1, true, cx),
            (_, InputEvent::BackTab) => self.step_stop(stop, -1, true, cx),
            (Field::Line(0), InputEvent::Up) => self.focus_field(Field::Subject, None, cx),
            (Field::Line(index), InputEvent::Up) => {
                let cursor = self
                    .compose
                    .as_ref()
                    .map(|c| c.lines[index].read(cx).cursor());
                self.focus_field(Field::Line(index - 1), cursor, cx)
            }
            (Field::Line(index), InputEvent::Down) if index + 1 < line_count => {
                let cursor = self
                    .compose
                    .as_ref()
                    .map(|c| c.lines[index].read(cx).cursor());
                self.focus_field(Field::Line(index + 1), cursor, cx)
            }
            // Enter splits the line at the cursor.
            (Field::Line(index), InputEvent::Enter) => {
                let (new_line, subscription) = self.new_field(Field::Line(index + 1), "", cx);
                let Some(composer) = &mut self.compose else {
                    return;
                };
                let current = composer.lines[index].clone();
                let (text, cursor) = {
                    let input = current.read(cx);
                    (input.text(), input.cursor())
                };
                let tail = text[cursor..].to_string();
                current.update(cx, |input, cx| {
                    input.set(text[..cursor].to_string(), cursor, cx)
                });
                new_line.update(cx, |input, cx| input.set(tail, 0, cx));
                composer.lines.insert(index + 1, new_line);
                composer._subscriptions.push(subscription);
                self.focus_field(Field::Line(index + 1), None, cx);
            }
            // Backspace at the start joins the line onto the one above.
            (Field::Line(index), InputEvent::BackspaceAtStart) if index > 0 => {
                let Some(composer) = &mut self.compose else {
                    return;
                };
                let removed = composer.lines.remove(index);
                let tail = removed.read(cx).text();
                let previous = composer.lines[index - 1].clone();
                let head = previous.read(cx).text();
                let join = head.len();
                previous.update(cx, |input, cx| input.set(format!("{head}{tail}"), join, cx));
                self.focus_field(Field::Line(index - 1), None, cx);
            }
            _ => {}
        }
    }

    /// Always Bcc (Settings › Composing › Addresses): puts `account`'s addresses in the
    /// composer's Bcc, in place of those it put there for another account (the ones still
    /// there), leaving out any already in To, Cc or Bcc. The Cc and Bcc row opens when it
    /// adds one, so what goes out shows.
    pub(super) fn apply_always_bcc(&self, composer: &mut Composer, account: &str, cx: &mut App) {
        let before = std::mem::take(&mut composer.always_bcc);
        composer.chips[2].retain(|c| !before.iter().any(|b| b.eq_ignore_ascii_case(c)));
        composer.always_bcc =
            composer.add_recipients([&[], &[], self.settings.always_bcc_of(account)], cx);
    }

    /// The account the open composer writes from.
    pub(super) fn compose_from(&self) -> Option<String> {
        let composer = self.compose.as_ref()?;
        Some(
            composer
                .account
                .clone()
                .unwrap_or_else(|| self.account_id.clone()),
        )
    }

    /// The account the open composer sends from, when it is signed out: nothing goes from it
    /// until the user signs in again.
    pub(super) fn compose_signed_out(&self) -> Option<String> {
        self.compose_from().filter(|from| self.is_signed_out(from))
    }

    /// Why nothing can be sent or saved from `account`, which has no connection.
    pub(super) fn not_connected(&self, account: &str) -> SharedString {
        if self.is_signed_out(account) {
            t!("compose-status-signed-out")
        } else {
            t!("sending-not-connected")
        }
    }

    /// Sign in again, under what the composer says of a signed-out account.
    fn sign_in_button(&self, t: &Theme, account: String, cx: &mut Context<Self>) -> AnyElement {
        let label = t!("settings-account-sign-in-again");
        div()
            .flex()
            .pt(dp(8.))
            .child(
                crate::ui::button(t, crate::ui::ButtonKind::Secondary, &label, None)
                    .id("compose-sign-in")
                    .a11y_button(label.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if account == this.account_id {
                            crate::show_main_window(cx);
                            this.sign_in(cx);
                        } else {
                            this.sign_in_from_notice(account.clone(), cx);
                        }
                    })),
            )
            .into_any_element()
    }

    /// The composer's From can change: with more than one account, or an account with
    /// other addresses (aliases). A reply too: it goes from its thread's account unless
    /// changed (see `Composer::reply_home`).
    pub(super) fn can_change_from(&self) -> bool {
        // From offers the Space shown's accounts.
        let on: Vec<crate::settings::AccountRef> =
            self.settings.space_accounts().cloned().collect();
        !self.is_demo() && self.compose.is_some() && several_addresses(&on)
    }

    /// The account `id` as Settings keep it.
    pub(super) fn account_ref(&self, id: &str) -> Option<&crate::settings::AccountRef> {
        self.settings.accounts.iter().find(|a| a.id == id)
    }

    /// Every address the account `id` sends from: its own, then its aliases. The address
    /// shown alone for an account Settings do not have (the sample's).
    pub(super) fn own_addresses(&self, id: &str) -> Vec<String> {
        match self.account_ref(id) {
            Some(account) => account
                .addresses()
                .into_iter()
                .map(str::to_string)
                .collect(),
            None => vec![self.account.to_string()],
        }
    }

    /// The alias of the account `id` with this address, as From says it (its name too);
    /// `None` for its own address or one it does not have.
    pub(super) fn alias_from(&self, id: &str, address: &str) -> Option<mail::Person> {
        self.account_ref(id)?.alias(address).map(alias_person)
    }

    /// Whether `address` is one of the shown account's: its own or an alias.
    pub(super) fn shown_owns(&self, address: &str) -> bool {
        let address = address.trim();
        (!address.is_empty() && address.eq_ignore_ascii_case(self.account.trim()))
            || self
                .account_ref(&self.account_id)
                .is_some_and(|a| a.owns(address))
    }

    /// The address the open composer sends from: its alias, or its account's own.
    pub(super) fn compose_address(&self) -> Option<String> {
        let composer = self.compose.as_ref()?;
        if let Some(from) = &composer.from {
            return Some(from.address.clone());
        }
        let id = self.compose_from()?;
        self.signature_accounts()
            .into_iter()
            .find(|(account, _)| *account == id)
            .map(|(_, email)| email)
    }

    /// The From row shows whenever there is a message: who it is from, always; a menu to
    /// change it only where there is another account to change to (`can_change_from`).
    fn shows_from(&self) -> bool {
        self.compose.is_some()
    }

    /// The composer's From changes. A draft it already saved is deleted from the old
    /// account's Drafts and saved again in the new one's.
    ///
    /// Files it has from Gmail (a forward's, a draft's) are in the old account, which the
    /// new one cannot read: they are read first, and From changes once the message holds
    /// them itself.
    ///
    /// `alias` is the account's other address picked, if one was: within the same account
    /// only that and its signature change (the draft stays where it is).
    pub(super) fn set_compose_account(
        &mut self,
        id: String,
        alias: Option<mail::Person>,
        cx: &mut Context<Self>,
    ) {
        if !self.can_change_from() {
            return;
        }
        let from = self.compose_from();
        let Some(composer) = &mut self.compose else {
            return;
        };
        composer.from_picked = true;
        if from.as_deref() == Some(id.as_str()) {
            // Back to the account it is in: a change under way is called off.
            let called_off = composer.moving_to.take().is_some();
            if composer.from != alias {
                composer.from = alias;
                self.change_signature_to_from(&id);
                self.composer_changed(cx);
            }
            if called_off {
                cx.notify();
            }
            return;
        }
        if self.client_for(Some(&id)).is_none() {
            self.notice = Some(t!("compose-not-connected"));
            cx.notify();
            return;
        }
        let old_client = self.client_for(from.as_deref());
        let Some(composer) = &mut self.compose else {
            return;
        };
        if composer.kept.is_empty() {
            self.switch_compose_account(id, alias, cx);
            return;
        }
        let Some(client) = old_client else {
            return;
        };
        // Already reading them (another account was picked a moment ago): only the
        // account to change to is new.
        if composer.moving_to.replace((id, alias)).is_some() {
            cx.notify();
            return;
        }
        let (serial, kept) = (composer.serial, composer.kept.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async move {
                    kept.into_iter()
                        .map(|att| {
                            let bytes = super::reading::download_attachment(&*client, &att)?;
                            let file = mail::OutgoingFile {
                                name: att.name.clone(),
                                mime: att.mime.clone(),
                                bytes,
                            };
                            Ok((att, file))
                        })
                        .collect::<anyhow::Result<Vec<_>>>()
                })
                .await;
            this.update(cx, |this, cx| this.attachments_read(serial, read, cx))
                .ok();
        })
        .detach();
    }

    /// The files a composer had in Gmail were read (or not) so that its From can change.
    fn attachments_read(
        &mut self,
        serial: u64,
        read: anyhow::Result<Vec<(mail::Attachment, mail::OutgoingFile)>>,
        cx: &mut Context<Self>,
    ) {
        // Closed or sent meanwhile: it stays in the account it was in.
        let Some(composer) = self.compose.as_mut().filter(|c| c.serial == serial) else {
            return;
        };
        match read {
            Ok(read) => {
                take_over(&mut composer.kept, &mut composer.files, read);
                // Called off meanwhile: the files are the message's own now, which is as good.
                if composer.kept.is_empty()
                    && let Some((id, alias)) = composer.moving_to.take()
                {
                    self.switch_compose_account(id, alias, cx);
                }
            }
            Err(error) => {
                composer.moving_to = None;
                self.say_failure(t!("compose-from-not-changed", error = error.to_string()));
            }
        }
        cx.notify();
    }

    /// Puts the signature of the address the composer is now from (`account`, and its
    /// alias in `from`) in place of the one it had, when that is another.
    fn change_signature_to_from(&mut self, account: &str) {
        let from = self.compose.as_ref().and_then(|c| c.from.clone());
        let signature = self.default_signature_for(account, from.as_ref());
        // One edited for this message stays: only choosing another signature replaces it.
        if self.compose_signature_edited() {
            return;
        }
        let Some(composer) = &mut self.compose else {
            return;
        };
        if composer.signature != signature {
            composer.signature = signature;
            composer.show_signature = true;
            composer.edits += 1;
            composer.saved = false;
        }
    }

    /// The message's signature was edited for it alone: it is no longer the saved one it
    /// came from.
    pub(super) fn compose_signature_edited(&self) -> bool {
        self.compose
            .as_ref()
            .and_then(|c| c.signature.as_ref())
            .is_some_and(|(id, html)| {
                self.settings
                    .signature(id)
                    .is_some_and(|saved| &saved.full_html() != html)
            })
    }

    /// From changes to `id` (to its `alias`, if one was picked), for a composer with
    /// nothing left in the old account but its saved draft.
    fn switch_compose_account(
        &mut self,
        id: String,
        alias: Option<mail::Person>,
        cx: &mut Context<Self>,
    ) {
        if self.client_for(Some(&id)).is_none() {
            self.notice = Some(t!("compose-not-connected"));
            cx.notify();
            return;
        }
        let old = self.compose_from();
        let old_client = self.client_for(old.as_deref());
        let protection = self.new_protection(&id);
        let Some(mut composer) = self.compose.take() else {
            return;
        };
        // The new account's Always Bcc in place of the old one's.
        self.apply_always_bcc(&mut composer, &id, cx);
        let composer = self.compose.insert(composer);
        composer.account = Some(id.clone());
        // The new account's certificate and what its mail asks for.
        composer.protection = protection;
        if composer.from != alias {
            composer.from = alias;
            composer.edits += 1;
            composer.saved = false;
        }
        // A reply's thread is its own account's: from another, it goes without it (its
        // reply headers still thread it for whoever gets it), and back home it has it again.
        if let Some(reply) = &mut composer.reply {
            if composer.reply_home.is_none()
                && let Some(home) = old.clone()
                && !reply.thread_id.is_empty()
            {
                composer.reply_home = Some((home, reply.thread_id.clone()));
            }
            reply.thread_id = match &composer.reply_home {
                Some((home, thread)) if *home == id => thread.clone(),
                Some(_) => String::new(),
                None => reply.thread_id.clone(),
            };
        }
        // A message from another account has that account's signature.
        self.change_signature_to_from(&id);
        let Some(composer) = &mut self.compose else {
            return;
        };
        // What quitting would keep belongs to the old account: start afresh.
        composer.saved_as = SavedAs::default();
        let serial = composer.serial;
        let moved = composer.draft_id.take();
        // So does its row in Drafts: it gets another in the new account's.
        let thread = composer.saved_thread.take();
        let made_up = std::mem::take(&mut composer.listed_new);
        let row = composer.listed_as.take().or(thread);
        let from = old.unwrap_or_else(|| self.account_id.clone());
        if let Some(row) = &row {
            composer.left_rows.push((row.clone(), from.clone()));
            if made_up {
                self.pending.forget(View::Drafts, &from, row);
            }
            self.show_draft_row(Some(from.clone()), row, false, cx);
        }
        // A scheduled one keeps its time, in the new account's list once it is saved there.
        let waiting = moved.as_ref().and_then(|id| self.waiting_for(&from, id));
        if let Some(w) = waiting {
            if let Some(composer) = &mut self.compose {
                composer.moved_time = Some(w.item.at_ms);
            }
            self.drop_schedule(&w, cx);
        }
        if let (Some(draft), Some(client)) = (moved.clone(), old_client) {
            self.delete_moved_draft(draft, row.clone(), from, client, cx);
        }
        let Some(composer) = &mut self.compose else {
            return;
        };
        if moved.is_some() || composer.saving || composer.local {
            // Unsaved in the new account: it counts as an edit, so it is saved there.
            composer.edits += 1;
            composer.saved = false;
            // One listed in Drafts is listed there again at once, as the new account's.
            self.save_composer(serial, row.is_some(), cx);
        }
        cx.notify();
    }

    /// Deletes the draft `id` a message left in `account` when its From changed. `row`: its
    /// row in Drafts, hidden until a listing no longer has it, and shown again when the
    /// draft could not be deleted.
    fn delete_moved_draft(
        &mut self,
        id: String,
        row: Option<String>,
        account: String,
        client: Arc<mail::Client>,
        cx: &mut Context<Self>,
    ) {
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let gone = id.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    client.delete_draft(&id)
                })
                .await;
            this.update(cx, |this, cx| {
                this.tally.touch(&account);
                this.recount_drafts_soon(&account, cx);
                let key = row.map(|row| (row, account.clone()));
                match result {
                    Err(error) if !mail::is_gone(&error) => {
                        this.say_failure(t!("compose-not-deleted", error = error.to_string()));
                        if let Some((row, account)) = key
                            && this
                                .hidden_drafts
                                .contains_key(&(row.clone(), account.clone()))
                        {
                            this.show_draft_row(Some(account), &row, true, cx);
                        }
                    }
                    _ => {
                        if let Some((row, account)) = key {
                            this.draft_row_gone(&account, &row, gone, cx);
                        }
                    }
                }
                this.drafts_changed(&account, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Who a new message is from: the account on screen, or in a view of every account
    /// (All inboxes and the like) the default account, or with Spaces the Space's own
    /// (`Settings::space_default_account`).
    pub(super) fn new_message_account(&self) -> Option<String> {
        if self.is_demo() || self.settings.space_accounts().count() < 2 {
            return None;
        }
        let id = if matches!(self.mailbox, View::Every(_)) {
            self.settings.space_default_account()?.id.clone()
        } else {
            self.account_id.clone()
        };
        self.client_for(Some(&id)).map(|_| id)
    }

    /// `dock`: docked under a conversation, the width of its column and its side padding,
    /// so the fields, the text and the footer line up with the messages above; `inline`:
    /// in the conversation, under the message it answers (`Nimbra::reply_place`).
    pub(super) fn compose_view(
        &self,
        t: &Theme,
        viewport: (f32, f32),
        dock: Option<(f32, f32)>,
        inline: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(composer) = &self.compose else {
            return div().into_any_element();
        };
        composer.bars.begin();
        let full = composer.full;
        let pointing = composer.pointing;
        // A screen reader listens: what only it needs is built.
        let listening = composer.listening;
        let docked = self.compose_docked();
        let (width, height) = composer.size;
        let height = if docked {
            dock_height(height, viewport.1)
        } else {
            height
        };
        let (left, top) = composer
            .position
            .unwrap_or((((viewport.0 - width) / 2.).max(0.), 96.));
        // Its own window keeps the text in a readable column instead of stretching it edge to
        // edge; docked, it keeps to the conversation's.
        let dock = dock.filter(|_| docked);
        // The editor's text keeps to the same column, from the next frame.
        if dock.is_some() && composer.dock_column.replace(dock) != dock {
            cx.notify();
        }
        let column = |d: Div| match dock {
            _ if full => d.w_full().max_w(dp(860.)),
            Some((width, _)) => d.w_full().max_w(dp(width)),
            None => d.w_full(),
        };
        // How far in the rows start: the labels and the text, and the icons (whose buttons
        // pad their glyphs by 6 more).
        let side = dock.map_or(20., |(_, side)| side);
        let dock_foot = Some(self.sidebar_foot.get()).filter(|foot| {
            dock.is_some()
                && self.compose_host.is_none()
                && *foot > 0.
                && self.sidebar_open
                && !self.sidebar_sliding()
        });
        let icons = side - 6.;
        // Writing help's card, above the message: under the toolbar, or over the plain lines.
        let ai_card = self.review_card_view(t, cx).map(|card| {
            div().flex().justify_center().child(
                column(div())
                    .px(dp(side))
                    .pt(dp(10.))
                    .pb(dp(2.))
                    .child(card),
            )
        });
        let (card_rich, card_plain) = if composer.rich {
            (ai_card, None)
        } else {
            (None, ai_card)
        };
        let ai_on = crate::ai::settings::load().ready();
        // The row of buttons under the message: Send later's and Send's shortcuts only when
        // all of it fits with them (a narrow composer, a longer language).
        let switches = self.protection_switches(t, composer.protection, cx);
        let later_key = Some(crate::shortcuts::label("send-later")).filter(|k| !k.is_empty());
        // Without even its words fitting, Send later is its icon alone.
        let (foot_keys, foot_words, foot_status) = match composer.foot_width.get() {
            drawn if drawn <= 0. => (true, true, f32::INFINITY),
            drawn => {
                let left = |keys| drawn - foot_needs(switches.len(), keys, icons, side, cx);
                let (keyed, plain) = (left(Some(later_key.as_deref())), left(None));
                let keys = keyed >= FOOT_STATUS;
                (keys, plain >= 0., if keys { keyed } else { plain })
            }
        };
        let label_w = label_column(cx);
        // A recipients' field with nothing typed takes only what its pills leave on their
        // line, not a line of its own.
        let idle: Vec<gpui::EntityId> = [&composer.to, &composer.cc, &composer.bcc]
            .into_iter()
            .filter(|input| input.read(cx).text().is_empty())
            .map(|input| input.entity_id())
            .collect();
        // A recipients' row (`group`: its id) is a group named as its field, holding the
        // recipients' pills and the field, for a screen reader.
        let field = |label: &str,
                     group: Option<&'static str>,
                     input: &Entity<TextInput>,
                     lead: Vec<AnyElement>,
                     trailing: Option<AnyElement>,
                     below: Option<AnyElement>| {
            let least = if !lead.is_empty() && idle.contains(&input.entity_id()) {
                24.
            } else {
                120.
            };
            // Beside the field, or in a narrow pane at the end of its last line: there they
            // would leave a recipient no room for its address.
            let narrow = dock.is_some_and(|(width, _)| width < NARROW_DOCK);
            let (inside, beside) = if narrow && group == Some("compose-to") {
                (trailing, None)
            } else {
                (None, trailing)
            };
            let row = column(div()).id(group.unwrap_or("compose-field"));
            let row = match group {
                Some(group) => row
                    .role(gpui::Role::Group)
                    .aria_label(SharedString::from(label.to_string()))
                    .accessibility_id(group),
                None => row,
            };
            div()
                .flex()
                .justify_center()
                .border_b_1()
                .border_color(t.border)
                .child(
                    row.relative()
                        .flex()
                        .items_center()
                        .gap(dp(12.))
                        .px(dp(side))
                        .py(dp(10.))
                        .child(
                            div()
                                .w(dp(label_w))
                                .flex_none()
                                .text_color(t.text3)
                                .child(label.to_string()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(dp(6.))
                                .text_size(dp(14.))
                                .children(lead)
                                .child(div().flex_1().min_w(dp(least)).child(input.clone()))
                                .children(inside),
                        )
                        .children(beside)
                        .children(below),
                )
        };
        // To, Cc and Bcc each take a recipient's pill dragged among them, tinted while one
        // from another is over it.
        let takes = |row: Div, to: usize, cx: &mut Context<Self>| {
            let tint = t.hover;
            row.drag_over::<DraggedRecipient>(
                move |s, d, _, _| {
                    if d.from == to { s } else { s.bg(tint) }
                },
            )
            .on_drop(cx.listener(move |this, dragged: &DraggedRecipient, _, cx| {
                crate::glide::landed();
                this.move_recipient(dragged, to, cx);
            }))
        };
        // Each finished address is a pill with a button to take it off.
        let pills = |field: Field, cx: &mut Context<Self>| -> Vec<AnyElement> {
            let Some(slot) = Composer::slot(field) else {
                return Vec::new();
            };
            let count = composer.chips[slot].len();
            composer.chips[slot]
                .iter()
                .enumerate()
                .map(|(i, address)| {
                    let hover = t.hover;
                    let face = self.recipient_face(&mail::address_of(address));
                    let dragged = DraggedRecipient {
                        from: slot,
                        address: address.clone(),
                        look: {
                            let (t, address) = (*t, address.clone());
                            std::rc::Rc::new(move || {
                                recipient_pill(&t, face(), &address)
                                    .pr(dp(8.))
                                    .into_any_element()
                            })
                        },
                        dark: t.dark,
                    };
                    let face = self.recipient_face(&mail::address_of(address));
                    // Dragged among To, Cc and Bcc, it moves where it is dropped
                    // (`move_recipient`): over another pill, before or after it, as a line
                    // shows. A click on its × still takes it off: a drag starts as it moves.
                    let mark = composer
                        .recipient_mark
                        .filter(|m| m.0 == slot && m.1 == i && cx.has_active_drag());
                    let accent = t.violet;
                    let spoken = SharedString::from(address.clone());
                    recipient_pill(t, face(), address)
                        .id(("recipient", slot * 1000 + i))
                        .role(gpui::Role::ListItem)
                        .aria_label(spoken.clone())
                        .aria_position_in_set(i + 1)
                        .aria_size_of_set(count)
                        .debug_selector(move || format!("recipient-{slot}-{i}"))
                        .relative()
                        .on_drag(dragged, |dragged, grab, window, cx| {
                            crate::glide::start(dragged, grab, window, cx)
                        })
                        .on_drag_move(cx.listener(
                            move |this, e: &gpui::DragMoveEvent<DraggedRecipient>, _, cx| {
                                let Some(composer) = &mut this.compose else {
                                    return;
                                };
                                let (b, p) = (e.bounds, e.event.position);
                                // Over it, or over half the gap beside it.
                                let over = p.y >= b.top()
                                    && p.y < b.bottom()
                                    && p.x >= b.left() - gpui::px(3.)
                                    && p.x < b.right() + gpui::px(3.);
                                let mark = if over {
                                    let at = if p.x < b.center().x { i } else { i + 1 };
                                    let d = e.drag(cx);
                                    // Where the pill is already: no move, so no line.
                                    let stays = d.from == slot
                                        && composer.chips[slot]
                                            .iter()
                                            .position(|c| c.eq_ignore_ascii_case(&d.address))
                                            .is_some_and(|w| at == w || at == w + 1);
                                    (!stays).then_some((slot, i, at))
                                } else if composer
                                    .recipient_mark
                                    .is_some_and(|m| m.0 == slot && m.1 == i)
                                {
                                    None
                                } else {
                                    return;
                                };
                                if composer.recipient_mark != mark {
                                    composer.recipient_mark = mark;
                                    cx.notify();
                                }
                            },
                        ))
                        .when_some(mark, |pill, m| {
                            let line = div()
                                .absolute()
                                .top(dp(1.))
                                .bottom(dp(1.))
                                .w(dp(2.))
                                .rounded_full()
                                .bg(accent);
                            pill.child(if m.2 == i {
                                line.left(dp(-4.))
                            } else {
                                line.right(dp(-4.))
                            })
                        })
                        .child(
                            // Drawn 16 across, taking the pointer over 24.
                            crate::ui::small_target(16.)
                                .id(("remove-recipient", slot * 1000 + i))
                                .role(gpui::Role::Button)
                                .when(listening, |d| {
                                    d.aria_label(t!(
                                        "compose-remove-recipient-a11y",
                                        address = address.as_str()
                                    ))
                                })
                                .cursor_pointer()
                                .child(
                                    // The kit's `x` icon, centred in its circle as the
                                    // search field's is: a "×" letter sits on the text's
                                    // baseline, a little off the middle.
                                    crate::ui::small_target_face(16.)
                                        .debug_selector(move || format!("recipient-x-{slot}-{i}"))
                                        .rounded_full()
                                        .group_hover(crate::ui::TARGET_GROUP, move |s| s.bg(hover))
                                        .child(crate::ui::icon("x", 10., t.text3)),
                                )
                                .on_press(cx.listener(move |this, _, _, cx| {
                                    if let Some(composer) = &mut this.compose
                                        && i < composer.chips[slot].len()
                                    {
                                        composer.chips[slot].remove(i);
                                        composer.sync_placeholder(field, cx);
                                        this.composer_changed(cx);
                                        cx.notify();
                                    }
                                })),
                        )
                        .into_any_element()
                })
                .collect()
        };
        // "Cc Bcc" opens the two extra recipient fields: a small pill with its own
        // shortcut, which Tab goes past; gone once they show.
        let cc_toggle = (!composer.show_cc).then(|| {
            let (hover, ring, bright, held) = (t.hover, t.border_strong, t.text, t.selected);
            let accent = t.violet;
            div()
                .id("show-cc")
                .key_context("ComposePill")
                .track_focus(&composer.cc_pill)
                .flex_none()
                .px(dp(8.))
                .py(dp(1.))
                .rounded_full()
                .border_1()
                .border_color(t.border)
                .text_size(dp(12.))
                .text_color(t.text3)
                .cursor_pointer()
                .hover(move |s| s.bg(hover).border_color(ring).text_color(bright))
                .active(move |s| s.bg(held))
                .focus(move |s| s.border_color(accent).text_color(bright))
                .role(gpui::Role::Button)
                .labelled_tip(
                    t.dark,
                    t!("compose-add-cc-bcc"),
                    crate::shortcuts::label("toggle-cc-bcc"),
                )
                .aria_expanded(false)
                .child(t!("compose-cc-bcc"))
                .on_action(cx.listener(|this, _: &PillOpen, _, cx| this.open_cc(cx)))
                .on_action(cx.listener(|this, _: &PillNext, _, cx| {
                    this.step_stop(Stop::ShowCc, 1, true, cx)
                }))
                .on_action(cx.listener(|this, _: &PillPrev, _, cx| {
                    this.step_stop(Stop::ShowCc, -1, true, cx)
                }))
                .on_press(cx.listener(|this, _, _, cx| this.open_cc(cx)))
                // A recipient dropped on it opens Cc and Bcc and goes in Cc.
                .drag_over::<DraggedRecipient>(move |s, _, _, _| {
                    s.border_color(accent).text_color(bright)
                })
                .on_drop(cx.listener(|this, dragged: &DraggedRecipient, _, cx| {
                    crate::glide::landed();
                    this.move_recipient(dragged, 1, cx);
                }))
                .into_any_element()
        });
        // A reply's or forward's switch between Reply, Reply all and Forward
        // (`switch_answer`): which it is, with its menu, a pill as "Cc Bcc" is.
        let answer_pill = composer.answer_kind().map(|kind| {
            let (hover, ring, bright, held) = (t.hover, t.border_strong, t.text, t.selected);
            let accent = t.violet;
            let anchor = composer.answer_anchor.clone();
            let (name, label) = answer_label(kind);
            let this = cx.weak_entity();
            div()
                .id("reply-kind")
                // A pop-up button: what it is now, and its menu.
                .role(gpui::Role::ComboBox)
                .aria_label(t!("compose-answer-tip"))
                .aria_value(label.clone())
                .aria_expanded(self.menu == Some(Menu::Answer))
                .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                    this.update(cx, |this, cx| this.open_pill_menu(Menu::Answer, window, cx))
                        .ok();
                })
                .debug_selector(|| "reply-kind".into())
                // A Tab stop: Space or Return opens its menu.
                .key_context("ComposePill")
                .track_focus(&composer.answer_pill)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .pl(dp(7.))
                .pr(dp(5.))
                .py(dp(1.))
                .rounded_full()
                .border_1()
                .border_color(t.border)
                .text_size(dp(12.))
                .text_color(t.text3)
                .cursor_pointer()
                .hover(move |s| s.bg(hover).border_color(ring).text_color(bright))
                .active(move |s| s.bg(held))
                .focus(move |s| s.border_color(accent).text_color(bright))
                .tooltip(tip(t.dark, t!("compose-answer-tip"), ""))
                .child(icon(name, 12., t.text3))
                .child(label)
                .child(icon("down", 10., t.text3))
                // Where it is, for its menu to open under it from the keyboard.
                .child(
                    gpui::canvas(
                        move |bounds, _, _| {
                            anchor.set((
                                from_screen(bounds.origin.x),
                                from_screen(bounds.origin.y + bounds.size.height),
                            ));
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top(dp(-1.))
                    .left(dp(-1.))
                    .right(dp(-1.))
                    .bottom(dp(-1.)),
                )
                .on_action(cx.listener(|this, _: &PillOpen, window, cx| {
                    if this.menu_open() {
                        return;
                    }
                    let Some(composer) = &this.compose else {
                        return;
                    };
                    let (left, bottom) = composer.answer_anchor.get();
                    this.menu_at = (left, bottom + 4.);
                    this.toggle_menu(Menu::Answer, window, cx);
                }))
                .on_action(cx.listener(|this, _: &PillNext, _, cx| {
                    this.step_stop(Stop::Answer, 1, true, cx)
                }))
                .on_action(cx.listener(|this, _: &PillPrev, _, cx| {
                    this.step_stop(Stop::Answer, -1, true, cx)
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        // Under the pointer, as the signature's menu is.
                        this.menu_at = (
                            from_screen(event.position.x) - 12.,
                            from_screen(event.position.y) + 12.,
                        );
                        this.toggle_menu(Menu::Answer, window, cx);
                    }),
                )
                .into_any_element()
        });
        // Folded, the switch is in the row that stands in for the fields.
        let (folded_answer, answer_pill) = if composer.folded {
            (answer_pill, None)
        } else {
            (None, answer_pill)
        };
        let to_trailing = match (answer_pill, cc_toggle) {
            (Some(answer), Some(cc)) => Some(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(6.))
                    .child(answer)
                    .child(cc)
                    .into_any_element(),
            ),
            (answer, cc) => answer.or(cc),
        };
        // An arrow on the line between Cc and Bcc folds the two away again; only while both
        // are empty, so no recipient is ever hidden.
        let cc_fold = (composer.show_cc && composer.cc_empty(cx)).then(|| {
            let (hover, ring, bright) = (t.hover, t.border_strong, t.text);
            let card = t.raised;
            // Solid, so the line under it does not show through; the hover tint is a layer
            // inside it, as the app's other icon buttons have theirs (`ui::icon_button`).
            // Drawn 22 across, taking the pointer over 24 (`ui::small_target`): the pad
            // reaches a point past it on each side.
            let pad = (crate::ui::TARGET - 22.) / 2.;
            div()
                .id("hide-cc")
                .group("hide-cc")
                .absolute()
                .top(dp(-12. - pad))
                // The footer's side space, so it ends in line with Send (and the attachment
                // row's arrow).
                .right(dp(14. - pad))
                .size(dp(crate::ui::TARGET))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .role(gpui::Role::Button)
                .labelled_tip(
                    t.dark,
                    t!("compose-hide-cc-bcc"),
                    crate::shortcuts::label("toggle-cc-bcc"),
                )
                .child(
                    div()
                        .size(dp(22.))
                        .rounded_full()
                        .bg(card)
                        .border_1()
                        .border_color(t.border)
                        .group_hover("hide-cc", move |s| s.border_color(ring))
                        .child(
                            div()
                                .size_full()
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .group_hover("hide-cc", move |s| s.bg(hover))
                                .child(
                                    icon("up", 12., t.text3)
                                        .group_hover("hide-cc", move |s| s.text_color(bright)),
                                ),
                        ),
                )
                .on_press(cx.listener(|this, _, _, cx| {
                    if let Some(composer) = &mut this.compose {
                        composer.show_cc = false;
                        let to = composer.to.clone();
                        this.pending_focus = Some(to.read(cx).focus_handle(cx));
                        cx.notify();
                    }
                }))
                .into_any_element()
        });
        let narrow = dock.is_some_and(|(width, _)| width < NARROW_DOCK);
        // With two or more addresses to send from, From stays visible even while folded so
        // the sender identity is never hidden.
        let hide_from = composer.folded && !self.can_change_from();
        let recipients = composer
            .folded
            .then(|| composer_fold::folded_recipients(t, composer, label_w, cx));
        let fold_toggle = composer
            .can_fold()
            .then(|| composer_fold::fold_toggle(t, composer, cx));
        let (top_recipients, row_recipients) = if hide_from {
            (recipients, None)
        } else {
            (None, recipients)
        };
        let (top_answer, row_answer) = if hide_from {
            (folded_answer, None)
        } else {
            (None, folded_answer)
        };
        let (top_fold, row_fold) = if composer.folded && !hide_from {
            (None, fold_toggle)
        } else {
            (fold_toggle, None)
        };
        let (top_answer_inline, top_answer_below) = if narrow {
            (None, top_answer)
        } else {
            (top_answer, None)
        };
        let (row_answer_inline, row_answer_below) = if narrow {
            (None, row_answer)
        } else {
            (row_answer, None)
        };
        // Address suggestions float over the fields below, in a window of their own (see
        // `suggest_popup`). Under the field, only an anchor that tells it where to be.
        let mut dropdown: Option<(Field, AnyElement)> = composer.suggest.as_ref().map(|s| {
            let owner = cx.weak_entity();
            let anchor = gpui::canvas(
                move |bounds, window, cx| {
                    let at = suggest_popup::anchor_at(window, bounds.origin);
                    let composer_window = window.window_handle();
                    if let Some(at) = at {
                        cx.defer(move |cx| {
                            owner
                                .update(cx, |this, cx| {
                                    this.place_suggestions(at, composer_window, cx)
                                })
                                .ok();
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .w(dp(suggest_popup::SUGGEST_WIDTH))
            .h(dp(1.));
            // The list is a window of its own that never has the keyboard, so a screen
            // reader would not hear it: the suggestion Return takes is said from here, as
            // it changes. Nothing drawn, and only while one listens.
            let heard = s.people.get(s.selected).filter(|_| listening).map(|p| {
                let (position, count) = (s.selected + 1, s.people.len());
                let said = if p.name.is_empty() {
                    t!(
                        "compose-suggestion-address-a11y",
                        address = p.address.as_str(),
                        position = position,
                        count = count
                    )
                } else {
                    t!(
                        "compose-suggestion-a11y",
                        name = p.name.as_str(),
                        address = p.address.as_str(),
                        position = position,
                        count = count
                    )
                };
                div()
                    .id("compose-suggestion")
                    .role(gpui::Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(said)
                    .absolute()
                    .size(dp(0.))
                    .overflow_hidden()
            });
            // Takes no room: the fields below stay where they are.
            let strip = div().h(dp(0.)).flex().justify_center().child(
                column(div())
                    .relative()
                    .pl(dp(side + label_w + 8.))
                    .pr(dp(side))
                    .child(anchor)
                    .children(heard),
            );
            (s.field, strip.into_any_element())
        });
        let mut drop_for = |f: Field| -> Option<AnyElement> {
            if dropdown.as_ref().is_some_and(|(field, _)| *field == f) {
                dropdown.take().map(|(_, el)| el)
            } else {
                None
            }
        };
        // Attached files, each with an eye to preview it and a × to take it off.
        let chip = |id: usize, name: &str, size: u64, preview: OnClick, remove: OnClick| {
            let hover = t.hover;
            // Each button is a square as tall as the chip, with a line on its left in the
            // chip's border colour.
            let button = |key: &'static str, label: SharedString| {
                div()
                    .id((key, id))
                    .flex()
                    .items_center()
                    .justify_center()
                    .h_full()
                    .w(dp(28.))
                    .border_l_1()
                    .border_color(t.border)
                    .cursor_pointer()
                    .text_color(t.text3)
                    .hover(move |s| s.bg(hover))
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, label, "")
            };
            // For a screen reader, an item of the attachments' list named by the file, its
            // size said after.
            div()
                .id(("attachment", id))
                .role(gpui::Role::ListItem)
                .aria_label(SharedString::from(name.to_string()))
                .when(size > 0, |d| d.aria_description(file_size(size)))
                .flex()
                .items_center()
                .gap(dp(6.))
                .h(dp(28.))
                .pl(dp(10.))
                .rounded(dp(8.))
                .overflow_hidden()
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(icon("clip", 13., t.text3))
                .child(short(name, 32))
                // A forwarded message's size is not known until it is read.
                .when(size > 0, |d| d.child(meta(file_size(size), t.text3)))
                .child(
                    div()
                        .flex()
                        .h_full()
                        .ml(dp(4.))
                        // Quick Look is the Mac's: elsewhere a file being attached is one the
                        // user picked on this computer, or one already in the account.
                        .when(cfg!(target_os = "macos"), |d| {
                            d.child(
                                self.bar_item(
                                    button("preview-file", t!("compose-preview-file")),
                                    Bar::Files,
                                    2 * id,
                                    t,
                                    cx,
                                )
                                .child(icon("eye", 13., t.text3))
                                .on_click(preview),
                            )
                        })
                        .child(
                            self.bar_item(
                                button("remove-file", t!("compose-remove-file")),
                                Bar::Files,
                                2 * id + 1,
                                t,
                                cx,
                            )
                            .child(icon("x", 13., t.text3))
                            .on_click(remove),
                        ),
                )
        };
        let attached = !composer.files.is_empty() || !composer.kept.is_empty();
        let chips: Vec<AnyElement> = composer
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| {
                chip(
                    i,
                    &f.name,
                    f.bytes.len() as u64,
                    // Read at the click, not on every frame: a file can be 25 MB.
                    Box::new(cx.listener(move |this, _, _, cx| {
                        let file = this
                            .compose
                            .as_ref()
                            .and_then(|c| c.files.get(i))
                            .map(|f| (f.name.clone(), f.bytes.clone()));
                        if let Some((name, bytes)) = file {
                            this.preview_file(name, bytes, cx)
                        }
                    })),
                    Box::new(cx.listener(move |this, _, _, cx| this.remove_attachment(i, cx))),
                )
                .into_any_element()
            })
            .chain(composer.kept.iter().enumerate().map(|(i, att)| {
                let att_for_preview = att.clone();
                chip(
                    1000 + i,
                    &att.name,
                    att.size,
                    // Already in the account: downloaded first, as one in received mail.
                    Box::new(cx.listener(move |this, _, _, cx| {
                        let account = this.compose_from();
                        this.fetch_attachment(
                            att_for_preview.clone(),
                            account.as_deref(),
                            reading::Fetch::Preview,
                            None,
                            cx,
                        )
                    })),
                    Box::new(
                        cx.listener(move |this, _, _, cx| this.remove_attachment(1000 + i, cx)),
                    ),
                )
                .into_any_element()
            }))
            .collect();
        let accent = t.violet;
        let title = if composer.draft_id.is_some() {
            Some(t!("compose-pill-draft"))
        } else if composer.reply.is_some() {
            Some(t!("compose-reply"))
        } else {
            None
        };
        let kind = title.clone().unwrap_or_else(|| t!("compose-new-message"));
        let signed_out = self.compose_signed_out();
        // Not said any more once the account signed in again.
        let error = composer
            .error
            .clone()
            .filter(|error| signed_out.is_some() || *error != t!("compose-status-signed-out"));
        // What is happening, in the footer. What went wrong is in the callout above it.
        let status = if composer.sending {
            t!("compose-status-sending")
        } else if composer.saving {
            t!("compose-status-saving")
        } else if composer.saved_locally() {
            // On this computer only: saved again until its server has it.
            t!("compose-status-saved-locally")
        } else if composer.saved {
            t!("compose-status-saved")
        } else if self.is_demo() {
            t!("compose-status-sample")
        } else if attached || (signed_out.is_some() && composer.error.is_some()) {
            // The row above says what is attached, or that it cannot be sent.
            SharedString::default()
        } else if signed_out.is_some() {
            // Short, for the little room here: Send says what to do, with a button for it.
            t!("settings-diagnostics-state-signed-out")
        } else {
            t!("compose-status-drop")
        };
        // The hint is only a hint: with no room for all of it, it is not drawn (a screen reader
        // still has it).
        let hint_cut = status == t!("compose-status-drop")
            && text_width(&status, 13., crate::theme::SANS, cx) + 5. > foot_status;
        // What it is, and the buttons for the card. Floating, they end its header row; in
        // its own window they sit in the top right corner, level with the traffic lights.
        let controls = div()
            .flex()
            .items_center()
            .gap(dp(8.))
            // What it is (a draft being edited, or a reply), as a pill before
            // the buttons. A new message has none.
            .children(title.map(|title| pill(t, &title, accent).mr(dp(4.))))
            // A reply: out from under its conversation to float, or back under it.
            .when(self.dock_here(), |d| {
                d.child(
                    icon_button(t, if docked { "pop-out" } else { "dock" })
                        .id("compose-dock")
                        .press(t)
                        .role(gpui::Role::Button)
                        .labelled_tip(
                            t.dark,
                            if docked {
                                t!("compose-pop-out")
                            } else {
                                t!("compose-dock")
                            },
                            "",
                        )
                        .on_a11y_action(gpui::AccessibleAction::Click, {
                            let this = cx.weak_entity();
                            move |_, _, cx| {
                                this.update(cx, |this, cx| this.toggle_dock(cx)).ok();
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_dock(cx)
                            }),
                        ),
                )
            })
            .when(!self.compose_detached, |d| {
                d.child(
                    icon_button(t, "detach")
                        .id("compose-detach")
                        .press(t)
                        .role(gpui::Role::Button)
                        .labelled_tip(
                            t.dark,
                            t!("compose-open-window"),
                            crate::shortcuts::label("full-compose"),
                        )
                        .on_a11y_action(gpui::AccessibleAction::Click, {
                            let this = cx.weak_entity();
                            move |_, _, cx| {
                                this.update(cx, |this, cx| this.toggle_compose_window(cx))
                                    .ok();
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_compose_window(cx)
                            }),
                        ),
                )
            })
            // Close (asks about the draft if there is one). A window of
            // its own has its close button in the title bar instead.
            .when(!self.compose_detached, |d| {
                d.child(
                    icon_button(t, "x")
                        .id("compose-close")
                        .press(t)
                        .role(gpui::Role::Button)
                        .labelled_tip(t.dark, t!("compose-close"), "esc")
                        .on_a11y_action(gpui::AccessibleAction::Click, {
                            let this = cx.weak_entity();
                            move |_, _, cx| {
                                this.update(cx, |this, cx| this.request_close_compose(cx))
                                    .ok();
                            }
                        })
                        // On press, not release: a press that takes the
                        // keyboard from the editor (a native view) can lose
                        // its release, which made a click need doing twice.
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.request_close_compose(cx)
                            }),
                        ),
                )
            })
            .when(self.compose_detached, |d| {
                d.child(
                    icon_button(t, "attach")
                        .id("compose-attach")
                        .press(t)
                        .role(gpui::Role::Button)
                        .labelled_tip(
                            t.dark,
                            t!("compose-back-into-window"),
                            crate::shortcuts::label("full-compose"),
                        )
                        .on_a11y_action(gpui::AccessibleAction::Click, {
                            let this = cx.weak_entity();
                            move |_, _, cx| {
                                this.update(cx, |this, cx| this.attach_compose(cx)).ok();
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.attach_compose(cx)
                            }),
                        ),
                )
                .child(kbd(t, "esc"))
            });
        // In its own window on the Mac they sit in the top corner, level with the traffic
        // lights. Windows and Linux draw the window's buttons in their own title bar: there
        // the composer starts with From, its buttons on that line, as in the floating card.
        let lights = full && cfg!(target_os = "macos");
        let (inline_controls, corner_controls) = if lights {
            (None, Some(controls))
        } else {
            (Some(controls), None)
        };
        // For a screen reader: named by its subject, or by what it is while it has none.
        // The subject is read only while one listens.
        let subject = listening
            .then(|| composer.subject.read(cx).text())
            .filter(|subject| !subject.trim().is_empty());
        let (name, about) = match subject {
            Some(subject) => (SharedString::from(subject), Some(kind)),
            None => (kind, None),
        };
        let card = div()
            .id("compose-card")
            .role(if full || docked {
                gpui::Role::Region
            } else {
                gpui::Role::Dialog
            })
            .aria_label(name)
            .when_some(about, |d, about| d.aria_description(about))
            .accessibility_id("compose")
            // Wherever its keyboard is (the editor, a field, a button), single-letter keys are
            // typed, never answers (`shortcuts::ANSWERING`): an answer only from the email.
            .key_context("ComposeCard")
            .flex()
            .flex_col()
            .bg(t.raised)
            .on_drop(cx.listener(|this, paths: &gpui::ExternalPaths, _, cx| {
                this.attach_files(paths.paths().to_vec(), cx)
            }))
            .drag_over::<gpui::ExternalPaths>(move |style, _, _, _| style.border_color(accent))
            // An attachment dragged from a message or from Files is attached too.
            .on_drop(cx.listener(
                |this, dragged: &super::attachments_out::DraggedFile, window, cx| {
                    this.attach_dragged(dragged, window, cx)
                },
            ))
            .drag_over::<super::attachments_out::DraggedFile>(move |style, _, _, _| {
                style.border_color(accent)
            })
            .when(full, |d| d.relative().size_full())
            // Under the conversation, across the whole pane, divided from it by a line like its own.
            .when(docked, |d| {
                // In the conversation, scrolled into view once it has a place there.
                let reveal = inline.then(|| (composer.reveal.clone(), self.reader_scroll.clone()));
                d.relative()
                    .w_full()
                    .h(dp(height))
                    .border_t_1()
                    .border_color(t.border)
                    .child(
                        gpui::canvas(
                            {
                                let at = composer.dock_rect.clone();
                                move |bounds, window, _| {
                                    at.set(Some((
                                        from_screen(bounds.origin.x),
                                        from_screen(bounds.origin.y),
                                        from_screen(bounds.size.width),
                                        from_screen(bounds.size.height),
                                    )));
                                    if let Some((reveal, scroll)) = &reveal
                                        && reveal.take()
                                    {
                                        reveal_in(scroll, bounds, window);
                                    }
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
            })
            .when(!full && !docked, |d| {
                d.absolute()
                    // What scrolls in the card stops there: the mail behind scrolls only
                    // around it. Not `occlude`, which would take the mouse from a drag of
                    // the card (heard behind it).
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .left(dp(left))
                    .top(dp(top))
                    .w(dp(width))
                    .h(dp(height))
                    .rounded(dp(18.))
                    .border_1()
                    // The app's own faint line: its shadow sets it apart from the mail.
                    .border_color(t.border)
                    // A plain shadow: no coloured glow spilling over the mail behind.
                    .shadow(vec![shadow(
                        c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                        30.,
                        80.,
                        -10.,
                    )])
            })
            // From to Subject: on a short card they scroll, so the body keeps room to write in
            // and Send stays in the card.
            .child(
                div()
                    .id("compose-fields")
                    .flex()
                    .flex_col()
                    .flex_shrink(1.)
                    .min_h(dp(0.))
                    .overflow_y_scroll()
                    // The line over the toolbar is the area's, not Subject's: it stays
                    // while Subject is scrolled out of sight.
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            // In its own window on the Mac the header also clears the traffic lights
                            // and is the strip you drag or double-click (elsewhere the title bar is).
                            .when(lights, |d| {
                                d.pt(dp(36.)).on_mouse_down(MouseButton::Left, drag_or_zoom)
                            })
                            .when(!full && !docked, |d| {
                                d.cursor(gpui::CursorStyle::OpenHand).on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, event, _, cx| {
                                        this.grab_composer(Grab::Move, event, cx)
                                    }),
                                )
                            })
                            // A field of its own when From shows, divided from To as the fields are.
                            .when(self.shows_from(), |d| d.border_b_1().border_color(t.border))
                            .child(
                                column(div())
                                    .flex()
                                    .flex_col()
                                    .gap(dp(6.))
                                    .px(dp(side))
                                    // The same above and below, so the buttons sit in the middle,
                                    // level with From.
                                    .py(dp(8.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(dp(8.))
                                            .children(top_recipients)
                                            // A new message: who it is from, and a menu to change it.
                                            .when(self.shows_from() && !hide_from, |d| {
                                        let label = div()
                                            .w(dp(label_w))
                                            .flex_none()
                                            .text_color(t.text3)
                                            .child(t!("compose-from"));
                                        // No account yet: nothing to send from, so a way to add
                                        // one (Settings › Accounts, as the sidebar's row goes).
                                        if self.settings.accounts.is_empty() && !self.is_demo() {
                                            let hover = t.hover;
                                            return d.child(label).child(
                                                div()
                                                    .id("compose-add-account")
                                                    .a11y_button(t!("compose-add-account"))
                                                    .on_a11y_action(
                                                        gpui::AccessibleAction::Click,
                                                        {
                                                            let this = cx.weak_entity();
                                                            move |_, _, cx| {
                                                                this.update(cx, |this, cx| {
                                                                    this.open_shown_account_settings(cx)
                                                                })
                                                                .ok();
                                                            }
                                                        },
                                                    )
                                                    .flex()
                                                    .items_center()
                                                    .px(dp(7.))
                                                    .py(dp(2.))
                                                    .rounded(dp(7.))
                                                    .border_1()
                                                    .border_color(t.border)
                                                    .text_size(dp(14.))
                                                    .text_color(t.text2)
                                                    .cursor_pointer()
                                                    .hover(move |s| s.bg(hover))
                                                    .child(t!("compose-add-account"))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.open_shown_account_settings(cx)
                                                        }),
                                                    ),
                                            );
                                        }
                                        // The account it is changing to shows at once, with what
                                        // it is waiting for.
                                        let moving = composer.moving_to.is_some();
                                        let email = match &composer.moving_to {
                                            Some((_, Some(alias))) => Some(alias.address.clone()),
                                            Some((id, None)) => self
                                                .signature_accounts()
                                                .into_iter()
                                                .find(|(account, _)| account == id)
                                                .map(|(_, email)| email),
                                            None => self.compose_address(),
                                        }
                                        .unwrap_or_default();
                                        // An alias wears its account's photo (or initial).
                                        let account = composer
                                            .moving_to
                                            .as_ref()
                                            .map(|(id, _)| id.clone())
                                            .or_else(|| self.compose_from());
                                        let photo = account
                                            .as_ref()
                                            .and_then(|id| self.photos.get(id).cloned());
                                        let account_email = account
                                            .and_then(|id| {
                                                self.signature_accounts()
                                                    .into_iter()
                                                    .find(|(account, _)| *account == id)
                                            })
                                            .map_or_else(|| email.clone(), |(_, email)| email);
                                        // As big as the recipients' pictures in their chips below.
                                        let initials = crate::data::account_initials_of(
                                            &self.settings.accounts,
                                            &account_email,
                                        );
                                        let face = menus::account_face(
                                            &initials,
                                            &account_email,
                                            photo.as_ref(),
                                            16.,
                                        );
                                        let anchor = self.from_anchor.clone();
                                        let hover = t.hover;
                                        let (ring, from_focus) =
                                            (t.violet, composer.from_focus.clone());
                                        let changes = self.can_change_from();
                                        // The label is the fields' label column (`label_column`, 12 to
                                        // the value) and only the photo and address are the button. This
                                        // row's gap is 8, and the button's padding takes the other 4
                                        // and 3 more: the photo and the address sit as a recipient's
                                        // do in their chip below.
                                        d.child(label)
                                            .child(
                                                div()
                                                    .id("compose-from")
                                                    .debug_selector(|| "compose-from".into())
                                                    .accessibility_id("compose-from")
                                                    // A pop-up button with the address it is
                                                    // from; with one address, just that.
                                                    .map(|d| {
                                                        let shown = SharedString::from(email.clone());
                                                        if !changes {
                                                            return d
                                                                .role(gpui::Role::Label)
                                                                .aria_label(shown)
                                                                .aria_description(t!("compose-from"));
                                                        }
                                                        let this = cx.weak_entity();
                                                        d.role(gpui::Role::ComboBox)
                                                            .aria_label(t!("compose-from"))
                                                            .aria_value(shown)
                                                            .aria_description(t!("compose-from-tip"))
                                                            .aria_expanded(self.menu == Some(Menu::From))
                                                            .on_a11y_action(
                                                                gpui::AccessibleAction::Click,
                                                                move |_, window, cx| {
                                                                    this.update(cx, |this, cx| {
                                                                        this.open_pill_menu(
                                                                            Menu::From,
                                                                            window,
                                                                            cx,
                                                                        )
                                                                    })
                                                                    .ok();
                                                                },
                                                            )
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .relative()
                                                    // A chip's: its gap and its photo's margin.
                                                    .gap(dp(5.))
                                                    .min_w(dp(0.))
                                                    // A clear border, for the focus ring; the padding is
                                                    // 1 less to keep the photo where it was.
                                                    .pl(dp(menus::FROM_PHOTO_INSET - 1.))
                                                    .pr(dp(7.))
                                                    .py(dp(2.))
                                                    .rounded(dp(7.))
                                                    .border_1()
                                                    .border_color(gpui::transparent_black())
                                                    .child(face)
                                                    .child(
                                                        div()
                                                            .min_w(dp(0.))
                                                            .truncate()
                                                            .text_size(dp(14.))
                                                            .text_color(t.text2)
                                                            .child(email),
                                                    )
                                                    // One account: the address only, nothing to open.
                                                    .when(changes, |d| {
                                                        // A Tab stop: Space, Return, ↑ or ↓ opens the menu.
                                                        d.key_context("ComposeFrom")
                                                            .track_focus(&from_focus)
                                                            .focus(move |s| s.border_color(ring))
                                                            .on_action(cx.listener(
                                                                |this, _: &PillOpen, window, cx| {
                                                                    if !this.menu_open() {
                                                                        this.toggle_menu(
                                                                            Menu::From,
                                                                            window,
                                                                            cx,
                                                                        )
                                                                    }
                                                                },
                                                            ))
                                                            .on_action(cx.listener(
                                                                |this, _: &PillNext, _, cx| {
                                                                    this.step_stop(
                                                                        Stop::From,
                                                                        1,
                                                                        true,
                                                                        cx,
                                                                    )
                                                                },
                                                            ))
                                                            .on_action(cx.listener(
                                                                |this, _: &PillPrev, _, cx| {
                                                                    this.step_stop(
                                                                        Stop::From,
                                                                        -1,
                                                                        true,
                                                                        cx,
                                                                    )
                                                                },
                                                            ))
                                                            .cursor_pointer()
                                                            .hover(move |s| s.bg(hover))
                                                            .when(
                                                                self.menu == Some(Menu::From),
                                                                |d| d.bg(t.selected),
                                                            )
                                                            .tooltip(tip(
                                                                t.dark,
                                                                t!("compose-from-tip"),
                                                                "",
                                                            ))
                                                            .child(icon("down", 12., t.text3))
                                                            // Where it is, for its menu to open under it.
                                                            .child(
                                                                gpui::canvas(
                                                                    move |bounds, _, _| {
                                                                        anchor.set((
                                                                            from_screen(
                                                                                bounds.origin.x,
                                                                            ),
                                                                            from_screen(
                                                                                bounds.origin.y
                                                                                    + bounds
                                                                                        .size
                                                                                        .height,
                                                                            ),
                                                                        ));
                                                                    },
                                                                    |_, _, _, _| {},
                                                                )
                                                                // Over the border too: the button's
                                                                // outer edge, as before it had one.
                                                                .absolute()
                                                                .top(dp(-1.))
                                                                .left(dp(-1.))
                                                                .right(dp(-1.))
                                                                .bottom(dp(-1.)),
                                                            )
                                                            // On press, as the header's other buttons (it
                                                            // is also where the card is dragged from).
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(
                                                                    |this, _, window, cx| {
                                                                        cx.stop_propagation();
                                                                        this.toggle_menu(
                                                                            Menu::From,
                                                                            window,
                                                                            cx,
                                                                        )
                                                                    },
                                                                ),
                                                            )
                                                    }),
                                            )
                                            .when(moving, |d| {
                                                d.child(meta(
                                                    t!("compose-moving-attachments"),
                                                    t.text3,
                                                ))
                                            })
                                    })
                                    .child(div().flex_1())
                                    .children(top_answer_inline)
                                    .children(top_fold)
                                    // They end where the fields' text does (Cc Bcc): an icon button's
                                    // box reaches 7 past its icon (30 around 16). In a window of its own
                                    // the last is the Esc key, which ends at its own edge.
                                    .children(inline_controls.map(|c| {
                                        c.mr(dp(if self.compose_detached { 0. } else { -7. }))
                                    })),
                                    )
                                    .when_some(top_answer_below, |d, answer| {
                                        d.child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .pl(dp(label_w + 12.))
                                                .child(answer),
                                        )
                                    }),
                            ),
                    )
                    .when_some(row_recipients, |d, recipients| {
                        d.child(
                            div()
                                .flex()
                                .justify_center()
                                .border_b_1()
                                .border_color(t.border)
                                .child(
                                    column(div())
                                        .flex()
                                        .flex_col()
                                        .gap(dp(6.))
                                        .px(dp(side))
                                        .py(dp(8.))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(dp(8.))
                                                .child(recipients)
                                                .child(div().flex_1())
                                                .children(row_answer_inline)
                                                .children(row_fold.map(|fold| {
                                                    div().flex_none().mr(dp(-7.)).child(fold)
                                                })),
                                        )
                                        .when_some(row_answer_below, |d, answer| {
                                            d.child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .pl(dp(label_w + 12.))
                                                    .child(answer),
                                            )
                                        }),
                                ),
                        )
                    })
                    .when(!composer.folded, |d| {
                        d.child(takes(
                            field(
                                &t!("compose-to"),
                                Some("compose-to"),
                                &composer.to,
                                pills(Field::To, cx),
                                to_trailing,
                                None,
                            ),
                            0,
                            cx,
                        ))
                        .children(drop_for(Field::To))
                    })
                    .when(composer.show_cc && !composer.folded, |d| {
                        d.child(takes(
                            field(
                                &t!("compose-cc"),
                                Some("compose-cc"),
                                &composer.cc,
                                pills(Field::Cc, cx),
                                None,
                                None,
                            ),
                            1,
                            cx,
                        ))
                        .children(drop_for(Field::Cc))
                        // The arrow is the Bcc row's, drawn over the line above it, so it is on
                        // top of both rows.
                        .child(takes(
                            field(
                                &t!("compose-bcc"),
                                Some("compose-bcc"),
                                &composer.bcc,
                                pills(Field::Bcc, cx),
                                cc_fold,
                                None,
                            ),
                            2,
                            cx,
                        ))
                        .children(drop_for(Field::Bcc))
                    })
                    .child(
                        field(
                            &t!("compose-subject"),
                            None,
                            &composer.subject,
                            Vec::new(),
                            None,
                            None,
                        )
                        .border_b_0(),
                    ),
            )
            .when(composer.rich, |d| {
                let editor = self.editor.clone();
                let drawn = self.editor.clone();
                let editor_focus = self.editor_focus.clone();
                // On a Mac the editor's page is in the window's accessibility tree, inside
                // the body's element (`appkit::name_for_a11y`): VoiceOver reads and writes
                // the message there, so the element holds no copy of its text.
                // The body's element as the page's host: the `accessibility_id` it takes,
                // and whether the page is read there.
                #[cfg(target_os = "macos")]
                let hosted = self
                    .editor
                    .as_ref()
                    .filter(|_| !self.editor_failed)
                    .map(|editor| (editor.a11y_id(), true));
                // On Linux the element takes the page's id once WPE binds it, and Orca reads
                // it there once the page has answered on the accessibility bus
                // (`webview::wpe::a11y`); the copy stays until then.
                #[cfg(target_os = "linux")]
                let hosted = self
                    .editor
                    .as_ref()
                    .filter(|_| !self.editor_failed)
                    .and_then(|editor| editor.a11y_host());
                #[cfg(not(any(target_os = "macos", target_os = "linux")))]
                let hosted: Option<(SharedString, bool)> = None;
                let in_place = hosted.as_ref().is_some_and(|(_, read)| *read);
                let native_editor = self.editor_is_native();
                let origin = self.editor_origin.clone();
                // Light mail gets a dark page in the dark theme, as in the reader.
                let darken = self.darkens_mail();
                let size = self.editor_size.clone();
                // The notices the main window draws over it (window points), cut out of it.
                let zoom = crate::ui::zoom();
                // On a message window's desk, the menu drawn in that window.
                let notches: Vec<_> = match self.desk_at {
                    None => self.notches(viewport),
                    Some(desk) => self.inline_menu_in(desk).into_iter().collect(),
                }
                .into_iter()
                .map(|(x, y, w, h)| (x * zoom, y * zoom, w * zoom, h * zoom))
                .collect();
                let tool = |id: usize,
                            name: &'static str,
                            label: &'static str,
                            key: SharedString,
                            command: &'static str,
                            active: bool| {
                    let hover = t.hover;
                    // Those that stay on at the cursor (bold, a list) say whether they are.
                    let toggles = matches!(
                        command,
                        "bold"
                            | "italic"
                            | "underline"
                            | "strikeThrough"
                            | "insertUnorderedList"
                            | "insertOrderedList"
                    );
                    self.bar_item(div().id(("format", id)), Bar::Toolbar, id, t, cx)
                        .when(listening, |d| d.accessibility_id(format!("format-{command}")))
                        .press(t)
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(dp(28.))
                        .rounded(dp(7.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .when(active, |d| d.bg(t.hover).border_1().border_color(t.border))
                        .child(icon(name, 15., if active { t.text } else { t.text2 }))
                        .role(gpui::Role::Button)
                        .labelled_tip(t.dark, crate::i18n::lookup(label, None), key)
                        .when(toggles, |d| {
                            d.aria_toggled(if active {
                                gpui::Toggled::True
                            } else {
                                gpui::Toggled::False
                            })
                        })
                        .on_press(cx.listener(move |this, _, _, cx| {
                            if let Some(editor) = &this.editor {
                                editor.exec(command);
                            }
                            this.pending_focus = Some(this.editor_focus.clone());
                            cx.notify();
                        }))
                };
                // A button whose menu (font, size, colours, alignment) the page drops under
                // it: the page is told where the button starts.
                let menu_origin = self.editor_origin.clone();
                let menu_tool =
                    |id: usize, name: &'static str, label: &'static str, menu: &'static str| {
                        let origin = menu_origin.clone();
                        let hover = t.hover;
                        self.bar_item(div().id(("format", id)), Bar::Toolbar, id, t, cx)
                            .when(listening, |d| d.accessibility_id(format!("format-{menu}")))
                            .press(t)
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .gap(dp(1.))
                            .h(dp(28.))
                            .px(dp(5.))
                            .rounded(dp(7.))
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .child(icon(name, 15., t.text2))
                            .child(icon("down", 10., t.text3))
                            .role(gpui::Role::Button)
                            .labelled_tip(t.dark, crate::i18n::lookup(label, None), "")
                            .on_press(cx.listener(
                                move |this, event: &gpui::MouseDownEvent, _, cx| {
                                    // Window points, as the page's are; a little left of the
                                    // pointer, about where the button starts (a key: its left).
                                    let keys = crate::ui::pressed_by_key(event);
                                    let x = f32::from(event.position.x)
                                        - origin.get().0
                                        - if keys { 0. } else { 12. };
                                    if let Some(editor) = &this.editor {
                                        // Opened by a key, the menu takes the keys (`toggleMenu`).
                                        let keys = if keys { ":keys" } else { "" };
                                        editor.exec(&format!(
                                            "menu:{menu}:{}{keys}",
                                            x.max(0.).round()
                                        ));
                                        if !keys.is_empty() {
                                            editor.focus();
                                        }
                                    }
                                    this.pending_focus = Some(this.editor_focus.clone());
                                    cx.notify();
                                },
                            ))
                    };
                let f = composer.format;
                let gap = || div().w(dp(1.)).h(dp(16.)).mx(dp(4.)).bg(t.border);
                // Nothing to undo (or redo) yet: shown, but faded.
                let dim = |d: Stateful<Div>| d.opacity(0.35).cursor_default();
                d.child(
                    div()
                        .flex()
                        .justify_center()
                        .border_b_1()
                        .border_color(t.border)
                        .child(
                            column(div())
                                .id("compose-toolbar")
                                .role(gpui::Role::Toolbar)
                                .aria_label(t!("compose-toolbar-a11y"))
                                .accessibility_id("compose-toolbar")
                                .flex()
                                // A narrow composer takes them on two lines.
                                .flex_wrap()
                                .items_center()
                                .gap(dp(2.))
                                .px(dp(icons))
                                .py(dp(5.))
                                .child(menu_tool(2, "font", "compose-format-font", "font"))
                                .child(menu_tool(3, "text-size", "compose-format-size", "size"))
                                .child(gap())
                                .child(tool(
                                    4,
                                    "bold",
                                    "compose-format-bold",
                                    crate::shortcuts::label("bold"),
                                    "bold",
                                    f[0],
                                ))
                                .child(tool(
                                    5,
                                    "italic",
                                    "compose-format-italic",
                                    crate::shortcuts::label("italic"),
                                    "italic",
                                    f[1],
                                ))
                                .child(tool(
                                    6,
                                    "underline",
                                    "compose-format-underline",
                                    crate::shortcuts::label("underline"),
                                    "underline",
                                    f[2],
                                ))
                                .child(tool(
                                    7,
                                    "strikethrough",
                                    "compose-format-strikethrough",
                                    "⇧⌘X".into(),
                                    "strikeThrough",
                                    f[5],
                                ))
                                .child(menu_tool(8, "text-color", "compose-format-color", "color"))
                                .child(gap())
                                .child(tool(
                                    9,
                                    "link",
                                    "compose-format-link",
                                    crate::shortcuts::label("link"),
                                    "link",
                                    false,
                                ))
                                .child(gap())
                                .child(menu_tool(10, "align-left", "compose-format-align", "align"))
                                .child(tool(
                                    11,
                                    "bullets",
                                    "compose-format-bullets",
                                    "⇧⌘8".into(),
                                    "insertUnorderedList",
                                    f[3],
                                ))
                                .child(tool(
                                    12,
                                    "numbers",
                                    "compose-format-numbers",
                                    "⇧⌘7".into(),
                                    "insertOrderedList",
                                    f[4],
                                ))
                                .child(tool(
                                    13,
                                    "outdent",
                                    "compose-format-outdent",
                                    "".into(),
                                    "outdent",
                                    false,
                                ))
                                .child(tool(
                                    14,
                                    "indent",
                                    "compose-format-indent",
                                    "".into(),
                                    "indent",
                                    false,
                                ))
                                .child(tool(
                                    15,
                                    "quote",
                                    "compose-format-quote",
                                    "".into(),
                                    "blockquote",
                                    false,
                                ))
                                .child(gap())
                                .child(tool(
                                    16,
                                    "clear-format",
                                    "compose-format-clear",
                                    "".into(),
                                    "removeFormat",
                                    false,
                                ))
                                .child(gap())
                                .child(
                                    tool(
                                        17,
                                        "undo",
                                        "compose-format-undo",
                                        "⌘Z".into(),
                                        "undo",
                                        false,
                                    )
                                    .aria_disabled(!f[6])
                                    .when(!f[6], dim),
                                )
                                .child(
                                    tool(
                                        18,
                                        "redo",
                                        "compose-format-redo",
                                        "⇧⌘Z".into(),
                                        "redo",
                                        false,
                                    )
                                    .aria_disabled(!f[7])
                                    .when(!f[7], dim),
                                )
                                // Writing help's menu, when it's on (⌘J either way).
                                .when(ai_on, |d| {
                                    let hover = t.hover;
                                    d.child(gap()).child(
                                        self.bar_item(
                                            div().id(("format", 19u32)),
                                            Bar::Toolbar,
                                            19,
                                            t,
                                            cx,
                                        )
                                        .press(t)
                                            .flex()
                                            .flex_none()
                                            .items_center()
                                            .justify_center()
                                            .size(dp(28.))
                                            .rounded(dp(7.))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(hover))
                                            .child(icon("sparkles", 15., t.mint))
                                            .role(gpui::Role::Button)
                                            .labelled_tip(
                                                t.dark,
                                                t!("ai-compose-tip"),
                                                crate::shortcuts::label("ai-compose"),
                                            )
                                            .on_press(cx.listener(
                                                |this, event: &gpui::MouseDownEvent, window, cx| {
                                                    let at = event.position;
                                                    this.menu_at = (
                                                        from_screen(at.x) - 12.,
                                                        from_screen(at.y) + 18.,
                                                    );
                                                    this.ai_menu_from_button = true;
                                                    this.toggle_ai_menu(window, cx);
                                                },
                                            )),
                                    )
                                }),
                        ),
                )
                .children(card_rich)
                // The editor is a web view: this element reserves its space and tells it
                // where that space is each frame. A native one draws itself there; on Linux
                // the app draws it (`EditorView::paint`).
                .child(
                    div()
                        .id("compose-body")
                        .map(|d| {
                            // Nimbra's own editor tells a screen reader its text itself
                            // (`editor::accessible`): characters, words, lines and the caret.
                            if native_editor {
                                return crate::editor::accessible(d, &self.editor);
                            }
                            d
                            // For a screen reader, the message's text field, with its text (the
                            // editor's own page may not reach it: on Linux it is drawn by the
                            // app; on Windows it is a pane beside the app's tree, not here).
                            // Focused from there, the editor takes the keyboard.
                            .role(if in_place {
                                gpui::Role::Group
                            } else {
                                gpui::Role::MultilineTextInput
                            })
                            .aria_label(t!("compose-body-a11y"))
                            .when(listening && !in_place, |d| {
                                let text = composer
                                    .spoken
                                    .borrow_mut()
                                    .get_or_insert_with(|| SharedString::from(composer.text.clone()))
                                    .clone();
                                // A copy of the editor's text: read, not typed into here.
                                // Its text runs are what Orca reads on Linux.
                                let runs = text.clone();
                                d.aria_value(text).aria_readonly(true).a11y_synthetic_children(
                                    move |builder| {
                                        crate::input::text_runs(builder, &runs, 0..0, false, false)
                                    },
                                )
                            })
                            .accessibility_id(
                                hosted.map_or_else(|| "compose-body".into(), |(author, _)| author),
                            )
                        })
                        .on_a11y_action(gpui::AccessibleAction::Focus, {
                            let this = cx.weak_entity();
                            move |_, _, cx| {
                                this.update(cx, |this, cx| {
                                    this.focus_field(Field::Line(0), None, cx)
                                })
                                .ok();
                            }
                        })
                        .relative()
                        .flex_1()
                        .min_h(dp(BODY_MIN))
                        .when_some(pointing, |d, cursor| d.cursor(cursor))
                        // On Linux the app takes drops itself (`EditorView`): files dropped on
                        // the message put pictures in there, as the web views' drops do.
                        .when(cfg!(target_os = "linux"), |d| {
                            let at = self.editor_origin.clone();
                            d.on_drop(cx.listener(
                                move |this, paths: &gpui::ExternalPaths, window, cx| {
                                    cx.stop_propagation();
                                    let (x, y) = at.get();
                                    let point = window.mouse_position();
                                    let session = this.compose.as_ref().map_or(0, |c| c.serial);
                                    let dropped = (f32::from(point.x) - x, f32::from(point.y) - y);
                                    this.take_files(
                                        session,
                                        paths.paths().to_vec(),
                                        Some(dropped),
                                        cx,
                                    );
                                },
                            ))
                        })
                        .key_context(if self.editor_ready {
                            crate::shortcuts::EDITOR
                        } else {
                            crate::shortcuts::EDITOR_LOADING
                        })
                        .track_focus(&self.editor_focus)
                        .child(
                            gpui::canvas(
                                move |bounds, window, cx| {
                                    // Floating, the editor (a native view) leaves the card's
                                    // side edges free for resizing.
                                    let inset = if full { 0. } else { 6. };
                                    origin.set((
                                        f32::from(bounds.origin.x) + inset,
                                        f32::from(bounds.origin.y),
                                    ));
                                    size.set((
                                        f32::from(bounds.size.width) - 2. * inset,
                                        f32::from(bounds.size.height),
                                    ));
                                    if let Some(editor) = &editor {
                                        editor.set_scale(window.scale_factor());
                                        editor.set_dark_mail(darken);
                                        // In whole points, rounded inward: resizing leaves
                                        // the space a fraction (the edge follows the
                                        // mouse), and a native view rounded outward covers
                                        // the line under it.
                                        let top = f32::from(bounds.origin.y).ceil();
                                        let bottom = f32::from(bounds.bottom()).floor();
                                        // Kept inside a conversation it is written in;
                                        // anywhere else, placed as it always was.
                                        let clip = window.content_mask().bounds;
                                        if inline {
                                            editor.set_clip(
                                                f32::from(clip.origin.y).floor(),
                                                f32::from(clip.bottom()).floor(),
                                            );
                                        } else {
                                            editor.set_clip(f32::MIN, f32::MAX);
                                        }
                                        editor.set_bounds(
                                            f32::from(bounds.origin.x) + inset,
                                            top,
                                            f32::from(bounds.size.width) - 2. * inset,
                                            (bottom - top).max(1.),
                                        );
                                        editor.set_notches(&notches);
                                        editor.prepaint(window, cx)
                                    } else {
                                        None
                                    }
                                },
                                move |_, hitbox, window, cx| {
                                    if let Some(editor) = &drawn {
                                        editor.paint(hitbox, &editor_focus, window, cx);
                                    }
                                },
                            )
                            .size_full(),
                        ),
                )
            })
            .when(!composer.rich, |d| {
                d.children(card_plain).child(
                    div()
                        .id("compose-body")
                        // One field per line, together the message.
                        .role(gpui::Role::Group)
                        .aria_label(t!("compose-body-a11y"))
                        .accessibility_id("compose-body")
                        .flex()
                        .justify_center()
                        .flex_1()
                        .min_h(dp(BODY_MIN))
                        .overflow_y_scroll()
                        .child(
                            column(div())
                                .flex()
                                .flex_col()
                                .px(dp(side))
                                .py(dp(if full { 24. } else { 14. }))
                                .text_size(dp(15.))
                                .children(composer.lines.iter().cloned())
                                // The quoted earlier message stays folded behind "…".
                                .when_some(composer.quoted.clone(), |d, quoted| {
                                    d.child(
                                        div().flex().pt(dp(10.)).child(
                                            div()
                                                .id("toggle-quoted")
                                                .a11y_button(t!("compose-editor-quote-tip"))
                                                .aria_expanded(composer.show_quoted)
                                                .px(dp(8.))
                                                .rounded(dp(6.))
                                                .bg(t.hover)
                                                .border_1()
                                                .border_color(t.border)
                                                .text_color(t.text3)
                                                .cursor_pointer()
                                                // As the formatted editor's (`editor.html`).
                                                .hover(|s| {
                                                    s.text_color(t.text)
                                                        .border_color(t.border_strong)
                                                })
                                                .child("•••")
                                                .on_press(cx.listener(|this, _, _, cx| {
                                                    if let Some(composer) = &mut this.compose {
                                                        composer.show_quoted =
                                                            !composer.show_quoted;
                                                        cx.notify();
                                                    }
                                                })),
                                        ),
                                    )
                                    .when(
                                        composer.show_quoted,
                                        |d| {
                                            let quoted = short(&quoted, 6000);
                                            d.child(
                                                div()
                                                    .id("compose-quoted")
                                                    .when(listening, |d| {
                                                        d.role(gpui::Role::Label)
                                                            .aria_label(quoted.clone())
                                                    })
                                                    .mt(dp(10.))
                                                    .pl(dp(14.))
                                                    .border_l_2()
                                                    .border_color(t.border_strong)
                                                    .text_size(dp(14.))
                                                    .line_height(dp(22.))
                                                    .text_color(t.text3)
                                                    .child(quoted),
                                            )
                                        },
                                    )
                                }),
                        ),
                )
            })
            // The attached files, in a row over the footer with the paperclip that adds them
            // and Send: they are the last thing seen before sending. None, no row. More
            // than one line of them folds to the first, with an arrow to open the rest, as
            // a conversation's messages do (same time, curve and arrow); open, the row is
            // never taller than `FILES_MAX` and scrolls, so the message and Send always
            // keep their room.
            .when(attached, |d| {
                let fold = composer.files_fold.clone();
                let open = composer.files_open;
                let full = fold.full.get().max(FILES_LINE);
                let more = full > FILES_LINE + 0.5;
                let target = if open {
                    full.min(FILES_MAX)
                } else {
                    FILES_LINE
                };
                let (shown, turn, moving, from) = match fold.moving.get() {
                    Some((from, start, closing)) => {
                        let t = (start.elapsed().as_secs_f32() / FOLD_TIME).clamp(0., 1.);
                        let eased = ease_in_out(t);
                        if t >= 1. {
                            fold.moving.set(None);
                        }
                        if closing {
                            fold.scroll.set_offset(gpui::point(
                                px(0.),
                                px(fold.scroll_from.get() * (1. - eased)),
                            ));
                        }
                        (
                            from + (target - from) * eased,
                            if closing { 1. - eased } else { eased },
                            t < 1.,
                            from,
                        )
                    }
                    None => (target, if open { 1. } else { 0. }, false, target),
                };
                // The room the row takes stays at its larger height while it moves, so the
                // message above (a web view, which follows a frame late) is resized once,
                // not every frame: the row slides within it, against the footer.
                let room = if moving { from.max(target) } else { target };
                let scrolls = open && !moving && full > FILES_MAX + 0.5;
                let noted = fold.clone();
                let hover = t.hover;
                let lines = div()
                    .id("compose-files")
                    .role(gpui::Role::List)
                    .aria_label(t!("compose-attachments-a11y"))
                    .accessibility_id("compose-files")
                    .relative()
                    .flex_none()
                    .flex()
                    .flex_wrap()
                    .gap(dp(8.))
                    // Inside what scrolls, so the chips pass under the lines over and
                    // under the row rather than stopping short of them.
                    .py(dp(FILES_PAD))
                    .children(chips)
                    // Notes how tall every line is, for the fold.
                    .child(
                        gpui::canvas(
                            move |bounds, window, _| {
                                // Without the room over and under the chips.
                                let height = from_screen(bounds.size.height) - FILES_PAD * 2.;
                                // A new height can bring or take away the arrow: draw again.
                                if (noted.full.get() - height).abs() > 0.5 {
                                    noted.full.set(height);
                                    window.refresh();
                                }
                                if moving {
                                    window.request_animation_frame();
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    );
                // The edges fade into the card where there is more of the list to see, by
                // how much more (so they come and go with the scroll, never at once): at the
                // top once scrolled down, at the bottom until its end. Folded, the bottom one
                // also hides the top of the next line. Solid for the outer part, so nothing
                // shows through right at the line.
                let scrolled = -from_screen(fold.scroll.offset().y);
                let end = from_screen(fold.scroll.max_offset().y);
                let top = (scrolled / FILES_PAD).clamp(0., 1.);
                // Not scrolling, the bottom one is always there: it is the card's colour over
                // empty space, and it must not wait for the chips to be measured, or a line
                // dropped in shows for a frame before it.
                let bottom = if scrolls {
                    ((end - scrolled) / FILES_PAD).clamp(0., 1.)
                } else {
                    1.
                };
                // The colour the composer is drawn on, in every place it is.
                let card = t.raised;
                let clear = Hsla { a: 0., ..card };
                let edge = |angle: f32| {
                    gpui::linear_gradient(
                        angle,
                        gpui::linear_color_stop(card, 0.4),
                        gpui::linear_color_stop(clear, 1.),
                    )
                };
                // The same size whether it scrolls or not, so nothing jumps when the row
                // starts to fold: from the line over the row to the line under it.
                let clip = div()
                    .relative()
                    .flex_1()
                    .min_w(dp(0.))
                    .h(dp(shown + FILES_PAD * 2.))
                    .child(
                        div()
                            .id("files-lines")
                            .size_full()
                            .flex()
                            .flex_col()
                            .track_scroll(&fold.scroll)
                            .map(|d| {
                                if scrolls {
                                    d.overflow_y_scroll()
                                } else {
                                    d.overflow_hidden()
                                }
                            })
                            // The fades follow the scroll.
                            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
                            .child(lines),
                    )
                    .when(top > 0., |d| {
                        d.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                .h(dp(FILES_PAD))
                                .opacity(top)
                                .bg(edge(180.)),
                        )
                    })
                    .when(bottom > 0., |d| {
                        d.child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .h(dp(FILES_PAD))
                                .opacity(bottom)
                                .bg(edge(0.)),
                        )
                    });
                let arrow = div()
                    .id("files-fold")
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(FILES_LINE))
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .role(gpui::Role::Button)
                    .labelled_tip(
                        t.dark,
                        if open {
                            t!("compose-files-fold")
                        } else {
                            t!("compose-files-unfold")
                        },
                        "",
                    )
                    .aria_expanded(open)
                    .child(fold_arrow(turn, t.text3))
                    .on_press(cx.listener(move |this, _, _, cx| {
                        if let Some(c) = &mut this.compose {
                            let closing = c.files_open;
                            c.files_open = !closing;
                            // Folding scrolls back to the top as it goes; opening starts there.
                            let at = if closing {
                                f32::from(c.files_fold.scroll.offset().y)
                            } else {
                                0.
                            };
                            c.files_fold.scroll_from.set(at);
                            if !closing {
                                c.files_fold.scroll.set_offset(gpui::point(px(0.), px(0.)));
                            }
                            c.files_fold.moving.set(Some((
                                shown,
                                std::time::Instant::now(),
                                closing,
                            )));
                            cx.notify();
                        }
                    }));
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .justify_end()
                        // Gives way when the composer is short (resized, Cc and Bcc open),
                        // down to one line, so the footer always stays in the card.
                        .flex_shrink_1()
                        .min_h(dp(FILES_LINE + FILES_PAD * 2. + 1.))
                        .overflow_hidden()
                        .h(dp(room + FILES_PAD * 2. + 1.))
                        .child(
                            div()
                                .flex_none()
                                .flex()
                                .justify_center()
                                .border_t_1()
                                .border_color(t.border)
                                .child(
                                    column(div())
                                        .flex()
                                        .items_start()
                                        .gap(dp(8.))
                                        .pl(dp(side))
                                        // The footer's, so the arrow ends in line with Send.
                                        .pr(dp(side))
                                        .child(clip)
                                        .when(more || open, |d| d.child(arrow.mt(dp(FILES_PAD)))),
                                ),
                        ),
                )
            })
            // Replies go somewhere new: said, with the way to reply to the sender instead.
            .when_some(
                composer.reply_note.clone().filter(|(_, address)| {
                    composer
                        .recipients(Field::To, cx)
                        .to_lowercase()
                        .contains(address.as_str())
                }),
                |d, (sender, address)| {
                    let name = if sender.name.trim().is_empty() {
                        sender.address.clone()
                    } else {
                        sender.name.trim().to_string()
                    };
                    let said: SharedString = if composer.reply_warned {
                        t!(
                            "scam-reply-warned",
                            address = sender.address.as_str(),
                            reply = address.as_str()
                        )
                    } else {
                        t!(
                            "scam-reply-note",
                            name = name.as_str(),
                            address = sender.address.as_str(),
                            reply = address.as_str()
                        )
                    };
                    let instead = t!("scam-reply-instead", address = sender.address.as_str());
                    let to = sender.address.clone();
                    let buttons = (!composer.reply_warned).then(|| {
                        div()
                            .flex()
                            .pt(dp(10.))
                            .child(
                                button(t, ButtonKind::Secondary, &instead, None)
                                    .id("reply-note-sender")
                                    .a11y_button(instead.clone())
                                    .press_soft()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.reply_to_sender_instead(&to, cx)
                                    })),
                            )
                            .into_any_element()
                    });
                    d.child(
                        div()
                            .flex()
                            .justify_center()
                            .border_t_1()
                            .border_color(t.border)
                            .child(
                                column(div())
                                    .id("compose-reply-note")
                                    .role(gpui::Role::Alert)
                                    .aria_label(said.clone())
                                    .px(dp(icons))
                                    .py(dp(12.))
                                    .child(if composer.reply_warned {
                                        crate::ui::error_callout(t, &said, buttons)
                                    } else {
                                        crate::ui::warning_callout(t, &said, buttons)
                                    }),
                            ),
                    )
                },
            )
            // Send found variables still to fill in: go back, or send anyway.
            .when_some(self.unfilled_reminder(t, cx), |d, (said, buttons)| {
                d.child(
                    div()
                        .flex()
                        .justify_center()
                        .border_t_1()
                        .border_color(t.border)
                        .child(
                            column(div())
                                .id("compose-unfilled")
                                .role(gpui::Role::Alert)
                                .aria_live(gpui::Live::Assertive)
                                .aria_label(said.clone())
                                .px(dp(icons))
                                .pt(dp(12.))
                                .child(crate::ui::warning_callout(t, &said, Some(buttons))),
                        ),
                )
            })
            // Send found something missing: put it in, or send anyway.
            .when_some(
                composer.still_forgot(cx),
                |d, (what, at)| {
                    let (said, id, fix) = match &what {
                        Forgot::Subject => (
                            t!("compose-forgot-subject"),
                            "forgot-subject",
                            t!("compose-add-subject"),
                        ),
                        Forgot::Attachment(word) => (
                            t!("compose-forgot-attachment", word = word.as_str()),
                            "forgot-attach",
                            t!("compose-attach-files"),
                        ),
                    };
                    let of_subject = what == Forgot::Subject;
                    let buttons = div()
                        .flex()
                        .gap(dp(8.))
                        .pt(dp(10.))
                        .child(
                            button(t, ButtonKind::Secondary, &fix, None)
                                .id(id)
                                .a11y_button(fix)
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let Some(composer) = &mut this.compose else {
                                        return;
                                    };
                                    composer.forgot = None;
                                    if of_subject {
                                        let subject = composer.subject.read(cx).focus_handle(cx);
                                        this.pending_focus = Some(subject);
                                        cx.notify();
                                    } else {
                                        this.pick_files(cx);
                                    }
                                })),
                        )
                        .child(
                            button(t, ButtonKind::Primary, &t!("compose-send-anyway"), None)
                                .id("forgot-send")
                                .a11y_button(t!("compose-send-anyway"))
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(composer) = &mut this.compose {
                                        composer.forgot = None;
                                        if of_subject {
                                            composer.subject_checked = true;
                                        } else {
                                            composer.attach_checked = true;
                                        }
                                    }
                                    match at {
                                        Some(at) => this.schedule_send(at, cx),
                                        None => this.send_mail(cx),
                                    }
                                })),
                        );
                    d.child(
                        div()
                            .flex()
                            .justify_center()
                            .border_t_1()
                            .border_color(t.border)
                            .child(
                                column(div())
                                    .id("compose-forgot")
                                    .role(gpui::Role::Alert)
                                    .aria_live(gpui::Live::Assertive)
                                    .aria_label(said.clone())
                                    .px(dp(icons))
                                    .pt(dp(12.))
                                    .child(crate::ui::warning_callout(
                                        t,
                                        &said,
                                        Some(buttons.into_any_element()),
                                    )),
                            ),
                    )
                },
            )
            // What went wrong, across the composer above its buttons; with Find key when
            // recipients have no OpenPGP key, or Sign in again.
            .when_some(error.clone(), |d, error| {
                let sign_in = signed_out
                    .filter(|_| error == t!("compose-status-signed-out"))
                    .map(|account| self.sign_in_button(t, account, cx));
                let after = sign_in
                    .or_else(|| self.missing_keys_buttons(t, &composer.missing_keys, cx));
                d.child(
                    div()
                        .flex()
                        .justify_center()
                        .border_t_1()
                        .border_color(t.border)
                        .child(
                            column(div())
                                .id("compose-error")
                                .role(gpui::Role::Alert)
                                .aria_live(gpui::Live::Assertive)
                                .aria_label(error.clone())
                                .px(dp(icons))
                                .pt(dp(12.))
                                .child(crate::ui::error_callout(t, &error, after)),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .when(error.is_none(), |d| {
                        d.border_t_1().border_color(t.border)
                    })
                    // Docked beside the open sidebar, as tall as its footer, so the two lines
                    // above them meet.
                    .when_some(dock_foot, |d, foot| d.min_h(dp(foot)))
                    .child(
                        column(div())
                            .relative()
                            .flex()
                            .items_center()
                            .gap(dp(8.))
                            // The paperclip's glyph in line with the text; Send's edge with
                            // Cc Bcc's and the header's buttons.
                            .pl(dp(icons))
                            .pr(dp(side))
                            .py(dp(12.))
                            // How wide it is, for the next frame's shortcuts (`foot_keys`).
                            .child(
                                gpui::canvas(
                                    {
                                        let at = composer.foot_width.clone();
                                        move |bounds, window, _| {
                                            let width = from_screen(bounds.size.width);
                                            if at.replace(width) != width {
                                                window.refresh();
                                            }
                                        }
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .size_full(),
                            )
                            .child(
                                self.bar_item(
                                    icon_button(t, "file-text").id("templates"),
                                    Bar::Footer,
                                    4,
                                    t,
                                    cx,
                                )
                                .accessibility_id("compose-templates")
                                .press(t)
                                .role(gpui::Role::Button)
                                .labelled_tip(t.dark, t!("compose-templates"), "")
                                .on_click(cx.listener(
                                    |this, event: &gpui::ClickEvent, window, cx| {
                                        // Above the button, from its left edge.
                                        let at = event.position();
                                        this.open_templates_menu(
                                            (from_screen(at.x) - 14., from_screen(at.y) - 14.),
                                            window,
                                            cx,
                                        );
                                    },
                                )),
                            )
                            .child(
                                self.bar_item(
                                    icon_button(t, "clip").id("attach"),
                                    Bar::Footer,
                                    0,
                                    t,
                                    cx,
                                )
                                .accessibility_id("compose-attach-files")
                                    .press(t)
                                    .role(gpui::Role::Button)
                                    .labelled_tip(
                                        t.dark,
                                        t!("compose-attach-files"),
                                        crate::shortcuts::label("attach-files"),
                                    )
                                    .on_press(cx.listener(|this, _, _, cx| this.pick_files(cx))),
                            )
                            .children(switches)
                            .child(
                                div()
                                    .id("compose-status")
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .pl(dp(4.))
                                    .text_color(t.text3)
                                    // One line, cut with "…" where the buttons leave too
                                    // little room (a longer language, a narrow composer).
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    // Said in full to a screen reader, as a status.
                                    .map(|d| {
                                        let status = status.clone();
                                        if status.is_empty() {
                                            d
                                        } else {
                                            d.role(gpui::Role::Status)
                                                .aria_live(gpui::Live::Polite)
                                                .aria_label(status)
                                        }
                                    })
                                    .when(!hint_cut, |d| d.child(status)),
                            )
                            .child(
                                self.bar_item(
                                    icon_button(t, "trash").id("discard"),
                                    Bar::Footer,
                                    1,
                                    t,
                                    cx,
                                )
                                .accessibility_id("compose-discard")
                                    .press(t)
                                    .role(gpui::Role::Button)
                                    .labelled_tip(
                                        t.dark,
                                        t!("compose-discard-draft"),
                                        crate::shortcuts::label("discard-draft"),
                                    )
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.discard_compose(cx)),
                                    ),
                            )
                            .child(
                                if foot_words {
                                    button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("compose-send-later"),
                                        later_key.as_deref().filter(|_| foot_keys),
                                    )
                                } else {
                                    icon_button(t, "clock-arrow-up")
                                }
                                .id("send-later")
                                .map(|d| self.bar_item(d, Bar::Footer, 2, t, cx))
                                .accessibility_id("compose-send-later")
                                .a11y_button(t!("compose-send-later"))
                                .aria_description(t!("compose-send-later-tip"))
                                .when_some(later_key.clone(), |d, key| {
                                    d.aria_keyshortcuts(crate::shortcuts::shown(&key))
                                })
                                .press_soft()
                                // Where the button has no room for its key.
                                .tooltip(tip(
                                    t.dark,
                                    t!("compose-send-later-tip"),
                                    later_key
                                        .clone()
                                        .filter(|_| !(foot_words && foot_keys))
                                        .unwrap_or_default(),
                                ))
                                .on_press(cx.listener(
                                    |this, _, window, cx| this.open_send_later_menu(window, cx),
                                )),
                            )
                            .child(crate::ui::glow(
                                button(
                                    t,
                                    ButtonKind::Primary,
                                    &t!("compose-send"),
                                    foot_keys.then_some("⌘↵"),
                                )
                                .id("send")
                                .map(|d| self.bar_item(d, Bar::Footer, 3, t, cx))
                                .accessibility_id("compose-send")
                                .a11y_button(t!("compose-send"))
                                .aria_keyshortcuts(crate::shortcuts::shown("⌘↵"))
                                .when(!foot_keys, |d| {
                                    let key = crate::shortcuts::label("send");
                                    d.tooltip(tip(t.dark, t!("compose-send"), key))
                                })
                                .press_soft()
                                // Greyed while it is sending.
                                .aria_disabled(composer.sending)
                                .when(composer.sending, |d| d.opacity(0.5))
                                .on_click(cx.listener(|this, _, _, cx| this.send_mail(cx))),
                                "send",
                                true,
                            )),
                    ),
            )
            // Last, so they are above the header strip that moves the window. The traffic
            // lights' middle is 25 pt down (18 to their top, 14 tall); the 30 pt buttons are
            // centred on it.
            .children(
                corner_controls.map(|controls| controls.absolute().top(dp(10.)).right(dp(16.))),
            )
            // Docked, its top edge sets how tall it is; in the conversation, its bottom one.
            .when(docked, |d| {
                let edge = if inline { 1 } else { -1 };
                d.child(
                    div()
                        .absolute()
                        .when(inline, |d| d.bottom(dp(-8.)))
                        .when(!inline, |d| d.top(dp(-8.)))
                        .left(dp(16.))
                        .right(dp(16.))
                        .h(dp(14.))
                        .cursor(gpui::CursorStyle::ResizeUpDown)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event, _, cx| {
                                cx.stop_propagation();
                                this.grab_composer(Grab::Resize(0, edge), event, cx)
                            }),
                        ),
                )
            })
            // Every edge and corner resizes the floating card (no visible grip).
            .when(!full && !docked, |d| {
                use gpui::CursorStyle as C;
                // Each handle reaches a little past the card (where the mouse also comes to
                // the app over a message window's email) and a little inside it.
                const EDGE: f32 = 6.;
                const CORNER: f32 = 16.;
                const OUT: f32 = 8.;
                let handles: [(i8, i8, C); 8] = [
                    (-1, -1, C::ResizeUpLeftDownRight),
                    (1, 1, C::ResizeUpLeftDownRight),
                    (1, -1, C::ResizeUpRightDownLeft),
                    (-1, 1, C::ResizeUpRightDownLeft),
                    (0, -1, C::ResizeUpDown),
                    (0, 1, C::ResizeUpDown),
                    (-1, 0, C::ResizeLeftRight),
                    (1, 0, C::ResizeLeftRight),
                ];
                // Edges first, so the corners sit on top of them.
                d.children(handles.into_iter().rev().map(|(hx, hy, cursor)| {
                    let corner = hx != 0 && hy != 0;
                    let mut h = div().absolute().cursor(cursor);
                    h = match hx {
                        -1 => h.left(dp(-OUT)),
                        1 => h.right(dp(-OUT)),
                        _ => h.left(dp(CORNER)).right(dp(CORNER)),
                    };
                    h = match hy {
                        -1 => h.top(dp(-OUT)),
                        1 => h.bottom(dp(-OUT)),
                        _ => h.top(dp(CORNER)).bottom(dp(CORNER)),
                    };
                    if corner {
                        h = h.size(dp(CORNER + OUT));
                    } else if hx == 0 {
                        h = h.h(dp(EDGE + OUT));
                    } else {
                        h = h.w(dp(EDGE + OUT));
                    }
                    h.on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event, _, cx| {
                            cx.stop_propagation();
                            this.grab_composer(Grab::Resize(hx, hy), event, cx)
                        }),
                    )
                }))
            })
            // "Save this draft?" over the composer.
            .when(self.compose_ask, |d| {
                d.child(
                    div()
                        .id("compose-ask")
                        .role(gpui::Role::AlertDialog)
                        .aria_label(t!("compose-save-title"))
                        .aria_description(t!("compose-save-detail"))
                        // The keyboard is here while the question shows: Esc cancels (back
                        // to writing), Return saves the draft and ⌘⌫ discards it, as the
                        // buttons say.
                        .track_focus(&self.ask_focus)
                        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                            let keys = &event.keystroke;
                            let m = keys.modifiers;
                            // ⌘⌫ on a Mac, Ctrl+Backspace elsewhere.
                            let command = if cfg!(target_os = "macos") {
                                m.platform && !m.control
                            } else {
                                m.control && !m.platform
                            };
                            if keys.key == "backspace"
                                && command
                                && !(m.alt || m.shift || m.function)
                            {
                                cx.stop_propagation();
                                this.answer_close_compose(false, cx);
                                return;
                            }
                            if keys.modifiers.modified() {
                                return;
                            }
                            match keys.key.as_str() {
                                "escape" => {
                                    cx.stop_propagation();
                                    this.request_close_compose(cx);
                                }
                                "enter" => {
                                    cx.stop_propagation();
                                    this.answer_close_compose(true, cx);
                                }
                                _ => {}
                            }
                        }))
                        .absolute()
                        // Over the composer's border too, which would stay bright around the
                        // dimmed composer otherwise (docked, it only has one on top).
                        .top(dp(-1.))
                        .left(dp(if docked { 0. } else { -1. }))
                        .right(dp(if docked { 0. } else { -1. }))
                        .bottom(dp(if docked { 0. } else { -1. }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(!full && !docked, |d| d.rounded(dp(18.)))
                        // Clear of the composer's edges, however narrow it is.
                        .px(dp(16.))
                        .bg(t.scrim)
                        .occlude()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(dp(14.))
                                // As wide as its buttons in a row (Ctrl+Backspace on
                                // Windows is longer than ⌘⌫), at most the composer's
                                // width: narrower, they wrap (below).
                                .max_w_full()
                                .p(dp(22.))
                                .rounded(dp(16.))
                                .bg(t.raised)
                                .border_1()
                                .border_color(t.border)
                                .shadow(vec![shadow(c(0x000000, 0.35), 18., 50., -8.)])
                                .child(title_text(&t!("compose-save-title"), 18., t.text))
                                .child(meta(t!("compose-save-detail"), t.text2))
                                .child(
                                    crate::ui::dialog_buttons(
                                        Some(
                                            button(
                                                t,
                                                ButtonKind::Ghost,
                                                &t!("compose-discard"),
                                                Some("⌘⌫"),
                                            )
                                            .id("ask-discard")
                                            .a11y_button(t!("compose-discard"))
                                            .aria_keyshortcuts(crate::shortcuts::shown("⌘⌫"))
                                            .press_soft()
                                            .text_color(t.rose)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.answer_close_compose(false, cx)
                                            }))
                                            .into_any_element(),
                                        ),
                                        [
                                            button(
                                                t,
                                                ButtonKind::Secondary,
                                                &t!("compose-cancel"),
                                                Some("esc"),
                                            )
                                            .id("ask-cancel")
                                            .a11y_button(t!("compose-cancel"))
                                            .aria_keyshortcuts("Esc")
                                            .press_soft()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.request_close_compose(cx)
                                            }))
                                            .into_any_element(),
                                            crate::ui::glow(
                                                button(
                                                    t,
                                                    ButtonKind::Primary,
                                                    &t!("compose-save-draft"),
                                                    Some("↵"),
                                                )
                                                .id("ask-save")
                                                .a11y_button(t!("compose-save-draft"))
                                                .aria_keyshortcuts(crate::shortcuts::shown("↵"))
                                                .press_soft()
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.answer_close_compose(true, cx)
                                                })),
                                                "ask-save",
                                                true,
                                            )
                                            .into_any_element(),
                                        ],
                                    )
                                    .pt(dp(4.)),
                                ),
                        ),
                )
            })
            .children(self.template_dialog(t, docked, full, cx));
        if docked {
            return card.into_any_element();
        }
        div()
            .id("compose-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            // A grabbed composer follows the mouse anywhere in the window.
            .on_mouse_move(
                cx.listener(move |this, event, _, cx| this.drag_composer(event, viewport, cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.release_composer(cx)),
            )
            // The mail behind stays readable and scrolls, as over a message window; in the
            // main window nothing else there is clicked meanwhile.
            .when(self.compose_host.is_none(), |d| {
                d.block_mouse_except_scroll()
            })
            .child(card)
            .into_any_element()
    }
}

/// A window holding only the composer (the composer's detach button).
pub(super) struct ComposeWindow {
    pub(super) owner: Entity<Nimbra>,
    /// Has shown the composer (until then it may not be registered as its window yet).
    pub(super) shown: bool,
    pub(super) _observe: gpui::Subscription,
}

impl Render for ComposeWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        let owner = self.owner.clone();
        let content = owner.update(cx, |n, cx| n.hosted_compose(window, cx));
        let t = owner.read(cx).theme();
        if content.is_some() && !self.shown {
            self.shown = true;
            // Drawn with its composer at last: it has the keyboard, so typing goes on here.
            // The window was made active as it opened, but a desktop whose focus follows
            // the mouse (Hyprland's default) gave it back to the window clicked in.
            window.defer(cx, |window, _| window.activate_window());
        }
        if content.is_none() && self.shown {
            // Sent, closed or discarded: the window goes with it.
            window.defer(cx, |window, _| window.remove_window());
        } else if let Some(title) = owner.update(cx, |n, cx| n.hosted_title(window, cx)) {
            window.set_window_title(&title);
        }
        let root = div()
            // Its last pixels at a fractional scale (`ui::backdrop`).
            .children(crate::ui::backdrop(t.raised))
            .children(crate::ui::title_band())
            .relative()
            .size_full()
            // The pop-up's colour, so it looks the same in a window of its own.
            .bg(t.raised)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            // ⌘W: asks about the draft (the window closes with the composer).
            .on_action(cx.listener(|this, _: &HideWindow, window, cx| {
                let handle = window.window_handle();
                this.owner.update(cx, |n, cx| {
                    if n.may_close_window(handle, cx) {
                        n.on_desk(Some(handle), cx, |n, cx| n.close_compose(cx));
                    }
                });
            }))
            .children(content)
            // On Linux the composer's menus (Signature, From) are drawn in this window, over
            // everything else; the editor leaves a hole for them (`notches`).
            .children(owner.update(cx, |n, cx| n.inline_menu_view(window.window_handle(), cx)))
            // A recipient's pill being dragged between To, Cc and Bcc (`glide`).
            .child(crate::glide::layer(window))
            // Its own frame where the desktop draws none (`csd`).
            .children(crate::csd::frame(window, &t, false, |window, cx| {
                window.dispatch_action(Box::new(HideWindow), cx)
            }));
        crate::csd::window(window, &t, root)
    }
}

/// Files read from Gmail become the message's own: each one still in `kept` (not taken off
/// while it was read) moves to `files`.
pub(super) fn take_over(
    kept: &mut Vec<mail::Attachment>,
    files: &mut Vec<mail::OutgoingFile>,
    read: Vec<(mail::Attachment, mail::OutgoingFile)>,
) {
    for (attachment, file) in read {
        if let Some(at) = kept.iter().position(|k| *k == attachment) {
            kept.remove(at);
            files.push(file);
        }
    }
}

/// Whether there is another address to send from: a second account, or an account's
/// alias.
fn several_addresses(accounts: &[crate::settings::AccountRef]) -> bool {
    accounts.len() >= 2 || accounts.iter().any(|a| !a.aliases.is_empty())
}

/// `out` as it goes from `account` (an id): an alias keeps its name, and the account's own
/// address takes the name set for it in Settings (`AccountRef::sent_from`; never Gmail's,
/// which adds its own). Mail from an alias with a reply-to address carries it as Reply-To.
pub(super) fn sent_as(
    accounts: &[crate::settings::AccountRef],
    account: &str,
    mut out: mail::Outgoing,
) -> mail::Outgoing {
    if let Some(entry) = accounts.iter().find(|a| a.id == account) {
        // Replies to an alias go where Gmail says they should.
        out.reply_to = entry.reply_to(out.from.as_ref());
        out.from = entry.sent_from(out.from.as_ref());
    }
    out
}

/// What goes out when the user says yes to an assistant's saved draft (`account` is its
/// account's id): from the alias it was saved from, else from the account's own address
/// with the account's name, as a draft reopened here sends (`draft_alias`). A draft saved
/// from the bare address reads back with it in `from`, which `sent_as` would keep as if it
/// were an alias, leaving the name out.
pub(super) fn assistant_sent_as(
    accounts: &[crate::settings::AccountRef],
    account: &str,
    draft: &mail::Draft,
) -> mail::Outgoing {
    let entry = accounts.iter().find(|a| a.id == account);
    let mut out = mail::Outgoing::from(draft);
    out.from = draft
        .from
        .as_ref()
        .and_then(|from| draft_alias(entry, from));
    sent_as(accounts, account, out)
}

/// An alias as From says it: its address and the name it is sent with.
pub(super) fn alias_person(alias: &crate::settings::Alias) -> mail::Person {
    mail::Person {
        name: alias.name.clone(),
        address: alias.address.clone(),
    }
}

/// The From a saved draft opens with: the alias of `account` it was saved from (with the
/// name it was saved with, else the alias's), or `None` for the account's own address and
/// for one the account no longer has.
fn draft_alias(
    account: Option<&crate::settings::AccountRef>,
    from: &mail::Person,
) -> Option<mail::Person> {
    let alias = account?.alias(&from.address)?;
    let name = from.name.trim();
    Some(mail::Person {
        name: if name.is_empty() {
            alias.name.clone()
        } else {
            name.to_string()
        },
        address: alias.address.clone(),
    })
}

/// How often an open draft is asked after, at most, when Nimbra comes back to the front.
const RECHECK_MS: i64 = 15_000;

/// Send found its draft gone: sent or deleted elsewhere.
pub(super) fn draft_gone_on_send() -> SharedString {
    t!("compose-draft-gone-on-send")
}

/// A save over a draft that is no longer in Drafts found it was sent elsewhere (another
/// device, Gmail on the web) after it was last there.
#[derive(Debug)]
struct SentElsewhere;

impl std::fmt::Display for SentElsewhere {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!("compose-sent-elsewhere"))
    }
}

impl std::error::Error for SentElsewhere {}

/// How long sending a message is put off at a time while its draft is being saved, and how
/// many times: about three seconds, more than a save takes on a connection that answers.
const PUT_OFF: Duration = Duration::from_millis(400);
const PUT_OFF_MOST: u32 = 8;

/// Saves over `draft_id`. Should that draft be gone (sent or discarded elsewhere), it fails
/// with [`SentElsewhere`] when a message in its thread was sent since `in_drafts_at`, and
/// is saved as a new draft otherwise, so no edit is lost. Blocking (network).
fn save_or_redraft(
    client: &mail::Client,
    draft_id: Option<&str>,
    thread: Option<&str>,
    in_drafts_at: i64,
    outgoing: &mail::Outgoing,
) -> anyhow::Result<mail::SavedDraft> {
    match client.save_draft(draft_id, outgoing) {
        Err(error) if draft_id.is_some() && error.is::<mail::DraftGone>() => {
            let sent = thread
                .is_some_and(|thread| client.sent_since(thread, in_drafts_at).unwrap_or(false));
            if sent {
                Err(SentElsewhere.into())
            } else {
                client.save_draft(None, outgoing)
            }
        }
        saved => saved,
    }
}

pub(super) use crate::when::{now_local, now_ms};

/// An edited quote's HTML, still marked as the quote block (`editor::draft_parts` finds it
/// there when the draft is opened again), even once the editor took its outer block away.
fn quote_block(html: String) -> String {
    if ["class=\"gmail_quote", "class=\"nimbra-quote"]
        .iter()
        .any(|m| html.contains(m))
    {
        html
    } else {
        format!("<div class=\"nimbra-quote\">{html}</div>")
    }
}

/// The quote's text as edited in the editor (its lines without "> "), for the plain part:
/// the lines under a reply's "… wrote:" get theirs back. `None` once all of it is deleted.
fn edited_quote(text: &str) -> Option<String> {
    let text = text.trim_end();
    if text.trim().is_empty() {
        return None;
    }
    let lines: Vec<&str> = text.lines().collect();
    let Some(intro) = lines
        .iter()
        .take(2)
        .position(|l| l.trim_end().ends_with("wrote:"))
    else {
        return Some(text.to_string());
    };
    let mut quoted = lines[..=intro].join("\n");
    for line in &lines[intro + 1..] {
        quoted.push_str(if line.is_empty() { "\n>" } else { "\n> " });
        quoted.push_str(line);
    }
    Some(quoted)
}

/// A signature edited in the editor, as it is kept and sent: each picture the page shows
/// from its downloaded copy (a `data:` address) is its web address again, as in `kept`, the
/// signature it was edited from, and the whole is cleaned as any signature is.
fn edited_signature(shown: &str, kept: &str) -> String {
    edited_signature_with(shown, kept, nimbra_core::signature_images::data_uri)
}

/// `edited_signature`, with `copy` giving a picture's downloaded copy by its address.
fn edited_signature_with(shown: &str, kept: &str, copy: impl Fn(&str) -> Option<String>) -> String {
    let mut html = shown.to_string();
    for url in crate::signature::image_sources(kept) {
        if let Some(data) = copy(&url) {
            let url = url.replace('&', "&amp;").replace('"', "&quot;");
            html = html.replace(&data, &url);
        }
    }
    // The signature's own pictures are shown as `data:` images too: the kept ones again.
    crate::signature::from_message(&html)
}

/// What a message about to go seems to miss (`Composer::forgot_something`).
#[derive(Clone, PartialEq)]
pub(super) enum Forgot {
    Subject,
    /// The word that mentions an attachment.
    Attachment(String),
}

/// The first of the words that say a file comes with a message (the language's, then
/// English) in what was written: whole words, any case, quoted lines ("> ") left out. A
/// word ending in "*" is a stem (it matches "attach*" in "attaching").
pub(super) fn mentions_attachment(written: &str) -> Option<String> {
    let text: String = written
        .lines()
        .filter(|line| !line.trim_start().starts_with('>'))
        .collect::<Vec<_>>()
        .join("\n")
        .replace('’', "'")
        .to_lowercase();
    let lists = [
        crate::i18n::lookup("compose-attachment-words", None),
        crate::i18n::lookup_in(crate::i18n::Language::English, "compose-attachment-words")
            .unwrap_or_default(),
    ];
    lists
        .iter()
        .flat_map(|list| list.split(','))
        .map(str::trim)
        .filter(|word| !word.is_empty())
        .find(|word| {
            let lower = word.replace('’', "'").to_lowercase();
            let (stem, open) = match lower.strip_suffix('*') {
                Some(stem) => (stem.to_string(), true),
                None => (lower, false),
            };
            text.match_indices(&stem).any(|(at, _)| {
                let before = text[..at].chars().next_back();
                let after = text[at + stem.len()..].chars().next();
                let edge = |inner: Option<char>, outer: Option<char>| {
                    // Scripts written without spaces between words have no edges to keep to.
                    !inner.is_some_and(spaced) || !outer.is_some_and(char::is_alphanumeric)
                };
                edge(stem.chars().next(), before) && (open || edge(stem.chars().next_back(), after))
            })
        })
        .map(|word| word.trim_end_matches('*').to_string())
}

/// A letter of a script that puts spaces between words (not Chinese, Japanese or Korean).
fn spaced(c: char) -> bool {
    c.is_alphanumeric()
        && !matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dragged_recipient_moves_to_the_field_it_is_dropped_on() {
        let chip = |a: &str| a.to_string();
        let mut chips = [
            vec![chip("ana@example.com"), chip("ben@example.com")],
            vec![chip("Cy@example.com")],
            Vec::new(),
        ];
        // To → Bcc: gone from To, last in Bcc.
        assert!(move_chip(&mut chips, 0, "ben@example.com", 2, None));
        assert_eq!(chips[0], ["ana@example.com"]);
        assert_eq!(chips[2], ["ben@example.com"]);
        // Already in the field it goes to: it is there once, and leaves where it was.
        chips[1].push(chip("ana@example.com"));
        assert!(move_chip(&mut chips, 0, "ANA@example.com", 1, None));
        assert!(chips[0].is_empty());
        assert_eq!(chips[1], ["Cy@example.com", "ana@example.com"]);
        // Dropped where it is, gone meanwhile, or nowhere: nothing changes.
        assert!(!move_chip(&mut chips, 1, "ana@example.com", 1, None));
        assert!(!move_chip(&mut chips, 1, "cy@example.com", 1, Some(1)));
        assert!(!move_chip(&mut chips, 0, "cy@example.com", 1, None));
        assert!(!move_chip(&mut chips, 1, "cy@example.com", 3, None));
        assert_eq!(chips[1].len(), 2);
        // Before a pill in another field.
        assert!(move_chip(&mut chips, 2, "ben@example.com", 1, Some(1)));
        assert_eq!(
            chips[1],
            ["Cy@example.com", "ben@example.com", "ana@example.com"]
        );
        assert!(chips[2].is_empty());
    }

    #[test]
    fn a_dragged_recipient_reorders_within_its_field() {
        let mut to = ["a@x.com", "b@x.com", "c@x.com"].map(String::from).to_vec();
        let mut chips = [std::mem::take(&mut to), Vec::new(), Vec::new()];
        // First to before the last, then to the end, then back to the front.
        assert!(move_chip(&mut chips, 0, "a@x.com", 0, Some(2)));
        assert_eq!(chips[0], ["b@x.com", "a@x.com", "c@x.com"]);
        assert!(move_chip(&mut chips, 0, "b@x.com", 0, Some(3)));
        assert_eq!(chips[0], ["a@x.com", "c@x.com", "b@x.com"]);
        assert!(move_chip(&mut chips, 0, "b@x.com", 0, Some(0)));
        assert_eq!(chips[0], ["b@x.com", "a@x.com", "c@x.com"]);
    }

    #[test]
    fn a_recipient_dropped_on_itself_or_beside_its_place_keeps_the_order() {
        let mut chips = [
            ["a@x.com", "b@x.com", "c@x.com"].map(String::from).to_vec(),
            Vec::new(),
            Vec::new(),
        ];
        // On no place in its own field (its own pill, or the half of a neighbour next
        // to it, shows no line), or just before or after itself: nothing moves.
        assert!(!move_chip(&mut chips, 0, "a@x.com", 0, None));
        assert!(!move_chip(&mut chips, 0, "a@x.com", 0, Some(0)));
        assert!(!move_chip(&mut chips, 0, "a@x.com", 0, Some(1)));
        assert!(!move_chip(&mut chips, 0, "b@x.com", 0, None));
        assert_eq!(chips[0], ["a@x.com", "b@x.com", "c@x.com"]);
        // On no place in another field: at its end.
        assert!(move_chip(&mut chips, 0, "a@x.com", 1, None));
        assert_eq!(chips[0], ["b@x.com", "c@x.com"]);
        assert_eq!(chips[1], ["a@x.com"]);
    }

    #[test]
    fn no_subject_and_gmails_no_subject_are_the_same_subject() {
        assert!(same_subject("", "(no subject)"));
        assert!(same_subject("  (No Subject) ", ""));
        assert!(same_subject(" Lunch ", "Lunch"));
        assert!(!same_subject("Lunch", "lunch"));
        assert!(!same_subject("Lunch", ""));
    }

    #[test]
    fn an_attachment_is_noticed_only_when_written_of() {
        let found = |text: &str| mentions_attachment(text);
        assert_eq!(found("See attached for the plan."), Some("attached".into()));
        assert_eq!(found("I’ve ATTACHED the file"), Some("attached".into()));
        assert_eq!(
            found("The attachments are below"),
            Some("attachments".into())
        );
        // Whole words only, and never in the quoted message.
        assert_eq!(found("I'm attaching nothing, just detached."), None);
        assert_eq!(found("Thanks!\n> I attached the report"), None);
        assert_eq!(found("Lunch tomorrow?"), None);
    }

    #[test]
    fn an_edited_quote_stays_quoted() {
        // A line taken out of a reply's quote, as the editor shows it (no "> ").
        let edited = edited_quote("On 1 Dec, Kristina wrote:\nLunch?\n\nRoom 4\n").unwrap();
        assert_eq!(edited, "On 1 Dec, Kristina wrote:\n> Lunch?\n>\n> Room 4");
        // Its HTML, whatever the editor left of it, is still found as the quote.
        let sent =
            crate::editor::message_html_quoting("Yes.", None, &quote_block("<b>Lunch?</b>".into()));
        assert_eq!(
            crate::editor::draft_parts(&sent)
                .map(|(own, _)| own)
                .as_deref(),
            Some("Yes.")
        );
        // A forward has no "wrote:" and stays as it is; all of it deleted leaves none.
        let forward = "---------- Forwarded message ---------\nFrom: Kristina";
        assert_eq!(edited_quote(forward).as_deref(), Some(forward));
        assert_eq!(edited_quote(" \n\n"), None);
    }

    #[test]
    fn an_edited_signature_keeps_its_links() {
        let kept = r#"<div>👋<br><strong>Luan Gjokaj</strong><br>UX Engineer &amp; Designer<br>🇲🇪 +382 69 660 777<br><a href="https://ch.linkedin.com/in/luangjokaj">LinkedIN</a><br> </div><div><strong>Riangle</strong> - <a href="https://riangle.com/">riangle.com</a></div>"#;
        let shown = crate::signature::for_display(kept);
        // The phone number taken out, as WebKit leaves the rest.
        let edited =
            edited_signature_with(&shown.replace("🇲🇪 +382 69 660 777<br>", ""), kept, |_| None);
        assert!(!edited.contains("660 777"));
        assert!(edited.contains(r#"<a href="https://ch.linkedin.com/in/luangjokaj">LinkedIN</a>"#));
        assert!(edited.contains(r#"<a href="https://riangle.com/">riangle.com</a>"#));
    }

    #[test]
    fn a_draft_keeps_its_signature_links() {
        let kept = r#"<div>👋<br><strong>Luan Gjokaj</strong><br><a href="https://ch.linkedin.com/in/luangjokaj">LinkedIN</a><br> </div><div><strong>Riangle</strong> - <a href="https://riangle.com/">riangle.com</a></div>"#;
        let saved = crate::editor::message_html("<p>Hi</p>", Some(kept), None);
        let (_, signature) = crate::editor::split_signature(&saved);
        let signature = crate::signature::clean(&signature.unwrap_or_default());
        assert!(signature.contains(r#"<a href="https://riangle.com/">riangle.com</a>"#));
    }

    #[test]
    fn an_edited_signature_sends_its_pictures_from_their_addresses() {
        let kept = r#"<p>Luan</p><p>+382 69 660 777</p><img src="https://riangle.com/logo.png?a=1&amp;b=2" width="80">"#;
        let copy = |url: &str| {
            (url == "https://riangle.com/logo.png?a=1&b=2")
                .then(|| "data:image/png;base64,AAAA".to_string())
        };
        // The phone number taken out; the logo as the page showed it, from its copy.
        let shown = r#"<p>Luan</p><img class="nimbra-picture" src="data:image/png;base64,AAAA" alt="" width="80">"#;
        let edited = edited_signature_with(shown, kept, copy);
        assert!(!edited.contains("660 777"));
        assert!(edited.contains("Luan"));
        assert!(edited.contains(r#"src="https://riangle.com/logo.png?a=1&amp;b=2""#));
        assert!(!edited.contains("data:"));
        // Nothing the page could add survives cleaning.
        let sneaky =
            edited_signature_with(r#"<p onclick="x()">Hi</p><script>x()</script>"#, kept, copy);
        assert!(!sneaky.contains("onclick") && !sneaky.contains("script"));
    }

    #[test]
    fn a_signature_picture_stays_through_edits_and_drafts() {
        // The picture is kept in the tests' shared folders: an app opening meanwhile
        // empties them, and drops pictures its settings do not use (`forget_unused`).
        let _one = crate::app::app_tests::one_app();
        let logo = image::RgbaImage::from_pixel(120, 60, image::Rgba([120, 80, 230, 255]));
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(logo)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let kept = nimbra_core::signature_pictures::add(png.get_ref()).unwrap();
        let src = nimbra_core::signature_pictures::src(&kept.id);
        let signature = crate::settings::Signature {
            id: "s".into(),
            account: String::new(),
            name: "Work".into(),
            html: "<div><b>Ana</b></div><div>ana@example.com</div>".into(),
            shared: false,
            picture: Some(crate::settings::SignaturePicture {
                id: kept.id.clone(),
                width: kept.width,
                height: kept.height,
                alt: "Logo".into(),
                placement: crate::settings::PicturePlacement::Beside,
                size: crate::settings::PictureSize::Medium,
            }),
        };
        let full = signature.full_html();
        // The composer shows the picture itself, and an edit there keeps it as kept.
        let shown = crate::signature::for_display(&full);
        assert!(shown.contains("src=\"data:image/png;base64,"), "{shown}");
        let edited = edited_signature(&shown.replace("ana@example.com", "ana@example.org"), &full);
        assert!(
            edited.contains(&src) && edited.contains("ana@example.org"),
            "{edited}"
        );
        // A draft comes back with the picture as a `data:` image: the same signature again.
        let data = nimbra_core::signature_pictures::data_uri(&src).unwrap();
        let saved = crate::editor::message_html("<p>Hi</p>", Some(&full), None);
        let (_, from_server) = crate::editor::split_signature(&saved.replace(&src, &data));
        assert_eq!(crate::signature::from_message(&from_server.unwrap()), full);
    }

    #[test]
    fn a_draft_gone_elsewhere_is_saved_again_as_a_new_one() {
        use mail::Provider as _;
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        let outgoing = mail::Outgoing {
            to: "you@example.com".into(),
            subject: "Hello".into(),
            body: "Edits".into(),
            ..Default::default()
        };
        let first = fake.save_draft(None, &outgoing).unwrap();
        // Discarded on another device: the edits go to a new draft, not nowhere.
        fake.delete_draft(&first.id).unwrap();
        let saved = save_or_redraft(&*fake, Some(&first.id), Some("t"), 0, &outgoing).unwrap();
        assert_ne!(saved.id, first.id);
        assert!(fake.draft(&saved.id).is_ok());
        // A draft that is there is saved over as before.
        let again = save_or_redraft(&*fake, Some(&saved.id), Some("t"), 0, &outgoing).unwrap();
        assert_eq!(again.id, saved.id);
        // Asked after, as Nimbra comes back to the front: there, then gone.
        assert!(fake.draft_exists(&saved.id).unwrap());
        fake.delete_draft(&saved.id).unwrap();
        assert!(!fake.draft_exists(&saved.id).unwrap());
        // Sending it fails as gone and sends nothing, so it is never sent twice.
        let sent = fake.send_draft(&saved.id, &outgoing).unwrap_err();
        assert!(mail::is_gone(&sent));
    }

    fn account_with(email: &str, aliases: &[(&str, &str)]) -> crate::settings::AccountRef {
        let mut account = crate::settings::AccountRef {
            mailboxes: Default::default(),
            default_from: String::new(),
            shared_mailboxes: Vec::new(),
            space: None,
            nickname: String::new(),
            color: None,
            id: email.into(),
            email: email.into(),
            name: String::new(),
            servers: None,
            oauth: None,
            aliases: Vec::new(),
            jmap: None,
            own: Default::default(),
        };
        for (address, name) in aliases {
            account.add_alias(address, name).unwrap();
        }
        account
    }

    fn person(name: &str, address: &str) -> mail::Person {
        mail::Person {
            name: name.into(),
            address: address.into(),
        }
    }

    #[test]
    fn from_changes_with_a_second_account_or_an_alias() {
        let one = account_with("me@example.com", &[]);
        assert!(!several_addresses(std::slice::from_ref(&one)));
        assert!(several_addresses(&[
            one.clone(),
            account_with("you@example.com", &[])
        ]));
        let aliased = account_with("me@example.com", &[("hi@example.com", "Hi")]);
        assert!(several_addresses(&[aliased]));
        assert!(!several_addresses(&[]));
    }

    #[test]
    fn mail_from_an_alias_carries_its_reply_to() {
        let mut account = account_with("me@example.com", &[]);
        account.set_gmail_aliases(&[crate::settings::Alias {
            address: "team@example.com".into(),
            name: "Team".into(),
            reply_to: "desk@example.com".into(),
            ..crate::settings::Alias::default()
        }]);
        let accounts = [account];
        let from_alias = sent_as(
            &accounts,
            "me@example.com",
            mail::Outgoing {
                from: Some(person("Team", "team@example.com")),
                ..Default::default()
            },
        );
        assert_eq!(from_alias.reply_to, Some(person("", "desk@example.com")));
        assert_eq!(from_alias.from, Some(person("Team", "team@example.com")));
        let from_own = sent_as(&accounts, "me@example.com", mail::Outgoing::default());
        assert_eq!(from_own.reply_to, None);
    }

    #[test]
    fn an_assistants_draft_goes_out_with_the_accounts_name() {
        let mut account = account_with("me@example.com", &[("team@example.com", "Team")]);
        account.name = "Jane Doe".into();
        use crate::servers::{Security, Server, Servers};
        account.servers = Some(Servers {
            username: "me".into(),
            imap: Server::new("mail.example.com", 993, Security::Tls),
            smtp: Server::new("mail.example.com", 465, Security::Tls),
        });
        let accounts = [account];
        let saved_from = |from: Option<mail::Person>| mail::Draft {
            id: "d1".into(),
            thread_id: String::new(),
            from,
            to: "ann@example.com".into(),
            cc: String::new(),
            bcc: String::new(),
            attachments: Vec::new(),
            subject: "Plans".into(),
            body: "See you then.".into(),
            quoted: None,
            html: None,
            reply: None,
            protection: Default::default(),
        };
        // Saved from the account's bare address, as an assistant's new draft is.
        let own = assistant_sent_as(
            &accounts,
            "me@example.com",
            &saved_from(Some(person("", "me@example.com"))),
        );
        assert_eq!(own.from, Some(person("Jane Doe", "me@example.com")));
        // Saved from nothing at all: the same.
        let none = assistant_sent_as(&accounts, "me@example.com", &saved_from(None));
        assert_eq!(none.from, Some(person("Jane Doe", "me@example.com")));
        // Saved from an alias: the alias, with its name.
        let alias = assistant_sent_as(
            &accounts,
            "me@example.com",
            &saved_from(Some(person("", "team@example.com"))),
        );
        assert_eq!(alias.from, Some(person("Team", "team@example.com")));
    }

    #[test]
    fn a_draft_reopens_from_its_alias_only_while_the_account_has_it() {
        let account = account_with("me@example.com", &[("Hi@Example.com", "Hello Team")]);
        // Saved from the alias with a name: kept as saved, spelt as Settings spell it.
        assert_eq!(
            draft_alias(Some(&account), &person("Luan", "hi@example.com")),
            Some(person("Luan", "Hi@Example.com"))
        );
        // Without a name: the alias's.
        assert_eq!(
            draft_alias(Some(&account), &person(" ", "HI@example.com")),
            Some(person("Hello Team", "Hi@Example.com"))
        );
        // The account's own address, an address it no longer has, or no account.
        assert_eq!(
            draft_alias(Some(&account), &person("", "me@example.com")),
            None
        );
        assert_eq!(
            draft_alias(Some(&account), &person("", "old@example.com")),
            None
        );
        assert_eq!(draft_alias(None, &person("", "hi@example.com")), None);
        assert_eq!(
            alias_person(&account.aliases[0]),
            person("Hello Team", "Hi@Example.com")
        );
    }

    #[test]
    fn a_docked_composer_leaves_the_conversation_room() {
        // As asked for, while it fits.
        assert_eq!(dock_height(400., 920.), 400.);
        // Never so tall the conversation above has no room, nor shorter than its fields.
        assert_eq!(dock_height(900., 920.), 680.);
        assert_eq!(dock_height(100., 920.), 300.);
        assert_eq!(dock_height(400., 500.), 300.);
    }

    /// Every place Tab reaches from To, in order, back to To.
    fn tab_walk(from: bool, cc: bool, by: isize) -> Vec<Stop> {
        tab_walk_with(
            Places {
                from,
                cc,
                answer: false,
                ..Default::default()
            },
            by,
        )
    }

    /// Every place Tab reaches from To with `places`, in order, back to To.
    fn tab_walk_with(places: Places, by: isize) -> Vec<Stop> {
        let mut walk = vec![Stop::To];
        loop {
            let next = walk[walk.len() - 1].step(places, true, by);
            if next == Stop::To {
                return walk;
            }
            walk.push(next);
        }
    }

    #[test]
    fn tab_walks_every_place_in_order() {
        use Stop::*;
        assert_eq!(tab_walk(false, false, 1), [To, Subject, Body]);
        assert_eq!(tab_walk(false, true, 1), [To, Cc, Bcc, Subject, Body]);
        assert_eq!(tab_walk(true, false, 1), [To, Subject, Body, From]);
        assert_eq!(tab_walk(true, true, 1), [To, Cc, Bcc, Subject, Body, From]);
        // Shift-Tab is the same order backwards: From before To, round to the body.
        assert_eq!(tab_walk(true, false, -1), [To, From, Body, Subject]);
        let (one, several) = (
            Places {
                from: false,
                cc: false,
                answer: false,
                ..Default::default()
            },
            Places {
                from: true,
                cc: true,
                answer: false,
                ..Default::default()
            },
        );
        assert_eq!(To.step(one, true, -1), Body);
        assert_eq!(Body.step(several, true, -1), Subject);
        assert_eq!(Subject.step(one, true, -1), To);
        assert_eq!(Subject.step(several, true, -1), Bcc);
        assert_eq!(From.step(several, true, 1), To);
    }

    #[test]
    fn tab_stops_on_a_replys_switch_after_to() {
        use Stop::*;
        let reply = |cc| Places {
            from: false,
            cc,
            answer: true,
            ..Default::default()
        };
        assert_eq!(tab_walk_with(reply(false), 1), [To, Answer, Subject, Body]);
        assert_eq!(
            tab_walk_with(reply(true), 1),
            [To, Answer, Cc, Bcc, Subject, Body]
        );
        assert_eq!(tab_walk_with(reply(false), -1), [To, Body, Subject, Answer]);
        // Return and the arrows go field to field, past it.
        assert_eq!(To.step(reply(false), false, 1), Subject);
    }

    #[test]
    fn return_and_arrows_skip_the_buttons() {
        use Stop::*;
        let hidden = Places {
            from: true,
            cc: false,
            answer: false,
            ..Default::default()
        };
        let shown = Places {
            from: true,
            cc: true,
            answer: false,
            ..Default::default()
        };
        assert_eq!(To.step(hidden, false, 1), Subject);
        assert_eq!(To.step(shown, false, 1), Cc);
        assert_eq!(Subject.step(shown, false, -1), Bcc);
        assert_eq!(Subject.step(hidden, false, -1), To);
        // The "Cc Bcc" button, clicked, counts from To.
        assert_eq!(ShowCc.step(shown, true, 1), Cc);
        assert_eq!(ShowCc.step(hidden, true, 1), Subject);
    }

    #[test]
    fn tab_walks_a_folded_reply_without_unfolding_it() {
        use Stop::*;
        let folded_one = Places {
            from: false,
            folded: true,
            fold: true,
            cc: false,
            answer: true,
            ..Default::default()
        };
        assert_eq!(
            Subject.step(folded_one, true, -1),
            Fold,
            "Shift-Tab from Subject lands on the fold arrow"
        );
        assert_eq!(Fold.step(folded_one, true, -1), Answer);
        assert_eq!(Answer.step(folded_one, true, -1), Recipients);
        assert_eq!(Recipients.step(folded_one, true, -1), Body);
        // Up from Subject (buttons = false) still steps to To so it unfolds.
        assert_eq!(Subject.step(folded_one, false, -1), To);

        let folded_multi = Places {
            from: true,
            ..folded_one
        };
        assert_eq!(Recipients.step(folded_multi, true, -1), From);
        assert_eq!(From.step(folded_multi, true, 1), Recipients);

        let unfolded = Places {
            folded: false,
            ..folded_multi
        };
        assert_eq!(To.step(unfolded, true, -1), Fold);
        assert_eq!(Fold.step(unfolded, true, -1), From);
    }

    #[derive(Debug)]
    struct NotFound;
    impl std::fmt::Display for NotFound {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Gmail error 404: Requested entity was not found.")
        }
    }
    impl std::error::Error for NotFound {}

    fn gone(error: &anyhow::Error) -> bool {
        error.is::<NotFound>()
    }

    #[test]
    fn a_draft_saved_into_another_thread_moves_its_rows_there() {
        let row = |id: &str, account: Option<&str>| Mail {
            row: crate::data::Row {
                id: Some(id.into()),
                account: account.map(String::from),
                ..Default::default()
            }
            .into(),
            ..Default::default()
        };
        // On screen (the account shown), kept for every account's Drafts, and another
        // account's row with the same id.
        let mut shown = vec![row("t1", None), row("t9", None)];
        let mut every = vec![row("t1", Some("a")), row("t1", Some("b"))];
        let rows = shown.iter_mut().chain(every.iter_mut());
        let moved = rethread(rows, "a", "a", "t1", "t2").unwrap();
        assert_eq!(moved.id.as_deref(), Some("t2"));
        let ids =
            |list: &[Mail]| -> Vec<String> { list.iter().filter_map(|m| m.id.clone()).collect() };
        assert_eq!(ids(&shown), ["t2", "t9"]);
        assert_eq!(ids(&every), ["t2", "t1"]);
        assert_eq!(every[1].account.as_deref(), Some("b"));
        // Another account's draft: only its own rows.
        let mut rows = vec![row("t1", None), row("t1", Some("b"))];
        rethread(rows.iter_mut(), "a", "b", "t1", "t3").unwrap();
        assert_eq!(ids(&rows), ["t1", "t3"]);
        // Nothing listed under it: nothing moves.
        assert!(rethread(rows.iter_mut(), "a", "a", "t7", "t8").is_none());
    }

    #[test]
    fn a_draft_not_found_just_after_a_save_is_asked_for_once_more() {
        // Found the second time: that answer, after one wait.
        let mut calls = 0;
        let mut waited = 0;
        let found = once_more(
            || {
                calls += 1;
                if calls == 1 {
                    Err(NotFound.into())
                } else {
                    Ok(7)
                }
            },
            gone,
            || waited += 1,
        );
        assert_eq!(found.unwrap(), 7);
        assert_eq!((calls, waited), (2, 1));
        // Not found twice: said plainly, not in Gmail's words.
        let still = once_more(
            || -> anyhow::Result<()> { Err(NotFound.into()) },
            gone,
            || {},
        );
        let error = still.unwrap_err();
        assert!(error.is::<StillSaving>());
        assert_eq!(
            error.to_string(),
            "That draft is still saving. Try again in a moment."
        );
        // Another failure is not tried again, and found at once needs no wait.
        let mut calls = 0;
        let other = once_more(
            || -> anyhow::Result<()> {
                calls += 1;
                Err(anyhow::anyhow!("offline"))
            },
            gone,
            || panic!("no wait"),
        );
        assert_eq!(
            (other.unwrap_err().to_string(), calls),
            ("offline".to_string(), 1)
        );
        assert_eq!(once_more(|| Ok(1), gone, || panic!("no wait")).unwrap(), 1);
    }

    fn attachment(name: &str) -> mail::Attachment {
        mail::Attachment {
            message_id: "m1".into(),
            attachment_id: format!("a-{name}"),
            name: name.into(),
            mime: "text/plain".into(),
            size: 3,
            rfc_message_id: None,
        }
    }

    fn read(name: &str) -> (mail::Attachment, mail::OutgoingFile) {
        let file = mail::OutgoingFile {
            name: name.into(),
            mime: "text/plain".into(),
            bytes: name.as_bytes().to_vec(),
        };
        (attachment(name), file)
    }

    #[test]
    fn files_read_from_gmail_become_the_messages_own() {
        let mut kept = vec![attachment("a"), attachment("b")];
        let mut files = Vec::new();
        take_over(&mut kept, &mut files, vec![read("a"), read("b")]);
        assert!(kept.is_empty());
        let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
    }

    #[test]
    fn a_file_taken_off_while_it_was_read_stays_off() {
        let mut kept = vec![attachment("b")];
        let mut files = Vec::new();
        take_over(&mut kept, &mut files, vec![read("a"), read("b")]);
        assert!(kept.is_empty());
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "b");
    }

    #[test]
    fn reading_them_twice_attaches_them_once() {
        let mut kept = vec![attachment("a")];
        let mut files = Vec::new();
        take_over(&mut kept, &mut files, vec![read("a")]);
        take_over(&mut kept, &mut files, vec![read("a")]);
        assert_eq!(files.len(), 1);
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;
    use crate::app::app_tests::{
        ForwardGone, sent, signed_in, signed_in_to, undo_time, wait, write_new,
    };
    use nimbra_core::mail::Provider as _;
    use nimbra_core::testing::Fake;

    /// ââ« on a Mac, Ctrl+Backspace elsewhere: Don't save, in the composer's question.
    const DONT_SAVE: &str = if cfg!(target_os = "macos") {
        "cmd-backspace"
    } else {
        "ctrl-backspace"
    };

    fn asking(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
        nimbra.read_with(cx, |n, _| n.compose_ask)
    }

    fn open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
        nimbra.read_with(cx, |n, _| n.compose.is_some())
    }

    /// (to, subject, text) of each draft on the server.
    fn drafts(fake: &Fake) -> Vec<(String, String, String)> {
        fake.drafts
            .lock()
            .unwrap()
            .values()
            .map(|d| (d.to.clone(), d.subject.clone(), d.body.clone()))
            .collect()
    }

    /// The answer to saving a draft of the account shown: its sign-in has expired.
    fn shown_sign_in_expired(
        nimbra: &Entity<Nimbra>,
        fake: &Arc<Fake>,
        cx: &mut gpui::VisualTestContext,
    ) {
        nimbra.update(cx, |nimbra, cx| {
            let shown = nimbra.account_id.clone();
            let expired = mail::SignedOut {
                account: shown.clone(),
            };
            // A save started before (a draft closed since): not the open composer's.
            nimbra.composer_saved(
                u64::MAX,
                1,
                false,
                Err(expired.into()),
                (shown, fake.clone()),
                cx,
            );
        });
        cx.run_until_parked();
    }

    #[test]
    fn another_accounts_message_stays_open_when_the_shown_sign_in_expires() {
        let shown = Fake::new("me@example.com");
        let work = Fake::new("work@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, shown.clone());
        let work_id = mail::new_account_id().expect("an account id");
        nimbra.update(cx, |nimbra, _| {
            nimbra.others.insert(work_id.clone(), work.clone());
        });
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        nimbra.update(cx, |nimbra, _| {
            if let Some(composer) = &mut nimbra.compose {
                composer.account = Some(work_id.clone());
            }
        });
        shown_sign_in_expired(&nimbra, &shown, cx);
        assert!(
            open(&nimbra, cx),
            "the other account's message is still being written"
        );
    }

    #[test]
    fn the_shown_accounts_message_closes_when_its_sign_in_expires() {
        let shown = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, shown.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        shown_sign_in_expired(&nimbra, &shown, cx);
        assert!(!open(&nimbra, cx));
    }

    fn lunch() -> Vec<(String, String, String)> {
        vec![(
            "mira@example.com".to_string(),
            "Lunch".to_string(),
            "See you at noon".to_string(),
        )]
    }

    #[test]
    fn an_empty_composer_closes_on_escape_and_keeps_nothing() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        cx.simulate_keystrokes("c");
        cx.run_until_parked();
        assert!(open(&nimbra, cx));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(!open(&nimbra, cx));
        assert!(!asking(&nimbra, cx));
        wait(cx, Duration::from_secs(10));
        assert!(drafts(&fake).is_empty());
    }

    #[test]
    fn escape_asks_about_what_was_written_and_return_keeps_it_as_a_draft() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(open(&nimbra, cx), "asked first, not closed");
        assert!(asking(&nimbra, cx));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert!(!open(&nimbra, cx));
        wait(cx, Duration::from_secs(5));
        assert_eq!(drafts(&fake), lunch());
        assert!(sent(&fake).is_empty());
    }

    #[test]
    fn escape_twice_goes_back_to_writing_with_the_text_kept() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        // Not taken as an answer when it comes at once (macOS's cancel after a click), by
        // the system's clock.
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(asking(&nimbra, cx), "an Esc at once is not an answer");
        std::thread::sleep(Duration::from_millis(450));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(open(&nimbra, cx));
        assert!(!asking(&nimbra, cx));
        let subject = nimbra.read_with(cx, |n, cx| {
            n.compose
                .as_ref()
                .map(|c| c.subject.read(cx).text().to_string())
        });
        assert_eq!(subject.as_deref(), Some("Lunch"));
    }

    #[test]
    fn dont_save_throws_away_the_draft_saved_as_it_was_written() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        // Saved as it is written.
        wait(cx, Duration::from_secs(5));
        assert_eq!(drafts(&fake), lunch());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.simulate_keystrokes(DONT_SAVE);
        cx.run_until_parked();
        assert!(!open(&nimbra, cx));
        // Once it can no longer be undone.
        wait(cx, Duration::from_secs(30));
        assert!(drafts(&fake).is_empty());
        assert!(sent(&fake).is_empty());
    }

    #[test]
    fn a_draft_saved_on_another_device_opens_with_what_it_had() {
        let fake = Fake::new("me@example.com");
        let saved = fake
            .save_draft(
                None,
                &mail::Outgoing {
                    to: "mira@example.com".into(),
                    subject: "Lunch".into(),
                    body: "See you at noon".into(),
                    ..Default::default()
                },
            )
            .expect("a draft");
        let mut row = Fake::thread(&saved.thread_id, &["DRAFT"], 1_000);
        row.subject = "Lunch".into();
        fake.add(row);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| n.open_draft(0, false, cx));
        cx.run_until_parked();
        let fields = nimbra.read_with(cx, |n, cx| {
            n.compose.as_ref().map(|c| {
                let out = c.outgoing(cx);
                (out.to, out.subject, out.body, c.draft_id.clone())
            })
        });
        assert_eq!(
            fields,
            Some((
                "mira@example.com".to_string(),
                "Lunch".to_string(),
                "See you at noon".to_string(),
                Some(saved.id.clone())
            ))
        );
    }

    /// A file of `bytes` in the tests' own folder.
    fn file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let dir = crate::folders::sandbox().join("files");
        std::fs::create_dir_all(&dir).expect("the files' folder");
        let path = dir.join(name);
        std::fs::write(&path, bytes).expect("a file");
        path
    }

    /// Paths dropped on the composer (its `on_drop`).
    fn drop_on(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        paths: Vec<std::path::PathBuf>,
    ) {
        nimbra.update(cx, |n, cx| n.attach_files(paths, cx));
        cx.run_until_parked();
    }

    fn error(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<SharedString> {
        nimbra.read_with(cx, |n, _| n.compose.as_ref().and_then(|c| c.error.clone()))
    }

    /// Signed in to `fake` on a server where the message being forwarded is gone.
    fn forward_gone(
        app: &mut gpui::TestAppContext,
        fake: Arc<Fake>,
    ) -> (
        crate::app::app_tests::OneApp,
        Entity<Nimbra>,
        &mut gpui::VisualTestContext,
    ) {
        let email = fake.email.clone();
        signed_in_to(app, &email, Arc::new(ForwardGone(fake)))
    }

    /// The open composer forwards a message's file, read from the server when it is saved
    /// or sent.
    fn forwarding(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
        nimbra.update(cx, |n, _| {
            if let Some(c) = &mut n.compose {
                c.kept = vec![mail::Attachment {
                    message_id: "494e424f58.7.145041".into(),
                    attachment_id: "2".into(),
                    name: "menu.pdf".into(),
                    mime: "application/pdf".into(),
                    size: 4,
                    rfc_message_id: None,
                }];
            }
        });
    }

    fn kept(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<usize> {
        nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.kept.len()))
    }

    #[test]
    fn a_forward_whose_message_is_gone_saves_without_its_files() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = forward_gone(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        forwarding(&nimbra, cx);
        // Saved as it is written: that fails, and once its files are off it works.
        wait(cx, Duration::from_secs(5));
        assert_eq!(kept(&nimbra, cx), Some(0));
        assert_eq!(error(&nimbra, cx), Some(t!("compose-forwarded-gone")));
        assert_eq!(drafts(&fake), lunch());
        assert!(
            fake.drafts
                .lock()
                .unwrap()
                .values()
                .all(|d| d.kept.is_empty())
        );
    }

    #[test]
    fn closing_a_forward_whose_message_is_gone_brings_it_back_then_saves() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = forward_gone(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        forwarding(&nimbra, cx);
        // Save this draft? Save.
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert!(open(&nimbra, cx), "back on screen, not closed or lost");
        assert_eq!(kept(&nimbra, cx), Some(0));
        assert_eq!(error(&nimbra, cx), Some(t!("compose-forwarded-gone")));
        assert!(drafts(&fake).is_empty());
        // Asked again, and saved without the files this time.
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(asking(&nimbra, cx));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert!(!open(&nimbra, cx));
        assert_eq!(drafts(&fake), lunch());
    }

    #[test]
    fn a_draft_that_cannot_reach_its_server_on_close_is_kept_and_can_still_be_discarded() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        fake.offline
            .store(true, std::sync::atomic::Ordering::SeqCst);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        // Kept on this computer, listed in Drafts: not back on screen with an error.
        assert!(!open(&nimbra, cx), "stays closed");
        assert_eq!(nimbra.read_with(cx, |n, _| n.local_waiting()), 1);
        // Discarded from Drafts: nothing kept, and nothing saved once the server is back.
        nimbra.update(cx, |n, cx| {
            let id = n.local_drafts[0].row.clone();
            n.trash_made_up(&id, cx);
        });
        wait(cx, Duration::from_secs(1));
        assert_eq!(nimbra.read_with(cx, |n, _| n.local_waiting()), 0);
        fake.offline
            .store(false, std::sync::atomic::Ordering::SeqCst);
        wait(cx, crate::outbox::RETRY_EVERY * 2);
        assert!(drafts(&fake).is_empty());
    }

    #[test]
    fn a_forward_whose_message_is_gone_comes_back_and_sends_without_its_files() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = forward_gone(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        forwarding(&nimbra, cx);
        cx.simulate_keystrokes("secondary-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        assert!(open(&nimbra, cx), "not sent: back in its composer");
        assert!(sent(&fake).is_empty());
        assert_eq!(kept(&nimbra, cx), Some(0));
        assert_eq!(error(&nimbra, cx), Some(t!("compose-forwarded-gone")));
        cx.simulate_keystrokes("secondary-enter");
        wait(cx, undo);
        assert!(!open(&nimbra, cx));
        assert_eq!(sent(&fake), lunch());
    }

    #[test]
    fn a_forward_whose_message_is_gone_goes_to_drafts_without_its_files() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = forward_gone(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        forwarding(&nimbra, cx);
        cx.simulate_keystrokes("secondary-enter");
        cx.run_until_parked();
        // Another message is being written when it fails: no room to bring it back.
        cx.simulate_keystrokes("c");
        cx.run_until_parked();
        assert!(open(&nimbra, cx));
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        assert!(sent(&fake).is_empty());
        assert_eq!(drafts(&fake), lunch());
        assert!(
            fake.drafts
                .lock()
                .unwrap()
                .values()
                .all(|d| d.kept.is_empty())
        );
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        let why = t!("sending-forwarded-gone", subject = "Lunch").to_string();
        assert_eq!(notice, Some(t!("sending-why-in-drafts", why = why)));
    }

    #[test]
    fn files_dropped_on_the_composer_go_with_the_message() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "The menu is attached");
        drop_on(&nimbra, cx, vec![file("menu.txt", b"soup")]);
        assert_eq!(error(&nimbra, cx), None);
        cx.simulate_keystrokes("secondary-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        let files: Vec<(String, Vec<u8>)> = fake
            .sent
            .lock()
            .unwrap()
            .iter()
            .flat_map(|m| m.files.iter().map(|f| (f.name.clone(), f.bytes.clone())))
            .collect();
        assert_eq!(files, [("menu.txt".to_string(), b"soup".to_vec())]);
    }

    #[test]
    fn a_folder_or_more_than_the_limit_is_not_attached_and_says_why() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        let attached = |cx: &mut gpui::VisualTestContext| {
            nimbra.read_with(cx, |n, _| n.compose.as_ref().map_or(0, |c| c.files.len()))
        };
        let folder = crate::folders::sandbox().join("a folder");
        std::fs::create_dir_all(&folder).expect("a folder");
        drop_on(&nimbra, cx, vec![folder]);
        assert_eq!(error(&nimbra, cx), Some(t!("compose-no-folders")));
        assert_eq!(attached(cx), 0);
        // Only its size is read, so it takes no room on the disk.
        let big = file("big.bin", b"");
        std::fs::File::options()
            .write(true)
            .open(&big)
            .and_then(|f| f.set_len(mail::ATTACHMENT_LIMIT + 1))
            .expect("a big file");
        drop_on(&nimbra, cx, vec![file("menu.txt", b"soup"), big]);
        assert_eq!(error(&nimbra, cx), Some(t!("compose-too-large")));
        assert_eq!(attached(cx), 0, "none of them, not just the big one");
    }

    #[test]
    fn a_message_to_something_not_an_address_is_not_sent() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira at example", "Lunch", "See you at noon");
        cx.simulate_keystrokes("secondary-enter");
        wait(cx, Duration::from_secs(30));
        assert!(sent(&fake).is_empty());
        assert!(open(&nimbra, cx), "left open to put right");
        assert_eq!(
            error(&nimbra, cx).as_deref(),
            Some("“mira at example” is not a valid email address.")
        );
    }
}

#[cfg(test)]
#[path = "composer_a11y_tests.rs"]
mod a11y_tests;

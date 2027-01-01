//! Writing help in the composer: ⌘J (or the sparkles in the toolbar) opens its menu, and
//! the answer comes back on a card above the message, as it is written. It works on what is
//! selected in the message, or on the whole message when nothing is: never the signature or
//! the quoted message. What is written anew goes into the message only on Replace (or Insert),
//! as one step Undo takes back. What changes the text there is done in it, to accept or reject
//! (`proofread.rs`); without the web editor, that is on the card too.
//!
//! The menu is one of the app's pop-up menus (`Menu::Ai`), with pages for the tones and
//! the languages. What needs words (Write, Change) asks for them in the
//! message's own bar, or on the card without the web editor. Reply needs none: it writes one at once: what only the user knows is left blank in
//! it, and the card offers other directions taken from the mail, and a field to change it.
//! The reader's Translate uses the same list of languages (`ai_ui.rs`).
//!
//! The card is the composer's, so it goes with it: closing or sending the message drops
//! the request, which stops it (`StopOnDrop`).

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::ai::{
    self, StopOnDrop, Update,
    actions::{Action, Needs, Tone},
    context::{Message as ThreadMessage, Thread},
    model::AiError,
    prompt::{self, Job},
    settings as ai_settings, voice,
};
use crate::i18n::Language;

/// Each request's number, so updates from one that was replaced are dropped.
static RUNS: AtomicU64 = AtomicU64::new(0);

/// A page of writing help's menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum AiPage {
    /// The composer's: write, reply, improve, … (`compose_choices`).
    Compose,
    Tone,
    /// The languages, for the message being written or the one being read.
    Translate(TranslateFor),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum TranslateFor {
    Draft,
    Message,
}

/// What needs the user's words before it can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AskFor {
    Write,
    Ask,
}

/// What an item of the menu does.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum AiChoice {
    Run(Action),
    Ask(AskFor),
    Page(AiPage),
    /// The reader's message, into this language (`ai_ui.rs`).
    TranslateMessage(String),
    /// Into the language typed in the list's search (`Nimbra::ai_typed`).
    Typed(TranslateFor),
}

/// The composer menu's items. Reply only when the message answers a conversation. Write is
/// for an empty message; one already started (`written`) is changed instead, so only one of
/// the two is ever offered.
pub(super) fn compose_choices(replying: bool, written: bool) -> Vec<AiChoice> {
    let mut out = Vec::new();
    if replying {
        out.push(AiChoice::Run(Action::Reply {
            intent: String::new(),
        }));
    }
    if !written {
        out.push(AiChoice::Ask(AskFor::Write));
        return out;
    }
    out.extend([
        AiChoice::Ask(AskFor::Ask),
        AiChoice::Run(Action::Improve),
        AiChoice::Run(Action::FixGrammar),
        AiChoice::Run(Action::Shorten),
        AiChoice::Run(Action::Expand),
        AiChoice::Page(AiPage::Tone),
        AiChoice::Page(AiPage::Translate(TranslateFor::Draft)),
    ]);
    out
}

pub(super) fn tone_choices() -> Vec<AiChoice> {
    Tone::ALL
        .iter()
        .map(|t| AiChoice::Run(Action::Tone(*t)))
        .collect()
}

/// The app's languages by their own names, the last one used first, then the row for a
/// language typed in the search (`menus.rs` shows it only while one is typed).
pub(super) fn language_choices(last: &str, of: TranslateFor) -> Vec<AiChoice> {
    let mut names: Vec<String> = Language::ALL
        .iter()
        .map(|l| l.label().to_string())
        .collect();
    let last = last.trim();
    if !last.is_empty() {
        names.retain(|n| n != last);
        names.insert(0, last.to_string());
    }
    let pick = |language: String| match of {
        TranslateFor::Draft => AiChoice::Run(Action::Translate { language }),
        TranslateFor::Message => AiChoice::TranslateMessage(language),
    };
    let mut out: Vec<AiChoice> = names.into_iter().map(pick).collect();
    out.push(AiChoice::Typed(of));
    out
}

/// The longest language name taken from the search.
const LANGUAGE_CHARS: usize = 60;

/// A typed language as it is used and kept: one line, spaces made single, at most
/// `LANGUAGE_CHARS` characters. `None` when nothing is left.
pub(super) fn typed_language(typed: &str) -> Option<String> {
    let one_line = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = one_line.chars().take(LANGUAGE_CHARS).collect();
    let cut = cut.trim().to_string();
    (!cut.is_empty()).then_some(cut)
}

/// The action for what was asked, with the user's words. `None` when there are none.
pub(super) fn asked(what: AskFor, words: &str) -> Option<Action> {
    let words = words.trim().to_string();
    if words.is_empty() {
        return None;
    }
    Some(match what {
        AskFor::Write => Action::Write { instruction: words },
        AskFor::Ask => Action::Ask { instruction: words },
    })
}

/// What an answer replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// What is selected in the message.
    Selection,
    /// Everything written (not the signature or the quote).
    Body,
}

/// What `action` works on and replaces: the selection when there is one and the action
/// changes text; otherwise the whole message.
pub(super) fn target(action: &Action, selection: &str) -> Target {
    let changes_text = action.needs() == Needs::Text;
    if changes_text && !selection.trim().is_empty() {
        Target::Selection
    } else {
        Target::Body
    }
}

/// The menu item's icon and words.
pub(super) fn choice_label(choice: &AiChoice) -> (&'static str, SharedString) {
    match choice {
        AiChoice::Ask(AskFor::Write) => ("draft", t!("ai-menu-write")),
        AiChoice::Ask(AskFor::Ask) => ("sparkles", t!("ai-menu-ask")),
        // Drawn with what was typed (`menus.rs`).
        AiChoice::Typed(_) => ("languages", SharedString::default()),
        AiChoice::Page(AiPage::Tone) => ("font", t!("ai-menu-tone")),
        AiChoice::Page(AiPage::Translate(_)) => ("languages", t!("ai-menu-translate-to")),
        AiChoice::Page(AiPage::Compose) => ("sparkles", t!("ai-menu-back")),
        AiChoice::Run(Action::Translate { language }) | AiChoice::TranslateMessage(language) => {
            ("languages", language.clone().into())
        }
        AiChoice::Run(action) => (action_icon(action), action_name(action)),
    }
}

fn action_icon(action: &Action) -> &'static str {
    match action {
        Action::Improve => "wand-sparkles",
        Action::FixGrammar => "circle-check",
        Action::Shorten => "scissors",
        Action::Expand => "unfold",
        Action::Tone(_) => "font",
        Action::Translate { .. } | Action::TranslateMessage { .. } => "languages",
        Action::Write { .. } => "draft",
        Action::Reply { .. } | Action::Revise { .. } => "reply",
        Action::Ask { .. } | Action::Summarize | Action::Signature { .. } => "sparkles",
    }
}

/// What the card is called while it does `action`.
pub(super) fn action_name(action: &Action) -> SharedString {
    match action {
        Action::Write { .. } => t!("ai-action-write"),
        Action::Reply { .. } | Action::Revise { .. } => t!("ai-action-reply"),
        Action::Improve => t!("ai-action-improve"),
        Action::FixGrammar => t!("ai-action-fix-grammar"),
        Action::Shorten => t!("ai-action-shorten"),
        Action::Expand => t!("ai-action-expand"),
        Action::Tone(tone) => crate::i18n::lookup(&format!("ai-tone-{}", tone.id()), None),
        Action::Translate { language } | Action::TranslateMessage { language } => {
            t!("ai-card-translation", language = language.clone())
        }
        Action::Ask { .. } => t!("ai-action-ask"),
        Action::Summarize => t!("ai-card-summary"),
        Action::Signature { .. } => t!("ai-card-title"),
    }
}

impl ReviewCard {
    /// Whether it writes a reply, which can take another direction.
    fn replies(&self) -> bool {
        matches!(
            self.action,
            Some(Action::Reply { .. } | Action::Revise { .. })
        )
    }

    /// Whether a change is typed under the reply and not asked for yet.
    fn asks_change(&self, cx: &App) -> bool {
        self.replies()
            && matches!(self.state, ReviewState::Done)
            && self
                .field
                .as_ref()
                .is_some_and(|(input, _)| !input.read(cx).text().trim().is_empty())
    }

    /// The answer so far, without a reply's line of directions.
    fn shown(&self) -> &str {
        if self.replies() {
            prompt::directions(&self.text, false).0
        } else {
            &self.text
        }
    }

    /// The answer is over: tidied, and a reply's directions kept apart from it.
    fn settle(&mut self) {
        if self.replies() {
            let (text, options) = prompt::directions(&self.text, true);
            let text = prompt::tidy(text);
            if self.options.is_empty() {
                self.options = options;
            }
            self.text = text;
        } else {
            self.text = prompt::tidy(&self.text);
        }
    }
}

/// Writing help on one message being written.
#[derive(Default)]
pub(super) struct ComposeAi {
    /// What is selected in the message (the page tells, `EditorEvent::Selection`).
    pub(super) selection: String,
    /// The selection when the menu opened, which writing help works on (`toggle_ai_menu`):
    /// opening a page of the menu or the card may move the message's own.
    pub(super) pinned: String,
    pub(super) card: Option<ReviewCard>,
    /// The proofread on its way (`proofread.rs`), stopped when dropped.
    pub(super) proofread: Option<super::proofread::Proofread>,
    /// What the words typed in the message's bar are for (`Nimbra::ask_in_message`).
    pub(super) asking: Option<AskFor>,
    /// A change to the message is on its way, or waits for a yes (`Nimbra::review_first`).
    pub(super) reviewing: bool,
    /// The text an assistant suggests, until the page has the message to mark it in
    /// (`Nimbra::start_suggestion`).
    pub(super) suggestion: Option<String>,
}

pub(super) enum ReviewState {
    /// Waiting for the user's words (`field`).
    Words(AskFor),
    /// The provider sends mail off this computer and the user hasn't said yes to it yet.
    Notice,
    /// Holding the stop, so dropping the card stops the provider.
    Running(#[allow(dead_code)] StopOnDrop),
    Done,
    Failed(AiError),
    /// Nothing written yet to change.
    Empty,
}

pub(super) struct ReviewCard {
    /// What it does; `None` while it waits for words.
    action: Option<Action>,
    target: Target,
    /// The text it works on, as it was when it started.
    input: String,
    /// The answer so far.
    text: String,
    state: ReviewState,
    /// Done, but stopped at the limit (Settings › AI) before the answer was finished: it
    /// can still be put in, under a warning.
    cut: bool,
    /// A reply's other directions, offered with its first answer (`prompt::directions`).
    options: Vec<String>,
    /// The reply as it was before the one being written: shown until that one comes, and what
    /// a change is made to.
    before: String,
    /// Where it runs: "On this computer · qwen3.5:9b".
    source: String,
    /// How many of the user's own emails it was shown, to write like them (`ai::voice`).
    voice: usize,
    run: u64,
    /// The field for the user's words, or for what to change in a reply, and its
    /// subscription.
    field: Option<(Entity<crate::input::TextInput>, gpui::Subscription)>,
    /// The card itself, for Return (Replace) and Esc (Discard).
    focus: FocusHandle,
}

impl Nimbra {
    /// ⌘J in the composer, or the toolbar's sparkles: the menu, or why it can't help yet.
    pub(super) fn toggle_ai_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.compose.is_none() {
            return;
        }
        // Off means no writing help anywhere: no menu, no card.
        if !ai_settings::load().ready() {
            return;
        }
        // What is selected now is what it works on, here and in the page.
        if let Some(composer) = self.compose.as_mut() {
            composer.ai.pinned = composer.ai.selection.clone();
        }
        if let Some(editor) = &self.editor {
            editor.pin_selection();
        }
        // Over the message's top left, unless the sparkles button placed it.
        if !std::mem::take(&mut self.ai_menu_from_button) {
            let origin = self.editor_origin.get();
            let zoom = crate::ui::zoom();
            self.menu_at = (origin.0 / zoom + 12., origin.1 / zoom + 8.);
        }
        self.toggle_menu(Menu::Ai(AiPage::Compose), window, cx);
    }

    /// ⌘J from inside the editor's page, which comes without its window.
    pub(super) fn ai_menu_from_editor(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.editor_window else {
            return;
        };
        let this = cx.entity().downgrade();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.toggle_ai_menu(window, cx))
                })
                .ok();
        });
    }

    /// The items of the menu's `page`, kept so a pick means what was shown.
    pub(super) fn ai_menu_items(
        &mut self,
        page: AiPage,
        t: &Theme,
        cx: &App,
    ) -> Vec<(&'static str, SharedString, Hsla)> {
        let replying = self
            .compose
            .as_ref()
            .is_some_and(|c| c.dock_on.is_some() || c.reply.is_some());
        let written = self.compose.as_ref().is_some_and(|c| c.written(cx));
        let choices = match page {
            AiPage::Compose => compose_choices(replying, written),
            AiPage::Tone => tone_choices(),
            AiPage::Translate(of) => language_choices(&ai_settings::load().last_language, of),
        };
        let items = choices
            .iter()
            .map(|choice| {
                let (icon, label) = choice_label(choice);
                (icon, label, t.text2)
            })
            .collect();
        self.ai_choices = choices;
        items
    }

    /// An item of writing help's menu was picked.
    pub(super) fn ai_menu_choice(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(choice) = self.ai_choices.get(index).cloned() else {
            return;
        };
        match choice {
            AiChoice::Page(page) => self.open_ai_page(page, cx),
            AiChoice::Run(action) => self.start_review(action, cx),
            AiChoice::Ask(what) => {
                if !self.ask_in_message(what, cx) {
                    self.show_review_card(None, ReviewState::Words(what), cx);
                }
            }
            AiChoice::TranslateMessage(language) => self.ai_translate_message_to(language, cx),
            AiChoice::Typed(of) => {
                let Some(language) = typed_language(&std::mem::take(&mut self.ai_typed)) else {
                    return;
                };
                match of {
                    TranslateFor::Draft => {
                        let last = language.clone();
                        ai_settings::change(|s| s.last_language = last);
                        self.start_review(Action::Translate { language }, cx);
                    }
                    TranslateFor::Message => self.ai_translate_message_to(language, cx),
                }
            }
        }
    }

    /// The language page as the menu's picker searches it: each language once, by its own
    /// name, also found by its English one.
    pub(super) fn ai_language_tree(&self) -> Vec<labels::PickLabel> {
        self.ai_choices
            .iter()
            .enumerate()
            .filter_map(|(item, choice)| match choice {
                AiChoice::Run(Action::Translate { language })
                | AiChoice::TranslateMessage(language) => Some((item, language)),
                _ => None,
            })
            .map(|(item, language)| labels::PickLabel {
                item,
                depth: 0,
                own: language.clone(),
                whole: language.clone(),
                above: Vec::new(),
                parent: false,
                inbox: false,
                also: Language::ALL
                    .iter()
                    .find(|l| l.label() == language)
                    .map(|l| l.english().to_string())
                    .unwrap_or_default(),
                note: String::new(),
            })
            .collect()
    }

    /// Opens another page of the menu where the last one was, once this update is over
    /// (the pop-up that was picked from closes first).
    pub(super) fn open_ai_page(&mut self, page: AiPage, cx: &mut Context<Self>) {
        let Some(handle) = self.ai_menu_window else {
            return;
        };
        let this = cx.entity().downgrade();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.toggle_menu(Menu::Ai(page), window, cx))
                })
                .ok();
        });
    }

    /// Shows the card, with `action` to do (or none, while it asks for words or says it's
    /// off). Starts it when it can go now.
    fn show_review_card(
        &mut self,
        action: Option<Action>,
        state: ReviewState,
        cx: &mut Context<Self>,
    ) {
        let t = self.theme();
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        // Not a card over the message and its own bar under it at once.
        let anew = action.as_ref().is_none_or(|a| a.needs() != Needs::Text)
            || matches!(state, ReviewState::Notice | ReviewState::Empty);
        if anew && let Some(editor) = self.editor.as_ref().filter(|_| composer.rich) {
            editor.proofread_keep();
        }
        let field = match &state {
            ReviewState::Words(what) => {
                let placeholder = match what {
                    AskFor::Write => t!("ai-ask-write"),
                    AskFor::Ask => t!("ai-ask-ask"),
                };
                Some(words_field(&placeholder, composer.serial, &t, cx))
            }
            _ => None,
        };
        let focus = cx.focus_handle();
        let to_focus = field
            .as_ref()
            .map(|(input, _)| input.read(cx).focus_handle(cx))
            .unwrap_or_else(|| focus.clone());
        let settings = ai_settings::load();
        composer.ai.card = Some(ReviewCard {
            action,
            target: Target::Body,
            input: String::new(),
            text: String::new(),
            state,
            cut: false,
            options: Vec::new(),
            before: String::new(),
            source: super::ai_ui::source(&settings),
            voice: 0,
            run: 0,
            field,
            focus,
        });
        self.pending_focus = Some(to_focus);
        cx.notify();
    }

    /// Starts `action` on the message: asks first when the provider's notice is due.
    pub(super) fn start_review(&mut self, action: Action, cx: &mut Context<Self>) {
        // The reader's own (summary, translating what came) never write here.
        if !action.edits_draft() {
            return;
        }
        let settings = ai_settings::load();
        if !settings.ready() {
            return;
        }
        let Some(composer) = self.compose.as_ref() else {
            return;
        };
        let target = target(&action, &composer.ai.pinned);
        let input = match target {
            Target::Selection => composer.ai.pinned.clone(),
            Target::Body => composer.typed(cx),
        };
        let notice = settings.needs_notice_for(&action);
        self.show_review_card(
            Some(action),
            if notice {
                ReviewState::Notice
            } else {
                ReviewState::Done
            },
            cx,
        );
        if let Some(card) = self.compose.as_mut().and_then(|c| c.ai.card.as_mut()) {
            card.target = target;
            card.input = input;
        }
        if !notice {
            self.run_review(cx);
        }
    }

    /// Writes the card's reply again: in another direction, or changed. What it was stays in
    /// view until the new one comes.
    fn rewrite_reply(&mut self, action: Action, cx: &mut Context<Self>) {
        let Some(card) = self.compose.as_mut().and_then(|c| c.ai.card.as_mut()) else {
            return;
        };
        // Picked while one is on its way: that one is no reply yet.
        if matches!(card.state, ReviewState::Done) {
            card.before = card.text.clone();
        }
        card.action = Some(action);
        self.run_review(cx);
    }

    /// A direction picked under the reply; the one it already takes goes back to the first.
    fn take_direction(&mut self, option: &str, cx: &mut Context<Self>) {
        let Some(card) = self.compose.as_ref().and_then(|c| c.ai.card.as_ref()) else {
            return;
        };
        let taken = matches!(&card.action, Some(Action::Reply { intent }) if intent == option);
        let intent = if taken { "" } else { option }.to_string();
        self.rewrite_reply(Action::Reply { intent }, cx);
    }

    /// Return in the card's field: what was typed becomes the request.
    fn submit_review_words(&mut self, cx: &mut Context<Self>) {
        let Some(card) = self.compose.as_ref().and_then(|c| c.ai.card.as_ref()) else {
            return;
        };
        let words = card
            .field
            .as_ref()
            .map(|(input, _)| input.read(cx).text())
            .unwrap_or_default();
        if card.replies() {
            if matches!(card.state, ReviewState::Done) && !words.trim().is_empty() {
                let instruction = words.trim().to_string();
                if let Some((input, _)) = &card.field {
                    let input = input.clone();
                    input.update(cx, |input, cx| input.set(String::new(), usize::MAX, cx));
                }
                self.rewrite_reply(Action::Revise { instruction }, cx);
            }
            return;
        }
        let ReviewState::Words(what) = card.state else {
            return;
        };
        let Some(action) = asked(what, &words) else {
            return;
        };
        if let Action::Translate { language } = &action {
            let language = language.clone();
            ai_settings::change(|s| s.last_language = language);
        }
        self.start_review(action, cx);
    }

    /// The thread a reply answers, as the model reads it: the conversation when it's loaded
    /// here, or else the quoted message alone.
    pub(super) fn reply_thread(&self) -> Option<Thread> {
        let composer = self.compose.as_ref()?;
        let key = composer.dock_on.as_ref()?;
        if let Some(mail) = self
            .mails
            .iter()
            .find(|m| m.loaded && &self.thread_key(m) == key)
        {
            let thread = Thread::to_answer(mail);
            if !thread.messages.is_empty() {
                return Some(thread);
            }
        }
        let quoted = composer.quoted.as_ref()?;
        Some(Thread {
            subject: String::new(),
            messages: vec![ThreadMessage {
                from: String::new(),
                date_ms: 0,
                text: quoted.clone(),
            }],
        })
    }

    /// Where the user's own emails are, for an answer written like them: those sent from the
    /// message's account. `None` while that is off (Settings › AI).
    pub(super) fn voice_source(
        &self,
        settings: &ai_settings::Settings,
        cx: &App,
    ) -> Option<voice::Source> {
        if !settings.voice {
            return None;
        }
        let composer = self.compose.as_ref()?;
        let account = self.compose_from().unwrap_or_default();
        let to = mail::addresses(&composer.recipients(Field::To, cx)).unwrap_or_default();
        Some(voice::Source {
            db: self.db_of(&account),
            rows: if self.is_demo() {
                crate::data::sample_sent(&self.account)
            } else {
                Vec::new()
            },
            own: self.own_addresses(&account),
            to,
            signatures: self
                .settings
                .signatures_of(&account)
                .map(|signature| signature.html.clone())
                .collect(),
        })
    }

    /// The name of who the message is from.
    pub(super) fn writer(&self) -> String {
        self.compose_from()
            .and_then(|account| {
                self.settings
                    .accounts
                    .iter()
                    .find(|a| a.id == account)
                    .map(|a| a.name.clone())
            })
            .unwrap_or_default()
    }

    /// Sends the card's request.
    fn run_review(&mut self, cx: &mut Context<Self>) {
        let t = self.theme();
        let settings = ai_settings::load();
        let thread = self.reply_thread();
        let me = self.writer();
        let voice = self.voice_source(&settings, cx);
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let serial = composer.serial;
        let subject = composer.subject.read(cx).text();
        let Some(card) = composer.ai.card.as_mut() else {
            return;
        };
        let Some(action) = card.action.clone() else {
            return;
        };
        // Try again after Settings changed (Write like me turned on, another provider): its
        // notice first.
        if settings.needs_notice_for(&action) {
            card.state = ReviewState::Notice;
            card.text.clear();
            cx.notify();
            return;
        }
        if card.input.trim().is_empty() && action.needs() == Needs::Text {
            card.state = ReviewState::Empty;
            card.text.clear();
            cx.notify();
            return;
        }
        if let Action::Translate { language } = &action {
            let language = language.clone();
            ai_settings::change(|s| s.last_language = language);
        }
        // In the message itself, where it can be: the card is for what writes anew.
        if (action.needs() == Needs::Text || matches!(action, Action::Write { .. }))
            && self.proofread(&action, cx)
        {
            return;
        }
        let Some(card) = self.compose.as_mut().and_then(|c| c.ai.card.as_mut()) else {
            return;
        };
        let job = Job {
            thread: matches!(
                action,
                Action::Write { .. } | Action::Reply { .. } | Action::Revise { .. }
            )
            .then_some(thread)
            .flatten(),
            subject,
            text: match action {
                Action::Revise { .. } => card.before.clone(),
                _ => card.input.clone(),
            },
            me,
            markup: None,
            budget: settings.budget(),
            voice: None,
            offers: card.options.is_empty(),
        };
        let voice = voice.filter(|_| action.writes_as_the_user());
        let source = super::ai_ui::source(&settings);
        let mut running = ai::start_like(action, job, voice, settings);
        let run = RUNS.fetch_add(1, Ordering::Relaxed) + 1;
        card.text.clear();
        card.cut = false;
        card.source = source;
        card.voice = 0;
        card.run = run;
        card.state = ReviewState::Running(StopOnDrop(running.cancel.clone()));
        self.pending_focus = Some(card.focus.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            while let Some(update) = running.updates.next().await {
                let ended = !matches!(update, Update::Text(_) | Update::Voice(_));
                let live = this
                    .update(cx, |this, cx| {
                        this.on_serial(serial, cx, |this, cx| {
                            let Some(card) = this
                                .compose
                                .as_mut()
                                .and_then(|c| c.ai.card.as_mut())
                                .filter(|c| c.run == run)
                            else {
                                return false;
                            };
                            match update {
                                Update::Voice(count) => card.voice = count,
                                Update::Text(text) => card.text.push_str(&text),
                                Update::Done | Update::Cut => {
                                    card.settle();
                                    card.cut = matches!(update, Update::Cut);
                                    card.state = ReviewState::Done;
                                    if card.replies() && card.field.is_none() {
                                        let hint = t!("ai-ask-ask");
                                        card.field = Some(words_field(&hint, serial, &t, cx));
                                    }
                                }
                                Update::Failed(e) => card.state = ReviewState::Failed(e),
                            }
                            cx.notify();
                            true
                        })
                        .unwrap_or(false)
                    })
                    .unwrap_or(false);
                if ended || !live {
                    break;
                }
            }
        })
        .detach();
    }

    /// The notice's Continue: the provider is remembered as agreed to (with the user's own
    /// emails, when the notice said so), then it runs.
    fn review_continue(&mut self, cx: &mut Context<Self>) {
        let Some(action) = self
            .compose
            .as_ref()
            .and_then(|c| c.ai.card.as_ref())
            .and_then(|card| card.action.clone())
        else {
            return;
        };
        ai_settings::change(|s| s.accept_notice(&action));
        self.run_review(cx);
    }

    /// Return on the card: Continue on the notice, the change typed under a reply, or
    /// Replace once the answer is in.
    fn review_confirm(&mut self, cx: &mut Context<Self>) {
        let notice = self
            .compose
            .as_ref()
            .and_then(|c| c.ai.card.as_ref())
            .is_some_and(|c| matches!(c.state, ReviewState::Notice));
        let change = self
            .compose
            .as_ref()
            .and_then(|c| c.ai.card.as_ref())
            .is_some_and(|c| c.asks_change(cx));
        if notice {
            self.review_continue(cx);
        } else if change {
            self.submit_review_words(cx);
        } else {
            self.review_apply(cx);
        }
    }

    /// Stop: the request ends; what came so far stays, to keep or try again.
    fn review_stop(&mut self, cx: &mut Context<Self>) {
        if let Some(card) = self.compose.as_mut().and_then(|c| c.ai.card.as_mut())
            && matches!(card.state, ReviewState::Running(_))
        {
            card.settle();
            card.state = ReviewState::Failed(AiError::Cancelled);
            cx.notify();
        }
    }

    /// Discard (Esc): the card goes, and with it any request.
    pub(super) fn review_discard(&mut self, cx: &mut Context<Self>) -> bool {
        let gone = self
            .compose
            .as_mut()
            .and_then(|c| c.ai.card.take())
            .is_some();
        if gone {
            self.back_to_message(cx);
            cx.notify();
        }
        gone
    }

    /// The keyboard goes back to the message: the editor, which takes it again as it shows,
    /// or the plain composer's last line.
    pub(super) fn back_to_message(&mut self, cx: &App) {
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        if composer.rich {
            composer.focus_body = true;
            self.pending_focus = Some(self.editor_focus.clone());
        } else if let Some(line) = composer.lines.last() {
            self.pending_focus = Some(line.read(cx).focus_handle(cx));
        }
    }

    /// Replace (Return): the answer goes into the message, where the text it worked on was.
    fn review_apply(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let Some(card) = composer.ai.card.as_ref() else {
            return;
        };
        if !matches!(card.state, ReviewState::Done) || card.text.trim().is_empty() {
            return;
        }
        let text = prompt::tidy(&card.text);
        let target = card.target;
        composer.ai.card = None;
        composer.ai.selection.clear();
        composer.ai.pinned.clear();
        if composer.rich {
            let html = crate::editor::text_to_html(&text);
            if let Some(editor) = &self.editor {
                match target {
                    Target::Selection => editor.replace_selection(&html),
                    Target::Body => editor.replace_body(&html),
                }
            }
        } else {
            self.replace_plain_lines(&text, cx);
        }
        self.back_to_message(cx);
        cx.notify();
    }

    /// The plain composer (no web editor): its lines become `text`'s.
    pub(super) fn replace_plain_lines(&mut self, text: &str, cx: &mut Context<Self>) {
        let lines: Vec<String> = text.lines().take(400).map(str::to_string).collect();
        let mut fields = Vec::new();
        for n in 1..lines.len() {
            fields.push(self.new_field(Field::Line(n), "", cx));
        }
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        composer.lines.truncate(1);
        let first = lines.first().cloned().unwrap_or_default();
        composer.lines[0].update(cx, |input, cx| input.set(first, usize::MAX, cx));
        for ((line, subscription), text) in fields.into_iter().zip(lines.into_iter().skip(1)) {
            line.update(cx, |input, cx| input.set(text, usize::MAX, cx));
            composer.lines.push(line);
            composer._subscriptions.push(subscription);
        }
        self.composer_changed(cx);
    }

    pub(super) fn open_ai_settings_from_composer(&mut self, cx: &mut Context<Self>) {
        self.review_discard(cx);
        self.open_settings_on(Some(settings_window::Tab::Ai), None, cx);
    }

    /// The card above the message, when there is one.
    pub(super) fn review_card_view(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let composer = self.compose.as_ref()?;
        // The answer is copied for a screen reader only while one listens.
        let listening = composer.listening;
        let card = composer.ai.card.as_ref()?;
        let running = matches!(card.state, ReviewState::Running(_));
        let done = matches!(card.state, ReviewState::Done);
        let title = match (&card.action, &card.state) {
            (Some(action), _) => action_name(action),
            (None, ReviewState::Words(what)) => match what {
                AskFor::Write => t!("ai-action-write"),
                AskFor::Ask => t!("ai-action-ask"),
            },
            _ => t!("ai-card-title"),
        };
        let small = |id: &'static str, kind: ButtonKind, label: SharedString| {
            button(t, kind, &label, None)
                .id(id)
                .a11y_button(label)
                .press_soft()
        };
        let head = div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .child(icon("sparkles", 15., t.mint))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title.clone()))
            .child(
                meta(
                    if matches!(card.state, ReviewState::Words(_) | ReviewState::Empty) {
                        SharedString::default()
                    } else {
                        card_source(&card.source, card.voice)
                    },
                    t.text3,
                )
                .flex_1()
                .min_w(dp(0.))
                .truncate(),
            )
            .child(
                icon_button(t, "x")
                    .id("ai-review-close")
                    .size(dp(24.))
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("ai-review-discard"), "Esc")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.review_discard(cx);
                    })),
            );
        let words = |text: SharedString, color: Hsla| {
            div()
                .text_size(dp(14.))
                .line_height(dp(22.))
                .text_color(color)
                .child(text)
        };
        let row = || div().flex().flex_wrap().items_center().gap(dp(8.));
        let body: AnyElement = match &card.state {
            ReviewState::Empty => div()
                .flex()
                .flex_col()
                .items_start()
                .gap(dp(10.))
                .child(
                    words(t!("ai-review-nothing"), t.text2)
                        .id("ai-review-nothing")
                        .role(gpui::Role::Label)
                        .aria_label(t!("ai-review-nothing")),
                )
                .child(
                    small(
                        "ai-review-empty-ok",
                        ButtonKind::Secondary,
                        t!("ai-card-close"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.review_discard(cx);
                    })),
                )
                .into_any_element(),
            ReviewState::Words(_) => {
                let column = div()
                    .flex()
                    .flex_col()
                    .gap(dp(10.))
                    .children(card.field.as_ref().map(|(input, _)| words_box(input, t)));
                column
                    .child(
                        row()
                            .child(
                                small("ai-review-go", ButtonKind::Primary, t!("ai-review-go"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.submit_review_words(cx)),
                                    ),
                            )
                            .child(
                                small("ai-review-cancel", ButtonKind::Ghost, t!("ai-card-cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.review_discard(cx);
                                    })),
                            ),
                    )
                    .into_any_element()
            }
            ReviewState::Notice => {
                let settings = ai_settings::load();
                super::ai_ui::consent(
                    t,
                    "ai-review",
                    if card
                        .action
                        .as_ref()
                        .is_some_and(|action| settings.notice_says_voice(action))
                    {
                        t!(
                            "ai-review-notice-voice",
                            provider = settings_window::settings_ai::where_to(&settings)
                        )
                    } else {
                        t!(
                            "ai-review-notice",
                            provider = settings_window::settings_ai::where_to(&settings)
                        )
                    },
                    vec![
                        small(
                            "ai-review-continue",
                            ButtonKind::Primary,
                            t!("ai-card-continue"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.review_continue(cx))),
                        small(
                            "ai-review-notice-cancel",
                            ButtonKind::Ghost,
                            t!("ai-card-cancel"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.review_discard(cx);
                        })),
                    ],
                )
                .into_any_element()
            }
            ReviewState::Running(_) | ReviewState::Done | ReviewState::Failed(_) => {
                let failed = match &card.state {
                    ReviewState::Failed(e) => Some(*e),
                    _ => None,
                };
                let so_far = card.shown();
                // Until a rewritten reply's first words come, the one before, faded.
                let waits = running && so_far.trim().is_empty() && !card.before.is_empty();
                let text = if waits {
                    Some(answer_text(&card.before, t).text_color(t.faint))
                } else if so_far.trim().is_empty() {
                    None
                } else {
                    Some(answer_text(so_far, t))
                };
                let thinking = || {
                    div()
                        .id("ai-review-thinking")
                        .role(gpui::Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(t!("ai-card-thinking"))
                        .child(crate::ui::ai_working(
                            t,
                            words(t!("ai-card-thinking"), t.text3),
                        ))
                };
                let mut column = div().flex().flex_col().gap(dp(10.));
                if running && text.is_none() {
                    column = column.child(thinking());
                }
                if let Some(text) = text {
                    column = column.child(
                        div()
                            .id("ai-review-text")
                            // The answer so far, as a screen reader reads it.
                            .when(listening, |d| {
                                d.role(gpui::Role::Label)
                                    .aria_label(SharedString::from(if waits {
                                        card.before.clone()
                                    } else {
                                        so_far.to_string()
                                    }))
                            })
                            .max_h(dp(220.))
                            .overflow_y_scroll()
                            .child(text),
                    );
                }
                if done && card.cut {
                    column = column.child(settings_window::settings_ai::limit_callout(t, None));
                }
                if let Some(e) = failed {
                    let message = settings_window::settings_ai::error_text(e);
                    // Stopped is no error: said plainly. Anything else in the error's box,
                    // an alert to a screen reader.
                    column = if e == AiError::Cancelled {
                        column.child(
                            words(message.clone(), t.text3)
                                .id("ai-review-stopped")
                                .role(gpui::Role::Label)
                                .aria_label(message),
                        )
                    } else {
                        column.child(
                            div()
                                .id("ai-review-error")
                                .role(gpui::Role::Alert)
                                .aria_live(gpui::Live::Assertive)
                                .aria_label(message.clone())
                                .child(crate::ui::error_callout(t, &message, None)),
                        )
                    };
                }
                // A reply's other directions, and the field to change it in words: they stay
                // in place while it is written again.
                if card.replies() && failed.is_none() {
                    if !card.options.is_empty() {
                        column = column.child(row().children(card.options.iter().enumerate().map(
                            |(n, option)| {
                                let taken = matches!(
                                    &card.action,
                                    Some(Action::Reply { intent }) if intent == option
                                );
                                let pick = option.clone();
                                button(t, ButtonKind::Secondary, option, None)
                                    .id(("ai-review-option", n))
                                    .a11y_button(SharedString::from(option.clone()))
                                    .aria_toggled(if taken {
                                        gpui::Toggled::True
                                    } else {
                                        gpui::Toggled::False
                                    })
                                    .when(taken, |b| b.bg(t.selected).border_color(t.violet))
                                    .press_soft()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.take_direction(&pick, cx)
                                    }))
                            },
                        )));
                    }
                    column =
                        column.children(card.field.as_ref().map(|(input, _)| words_box(input, t)));
                }
                let set_up = failed.is_some_and(AiError::set_up);
                let mut buttons = row();
                if card.asks_change(cx) {
                    // What is typed goes first: putting the reply in now would drop it.
                    buttons = buttons.child(
                        button(t, ButtonKind::Primary, &t!("ai-review-go"), Some("↵"))
                            .id("ai-review-change")
                            .a11y_button(t!("ai-review-go"))
                            .press_soft()
                            .on_click(cx.listener(|this, _, _, cx| this.submit_review_words(cx))),
                    );
                } else if done && !card.text.trim().is_empty() {
                    let label = if card.target == Target::Body && card.input.trim().is_empty() {
                        t!("ai-review-insert")
                    } else {
                        t!("ai-review-replace")
                    };
                    buttons = buttons.child(
                        small("ai-review-apply", ButtonKind::Primary, label)
                            .tooltip(tip(t.dark, t!("ai-review-apply-tip"), "↵"))
                            .on_click(cx.listener(|this, _, _, cx| this.review_apply(cx))),
                    );
                }
                if running {
                    buttons = buttons.child(
                        small(
                            "ai-review-stop",
                            ButtonKind::Secondary,
                            t!("ai-review-stop"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.review_stop(cx))),
                    );
                    if waits {
                        buttons = buttons.child(thinking());
                    }
                } else if !(done && card.replies()) {
                    buttons = buttons.child(
                        small(
                            "ai-review-again",
                            ButtonKind::Secondary,
                            t!("ai-card-again"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.run_review(cx))),
                    );
                }
                if done && card.cut {
                    buttons = buttons.child(
                        small(
                            "ai-review-change-limit",
                            ButtonKind::Secondary,
                            t!("ai-limit-change"),
                        )
                        .on_click(
                            cx.listener(|this, _, _, cx| this.open_ai_settings_from_composer(cx)),
                        ),
                    );
                }
                if set_up {
                    buttons = buttons.child(
                        small(
                            "ai-review-settings",
                            ButtonKind::Secondary,
                            t!("ai-card-open-settings"),
                        )
                        .on_click(
                            cx.listener(|this, _, _, cx| this.open_ai_settings_from_composer(cx)),
                        ),
                    );
                }
                buttons = buttons.child(
                    small(
                        "ai-review-discard",
                        ButtonKind::Ghost,
                        t!("ai-review-discard"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.review_discard(cx);
                    })),
                );
                column.child(buttons).into_any_element()
            }
        };
        let inner = div().flex().flex_col().gap(dp(10.)).child(head).child(body);
        Some(
            div()
                .id("ai-review")
                // For a screen reader, a group named by what it does, its source after.
                .role(gpui::Role::Group)
                .aria_label(title.clone())
                .when(!card.source.is_empty(), |d| {
                    d.aria_description(SharedString::from(card.source.clone()))
                })
                .accessibility_id("ai-review")
                .track_focus(&card.focus)
                // Return does the card's first button: Continue on the notice, else
                // Replace; the field takes its own. Under the composer Return is bound to
                // nothing, so the key comes here; where it is the app's Confirm, that
                // action does it. Esc discards.
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    let words = this
                        .compose
                        .as_ref()
                        .and_then(|c| c.ai.card.as_ref())
                        .and_then(|c| c.field.as_ref())
                        .is_some_and(|(input, _)| {
                            input.read(cx).focus_handle(cx).is_focused(window)
                        });
                    if event.keystroke.key == "enter"
                        && !event.keystroke.modifiers.modified()
                        && !words
                    {
                        cx.stop_propagation();
                        this.review_confirm(cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &Confirm, _, cx| this.review_confirm(cx)))
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| {
                    this.review_discard(cx);
                }))
                .child(review_frame(t, inner))
                .into_any_element(),
        )
    }
}

/// The card's line beside its title: where it runs, and how many of the user's emails it
/// was written like.
fn card_source(source: &str, voice: usize) -> SharedString {
    if voice == 0 {
        return source.to_string().into();
    }
    format!("{source} · {}", t!("ai-card-voice", count = voice)).into()
}

/// A field for the user's words on the card of the message numbered `serial`, sent with
/// Return.
fn words_field(
    placeholder: &str,
    serial: u64,
    t: &Theme,
    cx: &mut Context<Nimbra>,
) -> (Entity<crate::input::TextInput>, gpui::Subscription) {
    let input = cx.new(|cx| crate::input::TextInput::new(cx, placeholder, t.faint, t.violet));
    let subscription = cx.subscribe(
        &input,
        move |this, _, event: &crate::input::InputEvent, cx| {
            if matches!(event, crate::input::InputEvent::Enter) {
                this.on_serial(serial, cx, |this, cx| this.submit_review_words(cx));
            }
            // The card's button follows whether something is typed.
            if matches!(event, crate::input::InputEvent::Changed) {
                cx.notify();
            }
        },
    );
    (input, subscription)
}

/// The box around that field.
fn words_box(input: &Entity<crate::input::TextInput>, t: &Theme) -> Div {
    div()
        .px(dp(10.))
        .py(dp(6.))
        .rounded(dp(8.))
        .border_1()
        .border_color(t.border_strong)
        .bg(t.surface)
        .child(input.clone())
}

/// The composer's writing help frame.
fn review_frame(t: &Theme, inner: Div) -> Div {
    div()
        .p(dp(1.))
        .rounded(dp(12.))
        .bg(gradient(
            100.,
            c(crate::theme::primary().0, 0.75),
            c(0xffb86b, 0.3),
        ))
        .child(
            // The same room on every side.
            div().p(dp(14.)).rounded(dp(11.)).bg(t.raised).child(inner),
        )
}

/// The answer as plain text: each line its own, more room between paragraphs. At the size
/// of the message it goes into (`editor.html`: 15px, 1.6 lines), its blanks lit.
fn answer_text(text: &str, t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(dp(6.))
        .text_size(dp(15.))
        .line_height(dp(24.))
        .text_color(t.text)
        .children(
            text.split("\n\n")
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(|p| {
                    div().flex().flex_col().children(p.lines().map(|line| {
                        let line = line.trim_end();
                        let lit = gpui::HighlightStyle {
                            background_color: Some(t.amber.opacity(0.2)),
                            ..Default::default()
                        };
                        let blanks = prompt::blanks(line).into_iter().map(|at| (at, lit));
                        div().child(StyledText::new(line.to_string()).with_highlights(blanks))
                    }))
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_only_when_replying() {
        let at_once = AiChoice::Run(Action::Reply {
            intent: String::new(),
        });
        for written in [false, true] {
            assert!(!compose_choices(false, written).contains(&at_once));
            let reply = compose_choices(true, written);
            assert_eq!(reply[0], at_once, "it asks for nothing first");
        }
    }

    #[test]
    fn an_empty_message_is_written_and_a_started_one_is_changed() {
        let write = AiChoice::Ask(AskFor::Write);
        let change = AiChoice::Ask(AskFor::Ask);
        assert_eq!(compose_choices(false, false), std::slice::from_ref(&write));
        let started = compose_choices(false, true);
        assert_eq!(started[0], change);
        assert!(!started.contains(&write));
        assert!(started.contains(&AiChoice::Run(Action::Improve)));
        assert!(started.contains(&AiChoice::Page(AiPage::Tone)));
        assert!(started.contains(&AiChoice::Page(AiPage::Translate(TranslateFor::Draft))));
    }

    #[test]
    fn tones_are_all_four() {
        let tones = tone_choices();
        assert_eq!(tones.len(), 4);
        assert_eq!(tones[1], AiChoice::Run(Action::Tone(Tone::MoreFormal)));
    }

    #[test]
    fn languages_put_the_last_one_first_and_end_with_another() {
        let list = language_choices("Shqip", TranslateFor::Draft);
        assert_eq!(
            list[0],
            AiChoice::Run(Action::Translate {
                language: "Shqip".into()
            })
        );
        assert_eq!(list.len(), Language::ALL.len() + 1, "no duplicate of Shqip");
        assert_eq!(list.last(), Some(&AiChoice::Typed(TranslateFor::Draft)));
        // A language not in the app's list still goes first.
        let other = language_choices("Klingon", TranslateFor::Message);
        assert_eq!(other[0], AiChoice::TranslateMessage("Klingon".into()));
        assert_eq!(other.len(), Language::ALL.len() + 2);
        // None used yet: the app's order.
        let fresh = language_choices("", TranslateFor::Draft);
        assert_eq!(
            fresh[0],
            AiChoice::Run(Action::Translate {
                language: Language::ALL[0].label().into()
            })
        );
    }

    #[test]
    fn words_make_the_action() {
        assert_eq!(asked(AskFor::Write, "   "), None);
        assert_eq!(
            asked(AskFor::Ask, " make it a list "),
            Some(Action::Ask {
                instruction: "make it a list".into()
            })
        );
    }

    #[test]
    fn a_typed_language_is_one_short_line() {
        assert_eq!(typed_language("  \n "), None);
        assert_eq!(
            typed_language(" Swiss\n  German "),
            Some("Swiss German".into())
        );
        let long = "x".repeat(200);
        assert_eq!(typed_language(&long).unwrap().chars().count(), 60);
        // Cut at a character, never inside one.
        let wide = "ë".repeat(100);
        assert_eq!(typed_language(&wide), Some("ë".repeat(60)));
    }

    #[test]
    fn the_search_finds_languages_by_either_name_without_accents() {
        let fold = super::labels::search_fold;
        assert!(fold("Français").contains(&fold("francais")));
        assert!(fold("Čeština").contains(&fold("CESTINA")));
        assert_eq!(fold(" Română "), "romana");
        assert!(
            Language::ALL
                .iter()
                .any(|l| fold(l.english()).contains("albanian"))
        );
    }

    #[test]
    fn selection_or_whole_message() {
        let formal = Action::Tone(Tone::MoreFormal);
        assert_eq!(target(&formal, "a sentence"), Target::Selection);
        assert_eq!(target(&formal, "  \n "), Target::Body);
        // Writing and replying always make the whole message.
        let reply = Action::Reply {
            intent: String::new(),
        };
        assert_eq!(target(&reply, "a sentence"), Target::Body);
        let write = Action::Write {
            instruction: "x".into(),
        };
        assert_eq!(target(&write, "a sentence"), Target::Body);
    }
}

/// Writing help in the composer, answered by a model server on this machine.
#[cfg(test)]
mod window_tests {
    use super::*;
    use crate::ai::loopback::{Answer, LocalAi, Loopback};
    use crate::app::app_tests::{signed_in, write_new};
    use nimbra_core::testing::Fake;

    /// The card's state and answer so far, once `done` says so (the provider answers on a
    /// thread of its own).
    fn card_when(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        done: impl Fn(&ReviewState, &str) -> bool,
    ) -> String {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            cx.run_until_parked();
            let seen = nimbra.read_with(cx, |nimbra, _| {
                let card = nimbra.compose.as_ref()?.ai.card.as_ref()?;
                done(&card.state, &card.text).then(|| card.text.clone())
            });
            if let Some(text) = seen {
                return text;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the card never got there"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    fn typed(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
        // Rich editors report the replacement through the editor event queue.
        cx.run_until_parked();
        nimbra.update(cx, |nimbra, cx| nimbra.compose.as_ref().unwrap().typed(cx))
    }

    fn review(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, action: Action) {
        nimbra.update(cx, |nimbra, cx| nimbra.start_review(action, cx));
    }

    #[test]
    fn the_menu_follows_what_is_in_the_message() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        write_new(cx, "mira@example.com", "Lunch", "");
        let first = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
            nimbra.update(cx, |n, cx| {
                n.ai_menu_items(AiPage::Compose, &Theme::dark(), cx);
                n.ai_choices[0].clone()
            })
        };
        assert_eq!(first(&nimbra, cx), AiChoice::Ask(AskFor::Write));
        nimbra.update(cx, |n, cx| n.close_compose(cx));
        write_new(cx, "mira@example.com", "Lunch", "hi there");
        assert_eq!(first(&nimbra, cx), AiChoice::Ask(AskFor::Ask));
    }

    #[test]
    fn an_improved_text_streams_in_and_replaces_the_message() {
        let server = Loopback::start(|_| Answer::Stream(vec!["Hello".into(), " there.".into()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(cx, "mira@example.com", "Lunch", "hi there");
        review(&nimbra, cx, Action::Improve);
        let answer = card_when(&nimbra, cx, |state, _| matches!(state, ReviewState::Done));
        assert_eq!(answer, "Hello there.");
        assert!(
            server.asked()[0].body.contains("hi there"),
            "the message was asked about"
        );
        nimbra.update(cx, |nimbra, cx| nimbra.review_apply(cx));
        assert_eq!(typed(&nimbra, cx), "Hello there.");
        assert!(nimbra.read_with(cx, |nimbra, _| {
            nimbra.compose.as_ref().unwrap().ai.card.is_none()
        }));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn grammar_is_fixed_in_the_message_with_nimbras_own_editor() {
        let server = Loopback::start(|_| Answer::Stream(vec!["Hello".into(), " there.".into()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(cx, "mira@example.com", "Lunch", "helo there");
        assert!(nimbra.read_with(cx, |nimbra, _| {
            nimbra.editor.as_ref().is_some_and(|e| e.is_native())
        }));
        review(&nimbra, cx, Action::FixGrammar);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while typed(&nimbra, cx) != "Hello there." {
            assert!(std::time::Instant::now() < deadline, "never corrected");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(server.asked()[0].body.contains("helo there"));
        assert!(nimbra.read_with(cx, |nimbra, _| {
            nimbra.compose.as_ref().unwrap().ai.card.is_none()
        }));
        // Drawn with its bar, whose main button has the keys: Return accepts, and adds no line.
        cx.simulate_keystrokes("enter");
        assert_eq!(typed(&nimbra, cx), "Hello there.");
        cx.simulate_input("!");
        assert!(typed(&nimbra, cx).contains('!'));
        // Escape instead takes them back: here, of the message as it is now.
        cx.simulate_keystrokes("ctrl-z ctrl-z");
        assert_eq!(typed(&nimbra, cx), "helo there");
    }

    #[test]
    fn stopped_what_came_so_far_stays_on_the_card_and_the_message_is_left_alone() {
        let server = Loopback::start(|_| Answer::Hang(vec!["Hel".into()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(cx, "mira@example.com", "Lunch", "hi there");
        review(&nimbra, cx, Action::Improve);
        card_when(&nimbra, cx, |state, text| {
            matches!(state, ReviewState::Running(_)) && text == "Hel"
        });
        nimbra.update(cx, |nimbra, cx| nimbra.review_stop(cx));
        let kept = card_when(&nimbra, cx, |state, _| {
            matches!(state, ReviewState::Failed(AiError::Cancelled))
        });
        assert_eq!(kept, "Hel");
        nimbra.update(cx, |nimbra, cx| nimbra.review_apply(cx));
        assert_eq!(
            typed(&nimbra, cx),
            "hi there",
            "a stopped answer is not put in"
        );
    }

    #[test]
    fn an_answer_cut_at_the_limit_says_so_and_can_still_be_put_in() {
        let part = r#"data: {"choices":[{"delta":{"content":"Szia Mandro!"}}]}"#;
        let length = r#"data: {"choices":[{"delta":{},"finish_reason":"length"}]}"#;
        let server = Loopback::start(move |_| {
            Answer::Lines(vec![part.into(), length.into(), "data: [DONE]".into()])
        });
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(
            cx,
            "mira@example.com",
            "Lunch",
            "Hi Mandro, no need to apologize.",
        );
        let language = "Hungarian".to_string();
        review(&nimbra, cx, Action::Translate { language });
        let answer = card_when(&nimbra, cx, |state, _| matches!(state, ReviewState::Done));
        assert_eq!(answer, "Szia Mandro!");
        assert!(nimbra.read_with(cx, |nimbra, _| {
            nimbra
                .compose
                .as_ref()
                .unwrap()
                .ai
                .card
                .as_ref()
                .unwrap()
                .cut
        }));
        let body: serde_json::Value = serde_json::from_str(&server.asked()[0].body).unwrap();
        assert_eq!(
            body["max_tokens"],
            ai_settings::DEFAULT_LIMIT,
            "the limit is asked for"
        );
        nimbra.update(cx, |nimbra, cx| nimbra.review_apply(cx));
        assert_eq!(typed(&nimbra, cx), "Szia Mandro!");
    }

    #[test]
    fn discarded_the_card_goes_and_the_message_is_as_it_was() {
        let server = Loopback::start(|_| Answer::Stream(vec!["Hello there.".into()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(cx, "mira@example.com", "Lunch", "hi there");
        review(&nimbra, cx, Action::Improve);
        card_when(&nimbra, cx, |state, _| matches!(state, ReviewState::Done));
        assert!(nimbra.update(cx, |nimbra, cx| nimbra.review_discard(cx)));
        assert_eq!(typed(&nimbra, cx), "hi there");
        assert!(nimbra.read_with(cx, |nimbra, _| {
            nimbra.compose.as_ref().unwrap().ai.card.is_none()
        }));
    }

    #[test]
    fn written_like_the_users_emails_only_when_that_is_on() {
        let server = Loopback::start(|_| Answer::Stream(vec!["yes for monday".into()]));
        let mut app = gpui::TestAppContext::single();
        let fake = Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let _ai = LocalAi::on(&server);
        let db = nimbra.read_with(cx, |nimbra, _| nimbra.db_of(&nimbra.account_id).unwrap());
        voice::keep_sent(
            &fake,
            &db,
            View::Sent,
            &[
                ("mira@example.com", "hey Mira,\n\nlooking tomorrow"),
                ("jonah@example.com", "2pm works"),
                ("ana@example.com", "not sold on v2"),
            ],
        );
        write_new(cx, "mira@example.com", "Lunch", "");
        let write = || Action::Write {
            instruction: "yes, monday".into(),
        };
        let shown = |cx: &mut gpui::VisualTestContext| {
            nimbra.read_with(cx, |nimbra, _| {
                nimbra
                    .compose
                    .as_ref()
                    .unwrap()
                    .ai
                    .card
                    .as_ref()
                    .unwrap()
                    .voice
            })
        };

        review(&nimbra, cx, write());
        card_when(&nimbra, cx, |state, _| matches!(state, ReviewState::Done));
        assert!(!server.asked()[0].body.contains("looking tomorrow"));
        assert_eq!(shown(cx), 0);

        ai_settings::change(|s| s.voice = true);
        review(&nimbra, cx, write());
        let answer = card_when(&nimbra, cx, |state, _| matches!(state, ReviewState::Done));
        assert_eq!(answer, "yes for monday");
        let asked = &server.asked()[1].body;
        assert!(asked.contains("(to the person this email is for)\\nhey Mira,"));
        assert!(asked.contains("not sold on v2"));
        assert_eq!(shown(cx), 3);
        // Their words go, never who they were sent to or what they were about.
        for address in ["mira@example.com", "jonah@example.com", "ana@example.com"] {
            assert!(!asked.contains(address), "{address}");
        }
        let kept = db.page(View::Sent, None, None, 10).expect("Sent").rows;
        assert_eq!(kept.len(), 3);
        for row in &kept {
            assert!(row.subject.starts_with("Subject sent"));
            assert!(!asked.contains(&row.subject), "{}", row.subject);
        }
    }

    #[test]
    fn a_reply_is_written_at_once_then_takes_another_direction_or_a_change() {
        use crate::app::a11y_tests::{A11yTree, press, screen_reader_on};
        let server = Loopback::start(|_| {
            Answer::Stream(vec![
                "Hi,\n\nThursday: [yes or no].\nOPT".into(),
                "IONS: Yes for Thursday | Another day".into(),
            ])
        });
        let fake = Fake::new("me@example.com");
        fake.add_message(
            "t1",
            "m1",
            &["INBOX"],
            crate::app::composer::now_ms() - 60_000,
        );
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let _ai = LocalAi::on(&server);
        nimbra.update(cx, |n, cx| {
            let account = n.account_id.clone();
            assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
        cx.run_until_parked();
        screen_reader_on(cx);

        // Picked in the menu, it asks for nothing first.
        nimbra.update(cx, |n, cx| {
            n.ai_choices = compose_choices(true, false);
            n.ai_menu_choice(0, cx);
        });
        let done = |state: &ReviewState, _: &str| matches!(state, ReviewState::Done);
        let first = "Hi,\n\nThursday: [yes or no].";
        assert_eq!(card_when(&nimbra, cx, done), first);
        assert_eq!(typed(&nimbra, cx), "", "nothing goes in by itself");

        // A direction from the mail writes it again, and stays picked.
        let option = A11yTree::of(cx).expect("Button", "Yes for Thursday");
        press(cx, &option);
        card_when(&nimbra, cx, done);
        let asked = &server.asked()[1].body;
        assert!(asked.contains("Yes for Thursday") && !asked.contains("OPTIONS:"));
        A11yTree::of(cx).expect("Button", "Another day");

        // Words in the field change the reply shown: while some are typed, the button asks
        // for that instead of putting the reply in.
        nimbra.update(cx, |n, cx| {
            let card = n.compose.as_ref().unwrap().ai.card.as_ref().unwrap();
            let input = card.field.as_ref().expect("a field").0.clone();
            n.pending_focus = Some(input.read(cx).focus_handle(cx));
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_input("shorter");
        cx.run_until_parked();
        let tree = A11yTree::of(cx);
        assert!(!tree.dump().contains("\"Insert\""), "{}", tree.dump());
        press(cx, &tree.expect("Button", "Go"));
        card_when(&nimbra, cx, done);
        cx.run_until_parked();
        A11yTree::of(cx).expect("Button", "Insert");
        let asked = &server.asked()[2].body;
        assert!(asked.contains("shorter") && asked.contains("DRAFT SO FAR"));
        assert!(asked.contains("Thursday: [yes or no]."));

        nimbra.update(cx, |n, cx| n.review_apply(cx));
        assert_eq!(typed(&nimbra, cx), first, "never the line of directions");
    }

    #[test]
    fn a_refusal_shows_as_its_error() {
        let server = Loopback::start(|_| Answer::Status(401));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(cx, "mira@example.com", "Lunch", "hi there");
        review(&nimbra, cx, Action::Improve);
        card_when(&nimbra, cx, |state, _| {
            matches!(state, ReviewState::Failed(AiError::Unauthorized))
        });
        assert_eq!(typed(&nimbra, cx), "hi there");
    }

    #[test]
    fn with_nothing_written_nothing_is_sent_to_change() {
        let server = Loopback::start(|_| Answer::Stream(vec!["Hello".into()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(cx, "mira@example.com", "Lunch", "");
        review(&nimbra, cx, Action::Improve);
        card_when(&nimbra, cx, |state, _| matches!(state, ReviewState::Empty));
        assert!(server.asked().is_empty());
    }

    #[test]
    fn a_translation_remembers_its_language() {
        let server = Loopback::start(|_| Answer::Stream(vec!["Hallo".into()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        write_new(cx, "mira@example.com", "Lunch", "hi there");
        let language = "German".to_string();
        review(&nimbra, cx, Action::Translate { language });
        card_when(&nimbra, cx, |state, _| matches!(state, ReviewState::Done));
        assert_eq!(ai_settings::load().last_language, "German");
    }
}

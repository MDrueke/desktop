//! An assistant asks to set something up (`mcp::setup`): a smart mailbox, or one of the
//! settings. It is shown in the sheet, and only a yes does it.

use super::*;
use crate::mcp::setup::Knob;
use crate::mcp::{Setup, SetupAsked};
use crate::smart_mailboxes::SmartMailbox;
use nimbra_core::settings::{MarkRead, TextSize, ThemeChoice};

/// What an assistant asks to set up, as the sheet shows it.
pub(crate) struct AssistantSetup {
    pub(crate) client: String,
    pub(crate) what: Setup,
    /// When the assistant stops waiting: a yes after it does nothing.
    pub(crate) until: std::time::Instant,
    pub(crate) answer: Answer<bool>,
}

impl Knob {
    /// As Settings calls it.
    fn name(self) -> SharedString {
        match self {
            Knob::Theme => t!("settings-theme"),
            Knob::DarkEmails => t!("settings-dark-emails"),
            Knob::TextSize => t!("settings-text-size"),
            Knob::Conversations => t!("settings-conversations"),
            Knob::NewestFirst => t!("settings-newest-first"),
            Knob::SubjectOwnLine => t!("settings-subject-own-line"),
            Knob::MarkRead => t!("settings-mark-read"),
            Knob::AttachmentsAbove => t!("settings-attachments"),
            Knob::SpaceNextUnread => t!("settings-space-next-unread"),
            Knob::QuoteReplies => t!("settings-quote"),
            Knob::DoneAfterAnswer => t!("settings-done-after-answer"),
            Knob::ComposeInWindow => t!("settings-compose-in-window"),
        }
    }

    /// Its value at `at` of `values`, as Settings calls it.
    fn value(self, at: usize) -> SharedString {
        match (self, at) {
            (Knob::Theme, 0) => t!("settings-theme-system"),
            (Knob::Theme, 1) => t!("settings-theme-light"),
            (Knob::Theme, _) => t!("settings-theme-dark"),
            (Knob::TextSize, at) => text_size::size_name(size_at(at)),
            (Knob::MarkRead, 0) => t!("settings-mark-read-opened"),
            (Knob::MarkRead, 1) => t!("settings-mark-read-after", n = 2),
            (Knob::MarkRead, _) => t!("settings-mark-read-manually"),
            (Knob::AttachmentsAbove, 0) => t!("settings-attachments-below"),
            (Knob::AttachmentsAbove, _) => t!("settings-attachments-above"),
            (_, 0) => t!("app-assistant-setting-off"),
            _ => t!("app-assistant-setting-on"),
        }
    }
}

fn size_at(at: usize) -> TextSize {
    TextSize::ALL.get(at).copied().unwrap_or(TextSize::Default)
}

impl AssistantSetup {
    /// Nothing is lost by it: the accent's button.
    pub(super) fn is_primary(&self) -> bool {
        !matches!(self.what, Setup::DeleteMailbox(_))
    }

    /// The question's title, what it says under it, and its yes.
    pub(super) fn words(&self) -> (SharedString, SharedString, SharedString) {
        let name = short(&assistant_name(&self.client), 30);
        match &self.what {
            Setup::AddMailbox(_) => (
                t!("app-assistant-smart-title", name = &name),
                t!("app-assistant-smart-body", name = &name),
                t!("app-assistant-smart-add"),
            ),
            Setup::ChangeMailbox { was, .. } => (
                t!("app-assistant-smart-change-title", name = &name),
                t!(
                    "app-assistant-smart-change-body",
                    name = &name,
                    mailbox = short(was, 60)
                ),
                t!("app-assistant-change"),
            ),
            Setup::DeleteMailbox(_) => (
                t!("app-assistant-smart-delete-title", name = &name),
                t!("app-assistant-smart-delete-body", name = &name),
                t!("smart-delete"),
            ),
            Setup::Settings(changes) => (
                t!(
                    "app-assistant-settings-title",
                    name = &name,
                    n = changes.len()
                ),
                t!(
                    "app-assistant-settings-body",
                    name = &name,
                    n = changes.len()
                ),
                t!("app-assistant-change"),
            ),
            Setup::Setting { .. } => (
                t!("app-assistant-setting-title", name = &name),
                t!("app-assistant-setting-body", name = &name),
                t!("app-assistant-change"),
            ),
        }
    }

    /// Each part of what is asked, under its heading.
    fn parts(&self) -> Vec<(SharedString, String)> {
        match &self.what {
            Setup::AddMailbox(mailbox)
            | Setup::ChangeMailbox { to: mailbox, .. }
            | Setup::DeleteMailbox(mailbox) => mailbox_parts(mailbox),
            Setup::Setting { knob, from, to } => vec![
                (t!("app-assistant-setting"), knob.name().to_string()),
                (t!("app-assistant-setting-now"), knob.value(*from).into()),
                (t!("app-assistant-setting-then"), knob.value(*to).into()),
            ],
            Setup::Settings(changes) => changes
                .iter()
                .map(|change| (change.name(), change.values().into()))
                .collect(),
        }
    }

    pub(super) fn details(&self, t: &Theme) -> impl IntoElement {
        let part = |(label, value): (SharedString, String)| {
            div()
                .flex()
                .flex_col()
                .gap(dp(2.))
                .child(div().text_color(t.text3).child(label))
                .child(div().text_color(t.text).whitespace_normal().child(value))
        };
        div()
            .id("assistant-setup")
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
            .children(self.parts().into_iter().map(part))
    }
}

/// A smart mailbox in words, as its own sheet has them.
fn mailbox_parts(mailbox: &SmartMailbox) -> Vec<(SharedString, String)> {
    let how = if mailbox.any {
        t!("smart-any")
    } else {
        t!("smart-all")
    };
    let heading = format!(
        "{} {how} {}",
        t!("smart-match-before"),
        t!("smart-match-after")
    );
    let conditions: Vec<String> = (mailbox.conditions.iter())
        .map(smart_mailbox_sheet::condition_words)
        .collect();
    let mut parts = vec![
        (t!("smart-name"), mailbox.name.clone()),
        (heading.into(), conditions.join("\n")),
    ];
    let also: Vec<String> = [
        (mailbox.trash, t!("smart-include-trash")),
        (mailbox.sent, t!("smart-include-sent")),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, words)| words.to_string())
    .collect();
    if !also.is_empty() {
        parts.push((t!("app-assistant-smart-also"), also.join("\n")));
    }
    parts
}

impl Nimbra {
    /// Shows what an assistant asks to set up. One question at a time, as for a filter, and
    /// never in the sample mail.
    pub(super) fn ask_about_setup_for_assistant(
        &mut self,
        asked: SetupAsked,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo() || self.asking(cx) {
            let _ = asked.answer.send(false);
            return;
        }
        if asked.answer.is_canceled() || std::time::Instant::now() >= asked.until {
            return;
        }
        let setup = Arc::new(AssistantSetup {
            client: asked.client,
            what: asked.what,
            until: asked.until,
            answer: Answer::new(asked.answer),
        });
        let (answer, until) = (setup.answer.clone(), setup.until);
        // Not held on to: closing the sheet drops the question, which is its no.
        let asked = Arc::downgrade(&setup);
        self.ask_in_sheet(Ask::SetupForAssistant(setup));
        self.close_unanswered(
            answer,
            until,
            move |this, _| {
                let still = matches!(&this.confirm, Some(Ask::SetupForAssistant(shown))
                    if std::ptr::eq(Arc::as_ptr(shown), asked.as_ptr()));
                if still {
                    this.confirm = None;
                }
            },
            cx,
        );
        // Nimbra may be behind the assistant's window, or Settings in front of the sheet's.
        cx.activate(true);
        cx.defer(crate::show_main_window);
        cx.notify();
    }

    /// The user's yes. A smart mailbox is the server's to keep; a setting is changed here, as
    /// Settings would.
    pub(super) fn set_up_for_assistant(&mut self, asked: &AssistantSetup, cx: &mut Context<Self>) {
        // What it may do can have changed while the question was open.
        let allowed = crate::mcp::setup::may_set_up(&asked.client);
        if !allowed || !asked.answer.wanted(asked.until) {
            return;
        }
        match &asked.what {
            Setup::Setting { knob, to, .. } => self.turn_knob(*knob, *to, cx),
            Setup::Settings(changes) => {
                // Not done is no yes to the assistant.
                if !self.change_settings_for_assistant(changes, cx) {
                    return;
                }
            }
            _ => {}
        }
        asked.answer.give(true);
    }

    fn turn_knob(&mut self, knob: Knob, to: usize, cx: &mut Context<Self>) {
        let on = to == 1;
        let settings = &mut self.settings;
        match knob {
            // Those that do more than keep a value.
            Knob::Theme => {
                let themes = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];
                return self.set_theme(themes[to.min(2)], cx);
            }
            Knob::TextSize => return self.set_text_size(size_at(to), cx),
            Knob::Conversations => return self.set_conversations(on, cx),
            Knob::MarkRead => {
                settings.mark_read = [MarkRead::Open, MarkRead::Delay, MarkRead::Never][to.min(2)];
            }
            Knob::DarkEmails => settings.dark_emails = on,
            Knob::NewestFirst => settings.newest_first = on,
            Knob::SubjectOwnLine => settings.subject_own_line = on,
            Knob::AttachmentsAbove => settings.attachments_above = on,
            Knob::SpaceNextUnread => settings.space_next_unread = on,
            Knob::QuoteReplies => settings.quote_replies = on,
            Knob::DoneAfterAnswer => settings.done_after_answer = on,
            Knob::ComposeInWindow => settings.compose_in_window = on,
        }
        self.save_settings(cx);
        cx.notify();
    }
}

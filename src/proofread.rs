//! Writing help's Fix grammar, in the message itself: the page holds the message still under
//! a passing light while the model reads it, then only the words that changed are changed
//! there, marked, to accept or reject (`editor.html`). Its bold, links and pictures stay, as
//! the model's text never takes the message's place. Without the web editor it is on the
//! card, as the other actions are (`ai_compose.rs`).

use super::*;
use crate::ai::{
    self, StopOnDrop, Update,
    actions::Action,
    changes::{self, Change},
    model::AiError,
    prompt::{self, Job},
    settings as ai_settings,
};
use crate::editor::ProofreadAsks;

/// Each one's number, so an answer to one that was replaced is dropped.
static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A request on its way.
pub(super) struct Proofread {
    run: u64,
    _stop: StopOnDrop,
}

/// How a proofread ended.
#[derive(Debug, PartialEq)]
enum Ended {
    Changes(Vec<Change>),
    /// Stopped at the limit (Settings › AI): the rest of the message would read as removed.
    Cut,
    Failed(AiError),
}

/// What the model's whole `answer` changes in the `text` it was given.
fn outcome(text: &str, answer: &str) -> Ended {
    let answer = prompt::tidy(answer);
    if answer.is_empty() {
        return Ended::Failed(AiError::BadAnswer);
    }
    match changes::changes(text, &answer) {
        Some(changes) => Ended::Changes(changes),
        None => Ended::Failed(AiError::TooLong),
    }
}

impl Nimbra {
    /// Starts one in the message, in place of the card. False where there is no web editor,
    /// or the app's own one writes.
    pub(super) fn proofread(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(composer) = self.compose.as_mut().filter(|c| c.rich) else {
            return false;
        };
        let Some(editor) = &self.editor else {
            return false;
        };
        // The app's own editor marks no changes in the text: the card shows the answer.
        #[cfg(target_os = "linux")]
        if !editor.proofreads() {
            return false;
        }
        composer.ai.card = None;
        composer.ai.proofread = None;
        editor.proofread(false);
        // Return accepts, there.
        self.back_to_message(cx);
        cx.notify();
        true
    }

    /// What the page asks for during a proofread.
    pub(super) fn proofread_asks(&mut self, asks: ProofreadAsks, cx: &mut Context<Self>) {
        match asks {
            ProofreadAsks::Read(text) => self.proofread_text(text, cx),
            ProofreadAsks::Stop => {
                if let Some(composer) = self.compose.as_mut() {
                    composer.ai.proofread = None;
                }
            }
            // Another provider since: its notice first.
            ProofreadAsks::Again if ai_settings::load().needs_notice_for(&Action::FixGrammar) => {
                self.start_review(Action::FixGrammar, cx);
            }
            ProofreadAsks::Again => {
                if let Some(editor) = &self.editor {
                    editor.proofread(true);
                }
            }
            ProofreadAsks::Settings => self.open_ai_settings_from_composer(cx),
        }
    }

    /// Sends `text` to the model.
    fn proofread_text(&mut self, text: String, cx: &mut Context<Self>) {
        let settings = ai_settings::load();
        // Turned off, or another provider chosen, since it was asked for: nothing goes
        // anywhere without the user's yes to it.
        if !settings.ready() || settings.needs_notice_for(&Action::FixGrammar) {
            self.proofread_ended(Ended::Failed(AiError::NotSetUp));
            return;
        }
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let serial = composer.serial;
        let job = Job {
            text: text.clone(),
            budget: settings.budget(),
            ..Default::default()
        };
        let mut running = ai::start(Action::FixGrammar, job, settings);
        let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        composer.ai.proofread = Some(Proofread {
            run,
            _stop: StopOnDrop(running.cancel.clone()),
        });
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            let mut answer = String::new();
            let ended = loop {
                match running.updates.next().await {
                    Some(Update::Voice(_)) => {}
                    Some(Update::Text(more)) => answer.push_str(&more),
                    Some(Update::Done) => break outcome(&text, &answer),
                    Some(Update::Cut) => break Ended::Cut,
                    Some(Update::Failed(e)) => break Ended::Failed(e),
                    None => return,
                }
            };
            this.update(cx, |this, cx| {
                this.on_serial(serial, cx, |this, _| {
                    let current = this
                        .compose
                        .as_mut()
                        .is_some_and(|c| c.ai.proofread.take_if(|p| p.run == run).is_some());
                    if current {
                        this.proofread_ended(ended);
                    }
                });
            })
            .ok();
        })
        .detach();
    }

    fn proofread_ended(&self, ended: Ended) {
        let Some(editor) = &self.editor else {
            return;
        };
        match ended {
            Ended::Changes(changes) => {
                let counts = (0..=changes.len())
                    .map(|count| t!("ai-fix-count", count = count).to_string())
                    .collect();
                editor.proofread_done(&changes, counts);
            }
            Ended::Cut => {
                let limit = crate::i18n::number(u64::from(ai_settings::load().answer_limit()));
                editor.proofread_says(
                    &t!("ai-limit-reached", limit = limit),
                    vec![("settings", t!("ai-limit-change").to_string())],
                );
            }
            Ended::Failed(e) => {
                let mut buttons = vec![("again", t!("ai-card-again").to_string())];
                if e.set_up() {
                    buttons.push(("settings", t!("ai-card-open-settings").to_string()));
                }
                editor.proofread_says(&settings_window::settings_ai::error_text(e), buttons);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_becomes_changes() {
        let Ended::Changes(changes) = outcome("un chein", "```\nun chien\n```") else {
            panic!("changes");
        };
        assert_eq!(changes.len(), 1);
        assert_eq!(outcome("un chien", "un chien"), Ended::Changes(Vec::new()));
        // Nothing back never empties the message.
        assert_eq!(
            outcome("un chien", " \n"),
            Ended::Failed(AiError::BadAnswer)
        );
    }
}

//! Writing help that changes the message, in the message itself: the page holds it still under
//! a passing light while the model reads it, then only what changed is changed there, marked,
//! to accept or reject (`editor.html`, and for Fix grammar `rich_editor/view/fix.rs` in the
//! app's own editor). Its bold, links and pictures stay, as the model's answer never takes
//! the message's place.
//!
//! Fix grammar sends the words alone and corrects letters (`ai::changes`). The others send the
//! formatting with them, and can change it (`ai::rewrite`). Write puts a new message in the
//! same way, and what the user asks for is typed in the same bar. Without the web editor, and in
//! the app's own, they are on the card (`ai_compose.rs`).

use super::ai_compose::{AskFor, asked};
use super::*;
use crate::ai::{
    self, StopOnDrop, Update,
    actions::Action,
    changes::{self, Change},
    model::AiError,
    prompt::{self, Job},
    rewrite::{self, Edit},
    settings as ai_settings,
};
use crate::editor::ProofreadAsks;

/// Each one's number, so an answer to one that was replaced is dropped.
static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A change to the message: on its way, or the last one made.
pub(super) struct Proofread {
    work: Work,
    /// The request, stopped when dropped.
    on_its_way: Option<(u64, StopOnDrop)>,
}

enum Work {
    /// Writing help: a model is asked.
    Help(Action),
    /// The text an assistant suggests (`assistant_suggest.rs`): nothing goes anywhere.
    Suggested(String),
}

/// What the page gave to read.
enum Given {
    Text(String),
    Lines(Vec<rewrite::Line>),
    /// Nothing: the message is written anew.
    New,
}

/// How a proofread ended.
#[derive(Debug, PartialEq)]
enum Ended {
    Changes(Vec<Change>),
    Edits(Vec<Edit>),
    Written(String),
    /// A new message stopped at the limit: what there is of it.
    Unfinished(String),
    /// Stopped at the limit (Settings › AI): the rest of the message would read as removed.
    Cut,
    Failed(AiError),
}

/// Asks the page for what `action` needs, its bar saying what was asked for.
fn start(editor: &crate::editor::EditorView, again: bool, action: &Action) {
    let words = match action {
        Action::Ask { instruction } | Action::Write { instruction } => instruction,
        _ => "",
    };
    let anew = matches!(action, Action::Write { .. });
    editor.proofread(again, *action != Action::FixGrammar, words, anew);
}

/// Whether `editor` is the app's own, which corrects words in the message (Fix grammar) but
/// changes nothing else there yet: the card does the rest.
fn corrects_only(editor: &crate::editor::EditorView) -> bool {
    #[cfg(target_os = "linux")]
    return editor.is_native();
    #[cfg(not(target_os = "linux"))]
    {
        let _ = editor;
        false
    }
}

/// What the model's whole `answer` changes in what it was given for `action`.
fn outcome(action: &Action, given: &Given, answer: &str) -> Ended {
    let answer = prompt::tidy(answer);
    if answer.is_empty() {
        return Ended::Failed(AiError::BadAnswer);
    }
    let text = match given {
        Given::Text(text) => text,
        Given::New => return Ended::Written(answer),
        Given::Lines(lines) => {
            let asked = match action {
                Action::Ask { instruction } => instruction,
                _ => "",
            };
            let in_order = matches!(action, Action::Translate { .. });
            return match rewrite::edits(lines, &answer, asked, in_order) {
                Ok(edits) => Ended::Edits(edits),
                Err(rewrite::Unusable::Nothing) => Ended::Failed(AiError::BadAnswer),
                Err(rewrite::Unusable::TooLong) => Ended::Failed(AiError::TooLong),
            };
        }
    };
    match changes::changes(text, &answer) {
        Some(changes) => Ended::Changes(changes),
        None => Ended::Failed(AiError::TooLong),
    }
}

/// What an assistant's `text` changes in what the page gave. Plain text, so what looks like
/// markup in it is text. The message may have a signature in it, from another mail app, which
/// the assistant wasn't given: that part stays.
fn suggested(given: &Given, text: &str) -> Ended {
    let Given::Lines(lines) = given else {
        return Ended::Written(text.trim().to_string());
    };
    let sign = |line: &str| line.trim_end() == "--";
    let body = |line: &rewrite::Line| {
        let runs = line.runs.iter().map(|run| run.t.as_str());
        !sign(&runs.collect::<String>())
    };
    let own = match text.lines().any(sign) {
        true => lines.len(),
        false => lines.iter().take_while(|line| body(line)).count(),
    };
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    match rewrite::edits(&lines[..own], &escaped, "", false) {
        Ok(edits) => Ended::Edits(edits),
        Err(rewrite::Unusable::Nothing) => Ended::Failed(AiError::BadAnswer),
        Err(rewrite::Unusable::TooLong) => Ended::Failed(AiError::TooLong),
    }
}

/// What an answer that stopped at the limit is good for: a new message is still a start.
fn cut(given: &Given, answer: &str) -> Ended {
    let answer = prompt::tidy(answer);
    if matches!(given, Given::New) && !answer.is_empty() {
        Ended::Unfinished(answer)
    } else {
        Ended::Cut
    }
}

fn limit_reached() -> gpui::SharedString {
    let limit = crate::i18n::number(u64::from(ai_settings::load().answer_limit()));
    t!("ai-limit-reached", limit = limit)
}

impl Nimbra {
    /// Starts `action` in the message, in place of the card. False where its editor can't
    /// (`corrects_only`), or there is none.
    pub(super) fn proofread(&mut self, action: &Action, cx: &mut Context<Self>) -> bool {
        let Some(composer) = self.compose.as_mut().filter(|c| c.rich) else {
            return false;
        };
        let Some(editor) = &self.editor else {
            return false;
        };
        if *action != Action::FixGrammar && corrects_only(editor) {
            return false;
        }
        composer.ai.card = None;
        composer.ai.proofread = Some(Proofread {
            work: Work::Help(action.clone()),
            on_its_way: None,
        });
        start(editor, false, action);
        // Return accepts, there.
        self.back_to_message(cx);
        cx.notify();
        true
    }

    /// Marks the text an assistant suggests in the message, which the page has by now.
    pub(super) fn start_suggestion(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = self.compose.as_mut().filter(|c| c.rich) else {
            return;
        };
        let Some(editor) = &self.editor else {
            return;
        };
        // The editor page is on its way in its place (`Nimbra::page_for_suggestion`).
        if corrects_only(editor) {
            return;
        }
        let Some(text) = composer.ai.suggestion.take() else {
            return;
        };
        composer.ai.card = None;
        composer.ai.asking = None;
        composer.ai.proofread = Some(Proofread {
            work: Work::Suggested(text),
            on_its_way: None,
        });
        // An empty message has no lines to change.
        editor.suggest(composer.text.trim().is_empty());
        cx.notify();
    }

    /// What the page asks for during a proofread.
    pub(super) fn proofread_asks(&mut self, asks: ProofreadAsks, cx: &mut Context<Self>) {
        match asks {
            ProofreadAsks::Read(text) => self.proofread_given(Given::Text(text), cx),
            ProofreadAsks::Lines(lines) => self.proofread_given(Given::Lines(lines), cx),
            ProofreadAsks::New => self.proofread_given(Given::New, cx),
            ProofreadAsks::Words(words) => self.proofread_words(&words, cx),
            ProofreadAsks::Stop => {
                if let Some(composer) = self.compose.as_mut() {
                    composer.ai.proofread = None;
                }
            }
            ProofreadAsks::Again => {
                let Some(action) = self.proofread_action() else {
                    return;
                };
                // Another provider since: its notice first.
                if ai_settings::load().needs_notice_for(&action) {
                    self.start_review(action, cx);
                } else if let Some(editor) = &self.editor {
                    start(editor, true, &action);
                }
            }
            ProofreadAsks::Unmade => self.proofread_ended(Ended::Failed(AiError::BadAnswer)),
            ProofreadAsks::Reviewing(on) => {
                if let Some(composer) = self.compose.as_mut() {
                    composer.ai.reviewing = on;
                }
            }
            ProofreadAsks::Settings => self.open_ai_settings_from_composer(cx),
        }
    }

    /// Whether a change to the message is on its way or waits for a yes, which only this
    /// editor knows how to take back: the composer stays where it is until then, and its bar
    /// says so.
    pub(super) fn review_first(&self) -> bool {
        let reviewing = self
            .compose
            .as_ref()
            .is_some_and(|c| c.rich && c.ai.reviewing);
        match &self.editor {
            Some(editor) if reviewing => {
                editor.proofread_first();
                true
            }
            _ => false,
        }
    }

    /// Whether an assistant's changes wait for a yes in the message, which its bar then says:
    /// sent now, it would leave without them, and not as it is on screen.
    pub(super) fn suggestion_first(&self) -> bool {
        self.suggested_text().is_some() && self.review_first()
    }

    /// Asks for the user's words in the bar, in place of the card. False where its editor
    /// can't (`corrects_only`), or there is none.
    pub(super) fn ask_in_message(&mut self, what: AskFor, cx: &mut Context<Self>) -> bool {
        let Some(composer) = self.compose.as_mut().filter(|c| c.rich) else {
            return false;
        };
        let Some(editor) = &self.editor else {
            return false;
        };
        if corrects_only(editor) {
            return false;
        }
        composer.ai.card = None;
        composer.ai.proofread = None;
        composer.ai.asking = Some(what);
        let (hint, go) = match what {
            AskFor::Write => (t!("ai-ask-write"), t!("ai-action-write")),
            AskFor::Ask => (t!("ai-ask-ask"), t!("ai-action-ask")),
        };
        editor.ask_words(&hint, &go);
        // The page has it in the field.
        self.back_to_message(cx);
        cx.notify();
        true
    }

    /// The words typed in the bar: what they ask for starts, there.
    fn proofread_words(&mut self, words: &str, cx: &mut Context<Self>) {
        let asking = self.compose.as_ref().and_then(|c| c.ai.asking);
        let Some(action) = asking.and_then(|what| asked(what, words)) else {
            return;
        };
        let settings = ai_settings::load();
        // The provider's notice first, on the card; or turned off since.
        if !settings.ready() || settings.needs_notice_for(&action) {
            if let Some(editor) = &self.editor {
                editor.proofread_keep();
            }
            self.start_review(action, cx);
        } else {
            self.proofread(&action, cx);
        }
    }

    fn proofread_action(&self) -> Option<Action> {
        match &self.compose.as_ref()?.ai.proofread.as_ref()?.work {
            Work::Help(action) => Some(action.clone()),
            Work::Suggested(_) => None,
        }
    }

    /// The text an assistant suggests, when that is what is being shown.
    fn suggested_text(&self) -> Option<&str> {
        match &self.compose.as_ref()?.ai.proofread.as_ref()?.work {
            Work::Suggested(text) => Some(text),
            Work::Help(_) => None,
        }
    }

    /// Sends what the page gave to the model.
    fn proofread_given(&mut self, given: Given, cx: &mut Context<Self>) {
        if let Some(text) = self.suggested_text() {
            return self.proofread_ended(suggested(&given, text));
        }
        let settings = ai_settings::load();
        let Some(action) = self.proofread_action() else {
            return;
        };
        // Turned off, or another provider chosen, since it was asked for: nothing goes
        // anywhere without the user's yes to it.
        if !settings.ready() || settings.needs_notice_for(&action) {
            self.proofread_ended(Ended::Failed(AiError::NotSetUp));
            return;
        }
        let job = match &given {
            Given::Text(text) => Job {
                text: text.clone(),
                budget: settings.budget(),
                ..Default::default()
            },
            Given::New => Job {
                thread: self.reply_thread(),
                subject: self
                    .compose
                    .as_ref()
                    .map(|c| c.subject.read(cx).text())
                    .unwrap_or_default(),
                me: self.writer(),
                budget: settings.budget(),
                ..Default::default()
            },
            Given::Lines(lines) => Job {
                text: rewrite::text(lines),
                markup: Some(rewrite::markup(lines, matches!(action, Action::Ask { .. }))),
                me: self.writer(),
                budget: settings.budget(),
                ..Default::default()
            },
        };
        let voice = self
            .voice_source(&settings, cx)
            .filter(|_| action.writes_as_the_user());
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let serial = composer.serial;
        let mut running = ai::start_like(action.clone(), job, voice, settings);
        let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        composer.ai.proofread = Some(Proofread {
            work: Work::Help(action.clone()),
            on_its_way: Some((run, StopOnDrop(running.cancel.clone()))),
        });
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            let mut answer = String::new();
            let ended = loop {
                match running.updates.next().await {
                    Some(Update::Voice(_)) => {}
                    Some(Update::Text(more)) => answer.push_str(&more),
                    Some(Update::Done) => {
                        let compared = cx
                            .background_executor()
                            .spawn(async move { outcome(&action, &given, &answer) });
                        break compared.await;
                    }
                    Some(Update::Cut) => break cut(&given, &answer),
                    Some(Update::Failed(e)) => break Ended::Failed(e),
                    None => return,
                }
            };
            this.update(cx, |this, cx| {
                this.on_serial(serial, cx, |this, _| {
                    let current = this
                        .compose
                        .as_mut()
                        .and_then(|c| c.ai.proofread.as_mut())
                        .and_then(|p| p.on_its_way.take_if(|(own, _)| *own == run))
                        .is_some();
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
            Ended::Edits(edits) => {
                let most: usize = edits
                    .iter()
                    .map(|edit| match edit {
                        Edit::Words { changes, .. } => changes.len(),
                        _ => 1,
                    })
                    .sum();
                let counts = (0..=most)
                    .map(|count| t!("ai-edit-count", count = count).to_string())
                    .collect();
                editor.rewrite_done(&edits, counts);
            }
            Ended::Written(text) => editor.written(&crate::editor::text_to_html(&text), ""),
            Ended::Unfinished(text) => {
                editor.written(&crate::editor::text_to_html(&text), &limit_reached())
            }
            Ended::Changes(changes) => {
                let counts = (0..=changes.len())
                    .map(|count| t!("ai-fix-count", count = count).to_string())
                    .collect();
                editor.proofread_done(&changes, counts);
            }
            Ended::Cut => editor.proofread_says(
                &limit_reached(),
                vec![("settings", t!("ai-limit-change").to_string())],
            ),
            Ended::Failed(e) => {
                // An assistant's text would only fail again.
                let mut buttons = match self.suggested_text() {
                    Some(_) => Vec::new(),
                    None => vec![("again", t!("ai-card-again").to_string())],
                };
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
        let fix = |text: &str, answer: &str| {
            outcome(&Action::FixGrammar, &Given::Text(text.into()), answer)
        };
        let Ended::Changes(changes) = fix("un chein", "```\nun chien\n```") else {
            panic!("changes");
        };
        assert_eq!(changes.len(), 1);
        assert_eq!(fix("un chien", "un chien"), Ended::Changes(Vec::new()));
        let write = Action::Write {
            instruction: "say hi".into(),
        };
        assert_eq!(
            outcome(&write, &Given::New, "\nHi Mira,\n"),
            Ended::Written("Hi Mira,".into())
        );
        assert_eq!(
            outcome(&write, &Given::New, " "),
            Ended::Failed(AiError::BadAnswer)
        );
        // Stopped at the limit, a new message is a start; a change would lose the rest.
        assert_eq!(
            cut(&Given::New, "Hi Mira,\n"),
            Ended::Unfinished("Hi Mira,".into())
        );
        assert_eq!(cut(&Given::New, " "), Ended::Cut);
        assert_eq!(cut(&Given::Text("un chein".into()), "un"), Ended::Cut);
        // Nothing back never empties the message.
        assert_eq!(fix("un chien", " \n"), Ended::Failed(AiError::BadAnswer));
    }

    #[test]
    fn an_assistants_text_is_marked_against_the_message() {
        let line = |t: &str| rewrite::Line {
            solo: true,
            runs: vec![rewrite::Run {
                t: t.into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let given = Given::Lines(vec![line("See you Tuesday"), line("-- "), line("Luan")]);
        // The signature another app put in the text stays.
        let Ended::Edits(edits) = suggested(&given, "See you Thursday\n") else {
            panic!("edits");
        };
        assert!(matches!(&edits[..], [Edit::Words { line: 0, changes }] if changes.len() == 1));
        // What looks like markup is the text it is.
        let given = Given::Lines(vec![line("Use a tag")]);
        let Ended::Edits(edits) = suggested(&given, "Use a <b> tag") else {
            panic!("edits");
        };
        let shown = format!("{edits:?}");
        assert!(shown.contains("<b>"), "{shown}");
        // Nothing written yet: all of it is new.
        assert_eq!(suggested(&Given::New, "Hi\n"), Ended::Written("Hi".into()));
    }

    /// Only the user's own words take a picture out.
    #[test]
    fn a_shorter_message_keeps_its_pictures() {
        let run = |t: &str, hold: Option<u32>| rewrite::Run {
            t: t.into(),
            hold,
            ..Default::default()
        };
        let line = rewrite::Line {
            solo: true,
            runs: vec![run("Our logo", None), run("\u{fffc}", Some(1))],
            ..Default::default()
        };
        let given = Given::Lines(vec![line]);
        let answer = "<remove id=\"1\"/>\n<p>Our logo</p>";
        assert_eq!(
            outcome(&Action::Shorten, &given, answer),
            Ended::Edits(Vec::new())
        );
        let ask = Action::Ask {
            instruction: "remove the logo".into(),
        };
        assert_eq!(
            outcome(&ask, &given, answer),
            Ended::Edits(vec![Edit::Picture { hold: 1 }])
        );
    }

    #[test]
    fn an_answer_with_formatting_becomes_edits() {
        let line = rewrite::Line {
            solo: true,
            runs: vec![rewrite::Run {
                t: "See you Tuesday".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let ask = Action::Ask {
            instruction: "make Tuesday Thursday".into(),
        };
        let given = Given::Lines(vec![line]);
        let answer = "```html\n<p>See you Thursday</p>\n```";
        let Ended::Edits(edits) = outcome(&ask, &given, answer) else {
            panic!("edits");
        };
        assert!(matches!(&edits[..], [Edit::Words { line: 0, changes }] if changes.len() == 1));
        assert_eq!(
            outcome(&ask, &given, "<p> </p>"),
            Ended::Failed(AiError::BadAnswer)
        );
    }
}

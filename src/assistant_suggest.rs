//! An assistant suggests changes to a draft the user wrote (`mcp::suggest`). The user is asked
//! once for each draft, until Nimbra quits; the changes then show in the composer, marked, as
//! writing help's do (`proofread.rs`), to accept or reject.

use super::composer::DraftHolder;
use super::*;
use crate::mcp::suggest::{SuggestAsked, Suggested, TypedAsked};

/// The question, as the sheet shows it.
pub(crate) struct AssistantSuggest {
    pub(crate) client: String,
    pub(crate) email: String,
    pub(crate) subject: String,
    /// The assistant, the account and the draft a yes is for.
    allows: Allowed,
    pub(crate) until: std::time::Instant,
    pub(crate) answer: Answer<Result<Suggested, String>>,
}

/// The assistant, the account (its id) and the draft the user said yes to.
pub(super) type Allowed = (String, String, String);

const CHANGED: &str =
    "the draft has changed since it was read: read_user_draft gives it as it is now";

impl Nimbra {
    /// The composer with this draft, in whichever window.
    fn composer_of_draft(&self, account: &str, id: &str) -> Option<&Composer> {
        self.composers().find(|c| {
            c.account.as_deref().unwrap_or(&self.account_id) == account && c.has_draft(id)
        })
    }

    /// Whether the user let `client` suggest changes to this draft, under this id or one it
    /// had before it was last saved.
    fn may_suggest(&self, client: &str, account: &str, id: &str) -> bool {
        let open = self.composer_of_draft(account, id);
        self.suggest_allowed.iter().any(|(who, whose, draft)| {
            who == client
                && whose == account
                && (draft == id || open.is_some_and(|c| c.has_draft(draft)))
        })
    }

    /// What the user has typed in a draft since it was saved, for an assistant they let
    /// suggest changes to it.
    pub(super) fn typed_for_assistant(&self, asked: TypedAsked) {
        let typed = self
            .composer_of_draft(&asked.account, &asked.draft)
            .filter(|c| c.dirty() && c.rich)
            .filter(|_| self.may_suggest(&asked.client, &asked.account, &asked.draft))
            .map(|c| c.text.clone());
        let _ = asked.answer.send(typed);
    }

    /// Shows an assistant's changes to a draft, or asks the user about them first.
    pub(super) fn suggest_for_assistant(&mut self, asked: SuggestAsked, cx: &mut Context<Self>) {
        if asked.answer.is_canceled() || std::time::Instant::now() >= asked.until {
            return;
        }
        if self.is_demo() || self.asking(cx) {
            let _ = asked.answer.send(Err(
                "Nimbra can't ask the user about it right now: try again in a moment".into(),
            ));
            return;
        }
        if self.may_suggest(&asked.client, &asked.account, &asked.draft.id) {
            let SuggestAsked { answer, .. } = asked;
            let _ = answer.send(self.show_suggestion(
                Suggestion {
                    client: asked.client,
                    account: asked.account,
                    draft: asked.draft,
                    written: asked.written,
                    was: asked.was,
                    body: asked.body,
                },
                cx,
            ));
            cx.notify();
            return;
        }
        let question = Arc::new(AssistantSuggest {
            allows: (
                asked.client.clone(),
                asked.account.clone(),
                asked.draft.id.clone(),
            ),
            client: asked.client,
            email: asked.email,
            subject: asked.draft.subject,
            until: asked.until,
            answer: Answer::new(asked.answer),
        });
        let (answer, until) = (question.answer.clone(), question.until);
        // Not held on to: closing the sheet drops the question, which is its no.
        let asked = Arc::downgrade(&question);
        self.ask_in_sheet(Ask::SuggestForAssistant(question));
        self.close_unanswered(
            answer,
            until,
            move |this, _| {
                let still = matches!(&this.confirm, Some(Ask::SuggestForAssistant(shown))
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

    /// The user's yes: to this draft and this assistant, until Nimbra quits.
    pub(super) fn allow_suggestions(&mut self, asked: &AssistantSuggest) {
        if asked.answer.wanted(asked.until) {
            self.suggest_allowed.insert(asked.allows.clone());
            asked.answer.give(Ok(Suggested::Allowed));
        }
    }

    /// Opens the draft, or brings it forward, with the changes marked in it.
    fn show_suggestion(
        &mut self,
        new: Suggestion,
        cx: &mut Context<Self>,
    ) -> Result<Suggested, String> {
        let (account, id) = (new.account.clone(), new.draft.id.clone());
        if let Some(DraftHolder::Sending | DraftHolder::Closed) = self.draft_holder(&account, &id) {
            return Err("the draft is being sent, saved or deleted in Nimbra".into());
        }
        let open = self.composer_of_draft(&account, &id);
        if open.is_some_and(|c| c.ai.reviewing || c.ai.suggestion.is_some()) {
            return Err("the user is still looking at changes in this draft: wait until they accept or reject them".into());
        }
        if self.editor_failed || open.is_some_and(|c| !c.rich) || !self.page_for_suggestion() {
            return Err(
                "changes can't be marked here: Nimbra's formatted editor isn't available. Tell the user what you would change".into(),
            );
        }
        // What is there now, typed a moment ago too.
        let now = open.filter(|c| c.dirty()).map_or(&new.written, |c| &c.text);
        if !crate::mcp::same_text(&new.was, now) {
            return Err(CHANGED.into());
        }
        let opened = if open.is_some() {
            self.edit_draft(new.draft, Some(account.clone()), cx); // forward where it is
            true
        } else {
            if !self.draft_room() {
                return Err(
                    "Nimbra has something else open: the user has to finish or close it first"
                        .into(),
                );
            }
            self.open_assistants_draft(new.draft, account.clone(), cx)
        };
        let serial = self.composer_of_draft(&account, &id).map(|c| c.serial);
        let Some(serial) = serial.filter(|_| opened) else {
            return Err("Nimbra couldn't open the draft: try again in a moment".into());
        };
        // Its id now: a save may give it another, and closed it is known by the last one.
        self.suggest_allowed
            .insert((new.client, account.clone(), id));
        self.on_serial(serial, cx, |this, cx| {
            if let Some(composer) = &mut this.compose {
                composer.ai.suggestion = Some(new.body);
                #[cfg(target_os = "linux")]
                {
                    composer.needs_page = Some(true);
                }
            }
            let loaded = this.editor_shown == Some(serial)
                && this.compose.as_ref().is_some_and(|c| c.load.is_none());
            // Otherwise once the page has it (`editor_event`).
            if loaded {
                this.start_suggestion(cx);
            }
        });
        // Nimbra may be behind the assistant's window, and its own closed.
        cx.activate(true);
        cx.defer(crate::show_main_window);
        Ok(Suggested::Shown)
    }
}

struct Suggestion {
    client: String,
    account: String,
    draft: mail::Draft,
    written: String,
    was: String,
    body: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::app_tests::signed_in;
    use nimbra_core::mail::Provider as _;
    use nimbra_core::testing::Fake;

    #[test]
    fn an_assistant_suggests_in_a_draft_after_a_yes_only() {
        let fake = Fake::new("me@example.com");
        let written = mail::Outgoing {
            to: "ana@example.com".into(),
            subject: "Lunch".into(),
            body: "See you Tuesday".into(),
            ..Default::default()
        };
        let id = fake.save_draft(None, &written).unwrap().id;
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let account = nimbra.update(cx, |n, _| {
            n.editor_failed = false;
            n.account_id.clone()
        });
        let ask = |client: &str, was: &str| {
            let (answer, answered) = futures::channel::oneshot::channel();
            let asked = SuggestAsked {
                client: client.into(),
                account: account.clone(),
                email: "me@example.com".into(),
                draft: fake.draft(&id).unwrap(),
                written: "See you Tuesday".into(),
                was: was.into(),
                body: "See you Thursday".into(),
                until: std::time::Instant::now() + crate::mcp::SEND_WAIT,
                answer,
            };
            (asked, answered)
        };

        // Nothing opens before the yes, and closing the question is a no.
        let (first, mut answered) = ask("claude", "See you Tuesday");
        nimbra.update(cx, |n, cx| n.suggest_for_assistant(first, cx));
        nimbra.read_with(cx, |n, _| {
            assert!(matches!(n.confirm, Some(Ask::SuggestForAssistant(_))));
            assert!(n.compose.is_none());
        });
        nimbra.update(cx, |n, _| n.confirm = None);
        assert!(answered.try_recv().is_err());

        let (second, mut answered) = ask("claude", "See you Tuesday");
        nimbra.update(cx, |n, cx| n.suggest_for_assistant(second, cx));
        nimbra.update(cx, |n, cx| n.confirm_yes(cx));
        assert_eq!(answered.try_recv(), Ok(Some(Ok(Suggested::Allowed))));

        // Another assistant is asked about on its own.
        let (other, _answered) = ask("cursor", "See you Tuesday");
        nimbra.update(cx, |n, cx| n.suggest_for_assistant(other, cx));
        nimbra.update(cx, |n, _| {
            assert!(matches!(n.confirm, Some(Ask::SuggestForAssistant(_))));
            n.confirm = None;
        });

        // Changed since it was read: nothing is shown.
        let (late, mut answered) = ask("claude", "See you Monday");
        nimbra.update(cx, |n, cx| n.suggest_for_assistant(late, cx));
        assert!(matches!(answered.try_recv(), Ok(Some(Err(why))) if why == CHANGED));
        nimbra.read_with(cx, |n, _| assert!(n.compose.is_none()));

        // As it was: it opens, its text the user's own, and is not asked about again.
        let (again, mut answered) = ask("claude", "See you Tuesday");
        nimbra.update(cx, |n, cx| n.suggest_for_assistant(again, cx));
        assert_eq!(answered.try_recv(), Ok(Some(Ok(Suggested::Shown))));
        nimbra.read_with(cx, |n, _| {
            assert!(n.confirm.is_none());
            let composer = n.compose.as_ref().expect("open");
            assert_eq!(composer.draft_id.as_deref(), Some(id.as_str()));
        });
        assert_eq!(fake.draft(&id).unwrap().body, "See you Tuesday");
    }
}

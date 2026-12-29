//! What every provider takes and gives: one request (our instructions, then the user's
//! turn with the mail framed in it), the answer's text as it arrives, and why it failed.
//! A provider is a blocking call made off the main thread; it checks `Cancel` between
//! chunks and stops when it is set.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// One stateless request: no history, no tools.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    /// Our instructions (`prompt::system`).
    pub system: String,
    /// The user's turn: the framed mail and the task (`prompt::user`).
    pub user: String,
    /// The longest answer allowed, in tokens, a thinking model's thinking included: the
    /// user's limit (Settings › AI).
    pub max_tokens: u32,
}

/// How an answer that came whole ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// The model said all it had to say.
    Whole,
    /// The model was stopped at `max_tokens`: what came is all there is, unfinished.
    Cut,
}

/// Set from any thread to stop a request; the provider returns `AiError::Cancelled`.
#[derive(Clone, Debug, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Why a request gave no answer. Never carries the provider's own message: it can echo the
/// mail back, and these end up on screen and in the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiError {
    /// No provider chosen, or the chosen one is missing a model or a key.
    NotSetUp,
    /// The endpoint isn't one Nimbra will talk to (plain HTTP to another machine, a bad URL).
    BadEndpoint,
    /// Nothing answered at the address (Ollama or LM Studio not running, offline).
    Unreachable,
    /// The key or the sign-in was refused.
    Unauthorized,
    /// The provider asked to slow down, or the plan's limit is reached.
    RateLimited,
    /// The model isn't there (not pulled, wrong name).
    NoSuchModel,
    /// The text was too long for the model.
    TooLong,
    /// The provider answered with an error of its own.
    Provider,
    /// The answer couldn't be read.
    BadAnswer,
    /// The CLI isn't installed where Nimbra looks.
    CliMissing,
    /// The CLI is installed but not signed in.
    CliSignedOut,
    /// The CLI tried to use a tool, which Nimbra never allows; it was stopped.
    ToolRefused,
    /// The CLI is older than the first version Nimbra can talk with.
    CliOutdated,
    /// The CLI has hooks or MCP servers set up, which could run before Nimbra can stop them.
    CliExtras,
    /// No answer in time.
    TimedOut,
    /// The user stopped it.
    Cancelled,
}

impl AiError {
    /// Whether Settings › AI is where it is put right.
    pub fn set_up(self) -> bool {
        matches!(
            self,
            Self::NotSetUp
                | Self::CliMissing
                | Self::CliSignedOut
                | Self::Unauthorized
                | Self::NoSuchModel
                | Self::BadEndpoint
        )
    }

    /// The key of the message shown for it (`locales/*/ai.ftl`).
    pub fn message_key(self) -> &'static str {
        match self {
            Self::NotSetUp => "ai-error-not-set-up",
            Self::BadEndpoint => "ai-error-bad-endpoint",
            Self::Unreachable => "ai-error-unreachable",
            Self::Unauthorized => "ai-error-unauthorized",
            Self::RateLimited => "ai-error-rate-limited",
            Self::NoSuchModel => "ai-error-no-such-model",
            Self::TooLong => "ai-error-too-long",
            Self::Provider => "ai-error-provider",
            Self::BadAnswer => "ai-error-bad-answer",
            Self::CliMissing => "ai-error-cli-missing",
            Self::CliSignedOut => "ai-error-cli-signed-out",
            Self::ToolRefused => "ai-error-tool-refused",
            Self::CliOutdated => "ai-error-cli-outdated",
            Self::CliExtras => "ai-error-cli-extras",
            Self::TimedOut => "ai-error-timed-out",
            Self::Cancelled => "ai-error-cancelled",
        }
    }

    /// From an HTTP status the provider answered with.
    pub fn from_status(status: u16) -> Self {
        match status {
            401 | 403 => Self::Unauthorized,
            404 => Self::NoSuchModel,
            408 | 504 => Self::TimedOut,
            413 => Self::TooLong,
            429 => Self::RateLimited,
            _ => Self::Provider,
        }
    }
}

/// A model that answers a request, streaming its text to `on_text` as it comes.
pub trait Model: Send + Sync {
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<Ending, AiError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_map_to_errors() {
        assert_eq!(AiError::from_status(401), AiError::Unauthorized);
        assert_eq!(AiError::from_status(429), AiError::RateLimited);
        assert_eq!(AiError::from_status(404), AiError::NoSuchModel);
        assert_eq!(AiError::from_status(500), AiError::Provider);
    }

    #[test]
    fn cancel_is_shared() {
        let cancel = Cancel::new();
        let other = cancel.clone();
        assert!(!cancel.is_cancelled());
        other.cancel();
        assert!(cancel.is_cancelled());
    }
}

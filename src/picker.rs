//! What the system's Open or Save window came back with. It can fail to open at all (on
//! Windows, a broken file dialog extension), and then nothing appears: the error is logged
//! and said, so a click is never left unanswered.

use futures::channel::oneshot::Canceled;
use gpui::SharedString;

/// What `prompt_for_paths` or `prompt_for_new_path` answered, once awaited: what was picked,
/// `None` when the window was closed without a pick, or what to say when it failed.
pub(crate) fn answer<T>(
    picked: Result<anyhow::Result<Option<T>>, Canceled>,
) -> Result<Option<T>, SharedString> {
    match picked {
        Ok(Ok(picked)) => Ok(picked),
        Ok(Err(error)) => {
            log(&error);
            Err(t!("app-file-window-failed", error = error.to_string()))
        }
        // Nobody is waiting for an answer any more.
        Err(Canceled) => Ok(None),
    }
}

/// The line `nimbra.log` keeps of a file window that failed.
pub(crate) fn log(error: &anyhow::Error) {
    eprintln!("nimbra: the file window failed: {error:#}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_and_a_closed_window_say_nothing() {
        assert_eq!(answer(Ok(Ok(Some(1)))), Ok(Some(1)));
        assert_eq!(answer::<()>(Ok(Ok(None))), Ok(None));
        assert_eq!(answer::<()>(Err(Canceled)), Ok(None));
    }

    #[test]
    fn a_failure_is_said_with_its_cause() {
        let said = answer::<()>(Ok(Err(anyhow::anyhow!("class not registered")))).unwrap_err();
        assert!(said.contains("class not registered"), "{said}");
    }
}

//! Spell checking on Windows: the system's own (`ISpellChecker`), in the language of the app
//! or else of Windows, with the words the user added in Windows. Its COM objects live on a
//! thread of their own, which the editor asks and waits for (a check takes well under a
//! millisecond).

use std::ops::Range;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

use windows::Win32::Globalization::{
    CORRECTIVE_ACTION_NONE, GetUserDefaultLocaleName, ISpellChecker, ISpellCheckerFactory,
    SpellCheckerFactory,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::core::{HSTRING, PWSTR};

use super::State;

enum Ask {
    /// The misspelled words of a text, as UTF-16 ranges.
    Check(String, mpsc::SyncSender<Vec<(usize, usize)>>),
    Suggest(String, usize, mpsc::SyncSender<Vec<String>>),
}

/// Where the checker's thread is asked; `None` inside: Windows has no checker for any of
/// the languages.
static ASKS: OnceLock<Option<Mutex<mpsc::Sender<Ask>>>> = OnceLock::new();
static STARTED: std::sync::Once = std::sync::Once::new();
static WAITING: Mutex<Vec<Box<dyn FnOnce() + Send>>> = Mutex::new(Vec::new());

/// How long the editor waits for an answer before it underlines nothing.
const PATIENCE: Duration = Duration::from_millis(300);

pub fn state() -> State {
    STARTED.call_once(|| {
        std::thread::Builder::new()
            .name("nimbra-spelling".into())
            .spawn(run)
            .ok();
    });
    match ASKS.get() {
        None => State::Loading,
        Some(None) => State::Missing,
        Some(Some(_)) => State::Ready,
    }
}

pub fn when_read(then: impl FnOnce() + Send + 'static) {
    state();
    let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    if ASKS.get().is_some() {
        drop(waiting);
        then();
    } else {
        waiting.push(Box::new(then));
    }
}

fn ask(ask: Ask) -> bool {
    let Some(Some(asks)) = ASKS.get() else {
        return false;
    };
    asks.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .send(ask)
        .is_ok()
}

/// What Windows finds misspelled in `text`, as byte ranges with the word in each.
pub fn misspelled(text: &str) -> Vec<Range<usize>> {
    let (answer, answered) = mpsc::sync_channel(1);
    if !ask(Ask::Check(text.to_string(), answer)) {
        return Vec::new();
    }
    let Ok(found) = answered.recv_timeout(PATIENCE) else {
        return Vec::new();
    };
    let bytes = super::utf16_offsets(text);
    found
        .into_iter()
        .filter_map(|(start, len)| {
            let (start, end) = (*bytes.get(start)?, *bytes.get(start + len)?);
            super::checkable(text, start, &text[start..end]).then_some(start..end)
        })
        .collect()
}

pub fn suggestions(word: &str, limit: usize) -> Vec<String> {
    let (answer, answered) = mpsc::sync_channel(1);
    if !ask(Ask::Suggest(word.to_string(), limit, answer)) {
        return Vec::new();
    }
    answered.recv_timeout(PATIENCE).unwrap_or_default()
}

/// The checker's thread: makes the checker, then answers until the app ends.
fn run() {
    let (asks, asked) = mpsc::channel();
    let checker = checker();
    let _ = ASKS.set(checker.is_some().then(|| Mutex::new(asks)));
    for then in std::mem::take(&mut *WAITING.lock().unwrap_or_else(PoisonError::into_inner)) {
        then();
    }
    let Some(checker) = checker else {
        return;
    };
    for ask in asked {
        match ask {
            Ask::Check(text, answer) => {
                let _ = answer.send(check(&checker, &text));
            }
            Ask::Suggest(word, limit, answer) => {
                let _ = answer.send(suggest(&checker, &word, limit));
            }
        }
    }
}

/// The checker for the app's language, else Windows', else American English.
fn checker() -> Option<ISpellChecker> {
    // SAFETY: COM is started on this thread, which keeps it (and the checker) to the end.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
        let factory: ISpellCheckerFactory =
            CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let app = crate::i18n::language().tag().to_string();
        let mut system = [0u16; 85];
        let len = GetUserDefaultLocaleName(&mut system);
        let system = (len > 1).then(|| String::from_utf16_lossy(&system[..len as usize - 1]));
        let tags = [Some(app), system, Some("en-US".into())];
        tags.into_iter().flatten().find_map(|tag| {
            let tag = HSTRING::from(tag.as_str());
            factory
                .IsSupported(&tag)
                .is_ok_and(|yes| yes.as_bool())
                .then(|| factory.CreateSpellChecker(&tag).ok())
                .flatten()
        })
    }
}

fn check(checker: &ISpellChecker, text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    // SAFETY: the checker is this thread's; each error is let go of as it is read.
    unsafe {
        let Ok(errors) = checker.Check(&HSTRING::from(text)) else {
            return out;
        };
        loop {
            let mut error = None;
            if errors.Next(&mut error).is_err() {
                break;
            }
            let Some(error) = error else {
                break;
            };
            if error
                .CorrectiveAction()
                .is_ok_and(|action| action == CORRECTIVE_ACTION_NONE)
            {
                continue;
            }
            if let (Ok(start), Ok(len)) = (error.StartIndex(), error.Length()) {
                out.push((start as usize, len as usize));
            }
        }
    }
    out
}

fn suggest(checker: &ISpellChecker, word: &str, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    // SAFETY: each string the enumerator hands over is ours to free, and is freed once read.
    unsafe {
        let Ok(found) = checker.Suggest(&HSTRING::from(word.replace('’', "'"))) else {
            return out;
        };
        while out.len() < limit {
            let mut one = [PWSTR::null()];
            let mut fetched = 0u32;
            if found.Next(&mut one, Some(&mut fetched)).is_err() || fetched == 0 {
                break;
            }
            if let Ok(text) = one[0].to_string() {
                out.push(text);
            }
            CoTaskMemFree(Some(one[0].0 as *const _));
        }
    }
    out
}

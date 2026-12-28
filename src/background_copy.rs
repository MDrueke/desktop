//! Copying while Nimbra is in the background: a notification's Copy code is clicked with
//! another app in front, usually the browser waiting for the code.
//!
//! Windows, macOS and X11 let any app write the clipboard. Wayland takes it only from the
//! window with the keyboard, and GPUI then writes nothing and says nothing, so there it goes
//! another way (`linux`). `copy` says whether the text was really taken.

use gpui::{App, ClipboardItem, Task};

#[cfg(target_os = "linux")]
mod linux;

/// Whether `copy` can work here: a notification has no Copy code where it can't. May ask the
/// display server the first time, so not on the main thread.
#[cfg(target_os = "linux")]
pub fn possible() -> bool {
    !crate::session::wayland() || linux::possible()
}

/// Puts `text`, a code, on the clipboard, whichever app is in front. False when it could not.
/// Under Wayland clipboard histories are asked not to keep it.
pub fn copy(text: String, cx: &App) -> Task<bool> {
    #[cfg(target_os = "linux")]
    if crate::session::wayland() {
        return cx
            .background_executor()
            .spawn(async move { linux::copy(text) });
    }
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    Task::ready(true)
}

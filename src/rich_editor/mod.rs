//! A message editor drawn by the app itself, as the native alternative to the editor page
//! (`editor.html`) that runs in a web view. See `tasks/native-composer-plan.md`.

pub mod html;
pub mod layout;
pub mod model;
pub mod popup;
pub mod quote;
pub mod spelling;
pub mod view;

/// Whether `NIMBRA_EDITOR_DEBUG` is set (the editor traces what it does, on stderr).
fn debugging() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NIMBRA_EDITOR_DEBUG").is_some())
}

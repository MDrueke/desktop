//! The primary selection of a Linux desktop: the text last selected with the mouse, in any
//! app, which a middle click pastes and tools such as selection pop-ups read. Other systems
//! have none.

use gpui::App;

/// The text just selected with the mouse, once the button is let go. Nothing selected leaves
/// what another app offered.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn offer(text: String, cx: &App) {
    if !text.is_empty() {
        cx.write_to_primary(gpui::ClipboardItem::new_string(text));
    }
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
pub fn offer(_: String, _: &App) {}

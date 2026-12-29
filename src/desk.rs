//! A message is written in the window it belongs to: the main window, a message window
//! (a reply there) or a window of its own. Each such window has a desk: its composer, the
//! formatted editor (a native view, so it lives in one window), the "Save this draft?"
//! question and the focus waiting to be handed over. So several messages can be written
//! at once, one per window.
//!
//! The app's composer fields (`compose`, `editor`, `compose_ask`, …) are the desk in use;
//! the others wait in `desks`. The desk in use is the window with the keyboard's (the last
//! one of these windows made active), so keys, menus and clicks there act on its message.
//! A window drawing, its editor's events and a composer's own timers put their desk in use
//! for the moment (`on_desk`, `on_serial`), then give it back.

use super::*;

/// A window's composer and what goes with it, while another window's is in use.
pub(super) struct Desk {
    /// The window it belongs to: `None` for the main window.
    key: Option<gpui::AnyWindowHandle>,
    compose: Option<Composer>,
    compose_host: Option<gpui::AnyWindowHandle>,
    compose_detached: bool,
    compose_home: Option<gpui::AnyWindowHandle>,
    compose_ask: bool,
    compose_ask_at: Option<std::time::Instant>,
    ask_focus: FocusHandle,
    ask_return: Option<FocusHandle>,
    pending_focus: Option<FocusHandle>,
    editor: Option<std::rc::Rc<crate::editor::EditorView>>,
    editor_ready: bool,
    editor_painted: bool,
    editor_shown: Option<u64>,
    editor_theme: Option<super::EditorLook>,
    editor_focus: FocusHandle,
    editor_keys: bool,
    editor_window: Option<gpui::AnyWindowHandle>,
    editor_origin: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    editor_size: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    signature_choices: Vec<SignatureChoice>,
    from_choices: Vec<super::menus::FromChoice>,
}

impl Desk {
    /// Its composer is the one with this serial.
    pub(super) fn has_serial(&self, serial: u64) -> bool {
        self.compose.as_ref().is_some_and(|c| c.serial == serial)
    }

    /// An empty desk for the window `key`: a message started there floats over it.
    fn new(key: Option<gpui::AnyWindowHandle>, cx: &mut App) -> Self {
        Desk {
            key,
            compose: None,
            compose_host: key,
            compose_detached: false,
            compose_home: None,
            compose_ask: false,
            compose_ask_at: None,
            ask_focus: cx.focus_handle(),
            ask_return: None,
            pending_focus: None,
            editor: None,
            editor_ready: false,
            editor_painted: false,
            editor_shown: None,
            editor_theme: None,
            editor_focus: cx.focus_handle(),
            editor_keys: false,
            editor_window: None,
            editor_origin: Default::default(),
            editor_size: Default::default(),
            signature_choices: Vec::new(),
            from_choices: Vec::new(),
        }
    }
}

impl Nimbra {
    /// Trades the desk in use for `desk`.
    fn trade_desk(&mut self, desk: &mut Desk) {
        use std::mem::swap;
        swap(&mut self.desk_at, &mut desk.key);
        swap(&mut self.compose, &mut desk.compose);
        swap(&mut self.compose_host, &mut desk.compose_host);
        swap(&mut self.compose_detached, &mut desk.compose_detached);
        swap(&mut self.compose_home, &mut desk.compose_home);
        swap(&mut self.compose_ask, &mut desk.compose_ask);
        swap(&mut self.compose_ask_at, &mut desk.compose_ask_at);
        swap(&mut self.ask_focus, &mut desk.ask_focus);
        swap(&mut self.ask_return, &mut desk.ask_return);
        swap(&mut self.pending_focus, &mut desk.pending_focus);
        swap(&mut self.editor, &mut desk.editor);
        swap(&mut self.editor_ready, &mut desk.editor_ready);
        swap(&mut self.editor_painted, &mut desk.editor_painted);
        swap(&mut self.editor_shown, &mut desk.editor_shown);
        swap(&mut self.editor_theme, &mut desk.editor_theme);
        swap(&mut self.editor_focus, &mut desk.editor_focus);
        swap(&mut self.editor_keys, &mut desk.editor_keys);
        swap(&mut self.editor_window, &mut desk.editor_window);
        swap(&mut self.editor_origin, &mut desk.editor_origin);
        swap(&mut self.editor_size, &mut desk.editor_size);
        swap(&mut self.signature_choices, &mut desk.signature_choices);
        swap(&mut self.from_choices, &mut desk.from_choices);
    }

    /// The composers open in windows other than the main one, with their windows: the
    /// desk in use's and those waiting.
    pub(super) fn composers_in_windows(&self) -> Vec<(gpui::AnyWindowHandle, u64)> {
        let in_use = self.desk_at.zip(self.compose.as_ref().map(|c| c.serial));
        self.desks
            .iter()
            .filter_map(|d| d.key.zip(d.compose.as_ref().map(|c| c.serial)))
            .chain(in_use)
            .collect()
    }

    /// Puts the desk of the window `key` in use (a new one if it has none yet).
    fn use_desk(&mut self, key: Option<gpui::AnyWindowHandle>, cx: &mut App) {
        if self.desk_at == key {
            return;
        }
        let mut desk = match self.desks.iter().position(|d| d.key == key) {
            Some(at) => self.desks.swap_remove(at),
            None => Desk::new(key, cx),
        };
        self.trade_desk(&mut desk);
        self.desks.push(desk);
    }

    /// Runs `f` with the desk of the window `key` in use. Then, inside another such call,
    /// the desk that was in use is put back (unless `f` moved this one to another window,
    /// `move_desk`); after the outermost, the keyboard's window's desk is in use again.
    pub(super) fn on_desk<R>(
        &mut self,
        key: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Self, &mut Context<Self>) -> R,
    ) -> R {
        let before = self.desk_at;
        self.desk_depth += 1;
        self.use_desk(key, cx);
        let result = f(self, cx);
        self.desk_depth -= 1;
        if self.desk_depth == 0 {
            self.use_desk(self.desk_focus, cx);
        } else if self.desk_at == key {
            self.use_desk(before, cx);
        }
        result
    }

    /// Runs `f` with the desk of the composer `serial` in use, while one has it open.
    pub(super) fn on_serial<R>(
        &mut self,
        serial: u64,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Self, &mut Context<Self>) -> R,
    ) -> Option<R> {
        if self.compose.as_ref().is_some_and(|c| c.serial == serial) {
            return Some(f(self, cx));
        }
        let key = self
            .desks
            .iter()
            .find(|d| d.compose.as_ref().is_some_and(|c| c.serial == serial))?
            .key;
        Some(self.on_desk(key, cx, f))
    }

    /// The window `key` has the keyboard now: its desk is the one in use.
    fn desk_activated(&mut self, key: Option<gpui::AnyWindowHandle>, cx: &mut Context<Self>) {
        if self.desk_focus == key && self.desk_at == key {
            return;
        }
        self.desk_focus = key;
        self.use_desk(key, cx);
        cx.notify();
    }

    /// Watches `window` (the main window for `key` None, else a message window or a
    /// composer's own) becoming the one with the keyboard, for its desk.
    pub(super) fn watch_desk(
        &mut self,
        window: &mut Window,
        key: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let watch = cx.observe_window_activation(window, move |this, window, cx| {
            if window.is_window_active() {
                this.desk_activated(key, cx);
                // Nothing in the main window has the focus (it was in a composer that moved
                // to a window of its own and closed there): its keys, C or ⌘, among them,
                // would match nothing. The window's own view takes it.
                if key.is_none() && window.focused(cx).is_none() {
                    window.focus(&this.focus, cx);
                }
            } else {
                // Left for another window or app: what it let go goes back to the system,
                // and the open email is kept as it looks, for the next launch.
                this.keep_first_look();
                crate::memory::settle();
            }
        });
        self.desk_watch.push((key, watch));
        if window.is_window_active() {
            self.desk_activated(key, cx);
        }
    }

    /// The desk in use now belongs to the window `key` (its composer moved there, as a
    /// composer detaching into a window of its own does). That window's own desk, if it
    /// has one with nothing in it, goes.
    pub(super) fn move_desk(&mut self, key: Option<gpui::AnyWindowHandle>) {
        self.desks.retain(|d| d.key != key || d.compose.is_some());
        self.desk_at = key;
    }

    /// Whether the window `key` has a message being written in it.
    pub(super) fn desk_busy(&self, key: Option<gpui::AnyWindowHandle>) -> bool {
        self.desk_serial(key).is_some()
    }

    /// The message being written in the window `key`, by its serial.
    pub(super) fn desk_serial(&self, key: Option<gpui::AnyWindowHandle>) -> Option<u64> {
        let open = if self.desk_at == key {
            self.compose.as_ref()
        } else {
            let mut desks = self.desks.iter().filter(|d| d.key == key);
            desks.find_map(|d| d.compose.as_ref())
        };
        open.map(|c| c.serial)
    }

    /// Every open composer: the one in use and those of the other windows.
    pub(super) fn composers(&self) -> impl Iterator<Item = &Composer> {
        self.compose
            .iter()
            .chain(self.desks.iter().filter_map(|d| d.compose.as_ref()))
    }

    /// The window of the first composer in another window's desk that `is` picks:
    /// `Some(None)` for the main window.
    pub(super) fn desk_with(
        &self,
        is: impl Fn(&Composer) -> bool,
    ) -> Option<Option<gpui::AnyWindowHandle>> {
        self.desks
            .iter()
            .find(|d| d.compose.as_ref().is_some_and(&is))
            .map(|d| d.key)
    }

    /// The account shown is about to be `next`. Every message being written stays with the
    /// account it is from, in whichever window it is, and so does what is still finishing
    /// in the background or was closed: one that names no account is from the one shown.
    pub(super) fn keep_composers_accounts(&mut self, next: &str) {
        let shown = self.account_id.clone();
        let open = self
            .compose
            .iter_mut()
            .chain(self.desks.iter_mut().filter_map(|d| d.compose.as_mut()));
        let aside = self
            .parked
            .iter_mut()
            .map(|(_, composer)| composer)
            .chain(self.closed_drafts.iter_mut().map(|(_, composer)| composer));
        for composer in open.chain(aside) {
            let from = composer.account.take().unwrap_or_else(|| shown.clone());
            composer.account = (from != next).then_some(from);
        }
    }

    /// The composer with this serial in another window's desk.
    pub(super) fn desk_composer_mut(&mut self, serial: u64) -> Option<&mut Composer> {
        self.desks
            .iter_mut()
            .filter_map(|d| d.compose.as_mut())
            .find(|c| c.serial == serial)
    }

    /// Every window's composer goes, unsaved (signing out).
    pub(super) fn drop_composers(&mut self, cx: &mut Context<Self>) {
        let keys: Vec<Option<gpui::AnyWindowHandle>> = self
            .desks
            .iter()
            .map(|d| d.key)
            .chain(std::iter::once(self.desk_at))
            .collect();
        for key in keys {
            self.on_desk(key, cx, |this, cx| {
                this.compose = None;
                this.composer_gone(cx);
            });
        }
    }

    /// The desks of windows that have closed: a message still open in one is closed as
    /// the window was (its draft kept), and the desk goes.
    pub(super) fn sweep_desks(&mut self, cx: &mut Context<Self>) {
        let open = cx.windows();
        let gone: Vec<Option<gpui::AnyWindowHandle>> = self
            .desks
            .iter()
            .map(|d| d.key)
            .chain(std::iter::once(self.desk_at))
            .filter(|key| key.is_some_and(|key| !open.contains(&key)))
            .collect();
        for key in gone {
            self.on_desk(key, cx, |this, cx| {
                if this.compose.is_some() {
                    this.close_compose(cx);
                }
            });
            if self.desk_focus == key {
                // Its window had the keyboard: the main window's desk takes over.
                self.desk_focus = None;
            }
            if self.desk_at == key {
                self.use_desk(None, cx);
            }
            self.desks.retain(|d| d.key != key);
            self.desk_watch.retain(|(k, _)| *k != key);
        }
    }
}

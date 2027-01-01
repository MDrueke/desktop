//! The message editor's WPE web view (`crate::editor`), drawn by the app as the emails are
//! (`view.rs`): its frames are pictures painted where the editor is, the app's mouse goes to
//! it, and while it has the keyboard so does every key, before the app's own shortcuts, as
//! when a native view had the keyboard. The page runs the app's shortcuts itself.
//!
//! - Its page is the editor's own (`src/editor.html`), whose script is the only one that runs
//!   (its Content-Security-Policy's nonce). It talks to the app with `window.ipc.postMessage`,
//!   whose messages the editor checks (`crate::editor::parse`). It never navigates: the glue
//!   refuses everything but its own load (`super::on_decide`).
//! - It has a web process of its own, apart from the emails'.
//! - Text input comes through the app's input method: GPUI's input handler (`Input`) hands
//!   what is composed and committed to the glue's input method context (`input_method.c`).
//!   Keys go to WebKit as X keysyms and keycodes (`super::keys`).
//! - The system's clipboard is put in WebKit's before a paste (`seed_clipboard`); what the
//!   page copies comes back with its HTML (`super::Event::CopiedHtml`).
//! - A right-click opens Nimbra's own menu (`crate::webview::menu::EmailMenu`): spelling suggestions, Cut,
//!   Copy, Paste and Select all.

use std::cell::{Cell, RefCell};
use std::ffi::{CString, c_int, c_uint};
use std::ops::Range;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, FocusHandle, Hitbox, HitboxBehavior, KeyUpEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollDelta, ScrollEvent,
    UTF16Selection, Window, point, px, size,
};

use gpui::AppContext as _;

use super::keys;
use super::{Event, Sink, fns, loader, run};
use crate::webview::tiles::{Frame, PENDING};

/// WebKit's colour until the theme arrives: the page's own default `--bg` (`editor.html`).
const PAGE: (u8, u8, u8) = (0x16, 0x15, 0x1c);

/// The glue's right-click flags (`NIMBRA_WPE_MENU_*`).
const SELECTION: i32 = 1;
const EDITABLE: i32 = 2;

/// Editors' ids, apart from the emails' views' (`view.rs` counts from 1).
const FIRST_ID: u64 = 1 << 62;

thread_local! {
    /// The editors on the main thread, by id, for their events.
    static EDITORS: RefCell<std::collections::HashMap<u64, Weak<Shared>>> = RefCell::default();
    /// The glue's views and sinks, by id, on WebKit's thread.
    static MADE: RefCell<std::collections::HashMap<u64, (loader::View, *mut Sink)>> =
        RefCell::default();
}

/// The main thread's side of an editor, shared with what draws it and its events.
pub(super) struct Shared {
    id: u64,
    window: gpui::AnyWindowHandle,
    /// What the page says, to the editor (`crate::editor`), which checks it.
    on_message: Box<dyn Fn(&str)>,
    /// The page, loaded again if its web process ends.
    page: Arc<CString>,
    /// The scale (device pixels a point) last given.
    scale: Cell<f32>,
    /// Where it is, in window points (`set_bounds`): left, top, width, height.
    placed: Cell<Option<(f32, f32, f32, f32)>>,
    /// Its size as last given to WebKit, in points.
    given: Cell<(i32, i32)>,
    /// Asked to be on screen (`set_visible`), and whether WebKit was told it is.
    shown: Cell<bool>,
    visible: Cell<bool>,
    /// Its page has drawn what it was given (`set_opaque`): only then are its frames drawn.
    opaque: Cell<bool>,
    frame: RefCell<Frame>,
    cursor: Cell<CursorStyle>,
    /// The focus handle of the element it is drawn in (`paint`): keys go to the page only
    /// while it is focused.
    focus: RefCell<Option<FocusHandle>>,
    /// Whether WebKit has the keyboard: given (`focus`, a click) and not taken back since.
    keyboard: Cell<bool>,
    /// Whether its window was in front when last drawn (`paint`): in the background WebKit
    /// is told it lost the focus, as a native view is by its window, so its cursor stops
    /// blinking and nothing is drawn for it. A change of activity draws the window again.
    front: Cell<bool>,
    /// What WebKit was told last: that it has the focus (`keyboard` and `front`).
    told: Cell<bool>,
    /// The keys, taken before the app's shortcuts (`take_keys`).
    keys: RefCell<Option<gpui::Subscription>>,
    /// The mouse buttons pressed in it, still down: their moves and release go to it
    /// wherever the pointer is.
    pressed: Cell<u32>,
    /// The pointer was over it at the last move.
    inside: Cell<bool>,
    /// Where the last right-click was, in window points, for the menu.
    right_click: Cell<gpui::Point<Pixels>>,
    /// The spelling suggestions of the last right-click.
    guesses: RefCell<Vec<String>>,
    /// The caret, in the view's points, for the input method's candidate window.
    caret: Cell<Option<[f32; 4]>>,
    /// An editable field has the keyboard in the page: text input is wanted.
    editable: Cell<bool>,
    /// What the input method is composing, and the cursor in it (UTF-16).
    preedit: RefCell<Option<(String, usize)>>,
}

/// The message editor's view on Linux through WPE.
pub struct WpeEditor {
    shared: Rc<Shared>,
}

/// Runs `work` with editor `id`'s glue view on WebKit's thread, if it is still there.
fn on_view(id: u64, work: impl FnOnce(&'static super::Fns, loader::View, &Sink) + Send + 'static) {
    run(move || {
        let Some(fns) = fns() else {
            return;
        };
        let Some((view, sink)) = MADE.with(|made| made.borrow().get(&id).copied()) else {
            return;
        };
        // SAFETY: made in `new`, freed only in `drop`, both on this thread.
        work(fns, view, unsafe { &*sink });
    });
}

fn c_string(text: &str) -> CString {
    // A NUL is nothing in a page, a script or what is typed.
    CString::new(text.replace('\0', "")).unwrap_or_default()
}

impl WpeEditor {
    /// The editor for `window`, showing `page`; what the page says goes to `on_message`.
    /// `None` when WPE is not in use.
    pub fn new(window: &Window, page: &str, on_message: impl Fn(&str) + 'static) -> Option<Self> {
        if !super::installed() {
            return None;
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FIRST_ID);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let scale = super::page_scale(window.scale_factor());
        let page = Arc::new(c_string(page));
        let made = run({
            let page = page.clone();
            move || {
                let Some(fns) = fns() else {
                    return;
                };
                let sink = Box::into_raw(Box::new(Sink {
                    id,
                    editor: true,
                    loads: Cell::new(1),
                    size: Cell::new((0, 0)),
                }));
                // SAFETY: WebKit's thread; the sink lives until the view is freed (`drop`).
                let view = unsafe { (fns.nimbra_wpe_editor_new)(sink.cast(), 1, 1, scale as f64) };
                if view.is_null() {
                    // SAFETY: made just above, handed to nothing.
                    drop(unsafe { Box::from_raw(sink) });
                    return;
                }
                let (r, g, b) = PAGE;
                // SAFETY: a view just made; a NUL-terminated page.
                unsafe {
                    (fns.nimbra_wpe_view_set_background)(
                        view,
                        r as f64 / 255.,
                        g as f64 / 255.,
                        b as f64 / 255.,
                    );
                    (fns.nimbra_wpe_view_load_html)(view, page.as_ptr());
                }
                MADE.with(|made| made.borrow_mut().insert(id, (view, sink)));
            }
        });
        if !made {
            return None;
        }
        let shared = Rc::new(Shared {
            id,
            window: window.window_handle(),
            on_message: Box::new(on_message),
            page,
            scale: Cell::new(scale),
            placed: Cell::new(None),
            given: Cell::new((1, 1)),
            shown: Cell::new(false),
            visible: Cell::new(false),
            opaque: Cell::new(false),
            frame: RefCell::default(),
            cursor: Cell::new(CursorStyle::IBeam),
            focus: RefCell::new(None),
            keyboard: Cell::new(false),
            front: Cell::new(true),
            told: Cell::new(false),
            keys: RefCell::new(None),
            pressed: Cell::new(0),
            inside: Cell::new(false),
            right_click: Cell::new(point(px(0.), px(0.))),
            guesses: RefCell::default(),
            caret: Cell::new(None),
            editable: Cell::new(false),
            preedit: RefCell::new(None),
        });
        EDITORS.with(|editors| editors.borrow_mut().insert(id, Rc::downgrade(&shared)));
        Some(Self { shared })
    }

    /// Its node once its page is bound (`super::a11y::host`): the `accessibility_id` it
    /// takes, and whether a screen reader reads the page there; `None` until bound.
    pub fn a11y_host(&self) -> Option<(gpui::SharedString, bool)> {
        super::a11y::host(self.shared.id)
    }

    /// Runs one of the editor's own calls in the page.
    pub fn evaluate(&self, script: &str) {
        let script = c_string(script);
        extern "C" fn ignored(_: *mut std::ffi::c_void, _: *const std::ffi::c_char) {}
        on_view(self.shared.id, move |fns, view, _| {
            // SAFETY: a live view, a NUL-terminated script; `ignored` keeps nothing.
            unsafe {
                (fns.nimbra_wpe_view_evaluate)(view, script.as_ptr(), ignored, std::ptr::null_mut())
            };
        });
    }

    /// Gives WebKit the keyboard: what is typed while the editor's element has the app's
    /// focus goes to the page.
    pub fn focus(&self) {
        self.shared.take_keyboard();
    }

    /// Takes the keyboard back from WebKit.
    pub fn blur(&self) {
        self.shared.blur();
    }

    /// WebKit's colour where the page has not drawn: the page's own.
    pub fn set_background(&self, (r, g, b): (u8, u8, u8)) {
        on_view(self.shared.id, move |fns, view, _| {
            // SAFETY: a live view.
            unsafe {
                (fns.nimbra_wpe_view_set_background)(
                    view,
                    r as f64 / 255.,
                    g as f64 / 255.,
                    b as f64 / 255.,
                )
            };
        });
    }

    /// The window's scale, which follows the monitor it is on: the page is drawn at it,
    /// rounded up to a whole one (`page_scale`).
    pub fn set_scale(&self, scale: f32) {
        let scale = super::page_scale(scale);
        if scale > 0. && self.shared.scale.replace(scale) != scale {
            on_view(self.shared.id, move |fns, view, _| {
                // SAFETY: a live view.
                unsafe { (fns.nimbra_wpe_view_set_scale)(view, scale as f64) };
            });
        }
    }

    /// The page's zoom (1 at its own size), with the mail text size.
    pub fn set_zoom(&self, zoom: f32) {
        on_view(self.shared.id, move |fns, view, _| {
            // SAFETY: a live view.
            unsafe { (fns.nimbra_wpe_view_set_zoom)(view, zoom as f64) };
        });
    }

    /// Where the editor is, in window points.
    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        let s = &self.shared;
        s.placed.set(Some((x, y, width.max(1.), height.max(1.))));
        let size = (width.round().max(1.) as i32, height.round().max(1.) as i32);
        if s.given.replace(size) != size {
            on_view(s.id, move |fns, view, _| {
                // SAFETY: a live view.
                unsafe { (fns.nimbra_wpe_view_resize)(view, size.0, size.1) };
            });
        }
        self.update_visible();
    }

    pub fn set_visible(&self, visible: bool) {
        self.shared.shown.set(visible);
        self.update_visible();
    }

    /// Whether its frames are drawn: not until its page has drawn what it was given.
    pub fn set_opaque(&self, opaque: bool) {
        self.shared.opaque.set(opaque);
    }

    /// Tells WebKit the view is on screen once it is both shown and placed: until then it
    /// need not draw.
    fn update_visible(&self) {
        let s = &self.shared;
        let visible = s.shown.get() && s.placed.get().is_some();
        if s.visible.replace(visible) != visible {
            on_view(s.id, move |fns, view, _| {
                // SAFETY: a live view.
                unsafe { (fns.nimbra_wpe_view_set_visible)(view, c_int::from(visible)) };
            });
        }
    }

    /// Where it takes the mouse, at the place last set (`set_bounds`).
    pub fn prepaint(&self, window: &mut Window) -> Option<Hitbox> {
        let (x, y, width, height) = self.shared.placed.get()?;
        let bounds = Bounds::new(point(px(x), px(y)), size(px(width), px(height)));
        Some(window.insert_hitbox(bounds, HitboxBehavior::Normal))
    }

    /// Draws the latest frame where it was placed and takes the input over it (`hitbox`,
    /// from `prepaint`) and, while `focus` has the app's focus and WebKit the keyboard, the
    /// keys and the input method's text.
    pub fn paint(
        &self,
        hitbox: Option<Hitbox>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let s = &self.shared;
        s.focus.replace(Some(focus.clone()));
        self.take_keys(cx);
        // A pop-up of the app's taking the keyboard (a menu) leaves it in front: the page
        // would close its own bars on losing the focus.
        s.front.set(
            window.is_window_active() || cx.active_window().is_some_and(crate::popup::is_popup),
        );
        s.tell_focus();
        let Some(hitbox) = hitbox.filter(|_| s.shown.get()) else {
            return;
        };
        if s.opaque.get() {
            // Cut to where it is.
            let frame = s.frame.borrow();
            frame.paint(
                hitbox.bounds.origin,
                Some(hitbox.bounds),
                super::page_scale(window.scale_factor()),
                window,
            );
        }
        window.set_cursor_style(s.cursor.get(), &hitbox);
        window.handle_input(focus, Input(s.clone()), cx);
        self.listen(hitbox, window);
    }

    /// The keys, before the app's shortcuts see them, while the page has the keyboard: as a
    /// native view had them. Taken once, for as long as the editor lives.
    fn take_keys(&self, cx: &mut App) {
        if self.shared.keys.borrow().is_some() {
            return;
        }
        let editor = Rc::downgrade(&self.shared);
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let Some(s) = editor.upgrade().filter(|s| s.has_keys(window)) else {
                return;
            };
            let keystroke = &event.keystroke;
            // An open menu's, which hears it even so. Left to the window, a letter would run
            // a shortcut (A: Reply all).
            if super::menu_has_keys(window, cx) {
                cx.stop_propagation();
                return;
            }
            // Quit and Settings mean nothing in text: the app runs them.
            if crate::webview::menu::is_apps(keystroke, cx) {
                return;
            }
            if keys::pastes(keystroke) {
                seed_clipboard(cx);
            }
            // GPUI leaves Shift out of symbols' keystrokes; the page needs it.
            let shift = window.modifiers().shift;
            let composing = s.preedit.borrow().is_some();
            // A key WebKit has no key for (a dead key) is left to GPUI, whose input method
            // composes it and hands the result to `Input`.
            let Some(down) = keys::key_down(keystroke, shift, composing) else {
                return;
            };
            // The second key of a dead-key sequence brings the composed text: it replaces
            // what is being composed.
            if down.ends.is_some() {
                s.preedit.take();
            }
            s.key_down(down);
            // WebKit types the key itself: GPUI must neither run a shortcut for it nor hand
            // its text to the input handler as well.
            cx.stop_propagation();
        });
        self.shared.keys.replace(Some(keys));
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window) {
        let (s, over) = (self.shared.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !over.is_hovered(window) {
                return;
            }
            if let Some(focus) = s.focus.borrow().as_ref() {
                window.focus(focus, cx);
            }
            s.take_keyboard();
            let button = button(event.button);
            s.pressed.set(s.pressed.get() | button_bit(button));
            if event.button == MouseButton::Right {
                s.right_click.set(event.position);
            }
            let (x, y) = s.local(event.position);
            let (count, mods) = (
                event.click_count as u32,
                modifiers(&event.modifiers, s.pressed.get()),
            );
            s.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_pointer)(view, 0, x, y, button, count, mods)
            });
            cx.stop_propagation();
        });
        let s = self.shared.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            let bit = button_bit(button(event.button));
            if phase != DispatchPhase::Bubble || s.pressed.get() & bit == 0 {
                return;
            }
            s.pressed.set(s.pressed.get() & !bit);
            let (x, y) = s.local(event.position);
            let (button, mods) = (
                button(event.button),
                modifiers(&event.modifiers, s.pressed.get()),
            );
            s.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_pointer)(view, 1, x, y, button, 0, mods)
            });
            if event.button == MouseButton::Left {
                let s = s.clone();
                super::offer_selection(cx, move |script, answer| {
                    // SAFETY: a live view, a NUL-terminated script; `answer` takes no data.
                    s.send(move |fns, view| unsafe {
                        (fns.nimbra_wpe_view_evaluate)(
                            view,
                            script.as_ptr(),
                            answer,
                            std::ptr::null_mut(),
                        )
                    });
                });
            }
            cx.stop_propagation();
        });
        let (s, over) = (self.shared.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let inside = over.is_hovered(window);
            let (x, y) = s.local(event.position);
            if inside || s.pressed.get() != 0 {
                s.inside.set(inside);
                let mods = modifiers(&event.modifiers, s.pressed.get());
                s.send(move |fns, view| unsafe {
                    (fns.nimbra_wpe_view_pointer)(view, 2, x, y, 0, 0, mods)
                });
            } else if s.inside.replace(false) {
                s.send(move |fns, view| unsafe {
                    (fns.nimbra_wpe_view_pointer)(view, 3, x, y, 0, 0, 0)
                });
            }
        });
        // The page scrolls itself, both ways.
        let (s, over) = (self.shared.clone(), hitbox);
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !over.should_handle_scroll(window) {
                return;
            }
            let (dx, dy, precise) = match event.delta {
                ScrollDelta::Pixels(delta) => (f32::from(delta.x), f32::from(delta.y), 1),
                ScrollDelta::Lines(delta) => (delta.x, delta.y, 0),
            };
            let (x, y) = s.local(event.position);
            let mods = modifiers(&event.modifiers, 0);
            s.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_scroll)(view, dx as f64, dy as f64, precise, x, y, mods)
            });
            cx.stop_propagation();
        });
        // Key-downs are taken before the app's shortcuts (`take_keys`); key-ups need not be.
        let s = self.shared.clone();
        window.on_key_event(move |event: &KeyUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !s.has_keys(window) {
                return;
            }
            let shift = window.modifiers().shift;
            if let Some(key) = keys::wpe_key(&event.keystroke, shift) {
                let mods = keys::modifiers(&event.keystroke, shift);
                s.send(move |fns, view| unsafe {
                    (fns.nimbra_wpe_view_key)(view, 0, key.keycode, key.keyval, mods)
                });
            }
            cx.stop_propagation();
        });
    }
}

impl Shared {
    fn send(&self, work: impl FnOnce(&'static super::Fns, loader::View) + Send + 'static) {
        on_view(self.id, move |fns, view, _| work(fns, view));
    }

    fn editing(&self, command: &'static str) {
        let command = c_string(command);
        // SAFETY: a live view, a NUL-terminated command.
        self.send(move |fns, view| unsafe {
            (fns.nimbra_wpe_view_editing_command)(view, command.as_ptr())
        });
    }

    fn take_keyboard(&self) {
        self.keyboard.set(true);
        self.tell_focus();
    }

    fn blur(&self) {
        if self.keyboard.replace(false) {
            self.preedit.take();
            self.tell_focus();
        }
    }

    /// Tells WebKit whether it has the focus, when that changed: while it has the keyboard
    /// and its window is in front.
    fn tell_focus(&self) {
        let focused = self.keyboard.get() && self.front.get();
        if self.told.replace(focused) != focused {
            // SAFETY: a live view.
            self.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_focus)(view, c_int::from(focused))
            });
        }
    }

    /// Whether the keys in `window` are the page's: WebKit has the keyboard, and the
    /// element the editor is drawn in has the app's focus.
    fn has_keys(&self, window: &Window) -> bool {
        window.window_handle() == self.window
            && self.keyboard.get()
            && self.shown.get()
            && self
                .focus
                .borrow()
                .as_ref()
                .is_some_and(|focus| focus.is_focused(window))
    }

    fn key_down(&self, down: keys::KeyDown) {
        let keys::KeyDown {
            key,
            modifiers,
            ends,
        } = down;
        match ends {
            Some(text) => {
                let text = c_string(&text);
                // SAFETY: a live view, a NUL-terminated text.
                self.send(move |fns, view| unsafe {
                    (fns.nimbra_wpe_view_key_ending)(
                        view,
                        key.keycode,
                        key.keyval,
                        modifiers,
                        text.as_ptr(),
                    )
                });
            }
            // SAFETY: a live view.
            None => self.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_key)(view, 1, key.keycode, key.keyval, modifiers)
            }),
        }
    }

    fn preedit(&self, text: &str, cursor: usize) {
        let text = c_string(text);
        // SAFETY: a live view, a NUL-terminated text.
        self.send(move |fns, view| unsafe {
            (fns.nimbra_wpe_im_preedit)(view, text.as_ptr(), cursor as c_uint)
        });
    }

    fn commit(&self, text: &str) {
        let text = c_string(text);
        // SAFETY: a live view, a NUL-terminated text.
        self.send(move |fns, view| unsafe { (fns.nimbra_wpe_im_commit)(view, text.as_ptr()) });
    }

    /// `at` (window points) in the view's own points.
    fn local(&self, at: gpui::Point<Pixels>) -> (f64, f64) {
        let (x, y, _, _) = self.placed.get().unwrap_or_default();
        ((f32::from(at.x) - x) as f64, (f32::from(at.y) - y) as f64)
    }

    /// The pointer's shape WebKit asks for; true when it changed.
    fn set_cursor(&self, name: &str) -> bool {
        let cursor = match name {
            "pointer" => CursorStyle::PointingHand,
            "text" | "auto" => CursorStyle::IBeam,
            "not-allowed" | "no-drop" => CursorStyle::OperationNotAllowed,
            _ => CursorStyle::Arrow,
        };
        self.cursor.replace(cursor) != cursor
    }

    /// Its web process ended: the page is loaded again, which says it is ready, and the
    /// editor loads what is being written back into it (the app keeps every change).
    fn reload(&self) {
        let page = self.page.clone();
        self.opaque.set(false);
        on_view(self.id, move |fns, view, sink| {
            sink.loads.set(sink.loads.get() + 1);
            // SAFETY: a live view, a NUL-terminated page.
            unsafe { (fns.nimbra_wpe_view_load_html)(view, page.as_ptr()) };
        });
    }

    fn menu(self: &Rc<Self>, flags: i32) -> crate::webview::menu::EmailMenu {
        let editor = Rc::downgrade(self);
        crate::webview::menu::EmailMenu::new(
            self.window,
            self.right_click.get(),
            menu_items(&self.guesses.take(), flags),
            move |item, cx| {
                if let Some(editor) = editor.upgrade() {
                    editor.pick(item, cx);
                }
            },
        )
    }

    fn pick(&self, item: &crate::webview::menu::EmailMenuItem, cx: &mut App) {
        use crate::webview::menu::EmailMenuItem;
        match item {
            EmailMenuItem::Guess(index, _) => {
                let index = *index as c_int;
                // SAFETY: a live view.
                self.send(move |fns, view| unsafe {
                    (fns.nimbra_wpe_view_menu_guess)(view, index)
                });
            }
            EmailMenuItem::Cut => self.editing("Cut"),
            EmailMenuItem::Copy => self.editing("Copy"),
            EmailMenuItem::Paste => {
                seed_clipboard(cx);
                self.editing("Paste");
            }
            EmailMenuItem::SelectAll => self.editing("SelectAll"),
            EmailMenuItem::OpenLink(_) | EmailMenuItem::CopyLink(_) | EmailMenuItem::Image(..) => {}
        }
    }
}

/// The items of the editor's right-click menu: the spelling suggestions for the word under
/// it, then Cut, Copy and Paste where they apply, and Select all.
fn menu_items(guesses: &[String], flags: i32) -> Vec<crate::webview::menu::EmailMenuItem> {
    use crate::webview::menu::EmailMenuItem;
    let mut items: Vec<_> = guesses
        .iter()
        .enumerate()
        .map(|(index, word)| EmailMenuItem::Guess(index, word.clone()))
        .collect();
    let (selection, editable) = (flags & SELECTION != 0, flags & EDITABLE != 0);
    if selection && editable {
        items.push(EmailMenuItem::Cut);
    }
    if selection {
        items.push(EmailMenuItem::Copy);
    }
    if editable {
        items.push(EmailMenuItem::Paste);
    }
    items.push(EmailMenuItem::SelectAll);
    items
}

/// Puts the system's clipboard in WebKit's, before a paste reaches the page: its text, its
/// HTML and a picture. Always, empty when the system has nothing, so a paste never brings
/// back what was copied before. The page filters what is pasted.
fn seed_clipboard(cx: &mut App) {
    let item = cx.read_from_clipboard();
    let text = item
        .as_ref()
        .and_then(|item| item.text())
        .map(|t| c_string(&t));
    let html = item.as_ref().and_then(|item| item.html()).map(c_string);
    let image = item.as_ref().and_then(|item| {
        item.entries().iter().find_map(|entry| match entry {
            gpui::ClipboardEntry::Image(image) => {
                Some((c_string(image.format.mime_type()), image.bytes.clone()))
            }
            _ => None,
        })
    });
    run(move || {
        let Some(fns) = fns() else {
            return;
        };
        let pointer =
            |text: &Option<CString>| text.as_ref().map_or(std::ptr::null(), |t| t.as_ptr());
        let (mime, bytes) = image
            .as_ref()
            .map_or((std::ptr::null(), &[][..]), |(mime, bytes)| {
                (mime.as_ptr(), &bytes[..])
            });
        // SAFETY: NUL-terminated strings or null, and `bytes.len()` bytes, alive for the call.
        unsafe {
            (fns.nimbra_wpe_set_clipboard_rich)(
                pointer(&text),
                pointer(&html),
                mime,
                bytes.as_ptr(),
                bytes.len(),
            )
        };
    });
}

/// Handles an event of an editor's (`super::handle`); any other comes back.
pub(super) fn handle(
    event: Event,
    redraw: &mut Vec<gpui::AnyWindowHandle>,
    cx: &mut App,
) -> Option<Event> {
    let editor =
        |id: u64| EDITORS.with(|editors| editors.borrow().get(&id).and_then(Weak::upgrade));
    let mut redraw_of = |editor: &Shared| {
        if !redraw.contains(&editor.window) {
            redraw.push(editor.window);
        }
    };
    let id = match &event {
        Event::Frame(id)
        | Event::Loaded(id)
        | Event::Ended(id)
        | Event::Hovered(id, _)
        | Event::Cursor(id, _)
        | Event::Open(id, _)
        | Event::Menu(id, ..)
        | Event::Ipc(id, _)
        | Event::Caret(id, _)
        | Event::Editable(id, _)
        | Event::ImReset(id)
        | Event::Guesses(id, _)
        | Event::Plugged(id) => *id,
        Event::Copied(_) | Event::CopiedHtml(_) | Event::Selected(_) => return Some(event),
    };
    if id < FIRST_ID {
        return Some(event);
    }
    let editor = editor(id)?;
    match event {
        Event::Frame(_) => {
            if let Some(drawn) = PENDING.take(id) {
                editor.frame.borrow_mut().take(drawn);
                redraw_of(&editor);
            }
        }
        Event::Cursor(_, name) => {
            if editor.set_cursor(&name) {
                redraw_of(&editor);
            }
        }
        Event::Ended(_) => editor.reload(),
        Event::Plugged(_) => redraw_of(&editor),
        Event::Ipc(_, message) => (editor.on_message)(&message),
        Event::Caret(_, caret) => {
            if editor.caret.replace(Some(caret)) != Some(caret) {
                // The candidate window follows.
                let _ = cx.update_window(editor.window, |_, window, _| {
                    window.invalidate_character_coordinates()
                });
            }
        }
        Event::Editable(_, editable) => editor.editable.set(editable),
        Event::ImReset(_) => {
            editor.preedit.take();
        }
        Event::Guesses(_, words) => {
            editor.guesses.replace(words);
        }
        Event::Menu(_, _, _, flags) => {
            crate::webview::menu::open_menu(editor.menu(flags), cx);
        }
        // Nothing of its own loads, and nothing in it is followed.
        Event::Loaded(_) | Event::Hovered(..) | Event::Open(..) => {}
        Event::Copied(_) | Event::CopiedHtml(_) | Event::Selected(_) => {}
    }
    None
}

impl Drop for WpeEditor {
    fn drop(&mut self) {
        let s = &self.shared;
        EDITORS.with(|editors| editors.borrow_mut().remove(&s.id));
        let id = s.id;
        super::a11y::unplug(id);
        run(move || {
            let Some((view, sink)) = MADE.with(|made| made.borrow_mut().remove(&id)) else {
                return;
            };
            if let Some(fns) = fns() {
                // SAFETY: made in `new`, freed once, here; no callback reaches the sink after.
                unsafe { (fns.nimbra_wpe_view_free)(view) };
            }
            // SAFETY: made in `new`, its view gone.
            drop(unsafe { Box::from_raw(sink) });
            // No frame comes after: let go of one still waiting.
            PENDING.take(id);
        });
    }
}

/// The platform's input method, through GPUI: what it composes is shown by WebKit as the
/// page's composition, what it commits is typed there, and the candidate window sits at
/// WebKit's caret. Ranges are UTF-16, within the composition: the page's own text stays in
/// WebKit.
struct Input(Rc<Shared>);

impl gpui::InputHandler for Input {
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut App,
    ) -> Option<UTF16Selection> {
        let at = self
            .0
            .preedit
            .borrow()
            .as_ref()
            .map_or(0, |(_, cursor)| *cursor);
        Some(UTF16Selection {
            range: at..at,
            reversed: false,
        })
    }

    fn marked_text_range(&mut self, _: &mut Window, _: &mut App) -> Option<Range<usize>> {
        self.0
            .preedit
            .borrow()
            .as_ref()
            .map(|(text, _)| 0..text.encode_utf16().count())
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<String> {
        let preedit = self.0.preedit.borrow();
        let (text, _) = preedit.as_ref()?;
        let units: Vec<u16> = text.encode_utf16().collect();
        let range = range.start.min(units.len())..range.end.min(units.len());
        *adjusted = Some(range.clone());
        Some(String::from_utf16_lossy(&units[range]))
    }

    /// Committed text, or (empty) the composition dropped. Under an open menu, only what
    /// was being composed before it opened.
    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        let composing = self.0.preedit.take().is_some();
        if !text.is_empty() {
            if composing || !super::menu_has_keys(window, cx) {
                self.0.commit(text);
            }
        } else if composing {
            self.0.preedit("", 0);
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if text.is_empty() {
            if self.0.preedit.take().is_some() {
                self.0.preedit("", 0);
            }
            return;
        }
        if self.0.preedit.borrow().is_none() && super::menu_has_keys(window, cx) {
            return;
        }
        let (cursor, chars) = preedit_cursor(text, selected);
        self.0.preedit.replace(Some((text.to_owned(), cursor)));
        self.0.preedit(text, chars);
    }

    /// The composition is kept as typed (a click while composing).
    fn unmark_text(&mut self, _: &mut Window, _: &mut App) {
        if let Some((text, _)) = self.0.preedit.take() {
            self.0.commit(&text);
        }
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let [x, y, width, height] = self.0.caret.get()?;
        let (left, top, _, _) = self.0.placed.get()?;
        Some(Bounds::new(
            point(px(left + x), px(top + y)),
            size(px(width), px(height)),
        ))
    }

    fn character_index_for_point(
        &mut self,
        _: gpui::Point<Pixels>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<usize> {
        None
    }

    /// Only while an editable field in the page has the keyboard (on Wayland, this turns
    /// the compositor's text input on).
    fn accepts_text_input(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.0.editable.get() && self.0.keyboard.get()
    }
}

/// Where the cursor is in a composition `text` the input method selected `selected` of
/// (UTF-16; none is its end): in UTF-16, and in characters, as WebKit counts.
fn preedit_cursor(text: &str, selected: Option<Range<usize>>) -> (usize, usize) {
    let units: Vec<u16> = text.encode_utf16().collect();
    let cursor = selected.map_or(units.len(), |range| range.end.min(units.len()));
    let chars = String::from_utf16_lossy(&units[..cursor]).chars().count();
    (cursor, chars)
}

/// WebKit's number for a mouse button.
fn button(button: MouseButton) -> u32 {
    match button {
        MouseButton::Middle => 2,
        MouseButton::Right => 3,
        _ => 1,
    }
}

/// A button's bit among WPE's modifiers.
fn button_bit(button: u32) -> u32 {
    1 << (7 + button)
}

/// WPE's modifiers: the keys held, and the buttons `pressed` (as `button_bit`).
fn modifiers(modifiers: &gpui::Modifiers, pressed: u32) -> u32 {
    let mut bits = pressed;
    if modifiers.control {
        bits |= keys::CONTROL;
    }
    if modifiers.shift {
        bits |= keys::SHIFT;
    }
    if modifiers.alt {
        bits |= keys::ALT;
    }
    if modifiers.platform {
        bits |= keys::META;
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::webview::menu::EmailMenuItem;

    #[test]
    fn the_menu_offers_suggestions_then_what_applies() {
        let guesses = ["This".to_string(), "Thai".to_string()];
        assert_eq!(
            menu_items(&guesses, SELECTION | EDITABLE),
            [
                EmailMenuItem::Guess(0, "This".into()),
                EmailMenuItem::Guess(1, "Thai".into()),
                EmailMenuItem::Cut,
                EmailMenuItem::Copy,
                EmailMenuItem::Paste,
                EmailMenuItem::SelectAll
            ]
        );
        // Nothing selected in the message: only Paste and Select all.
        assert_eq!(
            menu_items(&[], EDITABLE),
            [EmailMenuItem::Paste, EmailMenuItem::SelectAll]
        );
        // Selected text that cannot be edited (the signature's preview).
        assert_eq!(
            menu_items(&[], SELECTION),
            [EmailMenuItem::Copy, EmailMenuItem::SelectAll]
        );
    }

    #[test]
    fn the_composition_cursor_is_counted_as_webkit_counts() {
        // At the end when the input method says nothing.
        assert_eq!(preedit_cursor("にほん", None), (3, 3));
        assert_eq!(preedit_cursor("にほん", Some(1..1)), (1, 1));
        // An emoji is two UTF-16 units and one character.
        assert_eq!(preedit_cursor("😀a", Some(3..3)), (3, 2));
        // Past the end, it stays at the end.
        assert_eq!(preedit_cursor("ab", Some(9..9)), (2, 2));
    }
}

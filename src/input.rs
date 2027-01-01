//! A single-line text field.
//!
//! Adapted from the `input` example that ships with GPUI (Apache-2.0), which implements
//! typing, selection, clipboard and IME on top of the platform text input handler. Added
//! here: theming, a few public accessors, and events so a parent view can chain fields
//! and build a multi-line editor out of several of them.

use std::ops::Range;
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, GlobalElementId, Hsla, KeyBinding,
    LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point,
    ShapedLine, SharedString, Style, TextRun, UTF16Selection, UnderlineStyle, Window, WrappedLine,
    actions, div, fill, point, prelude::*, px, relative, size,
};
use unicode_segmentation::*;

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        SelectToStart,
        SelectToEnd,
        DeleteWordLeft,
        DeleteWordRight,
        DeleteToStart,
        DeleteToEnd,
        TextStart,
        TextEnd,
        SelectToTextStart,
        SelectToTextEnd,
        Undo,
        Redo,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Enter,
        NewLine,
        Submit,
        Up,
        Down,
        Tab,
        BackTab,
    ]
);

/// What a field tells its parent so several fields can act as one form or editor.
pub enum InputEvent {
    Enter,
    /// Backspace pressed with the cursor at the very start.
    BackspaceAtStart,
    Up,
    Down,
    Tab,
    /// Shift-Tab: back to the field before.
    BackTab,
    /// The text was edited by typing, pasting or deleting (not by `set`).
    Changed,
    /// The field lost the keyboard (Tab, a click elsewhere): what was typed is done.
    Blur,
}

impl EventEmitter<InputEvent> for TextInput {}

/// Keys for every text field. They only apply while a field has focus.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(bindings());
}

/// The text fields' keys (`bind_keys`).
pub fn bindings() -> Vec<KeyBinding> {
    let context = Some("TextInput");
    let mut bindings = vec![
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        crate::shortcuts::fixed("secondary-a", SelectAll, context),
        crate::shortcuts::fixed("secondary-v", Paste, context),
        crate::shortcuts::fixed("secondary-c", Copy, context),
        crate::shortcuts::fixed("secondary-z", Undo, context),
        crate::shortcuts::fixed("secondary-shift-z", Redo, context),
        crate::shortcuts::fixed("secondary-x", Cut, context),
        KeyBinding::new("ctrl-a", SelectAll, context),
        KeyBinding::new("ctrl-v", Paste, context),
        KeyBinding::new("ctrl-c", Copy, context),
        KeyBinding::new("ctrl-x", Cut, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        // Emacs' line end, as in every Mac field (⌃A stays Select All).
        KeyBinding::new("ctrl-e", End, context),
        // By word and to either end; `line_or_word_keys` has the system's own.
        KeyBinding::new("alt-left", WordLeft, context),
        KeyBinding::new("alt-right", WordRight, context),
        KeyBinding::new("alt-shift-left", SelectWordLeft, context),
        KeyBinding::new("alt-shift-right", SelectWordRight, context),
        KeyBinding::new("shift-home", SelectToStart, context),
        KeyBinding::new("shift-end", SelectToEnd, context),
        KeyBinding::new("alt-backspace", DeleteWordLeft, context),
        KeyBinding::new("alt-delete", DeleteWordRight, context),
        crate::shortcuts::fixed("ctrl-secondary-space", ShowCharacterPalette, context),
        KeyBinding::new("enter", Enter, context),
        crate::shortcuts::fixed("secondary-enter", Submit, Some("TextInput && multiline")),
        KeyBinding::new("shift-enter", NewLine, Some("TextInput && multiline")),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("tab", Tab, context),
        KeyBinding::new("shift-tab", BackTab, context),
    ];
    bindings.extend(line_or_word_keys(context));
    bindings.extend(insert_keys(context));
    crate::shortcuts::unique(bindings)
}

/// Keys for stepping through the command palette, search panel, and Space/Home menus with
/// Ctrl+P and Ctrl+N. Off a Mac these are Compose and Print, which apply everywhere: the
/// later binding wins, so these are bound after the shortcuts. If the user gave either key
/// to `command-palette`, keep it free in the palette so it still toggles closed.
pub fn palette_bindings(overrides: &crate::shortcuts::Overrides) -> Vec<KeyBinding> {
    let toggle = crate::shortcuts::find("command-palette")
        .map(|s| crate::shortcuts::keys_in(overrides, s))
        .unwrap_or_default();
    let bound_to_palette = |key: &str| {
        toggle.iter().any(|k| {
            crate::shortcuts::keystroke(k)
                .is_some_and(|ks| ks.modifiers == gpui::Modifiers::control() && ks.key == key)
        })
    };
    let mut bindings = Vec::new();
    for context in ["Palette > TextInput", "Finder > TextInput", "SpaceMenu"] {
        if !(context == "Palette > TextInput" && bound_to_palette("p")) {
            bindings.push(KeyBinding::new("ctrl-p", Up, Some(context)));
        }
        if !(context == "Palette > TextInput" && bound_to_palette("n")) {
            bindings.push(KeyBinding::new("ctrl-n", Down, Some(context)));
        }
    }
    bindings
}

/// The older keys for the clipboard, which the fields of Windows and Linux take beside
/// Ctrl+C, V and X: Ctrl+Insert copies, Shift+Insert pastes, Shift+Delete cuts. A Mac's
/// keyboard has no Insert, and its fields know none of them.
fn insert_keys(context: Option<&str>) -> Vec<KeyBinding> {
    if cfg!(target_os = "macos") {
        return Vec::new();
    }
    vec![
        KeyBinding::new("ctrl-insert", Copy, context),
        KeyBinding::new("shift-insert", Paste, context),
        KeyBinding::new("shift-delete", Cut, context),
    ]
}

/// The arrows, Backspace and Delete with the system's main modifier: ⌘ goes by line in a
/// Mac's fields, Ctrl by word in Linux's and Windows'. So these are not "secondary-" keys.
/// The whole text's ends are ⌘↑ and ⌘↓ on a Mac, Ctrl+Home and Ctrl+End elsewhere.
fn line_or_word_keys(context: Option<&str>) -> Vec<KeyBinding> {
    if cfg!(target_os = "macos") {
        // In a field of one line ⌘↑ and ⌘↓ stay the parent's.
        let lines = Some("TextInput && multiline");
        vec![
            KeyBinding::new("cmd-up", TextStart, lines),
            KeyBinding::new("cmd-down", TextEnd, lines),
            KeyBinding::new("shift-cmd-up", SelectToTextStart, lines),
            KeyBinding::new("shift-cmd-down", SelectToTextEnd, lines),
            KeyBinding::new("cmd-left", Home, context),
            KeyBinding::new("cmd-right", End, context),
            KeyBinding::new("shift-cmd-left", SelectToStart, context),
            KeyBinding::new("shift-cmd-right", SelectToEnd, context),
            KeyBinding::new("cmd-backspace", DeleteToStart, context),
            KeyBinding::new("cmd-delete", DeleteToEnd, context),
        ]
    } else {
        vec![
            KeyBinding::new("ctrl-home", TextStart, context),
            KeyBinding::new("ctrl-end", TextEnd, context),
            KeyBinding::new("ctrl-shift-home", SelectToTextStart, context),
            KeyBinding::new("ctrl-shift-end", SelectToTextEnd, context),
            KeyBinding::new("ctrl-y", Redo, context),
            KeyBinding::new("ctrl-left", WordLeft, context),
            KeyBinding::new("ctrl-right", WordRight, context),
            KeyBinding::new("ctrl-shift-left", SelectWordLeft, context),
            KeyBinding::new("ctrl-shift-right", SelectWordRight, context),
            KeyBinding::new("ctrl-backspace", DeleteWordLeft, context),
            KeyBinding::new("ctrl-delete", DeleteWordRight, context),
        ]
    }
}

const SECRET_DOT: &str = "•";

pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    /// The placeholder in the language shown, for a field that outlives a change of
    /// language (`translated`): looked up as it draws, in place of `placeholder`.
    hint: Option<fn() -> SharedString>,
    /// What a screen reader calls the field (`set_label`); the placeholder when unset.
    label: Option<SharedString>,
    /// Whether the field's suggestions are open, for a field that offers them
    /// (`set_expanded`): a screen reader then hears it as a combo box.
    expanded: Option<bool>,
    /// Colours for the placeholder, the cursor and the selection, as they were given: see
    /// `tones`.
    pub muted: Hsla,
    pub accent: Hsla,
    /// They are the theme's of when the field was made: light then, or dark.
    made_dark: Option<bool>,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    /// How far the line is scrolled left, so the cursor stays in view in a narrow field.
    scroll_x: Pixels,
    is_selecting: bool,
    /// What a drag with the button held selects by: characters, or after a double-click
    /// whole words from the word it picked (`drag_origin`), or after a triple-click all.
    drag_unit: DragUnit,
    drag_origin: Range<usize>,
    /// Where the button went down, and the pointer since it left there (`dragged`).
    pressed_at: Point<Pixels>,
    dragged_to: Option<Point<Pixels>>,
    /// The last step of a drag that scrolls the line (`drag_step`).
    stepped: Option<Instant>,
    /// A password: drawn as dots, and never copied out.
    secret: bool,
    /// The cursor's blink: whether it shows now, which blink is current (a newer one ends
    /// the one before), whether one is running, and whether the field had focus when last
    /// drawn (a blink ends once it has not).
    cursor_shown: bool,
    blink_epoch: usize,
    blinking: bool,
    focused: bool,
    /// The window the field was last drawn in: its blink ends while that window is in the
    /// background (`window_in_front`), and starts again once it is in front.
    window: Option<gpui::AnyWindowHandle>,
    /// Tab and Shift-Tab move the window's focus on (its next tab stop), the field being
    /// one, instead of telling the parent (`tab_moves_focus`).
    tab_moves_focus: bool,
    /// Tells the parent when the field loses focus (`InputEvent::Blur`); set up on first draw,
    /// which is the first time a window is at hand.
    blur: Option<gpui::Subscription>,
    /// Shown but not usable (`set_disabled`): no cursor, no typing, no clicks.
    disabled: bool,
    /// Sized by the text around it (`fit_text`): the line its parent's text has, in place of
    /// the form fields' 24 pt line.
    fits_text: bool,
    /// Several lines (`multiline`): Return starts a new one, long ones wrap, and the field
    /// grows to fit them. Its layout as last drawn, a wrapped line for each line of text.
    multiline: bool,
    /// Return is done there too, and Shift-Return starts a new line (`return_submits`).
    return_submits: bool,
    wrapped: Vec<WrappedLine>,
    line_h: Pixels,
    /// Home put the caret here, at the start of a row a long line wraps to. The offset is
    /// also the end of the row above, where the caret is drawn otherwise (`caret_point`).
    row_start: Option<usize>,
    /// What ⌘Z takes back, and ⇧⌘Z does again (`undo`).
    history: History,
}

/// A field's text and selection at one time.
#[derive(Clone, Debug)]
struct Snapshot {
    text: SharedString,
    selected: Range<usize>,
    reversed: bool,
}

/// What an edit is, to tell which ones undo together.
#[derive(Clone, Copy, Debug, PartialEq)]
enum EditKind {
    /// One character typed; whether it is a space.
    Typed { space: bool },
    /// One character deleted, by Backspace or Delete.
    Deleted,
    /// An input method composing: all of it is one step.
    Composed,
    /// A paste, a word deleted, a selection replaced: a step of its own.
    Whole,
}

/// The edits made in a field by hand, to take back and do again. Never a password's.
#[derive(Default)]
struct History {
    /// The field before each step, the oldest first, and after each step taken back.
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// The last edit, and where it left the caret: the next one joins its step only there.
    last: Option<(EditKind, usize)>,
    /// Edited since it got the keyboard: ⌘Z is then the field's alone, with nothing left to
    /// take back too, and never goes on to undo something done to the mail.
    touched: bool,
}

/// The most steps a field keeps.
const STEPS: usize = 200;

impl History {
    /// An edit of `kind` is about to change `before`, starting at `from`.
    fn record(&mut self, kind: EditKind, from: usize, before: Snapshot) {
        use EditKind::*;
        self.touched = true;
        self.redo.clear();
        let joins = self.last.is_some_and(|(last, at)| {
            at == from
                && match (last, kind) {
                    // A word and the space after it, then the next word.
                    (Typed { space: was }, Typed { space }) => space || !was,
                    (Deleted, Deleted) | (Composed, Composed) => true,
                    _ => false,
                }
        });
        if !joins {
            if self.undo.len() == STEPS {
                self.undo.remove(0);
            }
            self.undo.push(before);
        }
    }

    /// Takes the last step back (or, `again`, does it again), the field being `now`: what
    /// the field is then.
    fn step(&mut self, again: bool, now: Snapshot) -> Option<Snapshot> {
        self.last = None;
        let (from, to) = if again {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        // A composition given up left the text as it was: no step to see.
        while let Some(then) = from.pop() {
            if then.text != now.text {
                to.push(now);
                return Some(then);
            }
        }
        None
    }

    /// Whether ⌘Z and ⇧⌘Z are the field's, rather than the window's.
    fn takes_keys(&self) -> bool {
        self.touched || !self.undo.is_empty() || !self.redo.is_empty()
    }
}

/// How long the cursor stays on and off as it blinks, and how long it holds still after
/// typing or moving before it blinks again: as macOS's own fields do.
const BLINK: Duration = Duration::from_millis(530);
const BLINK_PAUSE: Duration = Duration::from_millis(500);

/// Whether a window is in front: only there does a text cursor show and blink, as in the
/// system's own fields. That is the active window, or a pop-up of the app while the app is
/// in front (a menu's search takes the typing even where the window it opened from kept
/// the keyboard). A window in the background shows none, and wakes nothing to blink it.
/// Activity, not visibility: a change of activity draws the window again, which starts the
/// blink again, but a change of visibility alone does not.
pub fn window_in_front(window: &Window, cx: &App) -> bool {
    window.is_window_active()
        || (cx.active_window().is_some() && crate::popup::is_popup(window.window_handle()))
}

impl TextInput {
    pub fn new(cx: &mut Context<Self>, placeholder: &str, muted: Hsla, accent: Hsla) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: "".into(),
            placeholder: placeholder.to_string().into(),
            hint: None,
            label: None,
            expanded: None,
            muted,
            accent,
            made_dark: {
                let dark = crate::theme::shown_dark();
                let t = crate::theme::Theme::of(dark);
                ([t.faint, t.text3].contains(&muted) && accent == t.violet).then_some(dark)
            },
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            scroll_x: px(0.),
            is_selecting: false,
            drag_unit: DragUnit::Character,
            drag_origin: 0..0,
            pressed_at: Point::default(),
            dragged_to: None,
            stepped: None,
            secret: false,
            cursor_shown: true,
            blink_epoch: 0,
            blinking: false,
            focused: false,
            window: None,
            tab_moves_focus: false,
            blur: None,
            disabled: false,
            fits_text: false,
            multiline: false,
            return_submits: false,
            wrapped: Vec::new(),
            line_h: px(0.),
            row_start: None,
            history: History::default(),
        }
    }

    /// Makes it a field of several lines, as tall as they are: Return starts a new line,
    /// long ones wrap at its width, and Up and Down move between the lines it shows (and
    /// out of it, to the parent, past the first and the last).
    pub fn multiline(&mut self) {
        self.multiline = true;
    }

    /// In a field of several lines, Return is done, as in one of one line, and Shift-Return
    /// starts a new line: for a question, which mostly has one.
    pub fn return_submits(&mut self) {
        self.return_submits = true;
    }

    /// Sized by the text around it, as a search field set in a row of text is (Settings'
    /// sidebar search, the same height as the main window's): the line its parent's text
    /// has. Its cursor is the text's height in the middle of it, as every field's is.
    pub fn fit_text(&mut self) {
        self.fits_text = true;
    }

    /// Turns the field off (while what it asked for runs, say) or on again. Off, it shows
    /// its text without a cursor and takes no typing or clicks. It keeps the focus, so keys
    /// it does not take (Escape) still reach what holds it.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    /// Shows the cursor and holds it still for a moment (typing, moving, clicking), then
    /// blinks it for as long as the field has focus and its window is in front.
    fn hold_cursor(&mut self, cx: &mut Context<Self>) {
        self.cursor_shown = true;
        self.blink_epoch += 1;
        self.blinking = true;
        let epoch = self.blink_epoch;
        cx.spawn(async move |this, cx| {
            let mut wait = BLINK_PAUSE;
            loop {
                cx.background_executor().timer(wait).await;
                wait = BLINK;
                let window = this.read_with(cx, |input, _| input.window).ok().flatten();
                let in_front = window.is_none_or(|window| {
                    cx.update_window(window, |_, window, cx| window_in_front(window, cx))
                        .unwrap_or(false)
                });
                let going = this.update(cx, |input, cx| {
                    // A newer blink took over, or the field lost focus: this one ends.
                    if input.blink_epoch != epoch {
                        return false;
                    }
                    // The window went to the background: the cursor is not drawn there
                    // (`TextElement::paint`), so nothing is to blink. Its activation draws
                    // the window again, which starts a blink (`render`).
                    if !input.focused || !in_front {
                        input.blinking = false;
                        input.cursor_shown = true;
                        return false;
                    }
                    input.cursor_shown = !input.cursor_shown;
                    cx.notify();
                    true
                });
                if !matches!(going, Ok(true)) {
                    return;
                }
            }
        })
        .detach();
    }

    /// Makes the field a stop in its window's Tab order: Tab and Shift-Tab move to the
    /// next and previous stop (Settings), rather than being the parent's to handle.
    pub fn tab_moves_focus(&mut self) {
        self.tab_moves_focus = true;
        self.focus_handle = self.focus_handle.clone().tab_stop(true);
    }

    /// Makes the field a stop in its window's Tab order (reached by `Window::focus_next`),
    /// Tab inside it still being the parent's to handle.
    pub fn make_tab_stop(&mut self) {
        self.focus_handle = self.focus_handle.clone().tab_stop(true);
    }

    /// Makes this a password field: dots on screen, nothing to the clipboard.
    pub fn set_secret(&mut self, secret: bool) {
        self.secret = secret;
        self.history = History::default();
    }

    /// The text as drawn: itself, or a dot for each character of a password.
    fn shown(&self) -> SharedString {
        if self.secret {
            SECRET_DOT.repeat(self.content.chars().count()).into()
        } else {
            self.content.clone()
        }
    }

    /// An offset in the text, as an offset in the text as drawn.
    fn shown_offset(&self, offset: usize) -> usize {
        if self.secret {
            self.content[..clamp_boundary(&self.content, offset)]
                .chars()
                .count()
                * SECRET_DOT.len()
        } else {
            clamp_boundary(&self.content, offset)
        }
    }

    /// An offset in the text as drawn, as one in the text.
    fn text_offset(&self, offset: usize) -> usize {
        if self.secret {
            self.content
                .char_indices()
                .nth(offset / SECRET_DOT.len())
                .map_or(self.content.len(), |(at, _)| at)
        } else {
            clamp_boundary(&self.content, offset)
        }
    }

    pub fn text(&self) -> String {
        self.content.to_string()
    }

    /// A field whose placeholder is `hint` (a `t!` message) in whichever language is
    /// shown when it draws, so it follows Settings › Language while it stays open.
    pub fn translated(
        cx: &mut Context<Self>,
        hint: fn() -> SharedString,
        muted: Hsla,
        accent: Hsla,
    ) -> Self {
        let mut input = Self::new(cx, &hint(), muted, accent);
        input.hint = Some(hint);
        input
    }

    /// The placeholder's colour and the cursor's: a field that was there before the window
    /// turned light or dark has those it would be made with now.
    fn tones(&self) -> (Hsla, Hsla) {
        use crate::theme::Theme;
        let dark = crate::theme::shown_dark();
        match self.made_dark {
            Some(made) if made != dark => {
                let now = Theme::of(dark);
                let faint = self.muted == Theme::of(made).faint;
                (if faint { now.faint } else { now.text3 }, now.violet)
            }
            _ => (self.muted, self.accent),
        }
    }

    /// Follows Settings › Language from now on, as `translated`: the placeholder is `hint`.
    pub fn set_hint(&mut self, hint: fn() -> SharedString) {
        self.hint = Some(hint);
    }

    /// What a screen reader calls the field ("To", "Search"), a `t!` message. Without one it
    /// is called by its placeholder, which suits a field whose placeholder names it.
    // For the areas' fields whose placeholder does not name them (the composer's To).
    pub fn set_label(&mut self, label: impl Into<SharedString>) {
        self.label = Some(label.into());
    }

    /// For a field that offers suggestions under it (the composer's To): whether they are
    /// open now. A screen reader hears the field as an editable combo box, expanded or
    /// collapsed; `None` (the default) is a plain text field. Mark the suggestion the
    /// arrows are on with `aria_active_descendant_of` and this field's focus handle.
    pub fn set_expanded(&mut self, expanded: Option<bool>, cx: &mut Context<Self>) {
        if self.expanded != expanded {
            self.expanded = expanded;
            cx.notify();
        }
    }

    /// The field as a screen reader sees it: a text field (a password field for a secret)
    /// named by its label, its text as the value, focusable. Its placeholder is said only
    /// when it is not already the name. Cheap enough to set on every frame: the strings
    /// are shared. While a screen reader listens (`listening`), its text also goes in as text
    /// runs with the caret or selection on them (`text_runs`): Orca reads and follows a
    /// field only through those (AT-SPI's Text interface), not through the value.
    fn accessible(
        &self,
        root: gpui::Stateful<gpui::Div>,
        listening: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let root = self.described(root);
        if !listening {
            return root;
        }
        let text = self.shown();
        let selected = self.shown_offset(self.selected_range.start)
            ..self.shown_offset(self.selected_range.end);
        let reversed = self.selection_reversed;
        let secret = self.secret;
        root.a11y_synthetic_children(move |builder| {
            text_runs(builder, &text, selected, reversed, secret)
        })
    }

    /// The field's role, name, placeholder and value.
    fn described(&self, root: gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div> {
        let placeholder = self
            .hint
            .map_or_else(|| self.placeholder.clone(), |hint| hint());
        let root = root
            .role(if self.secret {
                gpui::Role::PasswordInput
            } else if self.expanded.is_some() {
                gpui::Role::EditableComboBox
            } else if self.multiline {
                gpui::Role::MultilineTextInput
            } else {
                gpui::Role::TextInput
            })
            .when_some(self.expanded, |d, expanded| d.aria_expanded(expanded));
        let root = match &self.label {
            Some(label) => root
                .aria_label(label.clone())
                .when(!placeholder.is_empty(), |d| d.aria_placeholder(placeholder)),
            None => root.aria_label(placeholder),
        };
        root.aria_value(self.shown())
    }

    /// The grey hint shown while the field is empty.
    pub fn set_placeholder(&mut self, text: &str, cx: &mut Context<Self>) {
        self.hint = None;
        if self.placeholder.as_ref() != text {
            self.placeholder = text.to_string().into();
            cx.notify();
        }
    }

    pub fn cursor(&self) -> usize {
        self.cursor_offset()
    }

    /// Replaces the text and puts the cursor at `cursor` (clamped to a character boundary).
    pub fn set(&mut self, text: String, cursor: usize, cx: &mut Context<Self>) {
        let mut cursor = cursor.min(text.len());
        while !text.is_char_boundary(cursor) {
            cursor -= 1;
        }
        // Another text than the one typed: its steps no longer fit.
        if self.content.as_ref() != text {
            let touched = self.history.touched;
            self.history = History {
                touched,
                ..History::default()
            };
        }
        self.content = text.into();
        self.row_start = None;
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
        self.hold_cursor(cx);
        cx.notify();
    }

    fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline && !self.return_submits {
            return self.replace_text_in_range(None, "\n", window, cx);
        }
        cx.emit(InputEvent::Enter);
    }

    fn new_line(&mut self, _: &NewLine, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text_in_range(None, "\n", window, cx);
    }

    /// ⌘Return in a field of several lines: done, as Return is in one of one line.
    fn submit(&mut self, _: &Submit, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(InputEvent::Enter);
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if !self.step_line(-1., window) {
            cx.emit(InputEvent::Up);
        } else {
            cx.notify();
        }
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if !self.step_line(1., window) {
            cx.emit(InputEvent::Down);
        } else {
            cx.notify();
        }
    }

    /// Up or Down in a field of several lines: the cursor to the line shown above or below,
    /// as near as it can be to where it was across. Whether there was one.
    fn step_line(&mut self, by: f32, window: &Window) -> bool {
        if !self.multiline || self.wrapped.is_empty() {
            return false;
        }
        let line_h = window.line_height();
        let at = self.caret_point(&self.wrapped, line_h);
        let y = at.y + line_h * by + line_h / 2.;
        let height = self
            .wrapped
            .iter()
            .map(|l| l.size(line_h).height)
            .sum::<Pixels>();
        if y < px(0.) || y >= height {
            return false;
        }
        let to = wrapped_index(&self.wrapped, line_h, point(at.x, y));
        self.row_start = (at.x == px(0.)).then_some(to);
        self.selected_range = to..to;
        self.selection_reversed = false;
        true
    }

    fn tab(&mut self, _: &Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab_moves_focus {
            crate::ui::set_keyboard_focus(true);
            window.focus_next(cx);
        } else {
            cx.emit(InputEvent::Tab);
        }
    }

    fn back_tab(&mut self, _: &BackTab, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab_moves_focus {
            crate::ui::set_keyboard_focus(true);
            window.focus_prev(cx);
        } else {
            cx.emit(InputEvent::BackTab);
        }
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx)
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), cx);
        } else {
            self.move_to(self.selected_range.end, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.select_all_text(cx);
    }

    /// Selects all of the text, to type over.
    pub fn select_all_text(&mut self, cx: &mut Context<Self>) {
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx)
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        let start = self.row().start;
        self.row_start = Some(start);
        self.move_to(start, cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        let end = self.row().end;
        self.row_start = None;
        self.move_to(end, cx);
    }

    /// The row the caret is on, from its start to its end: the whole text in a field of one
    /// line, else the line as shown, one of those a long line wraps to.
    fn row(&self) -> Range<usize> {
        if !self.multiline {
            return 0..self.content.len();
        }
        let cursor = self.cursor_offset();
        let drawn: usize = self.wrapped.iter().map(|l| l.len() + 1).sum();
        if drawn != self.content.len() + 1 {
            // Edited since it was drawn: the line as written.
            return line_at(&self.content, cursor);
        }
        let y = self.caret_point(&self.wrapped, self.line_h).y + self.line_h / 2.;
        let at = |x| wrapped_index(&self.wrapped, self.line_h, point(x, y));
        at(px(0.))..at(px(f32::MAX / 4.))
    }

    /// Where the caret is in a field of several lines, from its top left.
    fn caret_point(&self, lines: &[WrappedLine], line_h: Pixels) -> Point<Pixels> {
        let cursor = self.cursor_offset();
        let at = wrapped_point(lines, line_h, cursor);
        // Only where a long line wraps is an offset both a row's end and the next's start.
        let wraps = at.x > px(0.) && line_at(&self.content, cursor).end > cursor;
        if self.row_start != Some(cursor) || !wraps {
            return at;
        }
        let below = point(px(0.), at.y + line_h);
        if wrapped_index(lines, line_h, point(px(0.), below.y + line_h / 2.)) == cursor {
            below
        } else {
            at
        }
    }

    fn text_start(&mut self, _: &TextStart, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    fn text_end(&mut self, _: &TextEnd, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), cx);
    }

    fn undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        self.step_history(false, cx);
    }

    fn redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        self.step_history(true, cx);
    }

    /// ⌘Z and ⇧⌘Z: the field's last edit, taken back or done again. In a field nothing was
    /// typed in, the key goes on to the window, which undoes what was done to the mail.
    fn step_history(&mut self, again: bool, cx: &mut Context<Self>) {
        // An input method is composing: it has the keys.
        if self.marked_range.is_some() {
            return;
        }
        if !self.history.takes_keys() {
            return cx.propagate();
        }
        let Some(then) = self.history.step(again, self.snapshot()) else {
            return;
        };
        self.content = then.text;
        self.row_start = None;
        self.set_selection(then.selected, then.reversed, cx);
        cx.emit(InputEvent::Changed);
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.content.clone(),
            selected: self.selected_range.clone(),
            reversed: self.selection_reversed,
        }
    }

    /// Notes an edit about to be made, of `range` to `new_text`, for `undo`.
    fn record(&mut self, range: &Range<usize>, new_text: &str, composing: bool) {
        self.row_start = None;
        if self.secret || (range.is_empty() && new_text.is_empty()) {
            return;
        }
        let one = |text: &str| text != "\n" && text.graphemes(true).count() == 1;
        let kind = if composing || self.marked_range.is_some() {
            EditKind::Composed
        } else if range.is_empty() && one(new_text) {
            EditKind::Typed {
                space: new_text.trim().is_empty(),
            }
        } else if new_text.is_empty()
            && self.selected_range.is_empty()
            && one(&self.content[range.clone()])
        {
            EditKind::Deleted
        } else {
            EditKind::Whole
        };
        // Where the edit before must have left the caret, for this one to go on from it.
        let from = match (&self.marked_range, self.history.last) {
            // The same composition, wherever its caret is.
            (Some(_), Some((EditKind::Composed, at))) => at,
            _ => self.cursor_offset(),
        };
        let before = self.snapshot();
        self.history.record(kind, from, before);
        // A composition committed or given up is over: the next is a step of its own.
        let over = kind == EditKind::Composed && (!composing || new_text.is_empty());
        self.history.last = (!over).then_some((kind, range.start + new_text.len()));
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() && self.cursor_offset() == 0 {
            cx.emit(InputEvent::BackspaceAtStart);
            return;
        }
        if self.selected_range.is_empty() {
            let cursor = self.cursor_offset();
            return self.remove(self.previous_boundary(cursor)..cursor, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    /// A word or line key (`Motion`): moves, selects or deletes as a Mac field does.
    fn apply(&mut self, motion: Motion, window: &mut Window, cx: &mut Context<Self>) {
        let caret = Caret {
            text: &self.content,
            selected: self.selected_range.clone(),
            cursor: self.cursor_offset(),
            row: self.row(),
            secret: self.secret,
        };
        match caret.edit(motion) {
            Edit::MoveTo(offset) => self.move_to(offset, cx),
            Edit::SelectTo(offset) => self.select_to(offset, cx),
            Edit::Remove(range) => self.remove(range, window, cx),
            Edit::AtStart => cx.emit(InputEvent::BackspaceAtStart),
            Edit::Nothing => {}
        }
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let cursor = self.cursor_offset();
            return self.remove(cursor..self.next_boundary(cursor), window, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    /// Deletes `range`, the caret still where it was for `undo` to put back.
    fn remove(&mut self, range: Range<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let range = self.range_to_utf16(&range);
        self.replace_text_in_range(Some(range), "", window, cx)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;
        self.pressed_at = event.position;
        self.dragged_to = None;
        self.stepped = None;
        // A double-click picks the word under the pointer, a triple-click everything, as
        // in a Mac's (and Windows') own fields. A password is one word: it is all picked.
        match event.click_count {
            2 if !self.secret => {
                // Where the first click put the caret: the line may have moved since
                // (`reveal_caret`).
                let word = if self.selected_range.is_empty() {
                    word_range_at(&self.content, self.cursor_offset())
                } else {
                    self.word_under(event.position)
                };
                self.drag_unit = DragUnit::Word;
                self.drag_origin = word.clone();
                self.set_selection(word, false, cx);
            }
            count if count >= 2 => {
                self.drag_unit = DragUnit::All;
                self.set_selection(0..self.content.len(), false, cx);
            }
            _ => {
                self.drag_unit = DragUnit::Character;
                if event.modifiers.shift {
                    self.select_to(self.index_for_mouse_position(event.position), cx);
                } else {
                    self.move_to(self.index_for_mouse_position(event.position), cx)
                }
            }
        }
    }

    /// A right-click: the field takes the keyboard, the caret goes where it was unless it
    /// was in the selection, and its menu opens there (`field_menu`).
    fn on_right_click(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        window.focus(&self.focus_handle, cx);
        let at = self.index_for_mouse_position(event.position);
        let selected = !self.selected_range.is_empty();
        if !(selected && self.selected_range.contains(&at)) {
            self.move_to(at, cx);
        }
        let copies = !self.selected_range.is_empty() && !self.secret;
        let pastes = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .is_some();
        let enabled = [copies, copies, pastes, !self.content.is_empty()];
        crate::app::field_menu::open(window, event.position, enabled, cx);
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.is_selecting) {
            return;
        }
        let clicked = self.dragged_to.take().is_none();
        if clicked && self.drag_unit == DragUnit::Character && self.selected_range.is_empty() {
            self.reveal_caret(cx);
        }
        if !self.secret {
            let picked = self.content[self.selected_range.clone()].to_string();
            crate::primary::offer(picked, cx);
        }
    }

    /// The pointer moved with the button held, over the field or out of it.
    fn dragged(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.is_selecting {
            return;
        }
        // Let go where the field was not told.
        if event.pressed_button != Some(MouseButton::Left) {
            self.is_selecting = false;
            self.dragged_to = None;
            return;
        }
        // A click wavers a little: not a drag yet.
        let gone = event.position - self.pressed_at;
        if self.dragged_to.is_none() && gone.x.abs().max(gone.y.abs()) < DRAG_STARTS {
            return;
        }
        self.dragged_to = Some(event.position);
        self.select_to_pointer(event.position, cx);
    }

    /// Selects up to the pointer, by what the drag selects by. In a field of one line no
    /// further than it shows: past its ends the line scrolls instead (`drag_step`).
    fn select_to_pointer(&mut self, mut at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(bounds) = self.last_bounds.filter(|_| !self.multiline) {
            at.x = at.x.clamp(bounds.left(), bounds.right());
        }
        match self.drag_unit {
            DragUnit::Character => self.select_to(self.index_for_mouse_position(at), cx),
            // Grows by whole words from the one double-clicked, either way.
            DragUnit::Word => {
                let word = self.word_under(at);
                let (range, reversed) = word_drag(self.drag_origin.clone(), word);
                self.set_selection(range, reversed, cx);
            }
            DragUnit::All => {}
        }
    }

    /// How far the line can be scrolled left.
    fn max_scroll(&self) -> Pixels {
        match (&self.last_layout, &self.last_bounds) {
            (Some(line), Some(bounds)) if !self.content.is_empty() => {
                (line.width - bounds.size.width + px(2.)).max(px(0.))
            }
            _ => px(0.),
        }
    }

    /// How fast the line scrolls under the drag, in pixels a second (to the text's end is
    /// positive): 0 away from the field's ends, or with no more text past the one it is at.
    fn drag_speed(&self) -> f32 {
        let (Some(at), Some(bounds)) = (self.dragged_to, self.last_bounds.as_ref()) else {
            return 0.;
        };
        if !self.is_selecting || self.multiline || self.drag_unit == DragUnit::All {
            return 0.;
        }
        let speed = edge_speed(at.x, bounds);
        let more = if speed < 0. {
            self.scroll_x > px(0.)
        } else {
            self.scroll_x < self.max_scroll()
        };
        if more { speed } else { 0. }
    }

    /// Scrolls the line for a drag held at an end of the field, or past it, for `dt`, and
    /// selects what comes in.
    fn drag_step(&mut self, dt: Duration, cx: &mut Context<Self>) {
        let speed = self.drag_speed();
        let Some(at) = self.dragged_to.filter(|_| speed != 0.) else {
            return;
        };
        self.scroll_x = (self.scroll_x + px(speed * dt.min(MAX_DRAG_STEP).as_secs_f32()))
            .clamp(px(0.), self.max_scroll());
        self.select_to_pointer(at, cx);
    }

    /// After a click near an end of the field: some of the text past it comes in, so what
    /// is around the caret can be read.
    fn reveal_caret(&mut self, cx: &mut Context<Self>) {
        let (Some(line), Some(bounds)) = (&self.last_layout, &self.last_bounds) else {
            return;
        };
        if self.multiline || self.content.is_empty() {
            return;
        }
        let caret = line.x_for_index(self.shown_offset(self.cursor_offset()));
        let width = bounds.size.width;
        let room = (bounds.size.height * REVEALED).min(width / 3.);
        self.scroll_x = self
            .scroll_x
            .max(caret - width + room)
            .min(caret - room)
            .clamp(px(0.), self.max_scroll());
        cx.notify();
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline {
                text.replace("\r\n", "\n")
            } else {
                // A line break around it was only copied along: as a space at the end of
                // a password, it would have the server refuse it.
                text.trim_matches(['\r', '\n']).replace("\n", " ")
            };
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() && !self.secret {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }
    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() && !self.secret {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.hold_cursor(cx);
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        if self.multiline {
            let Some(bounds) = self.last_bounds.as_ref() else {
                return 0;
            };
            return wrapped_index(&self.wrapped, self.line_h, position - bounds.origin);
        }

        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        self.text_offset(line.closest_index_for_x(position.x - bounds.left() + self.scroll_x))
    }

    /// The word (or run of spaces, or punctuation mark) at the pointer, from the gap a
    /// click there puts the caret in (`word_range_at`).
    fn word_under(&self, position: Point<Pixels>) -> Range<usize> {
        word_range_at(&self.content, self.index_for_mouse_position(position))
    }

    fn set_selection(&mut self, range: Range<usize>, reversed: bool, cx: &mut Context<Self>) {
        self.selected_range = range;
        self.selection_reversed = reversed;
        self.hold_cursor(cx);
        cx.notify()
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        (self.selected_range, self.selection_reversed) =
            extend(self.selected_range.clone(), self.selection_reversed, offset);
        self.hold_cursor(cx);
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        offset_from_utf16_in(&self.content, offset)
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;

        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }

        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = clamp_range(&self.content, self.range_from_utf16(&range_utf16));
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
        self.history.last = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        let range = clamp_range(&self.content, range);
        self.record(&range, new_text, false);

        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range.take();
        self.hold_cursor(cx);
        cx.notify();
        cx.emit(InputEvent::Changed);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        let range = clamp_range(&self.content, range);
        self.record(&range, new_text, true);

        let (updated, marked, selected) = apply_marked_replace(
            &self.content,
            range,
            new_text,
            new_selected_range_utf16.as_ref(),
        );
        self.content = updated.into();
        self.marked_range = marked;
        self.selected_range = selected;
        self.selection_reversed = false;

        self.hold_cursor(cx);
        cx.notify();
        cx.emit(InputEvent::Changed);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if self.content.is_empty() {
            return Some(Bounds::from_corners(
                point(bounds.left(), bounds.top()),
                point(bounds.left(), bounds.bottom()),
            ));
        }
        // A layout from before the last edit still answers (offsets are clamped), so an
        // input method's candidate window stays by the text while it composes.
        let last_layout = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(
                bounds.left() + last_layout.x_for_index(self.shown_offset(range.start))
                    - self.scroll_x,
                bounds.top(),
            ),
            point(
                bounds.left() + last_layout.x_for_index(self.shown_offset(range.end))
                    - self.scroll_x,
                bounds.bottom(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;
        if self.content.is_empty() || last_layout.text != self.shown() {
            return None;
        }

        let utf8_index = self.text_offset(last_layout.index_for_x(line_point.x + self.scroll_x)?);
        Some(self.offset_to_utf16(utf8_index))
    }
}

fn clamp_boundary(text: &str, offset: usize) -> usize {
    let mut at = offset.min(text.len());
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

fn clamp_range(text: &str, range: Range<usize>) -> Range<usize> {
    let start = clamp_boundary(text, range.start);
    let end = clamp_boundary(text, range.end).max(start);
    start..end
}

fn offset_from_utf16_in(text: &str, offset: usize) -> usize {
    let mut utf8_offset = 0;
    let mut utf16_count = 0;
    for ch in text.chars() {
        if utf16_count >= offset {
            break;
        }
        utf16_count += ch.len_utf16();
        utf8_offset += ch.len_utf8();
    }
    utf8_offset
}

fn range_from_utf16_in(text: &str, range_utf16: &Range<usize>) -> Range<usize> {
    offset_from_utf16_in(text, range_utf16.start)..offset_from_utf16_in(text, range_utf16.end)
}

/// Applies an IME marked-text replacement cleanly.
///
/// `new_selected_utf16` is relative to `new_text` (matching macOS `setMarkedText` and GPUI's
/// `EntityInputHandler::replace_and_mark_text_in_range`), so both ends are converted against
/// `new_text` and offset from `range.start` (not the old `range.end`).
fn apply_marked_replace(
    content: &str,
    range: Range<usize>,
    new_text: &str,
    new_selected_utf16: Option<&Range<usize>>,
) -> (String, Option<Range<usize>>, Range<usize>) {
    let range = clamp_range(content, range);
    let updated = content[0..range.start].to_owned() + new_text + &content[range.end..];
    let marked = (!new_text.is_empty()).then_some(range.start..range.start + new_text.len());
    let selected = new_selected_utf16
        .map(|range_utf16| range_from_utf16_in(new_text, range_utf16))
        .map(|new_range| range.start + new_range.start..range.start + new_range.end)
        .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
    let selected = clamp_range(&updated, selected);
    (updated, marked, selected)
}

/// The text's runs: one, or with an input method's marked text underlined.
fn styled_runs(
    input: &TextInput,
    display_text: &str,
    font: gpui::Font,
    color: Hsla,
) -> Vec<TextRun> {
    let run = TextRun {
        len: display_text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    if let Some(marked_range) = input.marked_range.as_ref().filter(|_| !input.secret) {
        let marked_range = clamp_range(display_text, marked_range.clone());
        vec![
            TextRun {
                len: marked_range.start,
                ..run.clone()
            },
            TextRun {
                len: marked_range.end - marked_range.start,
                underline: Some(UnderlineStyle {
                    color: Some(run.color),
                    thickness: px(1.0),
                    wavy: false,
                }),
                ..run.clone()
            },
            TextRun {
                len: display_text.len() - marked_range.end,
                ..run
            },
        ]
        .into_iter()
        .filter(|run| run.len > 0)
        .collect()
    } else {
        vec![run]
    }
}

/// Where the text's `offset` is drawn in a field of several lines, from its top left.
fn wrapped_point(lines: &[WrappedLine], line_h: Pixels, offset: usize) -> Point<Pixels> {
    let (mut start, mut y) = (0, px(0.));
    for line in lines {
        if offset <= start + line.len() {
            let at = line
                .position_for_index(offset - start, line_h)
                .unwrap_or_default();
            return point(at.x, y + at.y);
        }
        start += line.len() + 1;
        y += line.size(line_h).height;
    }
    point(px(0.), y)
}

/// The text's offset nearest a point in a field of several lines, from its top left.
fn wrapped_index(lines: &[WrappedLine], line_h: Pixels, at: Point<Pixels>) -> usize {
    let (mut start, mut y) = (0, px(0.));
    for (n, line) in lines.iter().enumerate() {
        let height = line.size(line_h).height;
        if at.y < y + height || n + 1 == lines.len() {
            let local = point(at.x, (at.y - y).clamp(px(0.), height - px(1.)));
            let index = line
                .closest_index_for_position(local, line_h)
                .unwrap_or_else(|index| index);
            return start + index.min(line.len());
        }
        start += line.len() + 1;
        y += height;
    }
    0
}

/// The text of a field of several lines (`TextInput::multiline`): wrapped at its width,
/// and as tall as its lines.
struct WrapElement {
    input: Entity<TextInput>,
}

impl WrapElement {
    /// The text shown (or the placeholder) and its runs, as the field is now.
    fn shown(&self, window: &Window, cx: &App) -> (SharedString, Vec<TextRun>, Pixels) {
        let input = self.input.read(cx);
        let style = window.text_style();
        let (text, color) = if input.content.is_empty() {
            (
                input
                    .hint
                    .map_or_else(|| input.placeholder.clone(), |hint| hint()),
                input.tones().0,
            )
        } else {
            (input.content.clone(), style.color)
        };
        let runs = styled_runs(input, &text, style.font(), color);
        (text, runs, style.font_size.to_pixels(window.rem_size()))
    }
}

impl Element for WrapElement {
    type RequestLayoutState = ();
    type PrepaintState = Vec<WrappedLine>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let (text, runs, font_size) = self.shown(window, cx);
        let line_h = window.line_height();
        let layout = window.request_measured_layout(style, move |known, available, window, _| {
            let width = known.width.or(match available.width {
                gpui::AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let lines = window
                .text_system()
                .shape_text(text.clone(), font_size, &runs, width, None)
                .unwrap_or_default();
            let height = lines.iter().map(|l| l.size(line_h).height).sum::<Pixels>();
            size(width.unwrap_or_default(), height.max(line_h))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (text, runs, font_size) = self.shown(window, cx);
        window
            .text_system()
            .shape_text(text, font_size, &runs, Some(bounds.size.width), None)
            .unwrap_or_default()
            .into_vec()
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        lines: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let input = self.input.read(cx);
        let focus_handle = input.focus_handle.clone();
        let (disabled, shown, accent, empty) = (
            input.disabled,
            input.cursor_shown,
            input.tones().1,
            input.content.is_empty(),
        );
        let selected = input.selected_range.clone();
        if !disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.input.clone()),
                cx,
            );
        }
        let lines = std::mem::take(lines);
        let line_h = window.line_height();
        let origin = bounds.origin;
        // The selection, a band on each line it reaches.
        if !selected.is_empty() && !empty {
            let (from, to) = (
                wrapped_point(&lines, line_h, selected.start),
                wrapped_point(&lines, line_h, selected.end),
            );
            let mut y = from.y;
            while y <= to.y {
                let left = if y == from.y { from.x } else { px(0.) };
                let right = if y == to.y { to.x } else { bounds.size.width };
                window.paint_quad(fill(
                    Bounds::from_corners(
                        origin + point(left, y),
                        origin + point(right, y + line_h),
                    ),
                    accent.opacity(0.25),
                ));
                y += line_h;
            }
        }
        let mut y = px(0.);
        for line in &lines {
            line.paint(
                origin + point(px(0.), y),
                line_h,
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            )
            .ok();
            y += line.size(line_h).height;
        }
        let focused = focus_handle.is_focused(window) && !disabled && window_in_front(window, cx);
        if focused && shown && selected.is_empty() {
            let at = if empty {
                point(px(0.), px(0.))
            } else {
                self.input.read(cx).caret_point(&lines, line_h)
            };
            window.paint_quad(fill(Bounds::new(origin + at, size(px(2.), line_h)), accent));
        }
        self.input.update(cx, |input, _| {
            input.wrapped = lines;
            input.line_h = line_h;
            input.last_bounds = Some(bounds);
        });
        if !disabled {
            follow_drag(&self.input, window, cx);
        }
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    line: Option<ShapedLine>,
    scroll_x: Pixels,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let content = input.shown();
        let selected_range = input.shown_offset(input.selected_range.start)
            ..input.shown_offset(input.selected_range.end);
        let cursor = input.shown_offset(input.cursor_offset());
        let style = window.text_style();

        let content_empty = content.is_empty();
        let (display_text, text_color) = if content.is_empty() {
            (
                input
                    .hint
                    .map_or_else(|| input.placeholder.clone(), |hint| hint()),
                input.tones().0,
            )
        } else {
            (content, style.color)
        };

        let runs = styled_runs(input, &display_text, style.font(), text_color);

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        // Scroll sideways only as far as needed to keep the cursor in the field, and never
        // past the end of the text.
        let width = bounds.size.width;
        let caret = line.x_for_index(cursor);
        let mut scroll_x = input.scroll_x;
        if content_empty {
            scroll_x = px(0.);
        } else {
            if caret - scroll_x > width - px(2.) {
                scroll_x = caret - width + px(2.);
            }
            if caret < scroll_x {
                scroll_x = caret;
            }
            scroll_x = scroll_x
                .min((line.width - width + px(2.)).max(px(0.)))
                .max(px(0.));
        }
        let left = bounds.left() - scroll_x;
        let cursor_pos = caret;
        let (selection, cursor) = if selected_range.is_empty() {
            (
                None,
                Some(fill(
                    {
                        // The text's height, centred on its line, in every field: a form
                        // field's taller line (24, `fit_text`) left its cursor taller than
                        // the one in a field that fits its text.
                        let line_h = bounds.bottom() - bounds.top();
                        let h = (font_size * 1.25).min(line_h);
                        Bounds::new(
                            point(left + cursor_pos, bounds.top() + (line_h - h) / 2.),
                            size(px(2.), h),
                        )
                    },
                    input.tones().1,
                )),
            )
        } else {
            (
                Some(fill(
                    Bounds::from_corners(
                        point(left + line.x_for_index(selected_range.start), bounds.top()),
                        point(left + line.x_for_index(selected_range.end), bounds.bottom()),
                    ),
                    input.tones().1.opacity(0.25),
                )),
                None,
            )
        };
        PrepaintState {
            line: Some(line),
            scroll_x,
            cursor,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        let disabled = self.input.read(cx).disabled;
        // Off, nothing typed reaches it.
        if !disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.input.clone()),
                cx,
            );
        }
        let line = prepaint.line.take().unwrap();
        let scroll_x = prepaint.scroll_x;
        let focused = focus_handle.is_focused(window) && !disabled && window_in_front(window, cx);
        let shown = self.input.read(cx).cursor_shown;
        // Everything stays inside the field's own box.
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            if let Some(selection) = prepaint.selection.take() {
                window.paint_quad(selection)
            }
            line.paint(
                point(bounds.left() - scroll_x, bounds.top()),
                window.line_height(),
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            )
            .unwrap();
            if focused
                && shown
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });

        self.input.update(cx, |input, _cx| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
            input.scroll_x = scroll_x;
        });
        if !disabled {
            follow_drag(&self.input, window, cx);
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Focus comes in: the cursor shows at once, then blinks.
        self.focused = self.focus_handle.is_focused(window);
        if self.blur.is_none() {
            let focus = self.focus_handle.clone();
            self.blur = Some(cx.on_blur(&focus, window, |this, _, cx| {
                this.history.touched = false;
                this.history.last = None;
                cx.emit(InputEvent::Blur)
            }));
        }
        if self.disabled {
            // Its cursor's blink ends (`hold_cursor`), and starts again once it is on.
            self.focused = false;
            let root = div().id("text-input");
            return self
                .accessible(root, window.is_a11y_active())
                .flex()
                .track_focus(&self.focus_handle(cx))
                .w_full()
                .when(!self.fits_text, |d| d.line_height(px(24.)))
                .child(
                    div()
                        .when(!self.fits_text, |d| d.h(px(24.)))
                        .w_full()
                        .child(TextElement { input: cx.entity() }),
                )
                .into_any_element();
        }
        self.window = Some(window.window_handle());
        if self.focused && !self.blinking && window_in_front(window, cx) {
            self.hold_cursor(cx);
        }
        let root = div().id("text-input");
        self.accessible(root, window.is_a11y_active())
            .flex()
            .key_context(if self.multiline {
                "TextInput multiline"
            } else {
                "TextInput"
            })
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(|this, _: &WordLeft, window, cx| {
                this.apply(Motion::WordLeft, window, cx)
            }))
            .on_action(cx.listener(|this, _: &WordRight, window, cx| {
                this.apply(Motion::WordRight, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SelectWordLeft, window, cx| {
                this.apply(Motion::SelectWordLeft, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SelectWordRight, window, cx| {
                this.apply(Motion::SelectWordRight, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SelectToStart, window, cx| {
                this.apply(Motion::SelectToStart, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SelectToEnd, window, cx| {
                this.apply(Motion::SelectToEnd, window, cx)
            }))
            .on_action(cx.listener(|this, _: &DeleteWordLeft, window, cx| {
                this.apply(Motion::DeleteWordLeft, window, cx)
            }))
            .on_action(cx.listener(|this, _: &DeleteWordRight, window, cx| {
                this.apply(Motion::DeleteWordRight, window, cx)
            }))
            .on_action(cx.listener(|this, _: &DeleteToStart, window, cx| {
                this.apply(Motion::DeleteToStart, window, cx)
            }))
            .on_action(cx.listener(|this, _: &DeleteToEnd, window, cx| {
                this.apply(Motion::DeleteToEnd, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SelectToTextStart, _, cx| this.select_to(0, cx)))
            .on_action(cx.listener(|this, _: &SelectToTextEnd, _, cx| {
                this.select_to(this.content.len(), cx)
            }))
            .on_action(cx.listener(Self::text_start))
            .on_action(cx.listener(Self::text_end))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_click))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::new_line))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::tab))
            .on_action(cx.listener(Self::back_tab))
            .w_full()
            .when(self.multiline, |d| {
                d.child(WrapElement { input: cx.entity() })
            })
            .when(!self.multiline, |d| {
                d.when(!self.fits_text, |d| d.line_height(px(24.))).child(
                    div()
                        .when(!self.fits_text, |d| d.h(px(24.)))
                        .w_full()
                        .child(TextElement { input: cx.entity() }),
                )
            })
            .into_any_element()
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// Moves the selection's moving end (the caret) to `offset`, keeping the other end where
/// it is: the new range, and whether the caret is now at its start.
fn extend(range: Range<usize>, reversed: bool, offset: usize) -> (Range<usize>, bool) {
    let anchor = if reversed { range.end } else { range.start };
    if offset < anchor {
        (offset..anchor, true)
    } else {
        (anchor..offset, false)
    }
}

/// How far the pointer goes with the button held before it drags.
const DRAG_STARTS: Pixels = px(3.);
/// The longest step a drag scrolls at once: a slow frame doesn't make the text jump.
const MAX_DRAG_STEP: Duration = Duration::from_millis(50);
/// How much text a click near an end brings in (`reveal_caret`), in heights of the line.
const REVEALED: f32 = 1.5;

/// How fast a line scrolls with a drag at `x` in a field at `bounds`, in pixels a second:
/// from half its height inside an end, faster the further past it, and 0 between them.
fn edge_speed(x: Pixels, bounds: &Bounds<Pixels>) -> f32 {
    let height = bounds.size.height;
    // Never more than a third of a narrow field at either end: the middle holds still.
    let zone = (height * 0.5).min(bounds.size.width / 3.);
    let before = f32::from(bounds.left() + zone - x).max(0.);
    let after = f32::from(x - bounds.right() + zone).max(0.);
    let fastest = f32::from(height) * 40.;
    ((after - before) * 10.).clamp(-fastest, fastest)
}

/// Tells the field where a drag goes, out of it too, and scrolls its line on a frame at a
/// time while the drag is held at an end.
fn follow_drag(input: &Entity<TextInput>, window: &mut Window, cx: &mut App) {
    let field = input.downgrade();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase.bubble() {
            field.update(cx, |input, cx| input.dragged(event, cx)).ok();
        }
    });
    let scrolls = input.update(cx, |input, _| {
        let scrolls = input.drag_speed() != 0.;
        if !scrolls {
            input.stepped = None;
        }
        scrolls
    });
    if scrolls {
        let field = input.downgrade();
        window.on_next_frame(move |_, cx| {
            field
                .update(cx, |input, cx| {
                    let now = Instant::now();
                    let last = input.stepped.replace(now).unwrap_or(now);
                    input.drag_step(now - last, cx);
                    // The first step only starts the clock.
                    cx.notify();
                })
                .ok();
        });
    }
}

/// What a drag selects by (`TextInput::drag_unit`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum DragUnit {
    Character,
    Word,
    All,
}

/// The selection a word-by-word drag makes: from the double-clicked `origin` to the word
/// now under the pointer, and whether the caret is at its start (dragged back).
fn word_drag(origin: Range<usize>, word: Range<usize>) -> (Range<usize>, bool) {
    if word.start < origin.start {
        (word.start..origin.end, true)
    } else {
        (origin.start..word.end.max(origin.end), false)
    }
}

/// What a double-click picks when a click there puts the caret at `at`: the word there,
/// else the run of spaces or the one punctuation mark there, as a Mac field does. At a
/// word's end (a click on its last letter's right half, or on the edge of the space after
/// it) that word: a double-click near a word always gets it. Words are as the word keys
/// have them (`word_map`).
fn word_range_at(text: &str, at: usize) -> Range<usize> {
    let words = word_map(text);
    if words.is_empty() {
        return 0..0;
    }
    #[derive(PartialEq)]
    enum Kind {
        Word,
        Space,
        Mark,
    }
    let kind = |i: usize| {
        let (offset, word) = words[i];
        if word {
            Kind::Word
        } else if text[offset..].starts_with(char::is_whitespace) {
            Kind::Space
        } else {
            Kind::Mark
        }
    };
    let end_of = |i: usize| words.get(i + 1).map_or(text.len(), |(offset, _)| *offset);
    // The character after the caret; at a word's end, or past the text's, the one before.
    let after = words.iter().take_while(|(offset, _)| *offset < at).count();
    let i = if after > 0 && (after == words.len() || (!words[after].1 && words[after - 1].1)) {
        after - 1
    } else {
        after
    };
    let here = kind(i);
    if here == Kind::Mark {
        return words[i].0..end_of(i);
    }
    let mut start = i;
    while start > 0 && kind(start - 1) == here {
        start -= 1;
    }
    let mut end = i;
    while end + 1 < words.len() && kind(end + 1) == here {
        end += 1;
    }
    words[start].0..end_of(end)
}

/// The word and line keys, as `TextInput::apply` takes them.
#[derive(Clone, Copy, Debug)]
enum Motion {
    /// ⌥←: to the start of this word, or the one before.
    WordLeft,
    /// ⌥→: to the end of this word, or the one after.
    WordRight,
    /// ⇧⌥← / ⇧⌥→: the selection grows or shrinks by a word.
    SelectWordLeft,
    SelectWordRight,
    /// ⇧⌘← / ⇧⌘→ (⇧Home / ⇧End): select to the start / the end.
    SelectToStart,
    SelectToEnd,
    /// ⌥⌫ / ⌥⌦: delete the word before / after the caret.
    DeleteWordLeft,
    DeleteWordRight,
    /// ⌘⌫ / ⌘⌦: delete to the start / the end.
    DeleteToStart,
    DeleteToEnd,
}

/// What a `Motion` does to a field.
#[derive(Debug, PartialEq)]
enum Edit {
    /// The caret goes here, with nothing selected.
    MoveTo(usize),
    /// The caret goes here, the selection's other end stays.
    SelectTo(usize),
    /// This text goes.
    Remove(Range<usize>),
    /// A delete back with nothing before the caret: as Backspace there, the parent decides
    /// (a pill comes back as text, a line joins the one above).
    AtStart,
    Nothing,
}

/// A field's text and selection, without the view, to work out what a key does.
struct Caret<'a> {
    text: &'a str,
    selected: Range<usize>,
    cursor: usize,
    /// The row the caret is on (`TextInput::row`): what the line keys go by.
    row: Range<usize>,
    /// A password is one word, as on the Mac: word keys never show how it is made up.
    secret: bool,
}

impl Caret<'_> {
    fn edit(&self, motion: Motion) -> Edit {
        let selected = !self.selected.is_empty();
        let len = self.text.len();
        match motion {
            // A selection gives way at the side the key points to, then the caret moves
            // on from there, as on the Mac.
            Motion::WordLeft => {
                let from = if selected {
                    self.selected.start
                } else {
                    self.cursor
                };
                Edit::MoveTo(self.word_start(from))
            }
            Motion::WordRight => {
                let from = if selected {
                    self.selected.end
                } else {
                    self.cursor
                };
                Edit::MoveTo(self.word_end(from))
            }
            Motion::SelectWordLeft => Edit::SelectTo(self.word_start(self.cursor)),
            Motion::SelectWordRight => Edit::SelectTo(self.word_end(self.cursor)),
            Motion::SelectToStart => Edit::SelectTo(self.row.start),
            Motion::SelectToEnd => Edit::SelectTo(self.row.end),
            // Deleting with a selection takes just the selection.
            _ if selected => Edit::Remove(self.selected.clone()),
            Motion::DeleteWordLeft | Motion::DeleteToStart if self.cursor == 0 => Edit::AtStart,
            Motion::DeleteWordRight | Motion::DeleteToEnd if self.cursor == len => Edit::Nothing,
            Motion::DeleteWordLeft => Edit::Remove(self.word_start(self.cursor)..self.cursor),
            Motion::DeleteWordRight => Edit::Remove(self.cursor..self.word_end(self.cursor)),
            // At a row's end already, the line break there goes, as on the Mac.
            Motion::DeleteToStart => {
                let before = self.text[..self.cursor].grapheme_indices(true).next_back();
                let one = before.map_or(0, |(at, _)| at);
                Edit::Remove(self.row.start.min(one)..self.cursor)
            }
            Motion::DeleteToEnd => {
                let after = self.text[self.cursor..].graphemes(true).next();
                let one = self.cursor + after.map_or(0, str::len);
                Edit::Remove(self.cursor..self.row.end.max(one))
            }
        }
    }

    fn word_start(&self, offset: usize) -> usize {
        if self.secret {
            0
        } else {
            word_start(self.text, offset)
        }
    }

    fn word_end(&self, offset: usize) -> usize {
        if self.secret {
            self.text.len()
        } else if cfg!(windows) {
            next_word(self.text, offset)
        } else {
            word_end(self.text, offset)
        }
    }
}

/// The line of `text` that `offset` is on, without its line break.
fn line_at(text: &str, offset: usize) -> Range<usize> {
    let start = text[..offset].rfind('\n').map_or(0, |at| at + 1);
    let end = text[offset..]
        .find('\n')
        .map_or(text.len(), |at| offset + at);
    start..end
}

/// The start of the word after `offset`, where Windows' own fields stop going right.
fn next_word(text: &str, offset: usize) -> usize {
    let words = word_map(text);
    let mut i = words.iter().take_while(|(at, _)| *at < offset).count();
    while i < words.len() && words[i].1 {
        i += 1;
    }
    while i < words.len() && !words[i].1 {
        i += 1;
    }
    words.get(i).map_or(text.len(), |(at, _)| *at)
}

/// The start of the word at or before `offset`: back over spaces and punctuation, then
/// over the word. Always a grapheme boundary.
fn word_start(text: &str, offset: usize) -> usize {
    let words = word_map(text);
    let mut i = words.iter().take_while(|(at, _)| *at < offset).count();
    while i > 0 && !words[i - 1].1 {
        i -= 1;
    }
    while i > 0 && words[i - 1].1 {
        i -= 1;
    }
    words.get(i).map_or(0, |(at, _)| *at)
}

/// The end of the word at or after `offset`: on over spaces and punctuation, then over
/// the word. Always a grapheme boundary.
fn word_end(text: &str, offset: usize) -> usize {
    let words = word_map(text);
    let mut i = words.iter().take_while(|(at, _)| *at < offset).count();
    while i < words.len() && !words[i].1 {
        i += 1;
    }
    while i < words.len() && words[i].1 {
        i += 1;
    }
    words.get(i).map_or(text.len(), |(at, _)| *at)
}

/// Each grapheme's offset, and whether it is part of a word. Letters, digits and emoji
/// are; spaces and punctuation (`@ . - _ +` in an address too) end one, as on the Mac, so
/// ⌥→ stops at each part of `mira.kovac@northwind.studio`. An apostrophe between letters
/// stays in its word ("don't").
fn word_map(text: &str) -> Vec<(usize, bool)> {
    let graphemes: Vec<(usize, char)> = text
        .grapheme_indices(true)
        .map(|(at, g)| (at, g.chars().next().unwrap_or(' ')))
        .collect();
    let mut words: Vec<(usize, bool)> = graphemes
        .iter()
        .map(|&(at, c)| (at, !c.is_whitespace() && !is_punctuation(c)))
        .collect();
    for i in 1..words.len().saturating_sub(1) {
        if matches!(graphemes[i].1, '\'' | '’') && words[i - 1].1 && words[i + 1].1 {
            words[i].1 = true;
        }
    }
    words
}

/// The most characters in one text run: AccessKit keeps a run's word starts as bytes.
const RUN_CHARACTERS: usize = 255;

/// One run's share of a text: its bytes, each character's length in bytes and the
/// characters that start a word (both as AccessKit keeps them, in bytes).
#[derive(Debug, PartialEq)]
pub(crate) struct RunPlan {
    pub(crate) bytes: Range<usize>,
    pub(crate) character_lengths: Vec<u8>,
    pub(crate) word_starts: Vec<u8>,
}

/// `text` cut into AccessKit's characters and runs. Each character is a grapheme, as the
/// arrow keys move, except a grapheme over 255 bytes (a letter under a pile of combining
/// marks, "zalgo" text): AccessKit keeps a character's length in a byte and slices the
/// run's text by those lengths, so such a grapheme becomes several characters of at most
/// 255 bytes, cut between its chars. The lengths of a run always add up to its bytes.
/// Returns the runs and each character's byte offset.
pub(crate) fn plan_text_runs(text: &str, secret: bool) -> (Vec<RunPlan>, Vec<usize>) {
    let words = if secret { Vec::new() } else { word_map(text) };
    let starts_word = |i: usize| words.get(i).is_some_and(|w| w.1) && (i == 0 || !words[i - 1].1);
    // Each character: its offset, its length, whether it starts a word and whether it ends
    // a line.
    let mut characters: Vec<(usize, usize, bool, bool)> = Vec::new();
    for (i, (at, g)) in text.grapheme_indices(true).enumerate() {
        let mut from = 0;
        while from < g.len() {
            let mut to = g.len();
            if to - from > u8::MAX as usize {
                to = from + u8::MAX as usize;
                while !g.is_char_boundary(to) {
                    to -= 1;
                }
            }
            let last = to == g.len();
            characters.push((
                at + from,
                to - from,
                from == 0 && starts_word(i),
                last && g.ends_with('\n'),
            ));
            from = to;
        }
    }
    // Each run's characters (`first..last`); an empty text still has one (empty) run, for
    // the caret to sit on.
    let mut runs: Vec<Range<usize>> = Vec::new();
    let mut first = 0;
    for (i, c) in characters.iter().enumerate() {
        if c.3 || i + 1 - first == RUN_CHARACTERS {
            runs.push(first..i + 1);
            first = i + 1;
        }
    }
    // The rest; and after a last line break, the empty line it starts.
    let ends_line = characters.last().is_some_and(|c| c.3);
    if first < characters.len() || runs.is_empty() || ends_line {
        runs.push(first..characters.len());
    }
    let offset = |i: usize| characters.get(i).map_or(text.len(), |c| c.0);
    let plans = runs
        .iter()
        .map(|range| RunPlan {
            bytes: offset(range.start)..offset(range.end),
            character_lengths: characters[range.clone()]
                .iter()
                .map(|c| c.1 as u8)
                .collect(),
            word_starts: range
                .clone()
                .filter(|&i| characters[i].2)
                .map(|i| (i - range.start) as u8)
                .collect(),
        })
        .collect();
    (plans, characters.iter().map(|c| c.0).collect())
}

/// `text` (as drawn: dots for a password) as AccessKit's text runs under the current
/// node, and the caret or selection (`selected`, in bytes of `text`; `reversed` when it
/// was made leftwards) on that node. Orca reads and follows a field only through these
/// (AT-SPI's Text interface). Characters and runs are `plan_text_runs`'; words start
/// where `word_map`'s do (a password is one word). A run ends after each line break, as
/// AccessKit wants, or after `RUN_CHARACTERS`.
pub(crate) fn text_runs(
    builder: &mut gpui::A11ySubtreeBuilder,
    text: &str,
    selected: Range<usize>,
    reversed: bool,
    secret: bool,
) {
    use gpui::accesskit::{Node, Role, TextPosition, TextSelection};
    let (plans, offsets) = plan_text_runs(text, secret);
    let mut ids = Vec::with_capacity(plans.len());
    for (n, plan) in plans.iter().enumerate() {
        let id = builder.synthetic_node_id(("text-run", n));
        let mut run = Node::new(Role::TextRun);
        run.set_value(&text[plan.bytes.clone()]);
        run.set_character_lengths(plan.character_lengths.clone());
        run.set_word_starts(plan.word_starts.clone());
        builder.push_child(id, run);
        ids.push(id);
    }
    // A byte offset as a run and a character in it: the start of the next line is on that
    // line, the end of the text after the last run's last character.
    let mut starts = Vec::with_capacity(plans.len());
    let mut count = 0;
    for plan in &plans {
        starts.push(count..count + plan.character_lengths.len());
        count += plan.character_lengths.len();
    }
    let position = |offset: usize| {
        let index = offsets.iter().take_while(|at| **at < offset).count();
        let n = starts
            .iter()
            .position(|range| index < range.end)
            .unwrap_or(starts.len() - 1);
        TextPosition {
            node: ids[n],
            character_index: index - starts[n].start,
        }
    };
    let (anchor, focus) = if reversed {
        (selected.end, selected.start)
    } else {
        (selected.start, selected.end)
    };
    builder.parent_node().set_text_selection(TextSelection {
        anchor: position(anchor),
        focus: position(focus),
    });
}

/// Punctuation and the like, which ends a word. Letters and digits never are.
fn is_punctuation(c: char) -> bool {
    !c.is_alphanumeric()
        && (c.is_ascii_punctuation()
            || matches!(c,
                // Latin-1: ¡ £ § « ° ± ¶ · » ¿ × ÷ and the like.
                '\u{A1}'..='\u{BF}' | '\u{D7}' | '\u{F7}'
                // Dashes, quotes, ellipsis and the rest of general punctuation.
                | '\u{2010}'..='\u{205E}'
                // Currency, arrows and maths.
                | '\u{20A0}'..='\u{20CF}'
                | '\u{2190}'..='\u{22FF}'
                // CJK punctuation, and the full-width forms of the ASCII punctuation.
                | '\u{3000}'..='\u{303F}'
                | '\u{FF01}'..='\u{FF0F}'
                | '\u{FF1A}'..='\u{FF20}'
                | '\u{FF3B}'..='\u{FF40}'
                | '\u{FF5B}'..='\u{FF65}'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Off a Mac, Ctrl with Backspace, Delete and the arrows goes by word, in fields of one
    /// line and of several: Ctrl+Backspace once emptied the field, as ⌘⌫ does on a Mac.
    #[cfg(not(target_os = "macos"))]
    #[gpui::test]
    fn ctrl_goes_by_word(cx: &mut gpui::TestAppContext) {
        cx.update(bind_keys);
        // Ctrl+Delete takes the space after the word too on Windows (`next_word`).
        let (cut, rest) = if cfg!(windows) {
            ("mira ", "")
        } else {
            (" mira ", " ")
        };
        for several in [false, true] {
            let (input, cx) = cx.add_window_view(|window, cx| {
                let mut input = TextInput::new(cx, "", gpui::black(), gpui::black());
                if several {
                    input.multiline();
                }
                input.focus_handle(cx).focus(window, cx);
                input
            });
            cx.simulate_input("tell mira about lunch");
            for (keys, left) in [
                ("ctrl-backspace", "tell mira about "),
                ("ctrl-backspace", "tell mira "),
                ("ctrl-left ctrl-left ctrl-delete", cut),
                ("end ctrl-shift-left delete", rest),
            ] {
                cx.simulate_keystrokes(keys);
                let text = input.read_with(cx, |input, _| input.content.to_string());
                assert_eq!(text, left, "{keys}, several lines: {several}");
            }
        }
    }

    /// A field with the keyboard, in a window as wide as `add_window_view` makes one.
    fn focused(
        cx: &mut gpui::TestAppContext,
        several: bool,
    ) -> (Entity<TextInput>, &mut gpui::VisualTestContext) {
        cx.update(bind_keys);
        cx.add_window_view(|window, cx| {
            let mut input = TextInput::new(cx, "", gpui::black(), gpui::black());
            if several {
                input.multiline();
            }
            input.focus_handle(cx).focus(window, cx);
            input
        })
    }

    fn content(input: &Entity<TextInput>, cx: &gpui::VisualTestContext) -> String {
        input.read_with(cx, |input, _| input.content.to_string())
    }

    /// Off a Mac, Ctrl+Insert copies, Shift+Insert pastes and Shift+Delete cuts, as Ctrl+C,
    /// V and X do.
    #[cfg(not(target_os = "macos"))]
    #[gpui::test]
    fn the_insert_keys_copy_paste_and_cut(cx: &mut gpui::TestAppContext) {
        let clipboard = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
        };
        let (input, cx) = focused(cx, false);
        cx.simulate_input("lunch");
        cx.simulate_keystrokes("secondary-a ctrl-insert");
        assert_eq!(clipboard(cx).as_deref(), Some("lunch"));
        assert_eq!(content(&input, cx), "lunch");
        cx.simulate_keystrokes("end shift-insert");
        assert_eq!(content(&input, cx), "lunchlunch");
        cx.simulate_keystrokes("secondary-a shift-delete");
        assert_eq!(content(&input, cx), "");
        assert_eq!(clipboard(cx).as_deref(), Some("lunchlunch"));
        cx.simulate_keystrokes("shift-insert");
        assert_eq!(content(&input, cx), "lunchlunch");
    }

    #[gpui::test]
    fn undo_takes_back_words_and_redo_does_them_again(cx: &mut gpui::TestAppContext) {
        let (input, cx) = focused(cx, false);
        cx.simulate_input("tell mira about");
        // A word deleted is a step of its own, then the words as typed.
        cx.simulate_keystrokes("alt-backspace");
        for left in ["tell mira about", "tell mira ", "tell ", "", ""] {
            cx.simulate_keystrokes("secondary-z");
            assert_eq!(content(&input, cx), left);
        }
        for left in ["tell ", "tell mira ", "tell mira about", "tell mira "] {
            cx.simulate_keystrokes("secondary-shift-z");
            assert_eq!(content(&input, cx), left);
        }
        // Backspaces in a row are one step, and typing ends what could be done again.
        cx.simulate_keystrokes("secondary-z backspace backspace backspace");
        assert_eq!(content(&input, cx), "tell mira ab");
        cx.simulate_keystrokes("secondary-z");
        assert_eq!(content(&input, cx), "tell mira about");
        assert_eq!(input.read_with(cx, |i, _| i.selected_range.clone()), 15..15);
        cx.simulate_input("!");
        cx.simulate_keystrokes("secondary-shift-z");
        assert_eq!(content(&input, cx), "tell mira about!");
        // A selection typed over comes back selected.
        cx.simulate_keystrokes("secondary-a x secondary-z");
        assert_eq!(content(&input, cx), "tell mira about!");
        assert_eq!(input.read_with(cx, |i, _| i.selected_range.clone()), 0..16);
    }

    #[gpui::test]
    fn a_composition_undoes_as_one_step(cx: &mut gpui::TestAppContext) {
        let (input, cx) = focused(cx, false);
        for (typed, word) in [(["n", "ni"], "你"), (["h", "ha"], "好")] {
            input.update_in(cx, |input, window, cx| {
                for part in typed {
                    input.replace_and_mark_text_in_range(None, part, None, window, cx);
                }
                input.replace_text_in_range(None, word, window, cx);
            });
        }
        for left in ["你", ""] {
            cx.simulate_keystrokes("secondary-z");
            assert_eq!(content(&input, cx), left);
        }
    }

    /// A line break copied along with a password must not become a space at its end: the
    /// server would refuse it. Spaces that were copied stay, and so do breaks in between,
    /// as spaces.
    #[gpui::test]
    fn a_line_break_around_a_pasted_line_is_left_out(cx: &mut gpui::TestAppContext) {
        let (input, cx) = focused(cx, false);
        input.update(cx, |input, _| input.set_secret(true));
        for (copied, pasted) in [
            ("p&(!w\n", "p&(!w"),
            ("p&(!w\r\n", "p&(!w"),
            ("\np&(!w\n\n", "p&(!w"),
            (" p&(!w \n", " p&(!w "),
            ("one\ntwo\n", "one two"),
        ] {
            cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(copied.into())));
            cx.simulate_keystrokes("secondary-a secondary-v");
            assert_eq!(content(&input, cx), pasted, "{copied:?}");
        }
    }

    #[gpui::test]
    fn a_password_keeps_no_history(cx: &mut gpui::TestAppContext) {
        let (input, cx) = focused(cx, false);
        cx.simulate_input("before");
        input.update(cx, |input, _| input.set_secret(true));
        cx.simulate_input("hunter2");
        cx.simulate_keystrokes("alt-backspace secondary-z");
        assert_eq!(content(&input, cx), "");
        input.read_with(cx, |input, _| {
            assert!(input.history.undo.is_empty() && input.history.redo.is_empty())
        });
    }

    #[gpui::test]
    fn undo_in_a_field_not_typed_in_is_the_windows(cx: &mut gpui::TestAppContext) {
        let (input, cx) = focused(cx, false);
        input.update(cx, |input, cx| input.set("a query".into(), 7, cx));
        assert!(!input.read_with(cx, |input, _| input.history.takes_keys()));
        cx.simulate_input("x");
        cx.simulate_keystrokes("secondary-z secondary-z secondary-z");
        assert_eq!(content(&input, cx), "a query");
        // Nothing is left to take back, and the key still goes no further.
        assert!(input.read_with(cx, |input, _| input.history.takes_keys()));
    }

    #[gpui::test]
    fn home_and_end_go_by_the_line_shown(cx: &mut gpui::TestAppContext) {
        let (input, cx) = focused(cx, true);
        let long = "word ".repeat(400);
        let text = format!("first\n{long}\nlast");
        input.update(cx, |input, cx| input.set(text.clone(), 3, cx));
        cx.run_until_parked();
        let at = |cx: &gpui::VisualTestContext| input.read_with(cx, |i, _| i.cursor_offset());
        cx.simulate_keystrokes("end");
        assert_eq!(at(cx), 5);
        cx.simulate_keystrokes("home");
        assert_eq!(at(cx), 0);
        // The long line wraps: its second row has a start and an end of its own, and the
        // caret stays on that row.
        cx.simulate_keystrokes("down down end");
        let end = at(cx);
        cx.simulate_keystrokes("home");
        let start = at(cx);
        assert!(
            6 < start && start < end && end < 6 + long.len(),
            "{start}..{end}"
        );
        cx.simulate_keystrokes("home");
        assert_eq!(at(cx), start);
        cx.simulate_keystrokes("end");
        assert_eq!(at(cx), end);
        let (first, last) = if cfg!(target_os = "macos") {
            ("cmd-up", "cmd-down")
        } else {
            ("ctrl-home", "ctrl-end")
        };
        cx.simulate_keystrokes(last);
        assert_eq!(at(cx), text.len());
        cx.simulate_keystrokes("shift-home delete");
        assert!(content(&input, cx).ends_with(" \n"));
        cx.simulate_keystrokes(first);
        assert_eq!(at(cx), 0);
    }

    #[test]
    fn windows_goes_on_to_the_next_word() {
        assert_eq!(next_word("tell mira, now", 0), 5);
        assert_eq!(next_word("tell mira, now", 5), 11);
        assert_eq!(next_word("tell mira, now", 11), 14);
    }

    /// The stops ⌥→ makes from the start, and ⌥← from the end.
    fn stops(text: &str) -> (Vec<&str>, Vec<&str>) {
        let mut right = Vec::new();
        let mut at = 0;
        while at < text.len() {
            let next = word_end(text, at);
            assert!(next > at, "⌥→ stuck at {at} in {text:?}");
            right.push(&text[..next]);
            at = next;
        }
        let mut left = Vec::new();
        let mut at = text.len();
        while at > 0 {
            let next = word_start(text, at);
            assert!(next < at, "⌥← stuck at {at} in {text:?}");
            left.push(&text[next..]);
            at = next;
        }
        (right, left)
    }

    /// Each run's text cut by its character lengths, as AccessKit does when a screen
    /// reader reads it (slicing panics off a char boundary).
    fn run_characters(text: &str, secret: bool) -> Vec<Vec<String>> {
        let (plans, offsets) = plan_text_runs(text, secret);
        let mut all = Vec::new();
        for plan in &plans {
            let value = &text[plan.bytes.clone()];
            let total: usize = plan.character_lengths.iter().map(|&n| n as usize).sum();
            assert_eq!(total, value.len(), "lengths must add up to the run's text");
            let mut at = 0;
            let mut characters = Vec::new();
            for &n in &plan.character_lengths {
                assert!(n > 0);
                characters.push(value[at..at + n as usize].to_string());
                at += n as usize;
            }
            all.push(characters);
        }
        assert_eq!(offsets.len(), all.iter().map(Vec::len).sum::<usize>());
        all
    }

    #[test]
    fn a_grapheme_over_255_bytes_is_cut_into_characters_that_fit() {
        // A letter under 300 combining acute accents: one 601-byte grapheme.
        let zalgo = format!("a{}", "\u{301}".repeat(300));
        assert_eq!(zalgo.graphemes(true).count(), 1);
        let text = format!("Hi {zalgo} there\n{zalgo}");
        let runs = run_characters(&text, false);
        assert_eq!(runs.len(), 2);
        // "Hi ", the grapheme in three pieces, " there\n".
        assert_eq!(runs[0].len(), 3 + 3 + 7);
        assert_eq!(runs[0][3..6].concat(), zalgo);
        assert!(runs[0][3..6].iter().all(|c| c.len() <= 255));
        assert_eq!(runs[1].concat(), zalgo);
        // Its word starts once, at its first piece.
        let (plans, _) = plan_text_runs(&text, false);
        assert_eq!(plans[0].word_starts, vec![0, 3, 7]);
        assert_eq!(plans[1].word_starts, vec![0]);
    }

    #[test]
    fn text_runs_end_after_each_line_and_keep_an_empty_last_line() {
        assert_eq!(run_characters("", false), vec![Vec::<String>::new()]);
        let runs = run_characters("one\ntwo\n", false);
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].concat(), "one\n");
        assert!(runs[2].is_empty());
        let long = "x".repeat(600);
        let runs = run_characters(&long, true);
        assert_eq!(
            runs.iter().map(Vec::len).collect::<Vec<_>>(),
            vec![255, 255, 90]
        );
    }

    #[test]
    fn a_double_click_picks_the_word_under_the_pointer() {
        let pick = |text: &str, at: usize| {
            let range = word_range_at(text, at);
            text[range].to_string()
        };
        // Anywhere in the word, at its start and at its end too.
        assert_eq!(pick("Signature", 0), "Signature");
        assert_eq!(pick("Signature", 8), "Signature");
        assert_eq!(pick("Signature", 9), "Signature");
        assert_eq!(pick("My work signature", 3), "work");
        assert_eq!(pick("My work signature", 7), "work");
        // A run of spaces, or one punctuation mark, away from a word's end.
        assert_eq!(pick("one   two", 4), "   ");
        assert_eq!(pick("a..b", 2), ".");
        assert_eq!(pick("mira.kovac@northwind.studio", 5), "kovac");
        // An address splits where ⌥→ stops.
        assert_eq!(pick("mira.kovac@northwind.studio", 13), "northwind");
        // An apostrophe stays in its word, and emoji and accents are letters.
        assert_eq!(pick("don't stop", 2), "don't");
        assert_eq!(pick("café ☕", 1), "café");
        assert_eq!(pick("", 0), "");
    }

    #[test]
    fn a_word_drag_grows_by_whole_words_either_way() {
        // Double-clicked "two" in "one two three" (4..7).
        assert_eq!(word_drag(4..7, 8..13), (4..13, false));
        assert_eq!(word_drag(4..7, 0..3), (0..7, true));
        assert_eq!(word_drag(4..7, 4..7), (4..7, false));
    }

    #[test]
    fn words_in_plain_text() {
        let (right, left) = stops("Lunch on Friday");
        assert_eq!(right, ["Lunch", "Lunch on", "Lunch on Friday"]);
        assert_eq!(left, ["Friday", "on Friday", "Lunch on Friday"]);
    }

    #[test]
    fn spaces_between_words_are_skipped_whole() {
        assert_eq!(word_end("one   two", 3), 9);
        assert_eq!(word_start("one   two", 6), 0);
        // Leading and trailing spaces.
        assert_eq!(word_end("  hi  ", 0), 4);
        assert_eq!(word_end("  hi  ", 4), 6);
        assert_eq!(word_start("  hi  ", 6), 2);
        assert_eq!(word_start("  hi  ", 2), 0);
    }

    #[test]
    fn an_address_stops_at_each_part() {
        let (right, left) = stops("mira.kovac@northwind.studio");
        assert_eq!(
            right,
            [
                "mira",
                "mira.kovac",
                "mira.kovac@northwind",
                "mira.kovac@northwind.studio"
            ]
        );
        assert_eq!(
            left,
            [
                "studio",
                "northwind.studio",
                "kovac@northwind.studio",
                "mira.kovac@northwind.studio"
            ]
        );
        assert_eq!(word_end("first_last+tag@x-y.io", 0), 5);
        assert_eq!(word_end("first_last+tag@x-y.io", 5), 10);
        assert_eq!(word_end("first_last+tag@x-y.io", 10), 14);
        assert_eq!(word_end("first_last+tag@x-y.io", 14), 16);
    }

    #[test]
    fn punctuation_ends_a_word_and_is_skipped() {
        let (right, _) = stops("Re: lunch, maybe?");
        assert_eq!(
            right,
            ["Re", "Re: lunch", "Re: lunch, maybe", "Re: lunch, maybe?"]
        );
        assert_eq!(word_start("Re: lunch", 4), 0);
        // Only punctuation: one step to either end.
        assert_eq!(word_end("...", 0), 3);
        assert_eq!(word_start("...", 3), 0);
        // Dashes and quotes beyond ASCII.
        assert_eq!(word_end("yes—no", 0), 3);
        assert_eq!(word_end("«oui»", 0), "«oui".len());
    }

    #[test]
    fn an_apostrophe_inside_a_word_stays_in_it() {
        assert_eq!(word_end("don't go", 0), 5);
        assert_eq!(word_end("it’s late", 0), "it’s".len());
        assert_eq!(word_start("don't", 5), 0);
        // Not between letters: punctuation.
        assert_eq!(word_end("'quoted'", 0), 7);
    }

    #[test]
    fn accents_emoji_and_other_scripts_stay_whole() {
        // Composed and decomposed accents.
        let (right, left) = stops("Café cafe\u{301} Zürich");
        assert_eq!(
            right,
            ["Café", "Café cafe\u{301}", "Café cafe\u{301} Zürich"]
        );
        assert_eq!(
            left,
            ["Zürich", "cafe\u{301} Zürich", "Café cafe\u{301} Zürich"]
        );
        // An emoji (several code points) is a word, never split.
        let text = "hi 👋🏽 there 👨‍👩‍👧";
        let (right, _) = stops(text);
        assert_eq!(right, ["hi", "hi 👋🏽", "hi 👋🏽 there", text]);
        for (at, _) in text.char_indices() {
            assert!(text.is_char_boundary(word_end(text, at)));
            assert!(text.is_char_boundary(word_start(text, at)));
        }
        assert_eq!(stops("Привет мир").0, ["Привет", "Привет мир"]);
        assert_eq!(stops("").0, Vec::<&str>::new());
        assert_eq!(word_start("", 0), 0);
        assert_eq!(word_end("", 0), 0);
    }

    /// Where a key that goes right by word stops: at the next word's start on Windows
    /// (`next_word`), at the word's end elsewhere.
    fn stop(windows: usize, elsewhere: usize) -> usize {
        if cfg!(windows) { windows } else { elsewhere }
    }

    fn caret(text: &str, selected: Range<usize>, cursor: usize) -> Caret<'_> {
        Caret {
            text,
            selected,
            cursor,
            row: 0..text.len(),
            secret: false,
        }
    }

    #[test]
    fn word_keys_move_from_the_caret() {
        let text = "Lunch on Friday";
        let at = |cursor| caret(text, cursor..cursor, cursor);
        assert_eq!(at(7).edit(Motion::WordLeft), Edit::MoveTo(6));
        assert_eq!(at(6).edit(Motion::WordLeft), Edit::MoveTo(0));
        assert_eq!(at(0).edit(Motion::WordLeft), Edit::MoveTo(0));
        assert_eq!(at(7).edit(Motion::WordRight), Edit::MoveTo(stop(9, 8)));
        assert_eq!(at(8).edit(Motion::WordRight), Edit::MoveTo(stop(9, 15)));
        assert_eq!(at(15).edit(Motion::WordRight), Edit::MoveTo(15));
        assert_eq!(at(7).edit(Motion::SelectWordLeft), Edit::SelectTo(6));
        assert_eq!(
            at(7).edit(Motion::SelectWordRight),
            Edit::SelectTo(stop(9, 8))
        );
        assert_eq!(at(7).edit(Motion::SelectToStart), Edit::SelectTo(0));
        assert_eq!(at(7).edit(Motion::SelectToEnd), Edit::SelectTo(15));
    }

    #[test]
    fn a_selection_gives_way_at_the_side_the_key_points_to() {
        // "on" selected, the caret at either end.
        let text = "Lunch on Friday";
        for cursor in [6, 8] {
            let c = caret(text, 6..8, cursor);
            assert_eq!(c.edit(Motion::WordLeft), Edit::MoveTo(0));
            assert_eq!(c.edit(Motion::WordRight), Edit::MoveTo(stop(9, 15)));
            // Deleting takes the selection, nothing more.
            for motion in [
                Motion::DeleteWordLeft,
                Motion::DeleteWordRight,
                Motion::DeleteToStart,
                Motion::DeleteToEnd,
            ] {
                assert_eq!(c.edit(motion), Edit::Remove(6..8));
            }
        }
        // Inside a word, ⌥← and ⌥→ go to its own ends (on Windows, right to the next word).
        let c = caret(text, 1..3, 3);
        assert_eq!(c.edit(Motion::WordLeft), Edit::MoveTo(0));
        assert_eq!(c.edit(Motion::WordRight), Edit::MoveTo(stop(6, 5)));
    }

    #[test]
    fn delete_keys_take_a_word_or_the_rest_of_the_line() {
        let text = "mira.kovac@north";
        let at = |cursor| caret(text, cursor..cursor, cursor);
        assert_eq!(at(16).edit(Motion::DeleteWordLeft), Edit::Remove(11..16));
        assert_eq!(at(11).edit(Motion::DeleteWordLeft), Edit::Remove(5..11));
        assert_eq!(
            at(0).edit(Motion::DeleteWordRight),
            Edit::Remove(0..stop(5, 4))
        );
        assert_eq!(
            at(4).edit(Motion::DeleteWordRight),
            Edit::Remove(4..stop(5, 10))
        );
        assert_eq!(at(10).edit(Motion::DeleteToStart), Edit::Remove(0..10));
        assert_eq!(at(10).edit(Motion::DeleteToEnd), Edit::Remove(10..16));
        // At the end, nothing to delete forward.
        assert_eq!(at(16).edit(Motion::DeleteWordRight), Edit::Nothing);
        assert_eq!(at(16).edit(Motion::DeleteToEnd), Edit::Nothing);
    }

    #[test]
    fn deleting_back_from_the_start_is_left_to_the_parent() {
        // As Backspace there: a recipient field takes its last pill back as text, and
        // never deletes it. With text after the caret, the parent leaves it be.
        for text in ["", "next"] {
            let c = caret(text, 0..0, 0);
            assert_eq!(c.edit(Motion::DeleteWordLeft), Edit::AtStart);
            assert_eq!(c.edit(Motion::DeleteToStart), Edit::AtStart);
        }
        // Not when something is selected: that goes, as typed text.
        assert_eq!(
            caret("next", 0..2, 0).edit(Motion::DeleteWordLeft),
            Edit::Remove(0..2)
        );
    }

    #[test]
    fn a_password_is_one_word() {
        let text = "correct horse.battery";
        let at = |cursor| Caret {
            text,
            selected: cursor..cursor,
            cursor,
            row: 0..text.len(),
            secret: true,
        };
        assert_eq!(at(10).edit(Motion::WordLeft), Edit::MoveTo(0));
        assert_eq!(at(10).edit(Motion::WordRight), Edit::MoveTo(text.len()));
        assert_eq!(at(10).edit(Motion::DeleteWordLeft), Edit::Remove(0..10));
        assert_eq!(
            at(10).edit(Motion::DeleteWordRight),
            Edit::Remove(10..text.len())
        );
        assert_eq!(at(10).edit(Motion::SelectWordLeft), Edit::SelectTo(0));
    }

    #[test]
    fn a_selection_grows_and_shrinks_from_its_anchor() {
        // Caret at 6 going right, then back past the anchor.
        assert_eq!(extend(6..6, false, 8), (6..8, false));
        assert_eq!(extend(6..8, false, 15), (6..15, false));
        assert_eq!(extend(6..15, false, 0), (0..6, true));
        assert_eq!(extend(0..6, true, 3), (3..6, true));
        assert_eq!(extend(3..6, true, 9), (6..9, false));
        assert_eq!(extend(6..9, false, 6), (6..6, false));
    }

    #[test]
    fn ime_marked_replace_shortening_text_keeps_selection_in_bounds() {
        // Simulates macOS Pinyin IME shortening marked "nihao" (0..5) to "ni" with caret at UTF-16 2.
        let (content, marked, selected) = apply_marked_replace("nihao", 0..5, "ni", Some(&(2..2)));
        assert_eq!(content, "ni");
        assert_eq!(marked, Some(0..2));
        assert_eq!(selected, 2..2);

        // Multi-byte UTF-8 prefix before the IME composition ("你好" = 6 bytes, 2 UTF-16 units).
        let prefix = "你好";
        let initial = format!("{prefix}shijie");
        let (content, marked, selected) =
            apply_marked_replace(&initial, prefix.len()..initial.len(), "shi", Some(&(3..3)));
        assert_eq!(content, "你好shi");
        assert_eq!(marked, Some(6..9));
        assert_eq!(selected, 9..9);
        assert!(content.is_char_boundary(selected.start));
        assert!(content.is_char_boundary(selected.end));

        // Replacing marked Pinyin with a shorter Chinese character keeps selection on a UTF-8 boundary.
        let (content, marked, selected) = apply_marked_replace(&content, 6..9, "世", Some(&(1..1)));
        assert_eq!(content, "你好世");
        assert_eq!(marked, Some(6..9));
        assert_eq!(selected, 9..9);

        // Clamping protects against any out-of-bounds or mid-character byte indices.
        assert_eq!(clamp_range("你好", 1..99), 0..6);
    }

    #[test]
    fn character_index_for_point_handles_placeholder_and_stale_layout() {
        let mut app = gpui::TestAppContext::single();
        let (input, cx) = app.add_window_view(|_, cx| {
            let mut input = TextInput::new(
                cx,
                "Paste your API key",
                gpui::hsla(0., 0., 0.5, 1.),
                gpui::hsla(0., 0., 1., 1.),
            );
            input.set_secret(true);
            input
        });
        cx.run_until_parked();

        let bounds = input
            .read_with(cx, |input, _| input.last_bounds)
            .expect("painted input records bounds");
        let inside = point(bounds.left() + px(1.), bounds.top() + px(1.));

        // Empty field showing placeholder: last_layout holds placeholder text while shown() is "".
        let idx = input.update_in(cx, |input, window, cx| {
            input.character_index_for_point(inside, window, cx)
        });
        assert_eq!(idx, None);

        let caret = input.update_in(cx, |input, window, cx| {
            input.bounds_for_range(0..0, bounds, window, cx)
        });
        assert_eq!(
            caret,
            Some(Bounds::from_corners(
                point(bounds.left(), bounds.top()),
                point(bounds.left(), bounds.bottom()),
            ))
        );

        // Mutated content before the next paint: stale layout must not panic or return bogus bounds.
        let far_right = point(bounds.right() - px(1.), bounds.top() + px(1.));
        input.update_in(cx, |input, window, cx| {
            input.set("sk-test".into(), 7, cx);
            assert_eq!(input.character_index_for_point(inside, window, cx), None);
            assert!(input.bounds_for_range(0..7, bounds, window, cx).is_some());
            let mouse_idx = input.index_for_mouse_position(far_right);
            assert!(mouse_idx <= "sk-test".len());
            assert!("sk-test".is_char_boundary(mouse_idx));
        });

        // After repaint, last_layout matches shown() (secret dots) and lookup succeeds.
        cx.run_until_parked();
        let painted_idx = input.update_in(cx, |input, window, cx| {
            input.character_index_for_point(inside, window, cx)
        });
        assert_eq!(painted_idx, Some(0));
        let painted_bounds = input.update_in(cx, |input, window, cx| {
            input.bounds_for_range(0..7, bounds, window, cx)
        });
        assert!(painted_bounds.is_some());

        // Non-secret field shortened to multi-byte UTF-8 before repaint keeps mouse offset valid.
        input.update_in(cx, |input, _window, cx| {
            input.set_secret(false);
            input.set("你好".into(), 6, cx);
            let mouse_idx = input.index_for_mouse_position(far_right);
            assert!(mouse_idx <= "你好".len());
            assert!("你好".is_char_boundary(mouse_idx));
        });
        cx.run_until_parked();

        // Clearing back to empty (as saving an API key does) stays safe before and after repaint.
        input.update_in(cx, |input, window, cx| {
            input.set(String::new(), 0, cx);
            assert_eq!(input.character_index_for_point(inside, window, cx), None);
        });
        cx.run_until_parked();
        let cleared_after_paint = input.update_in(cx, |input, window, cx| {
            input.character_index_for_point(inside, window, cx)
        });
        assert_eq!(cleared_after_paint, None);
    }

    /// A field in the middle of its window, 200 wide, with more text than it shows.
    struct Narrow(Entity<TextInput>);

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(100.))
                .child(div().w(px(200.)).child(self.0.clone()))
        }
    }

    const LONG: &str = "one two three four five six seven eight nine ten eleven twelve \
                        thirteen fourteen fifteen sixteen seventeen eighteen nineteen";

    fn narrow(
        app: &mut gpui::TestAppContext,
    ) -> (
        Entity<TextInput>,
        Bounds<Pixels>,
        &mut gpui::VisualTestContext,
    ) {
        let (view, cx) = app.add_window_view(|_, cx| {
            let grey = gpui::hsla(0., 0., 0.5, 1.);
            Narrow(cx.new(|cx| {
                let mut input = TextInput::new(cx, "Search", grey, grey);
                input.set(LONG.into(), 0, cx);
                input
            }))
        });
        cx.run_until_parked();
        let input = view.read_with(cx, |view, _| view.0.clone());
        let bounds = input.read_with(cx, |i, _| i.last_bounds).expect("drawn");
        (input, bounds, cx)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn text_picked_with_the_mouse_is_the_desktops_selection_but_never_a_password() {
        let mut app = gpui::TestAppContext::single();
        let (input, bounds, cx) = narrow(&mut app);
        let none = gpui::Modifiers::none();
        let offered = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| cx.read_from_primary().and_then(|item| item.text()))
        };
        let drag = |cx: &mut gpui::VisualTestContext| {
            let to = bounds.center() + point(px(30.), px(0.));
            cx.simulate_mouse_down(bounds.center(), MouseButton::Left, none);
            cx.simulate_mouse_move(to, MouseButton::Left, none);
            cx.simulate_mouse_up(to, MouseButton::Left, none);
        };
        input.update(cx, |i, _| i.secret = true);
        drag(cx);
        assert!(input.read_with(cx, |i, _| !i.selected_range.is_empty()));
        assert_eq!(offered(cx), None);

        input.update(cx, |i, _| i.secret = false);
        drag(cx);
        let picked = input.read_with(cx, |i, _| i.content[i.selected_range.clone()].to_string());
        assert!(!picked.is_empty());
        assert_eq!(offered(cx), Some(picked.clone()));
        // A click picks nothing, and takes nothing away.
        cx.simulate_mouse_down(bounds.center(), MouseButton::Left, none);
        cx.simulate_mouse_up(bounds.center(), MouseButton::Left, none);
        assert_eq!(offered(cx), Some(picked));
    }

    #[test]
    fn a_drag_held_past_an_end_scrolls_the_line_and_selects_what_comes_in() {
        let mut app = gpui::TestAppContext::single();
        let (input, bounds, cx) = narrow(&mut app);
        let none = gpui::Modifiers::none();
        let now = |cx: &mut gpui::VisualTestContext| {
            input.read_with(cx, |i, _| (i.selected_range.clone(), i.scroll_x))
        };
        let hold = |cx: &mut gpui::VisualTestContext| {
            for _ in 0..400 {
                input.update(cx, |i, cx| i.drag_step(MAX_DRAG_STEP, cx));
                cx.run_until_parked();
            }
        };
        cx.simulate_mouse_down(bounds.center(), MouseButton::Left, none);
        let from = now(cx).0.start;
        assert!(from > 0);
        // Out of the field, and a little below it.
        let past = point(bounds.right() + px(40.), bounds.bottom() + px(30.));
        cx.simulate_mouse_move(past, MouseButton::Left, none);
        let (selected, _) = now(cx);
        assert_eq!(selected.start, from);
        assert!(
            from < selected.end && selected.end < LONG.len(),
            "{selected:?}"
        );
        hold(cx);
        assert_eq!(now(cx).0, from..LONG.len());
        assert!(now(cx).1 > px(0.));
        assert_eq!(input.read_with(cx, |i, _| i.drag_speed()), 0., "the end");
        // Back past the other end, to the start.
        let before = point(bounds.left() - px(40.), bounds.top());
        cx.simulate_mouse_move(before, MouseButton::Left, none);
        hold(cx);
        assert_eq!(now(cx), (0..from, px(0.)));
        // Let go out of the field: moving on selects nothing more.
        cx.simulate_mouse_up(before, MouseButton::Left, none);
        cx.simulate_mouse_move(bounds.center(), None, none);
        assert_eq!(now(cx).0, 0..from);
    }

    #[test]
    fn a_click_near_an_end_brings_in_the_text_past_it() {
        let mut app = gpui::TestAppContext::single();
        let (input, bounds, cx) = narrow(&mut app);
        let none = gpui::Modifiers::none();
        let scroll = |cx: &mut gpui::VisualTestContext| input.read_with(cx, |i, _| i.scroll_x);
        cx.simulate_click(bounds.center(), none);
        assert_eq!(scroll(cx), px(0.), "in the middle it holds still");
        let edge = point(bounds.right() - px(2.), bounds.center().y);
        cx.simulate_mouse_down(edge, MouseButton::Left, none);
        // A click wavers.
        cx.simulate_mouse_move(edge + point(px(1.), px(1.)), MouseButton::Left, none);
        cx.simulate_mouse_up(edge, MouseButton::Left, none);
        let shown = scroll(cx);
        assert!(shown > px(10.), "{shown:?}");
        // A second click there picks the word of the first one, not what moved under it.
        let at = input.read_with(cx, |i, _| i.cursor_offset());
        cx.simulate_event(MouseDownEvent {
            position: edge,
            modifiers: none,
            button: MouseButton::Left,
            click_count: 2,
            first_mouse: false,
        });
        let picked = input.read_with(cx, |i, _| i.selected_range.clone());
        assert_eq!(picked, word_range_at(LONG, at));
        cx.simulate_mouse_up(edge, MouseButton::Left, none);
        // And back at the start.
        let start = point(bounds.left() + px(1.), bounds.center().y);
        for _ in 0..40 {
            cx.simulate_click(start, none);
        }
        assert_eq!(scroll(cx), px(0.));
    }

    /// A focused field blinks its cursor while its window is in front, and stops (no timer
    /// left waking the app) once the window is in the background, until it is in front again.
    #[test]
    fn the_cursor_blinks_only_while_its_window_is_in_front() {
        let mut app = gpui::TestAppContext::single();
        let (input, cx) = app.add_window_view(|_, cx| {
            TextInput::new(
                cx,
                "Search",
                gpui::hsla(0., 0., 0.5, 1.),
                gpui::hsla(0., 0., 1., 1.),
            )
        });
        cx.update(|window, cx| {
            window.activate_window();
            window.focus(&input.focus_handle(cx), cx);
        });
        cx.run_until_parked();
        let blinking = |cx: &mut gpui::VisualTestContext| input.read_with(cx, |i, _| i.blinking);
        assert!(blinking(cx));

        cx.deactivate_window();
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        assert!(!blinking(cx));

        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        assert!(blinking(cx));
    }
}

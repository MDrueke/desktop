//! The right-click menu of an email the app draws (WebKit's or Blitz's view): the view says
//! what it offers, and the app shows it in its own menu (`menus.rs`).

use std::cell::RefCell;

/// What a right-click in an email (or WebKit's message editor) offers.
pub struct EmailMenu {
    /// The window the email is in, and where in it the menu opens (window points).
    pub window: gpui::AnyWindowHandle,
    pub at: gpui::Point<gpui::Pixels>,
    pub items: Vec<EmailMenuItem>,
    /// Does what an item says, in the view it was opened in.
    picked: Picked,
}

/// What picking an item of an `EmailMenu` does.
type Picked = Box<dyn Fn(&EmailMenuItem, &mut gpui::App)>;

#[derive(Clone, Debug, PartialEq)]
pub enum EmailMenuItem {
    /// The link under the pointer, to the system's browser (or Nimbra's composer).
    OpenLink(String),
    CopyLink(String),
    /// The picture under the pointer (its address), and what to do with it: WPE's views only.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Image(crate::app::image_menu::ImageAct, String),
    /// A spelling suggestion for the word clicked in the editor: its place among the
    /// suggestions, and the word.
    Guess(usize, String),
    /// The editor's: what is selected, and the clipboard.
    Cut,
    /// What is selected in the email.
    Copy,
    Paste,
    SelectAll,
}

impl EmailMenu {
    /// A menu for the view at `window`, `at`, whose items `picked` does.
    pub(crate) fn new(
        window: gpui::AnyWindowHandle,
        at: gpui::Point<gpui::Pixels>,
        items: Vec<EmailMenuItem>,
        picked: impl Fn(&EmailMenuItem, &mut gpui::App) + 'static,
    ) -> Self {
        Self {
            window,
            at,
            items,
            picked: Box::new(picked),
        }
    }

    /// Does what `item` says, as the user picked it.
    pub fn pick(&self, item: &EmailMenuItem, cx: &mut gpui::App) {
        (self.picked)(item, cx);
    }
}

/// The menu a right-click in an email opens, by the window it is in (`set_menu_handler`).
type MenuHandler = Box<dyn Fn(EmailMenu, &mut gpui::App)>;

thread_local! {
    static MENU: RefCell<Option<MenuHandler>> = RefCell::default();
}

/// Who opens an email's right-click menu: the app, with its own menus.
pub fn set_menu_handler(handler: impl Fn(EmailMenu, &mut gpui::App) + 'static) {
    MENU.with(|menu| menu.replace(Some(Box::new(handler))));
}

/// Opens an email's right-click menu, through the app's handler (`set_menu_handler`).
pub(crate) fn open_menu(menu: EmailMenu, cx: &mut gpui::App) {
    MENU.with(|handler| {
        if let Some(handler) = handler.borrow().as_ref() {
            handler(menu, cx);
        }
    });
}

/// Whether an open menu has the keys (`set_menu_keys`).
type MenuKeys = Box<dyn Fn(&gpui::Window, &gpui::App) -> bool>;

thread_local! {
    static MENU_KEYS: RefCell<Option<MenuKeys>> = RefCell::default();
}

/// Who says whether an open menu has the keys pressed in a window: the app.
pub fn set_menu_keys(open: impl Fn(&gpui::Window, &gpui::App) -> bool + 'static) {
    MENU_KEYS.with(|keys| keys.replace(Some(Box::new(open))));
}

pub(crate) fn menu_has_keys(window: &gpui::Window, cx: &gpui::App) -> bool {
    MENU_KEYS.with_borrow(|open| open.as_ref().is_some_and(|open| open(window, cx)))
}

/// Whether a key pressed in the text is the app's all the same: Quit's, or Settings' as set in
/// Settings › Shortcuts. Never one that types.
pub fn is_apps(keystroke: &gpui::Keystroke, cx: &gpui::App) -> bool {
    let m = &keystroke.modifiers;
    if !(m.control || m.alt || m.platform) {
        return false;
    }
    let bound = cx.all_bindings_for_input(std::slice::from_ref(keystroke));
    bound.iter().any(|binding| {
        let action = binding.action().as_any();
        action.is::<crate::app::Quit>() || action.is::<crate::app::OpenSettings>()
    })
}

//! The message editor: formatted text (bold, italic, lists, links, quotes) with real line
//! wrapping, in a system web view running our own page (`editor.html`).
//!
//! The page is the only script that runs: the Content-Security-Policy allows scripts with a
//! fresh random nonce only, so inline handlers in loaded or pasted markup never run.
//! Everything loaded or pasted is filtered down to plain formatting by the page itself.
//! Nothing remote loads, the view can never navigate, and messages back to the app are
//! checked here before they are used.

use std::path::PathBuf;

use futures::channel::mpsc::UnboundedSender;
use serde::Deserialize;

pub use nimbra_core::rich::text_to_html;

/// What the editor page tells the app.
#[derive(Debug)]
pub enum EditorEvent {
    /// The page has loaded and can take content.
    Ready,
    /// The content of composer `session`, as HTML and as plain text. `edited` is false for
    /// the copy sent right after loading.
    Content {
        session: u64,
        html: String,
        text: String,
        edited: bool,
    },
    /// The formatting at the cursor: bold, italic, underline, bullets, numbers,
    /// strikethrough; then whether there is something to undo, and to redo.
    Format {
        session: u64,
        state: [bool; 8],
    },
    /// The loaded content has been drawn: the view can be shown without a blank frame.
    Painted,
    /// The editor got keyboard focus.
    Focused,
    /// Arrow up at the very start, or Shift-Tab (but in a nested list item, which it takes
    /// back out): go to the Subject field.
    Up,
    /// Tab outside a list, when `tab_leaves` asked for it: go to the next control.
    Down,
    /// Escape in the editor.
    Escape,
    /// ⌘↵, ⌘S or ⌘⇧F in the editor (or the keys Settings gives them), and ⇧⌘↵ (Send
    /// later's menu) and ⇧⌘A (Attach files).
    Send,
    SendLater,
    Attach,
    /// The shortcut for Cc and Bcc, pressed in the editor.
    ToggleCcBcc,
    /// ⇧⌘⌫ (or the key Settings gives Discard draft): the composer's Discard.
    Discard,
    Save,
    ToggleFull,
    /// ⇧⌘V or ⌥⇧⌘V: paste the clipboard's text without formatting (`insert_plain`).
    PastePlain,
    /// Paste with image or file items on the clipboard: handled by the app so images go
    /// inline and non-image files become attachments.
    Paste {
        session: u64,
    },
    /// Files dropped on the editor (the Mac's and Windows' web views; on Linux the app takes
    /// drops itself), `at` where in the view: pictures go in there, the rest is attached.
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    Dropped {
        paths: Vec<PathBuf>,
        at: (f32, f32),
    },
    /// The handle above the signature was clicked: `at` is the handle's bottom left in the
    /// view, where the menu of signatures goes.
    SignatureMenu {
        session: u64,
        at: (f32, f32),
    },
    /// The HTML source being edited (`EditorView::source`), as typed.
    Source {
        session: u64,
        text: String,
    },
    /// The quoted message as edited in this message: its block's HTML, and as text.
    Quoted {
        session: u64,
        html: String,
        text: String,
    },
    /// The signature as edited in this message (`signature::for_display`'s form, its
    /// pictures as the page shows them): it never changes the saved one.
    SignatureEdited {
        session: u64,
        html: String,
    },
    /// The pointer went onto one of the page's buttons (the pointing hand) or a picture's
    /// corner (resize arrows), a picture is being moved (the closed hand), or none of these
    /// (`None`): the app shows that cursor there, since on the Mac its window sets the
    /// cursor over the view too.
    Pointer(Option<gpui::CursorStyle>),
    /// Go to link, in the pop-up under a link: an http, https or mailto address.
    OpenLink(String),
    /// What is selected in composer `session`'s message (empty: nothing), a moment after
    /// it settles: what writing help works on (`ai_compose.rs`).
    Selection {
        session: u64,
        text: String,
    },
    /// ⌘J in the editor (or the key Settings gives it): writing help's menu.
    Ai,
    /// About the proofread in composer `session`'s message (`proofread`).
    Proofread {
        session: u64,
        asks: ProofreadAsks,
    },
    /// A wheel turn the page had no room to scroll (pixels, down positive): for what holds
    /// the editor to scroll instead.
    Overscroll(f32),
}

/// What the page asks of the app during a proofread.
#[derive(Debug, PartialEq, Eq)]
pub enum ProofreadAsks {
    /// The text to read: what was selected, or the whole message.
    Read(String),
    /// The same as lines with their formatting, for what changes more than letters.
    Lines(Vec<crate::ai::rewrite::Line>),
    /// Nothing to read: the message is written anew.
    New,
    /// What the user typed in the bar's field (`ask_words`).
    Words(String),
    Stop,
    Again,
    /// The answer couldn't be put in the message.
    Unmade,
    /// Whether a change is on its way, or waits for a yes.
    Reviewing(bool),
    /// Settings › AI.
    Settings,
}

/// The largest message the page may send back (HTML of what the user wrote).
const MAX_MESSAGE: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum Raw {
    Ready,
    Change {
        s: u64,
        html: String,
        text: String,
    },
    Loaded {
        s: u64,
        html: String,
        text: String,
    },
    State {
        s: u64,
        b: bool,
        i: bool,
        u: bool,
        ul: bool,
        ol: bool,
        #[serde(default)]
        st: bool,
        #[serde(default)]
        un: bool,
        #[serde(default)]
        re: bool,
    },
    Painted,
    Focus,
    Key {
        k: String,
    },
    Sig {
        s: u64,
        x: f64,
        y: f64,
    },
    Source {
        s: u64,
        text: String,
    },
    Pointer {
        on: bool,
        #[serde(default)]
        r: String,
    },
    Wheel {
        dy: f64,
    },
    Sigedit {
        s: u64,
        html: String,
    },
    Quote {
        s: u64,
        html: String,
        text: String,
    },
    Open {
        url: String,
    },
    Paste {
        s: u64,
    },
    Sel {
        s: u64,
        text: String,
    },
    Fix {
        s: u64,
        k: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        lines: Vec<crate::ai::rewrite::Line>,
    },
}

/// Turns a message from the page into an event; anything unexpected is dropped.
fn parse(body: &str) -> Option<EditorEvent> {
    if body.len() > MAX_MESSAGE {
        return None;
    }
    Some(match serde_json::from_str::<Raw>(body).ok()? {
        Raw::Ready => EditorEvent::Ready,
        Raw::Change { s, html, text } => EditorEvent::Content {
            session: s,
            html,
            text,
            edited: true,
        },
        Raw::Loaded { s, html, text } => EditorEvent::Content {
            session: s,
            html,
            text,
            edited: false,
        },
        Raw::State {
            s,
            b,
            i,
            u,
            ul,
            ol,
            st,
            un,
            re,
        } => EditorEvent::Format {
            session: s,
            state: [b, i, u, ul, ol, st, un, re],
        },
        Raw::Painted => EditorEvent::Painted,
        Raw::Wheel { dy } if dy.is_finite() && dy.abs() <= 10_000. => {
            EditorEvent::Overscroll(dy as f32)
        }
        Raw::Wheel { .. } => return None,
        Raw::Focus => EditorEvent::Focused,
        Raw::Key { k } => match k.as_str() {
            "up" => EditorEvent::Up,
            "down" => EditorEvent::Down,
            "esc" => EditorEvent::Escape,
            "send" => EditorEvent::Send,
            "save" => EditorEvent::Save,
            "later" => EditorEvent::SendLater,
            "attach" => EditorEvent::Attach,
            "cc" => EditorEvent::ToggleCcBcc,
            "discard" => EditorEvent::Discard,
            "full" => EditorEvent::ToggleFull,
            "plain" => EditorEvent::PastePlain,
            "ai" => EditorEvent::Ai,
            _ => return None,
        },
        Raw::Sig { s, x, y } => {
            // A place in the view, which is never far from its origin.
            let place =
                |v: f64| (v.is_finite() && (0. ..=100_000.).contains(&v)).then_some(v as f32);
            EditorEvent::SignatureMenu {
                session: s,
                at: (place(x)?, place(y)?),
            }
        }
        Raw::Source { s, text } => EditorEvent::Source { session: s, text },
        Raw::Pointer { on, r } => EditorEvent::Pointer(match r.as_str() {
            "nwse" => Some(gpui::CursorStyle::ResizeUpLeftDownRight),
            "nesw" => Some(gpui::CursorStyle::ResizeUpRightDownLeft),
            "grab" => Some(gpui::CursorStyle::ClosedHand),
            _ => on.then_some(gpui::CursorStyle::PointingHand),
        }),
        Raw::Sigedit { s, html } => EditorEvent::SignatureEdited { session: s, html },
        Raw::Quote { s, html, text } => EditorEvent::Quoted {
            session: s,
            html,
            text,
        },
        Raw::Open { url } => {
            let lower = url.to_ascii_lowercase();
            let web = ["http://", "https://", "mailto:"]
                .iter()
                .any(|scheme| lower.starts_with(scheme));
            (web && url.len() <= 8192).then_some(EditorEvent::OpenLink(url))?
        }
        Raw::Paste { s } => EditorEvent::Paste { session: s },
        Raw::Sel { s, text } => EditorEvent::Selection { session: s, text },
        Raw::Fix { s, k, text, lines } => EditorEvent::Proofread {
            session: s,
            asks: match k.as_str() {
                "text" => ProofreadAsks::Read(text),
                "lines" => ProofreadAsks::Lines(lines),
                "words" => ProofreadAsks::Words(text),
                "new" => ProofreadAsks::New,
                "stop" => ProofreadAsks::Stop,
                "again" => ProofreadAsks::Again,
                "unmade" => ProofreadAsks::Unmade,
                "busy" => ProofreadAsks::Reviewing(true),
                "free" => ProofreadAsks::Reviewing(false),
                "settings" => ProofreadAsks::Settings,
                _ => return None,
            },
        },
    })
}

/// `text` safe inside the page's HTML, as an element's text or an attribute's value.
pub(crate) fn html_escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// `rgba(r,g,b,a)` as the composer writes `--bg` (`composer.rs`), as bytes.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn rgba(css: &str) -> Option<(u8, u8, u8, u8)> {
    let inner = css.trim().strip_prefix("rgba(")?.strip_suffix(')')?;
    let mut parts = inner.split(',').map(|p| p.trim().parse::<f32>().ok());
    let mut next = || parts.next().flatten();
    let byte = |v: f32| v.round().clamp(0., 255.) as u8;
    let (r, g, b, a) = (next()?, next()?, next()?, next()?);
    Some((byte(r), byte(g), byte(b), byte(a * 255.)))
}

/// A fresh random nonce for the page's script (`page`).
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn nonce() -> Option<String> {
    let mut nonce = [0u8; 18];
    getrandom::fill(&mut nonce).ok()?;
    Some(nonce.iter().map(|b| format!("{b:02x}")).collect())
}

/// A call of the page's `window.nimbra.<function>`, its arguments as JSON.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn script(function: &str, args: &[serde_json::Value]) -> String {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    format!(
        "window.nimbra && window.nimbra.{function}({})",
        args.join(",")
    )
}

/// A place in the view (its own points) as a place in the page (CSS pixels) at `zoom`,
/// and back: the page is zoomed with the mail text size (`set_zoom`).
fn to_page((x, y): (f32, f32), zoom: f32) -> (f32, f32) {
    let zoom = zoom.max(0.1);
    (x / zoom, y / zoom)
}

fn to_view((x, y): (f32, f32), zoom: f32) -> (f32, f32) {
    (x * zoom, y * zoom)
}

/// The editor page with a fresh nonce, the bundled fonts and its words in the language
/// shown.
fn page(nonce: &str) -> String {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    static REGULAR: &[u8] = include_bytes!("../assets/fonts/Geist-Regular.ttf");
    static BOLD: &[u8] = include_bytes!("../assets/fonts/Geist-SemiBold.ttf");
    // Filled in last, so nothing in a translation is taken for one of the page's own marks.
    let words = [
        ("__BODY_PLACEHOLDER__", t!("compose-body-placeholder")),
        // What a screen reader calls the editable parts.
        ("__BODY_LABEL__", t!("compose-body-a11y")),
        ("__SIGNATURE_LABEL__", t!("compose-signature-a11y")),
        ("__QUOTE_LABEL__", t!("compose-quoted-a11y")),
        (
            "__SOURCE_PLACEHOLDER__",
            t!("compose-editor-source-placeholder"),
        ),
        ("__SIGNATURE_TIP__", t!("compose-editor-signature-tip")),
        ("__SIGNATURE_ADD__", t!("compose-editor-signature-add")),
        (
            "__SIGNATURE_EDITED__",
            t!("compose-editor-signature-edited"),
        ),
        ("__QUOTE_TIP__", t!("compose-editor-quote-tip")),
        (
            "__LINK_PLACEHOLDER__",
            t!("compose-editor-link-placeholder"),
        ),
        ("__LINK_GO__", t!("compose-editor-link-go")),
        ("__LINK_CHANGE__", t!("compose-editor-link-change")),
        ("__LINK_REMOVE__", t!("compose-editor-link-remove")),
        ("__FONT_SANS__", t!("compose-font-sans")),
        ("__FONT_SERIF__", t!("compose-font-serif")),
        ("__FONT_FIXED__", t!("compose-font-fixed")),
        ("__FONT_WIDE__", t!("compose-font-wide")),
        ("__FONT_NARROW__", t!("compose-font-narrow")),
        ("__SIZE_SMALL__", t!("compose-size-small")),
        ("__SIZE_NORMAL__", t!("compose-size-normal")),
        ("__SIZE_LARGE__", t!("compose-size-large")),
        ("__SIZE_HUGE__", t!("compose-size-huge")),
        ("__COLOR_BACK__", t!("compose-color-background")),
        ("__COLOR_TEXT__", t!("compose-color-text")),
        ("__COLOR_DEFAULT__", t!("compose-color-default")),
        // The toolbar's menus and the colours' names, for a screen reader.
        ("__MENU_FONT__", t!("compose-format-font")),
        ("__MENU_SIZE__", t!("compose-format-size")),
        ("__MENU_COLOR__", t!("compose-format-color")),
        ("__MENU_ALIGN__", t!("compose-format-align")),
        ("__COLOR_GRAY__", t!("spaces-color-gray")),
        ("__COLOR_RED__", t!("spaces-color-red")),
        ("__COLOR_ORANGE__", t!("spaces-color-orange")),
        ("__COLOR_YELLOW__", t!("spaces-color-yellow")),
        ("__COLOR_GREEN__", t!("spaces-color-green")),
        ("__COLOR_TEAL__", t!("spaces-color-teal")),
        ("__COLOR_BLUE__", t!("spaces-color-blue")),
        ("__COLOR_PURPLE__", t!("spaces-color-purple")),
        ("__COLOR_PINK__", t!("spaces-color-pink")),
        ("__ALIGN_LEFT__", t!("compose-align-left")),
        ("__ALIGN_CENTER__", t!("compose-align-center")),
        ("__ALIGN_RIGHT__", t!("compose-align-right")),
        ("__IMAGE_SMALL__", t!("compose-image-small")),
        ("__IMAGE_FIT__", t!("compose-image-fit")),
        ("__IMAGE_ORIGINAL__", t!("compose-image-original")),
        ("__IMAGE_FULL__", t!("compose-image-full")),
        ("__IMAGE_BESIDE__", t!("compose-image-beside")),
        ("__IMAGE_INLINE__", t!("compose-image-inline")),
        ("__IMAGE_ALT__", t!("compose-image-alt")),
        ("__IMAGE_ALT_EDIT__", t!("compose-image-alt-edit")),
        (
            "__IMAGE_ALT_PLACEHOLDER__",
            t!("compose-image-alt-placeholder"),
        ),
        ("__IMAGE_REMOVE__", t!("compose-image-remove")),
        // The bar over a proofread message (writing help's Fix grammar).
        ("__FIX_NAME__", t!("ai-action-fix-grammar")),
        ("__FIX_WORD__", t!("ai-fix-word")),
        ("__FIX_WORKING__", t!("ai-fix-working")),
        ("__FIX_STOP__", t!("ai-review-stop")),
        ("__FIX_PREVIOUS__", t!("ai-fix-previous")),
        ("__FIX_NEXT__", t!("ai-fix-next")),
        ("__FIX_ORIGINAL__", t!("ai-fix-original")),
        ("__FIX_REFUSE__", t!("ai-fix-reject")),
        ("__FIX_ACCEPT__", t!("ai-fix-accept")),
        ("__FIX_ACCEPTED__", t!("ai-fix-accepted")),
        ("__FIX_REFUSED__", t!("ai-fix-rejected")),
        ("__FIX_NONE__", t!("ai-fix-none")),
        ("__FIX_UNDO__", t!("compose-format-undo")),
        ("__FIX_CLOSE__", t!("ai-card-close")),
        ("__FIX_BACK__", t!("ai-fix-put-back")),
        ("__FIX_AGAIN__", t!("ai-fix-correct")),
        // The same bar over a message changed any other way.
        ("__EDIT_NAME__", t!("ai-card-title")),
        ("__EDIT_WORD__", t!("ai-edit-word")),
        ("__EDIT_WORKING__", t!("ai-card-thinking")),
        ("__EDIT_PREVIOUS__", t!("ai-edit-previous")),
        ("__EDIT_NEXT__", t!("ai-edit-next")),
        ("__EDIT_ACCEPTED__", t!("ai-edit-accepted")),
        ("__EDIT_NONE__", t!("ai-edit-none")),
        ("__EDIT_AGAIN__", t!("compose-format-redo")),
        ("__EDIT_OUT__", t!("compose-image-remove")),
    ];
    let page = include_str!("editor.html")
        .replace("__NONCE__", nonce)
        .replace(
            "__MAC__",
            if cfg!(target_os = "macos") {
                "true"
            } else {
                "false"
            },
        );
    let page = words.iter().fold(page, |page, (mark, text)| {
        page.replace(mark, &html_escaped(text))
    });
    // The fonts after the words: each word is looked for in the whole page, which they make
    // several times longer.
    page.replace("__REGULAR__", &STANDARD.encode(REGULAR))
        .replace("__BOLD__", &STANDARD.encode(BOLD))
}

// The HTML part sent and a draft's signature: the engine's (both apps send the same).
pub use nimbra_core::composing::{
    draft_parts, message_html, message_html_quoting, split_signature,
};

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod platform {
    use super::{EditorEvent, UnboundedSender, nonce, page, parse, script, to_page, to_view};
    use wry::dpi::{LogicalPosition, LogicalSize};
    use wry::{DragDropEvent, NewWindowResponse, Rect, WebView, WebViewBuilder};

    pub struct NativeEditor {
        /// Files dropped on the text, taken from WebView2's own windows
        /// (`crate::webview_drops`): wry alone missed the one the page is drawn in.
        /// Before `view`, to be dropped first: its windows must still be there to take the
        /// targets off them.
        #[cfg(target_os = "windows")]
        drops: crate::webview_drops::Drops,
        view: WebView,
        /// The window's scale (`set_scale`): Windows gives a drop's place in pixels.
        #[cfg(target_os = "windows")]
        scale: std::cell::Cell<f32>,
        /// The page's zoom (`set_zoom`).
        zoom: std::cell::Cell<f32>,
        /// The part of the window it may show in, top to bottom (`set_clip`).
        clip: std::cell::Cell<(f32, f32)>,
        /// Shown (`set_visible`), and cut away for being scrolled past the top of its clip.
        shown: std::cell::Cell<bool>,
        cut: std::cell::Cell<bool>,
        /// The web view's id in the window's accessibility tree (`a11y_id`).
        #[cfg(target_os = "macos")]
        a11y_id: gpui::SharedString,
    }

    impl NativeEditor {
        /// Creates the (hidden) editor as a child of the app window. Events from the page
        /// arrive on `events`.
        pub fn new(
            window: &gpui::Window,
            events: UnboundedSender<EditorEvent>,
            _native: bool,
        ) -> Option<Self> {
            let nonce = nonce()?;
            let drops = events.clone();
            #[cfg(target_os = "windows")]
            let dropped = events.clone();
            // WebView2 starts the page as a data: URL, not about:blank: that first one only.
            #[cfg(target_os = "windows")]
            let first = std::sync::atomic::AtomicBool::new(true);
            let ours = move |link: &str| {
                #[cfg(target_os = "windows")]
                if link.starts_with("data:text/html")
                    && first.swap(false, std::sync::atomic::Ordering::SeqCst)
                {
                    return true;
                }
                link == "about:blank"
            };
            let builder = WebViewBuilder::new()
                .with_html(page(&nonce))
                .with_incognito(true)
                .with_devtools(false)
                .with_visible(false)
                // `focus` gives it the keyboard. On Windows it took it when made, from the To
                // field being typed in.
                .with_focused(false)
                // No page colour of WebKit's own: where the page has not painted yet (the
                // strip a resize uncovers, for a frame) the composer's card shows through,
                // which is the page's colour, instead of a light flash.
                .with_transparent(true)
                .with_ipc_handler(move |request| {
                    if let Some(event) = parse(request.body()) {
                        let _ = events.unbounded_send(event);
                    }
                })
                .with_drag_drop_handler(move |event| match event {
                    // Files go to the app instead of being opened by the page.
                    DragDropEvent::Drop { paths, position } if !paths.is_empty() => {
                        let at = (position.0 as f32, position.1 as f32);
                        let _ = drops.unbounded_send(EditorEvent::Dropped { paths, at });
                        true
                    }
                    DragDropEvent::Enter { paths, .. } => !paths.is_empty(),
                    _ => false,
                })
                // Our page arrives as about:blank; nothing may replace it. Links in a
                // message being written are not followed.
                .with_navigation_handler(move |link| ours(&link))
                .with_new_window_req_handler(|_, _| NewWindowResponse::Deny);
            // WebView2 pumps the window's messages while it is made: the app's own tasks wait
            // (see `webview::HtmlView::with_events`).
            #[cfg(target_os = "windows")]
            let view =
                gpui_platform_windows::hold_main_thread_tasks(|| builder.build_as_child(window))
                    .ok()?;
            // Its pane in UI Automation's tree, named as the message's field (`composer`).
            #[cfg(target_os = "windows")]
            {
                use wry::WebViewExtWindows as _;
                crate::webview::name_for_screen_readers(view.hwnd(), &t!("compose-body-a11y"));
            }
            #[cfg(target_os = "macos")]
            let view = builder.build_as_child(window).ok()?;
            #[cfg(target_os = "macos")]
            let a11y_id = {
                use wry::WebViewExtMacOS as _;
                let webview = view.webview();
                let webview = &*webview as *const _ as *mut objc2::runtime::AnyObject;
                // SAFETY: main thread, the WKWebView wry has just made.
                unsafe { crate::webkeys::mark_editor(webview) };
                // SAFETY: as above.
                unsafe { crate::appkit::name_for_a11y(webview, "editor") }
            };
            #[cfg(target_os = "windows")]
            let drops = {
                use wry::WebViewExtWindows as _;
                crate::webview_drops::Drops::new(
                    windows::Win32::Foundation::HWND(view.hwnd().0),
                    std::rc::Rc::new(move |paths, at| {
                        let _ = dropped.unbounded_send(EditorEvent::Dropped { paths, at });
                    }),
                )
            };
            Some(Self {
                #[cfg(target_os = "macos")]
                a11y_id,
                view,
                #[cfg(target_os = "windows")]
                drops,
                #[cfg(target_os = "windows")]
                scale: std::cell::Cell::new(1.),
                zoom: std::cell::Cell::new(1.),
                clip: std::cell::Cell::new((f32::MIN, f32::MAX)),
                shown: std::cell::Cell::new(false),
                cut: std::cell::Cell::new(false),
            })
        }

        /// Where in the page a drop `EditorEvent::Dropped` gave was. On the Mac wry flips
        /// AppKit's place in the window against the view's height, not the window's: it is
        /// turned back and into the view's own. On Windows it is in the view's pixels.
        pub fn page_point(&self, (x, y): (f32, f32)) -> (f32, f32) {
            #[cfg(target_os = "macos")]
            {
                use objc2_foundation::NSPoint;
                use wry::WebViewExtMacOS as _;
                let view = self.view.webview();
                let height = view.frame().size.height;
                let at =
                    view.convertPoint_fromView(NSPoint::new(x as f64, height - y as f64), None);
                let y = if view.isFlipped() {
                    at.y
                } else {
                    height - at.y
                };
                (at.x as f32, y as f32)
            }
            #[cfg(target_os = "windows")]
            {
                let scale = self.scale.get().max(0.5);
                (x / scale, y / scale)
            }
        }

        fn call(&self, function: &str, args: &[serde_json::Value]) {
            let _ = self.view.evaluate_script(&script(function, args));
        }

        /// Shows composer `session`'s content and the quoted message's block (HTML) below it.
        pub fn load(&self, session: u64, html: &str, quoted: &str, focus: bool) {
            // The shortcuts in effect, which Settings may have changed since the last load.
            self.call("keys", &[crate::shortcuts::editor_keys()]);
            self.call(
                "load",
                &[session.into(), html.into(), quoted.into(), focus.into()],
            );
            if focus {
                self.take_keyboard();
            }
        }

        /// The id that puts the editor's page in the window's accessibility tree at the
        /// element with this `accessibility_id` (`appkit::name_for_a11y`), where VoiceOver
        /// reads and writes it.
        #[cfg(target_os = "macos")]
        pub fn a11y_id(&self) -> gpui::SharedString {
            self.a11y_id.clone()
        }

        /// Puts the keyboard in the editor.
        fn take_keyboard(&self) {
            let _ = self.view.focus();
        }

        /// Shows `html` (from `signature::for_display`) as the signature, editable for this
        /// message, named `name` on the chip that opens the menu of signatures on hover, and
        /// marked `edited` when it is no longer the saved one. Empty: no signature, only the
        /// handle that adds one.
        pub fn signature(&self, html: &str, name: &str, edited: bool) {
            self.call("signature", &[html.into(), name.into(), edited.into()]);
        }

        /// Shows `html` (from `signature::for_display`) alone and read-only, as it is sent:
        /// Settings' Preview. `load` or `source` goes back to editing.
        pub fn preview(&self, html: &str) {
            self.call("preview", &[html.into()]);
        }

        /// Brings what was just loaded in with a short fade and rise (a signature writing
        /// help made). Still where motion is reduced.
        pub fn reveal(&self) {
            self.call("reveal", &[]);
        }

        /// Shows `text` as editable HTML source for `session`, in place of the formatted
        /// text; each change comes back as `EditorEvent::Source`. `load` goes back.
        pub fn source(&self, session: u64, text: &str) {
            self.call("source", &[session.into(), text.into()]);
        }

        /// What the empty editor says.
        pub fn placeholder(&self, text: &str) {
            self.call("placeholder", &[text.into()]);
        }

        /// What a screen reader calls the editable text: the message's (`compose-body-a11y`)
        /// unless given another, as Settings' signature editor does.
        pub fn label(&self, text: &str) {
            self.call("label", &[text.into()]);
            // Its pane in UI Automation's tree too, named as the message's when it was made.
            #[cfg(target_os = "windows")]
            {
                use wry::WebViewExtWindows as _;
                crate::webview::name_for_screen_readers(self.view.hwnd(), text);
            }
        }

        /// Keeps the selection as it is now (writing help's menu opening) for
        /// `replace_selection`, whatever the selection does while the menu and the card are up.
        pub fn pin_selection(&self) {
            self.call("pinSelection", &[]);
        }

        /// Puts `html` (made from plain text, `text_to_html`) in place of the selection
        /// pinned when writing help's menu opened (`pin_selection`); nothing changes if that
        /// text is gone. One step Undo takes back; the signature and the quote stay.
        pub fn replace_selection(&self, html: &str) {
            self.call("replaceSelection", &[html.into()]);
        }

        /// Puts `html` in place of everything written (not the signature or the quote).
        pub fn replace_body(&self, html: &str) {
            self.call("replaceBody", &[html.into()]);
        }

        /// Starts a proofread in the message: the page answers with the text to read
        /// (`ProofreadAsks::Read`) and waits for one of the next two. `again`: of the same
        /// text as the last one. `rewrite`: any other change, so with the text's formatting
        /// (`ProofreadAsks::Lines`), and `rewrite_done` in place of `proofread_done`.
        /// `words`: what the user asked for, which the bar shows. `anew`: nothing to read
        /// (`ProofreadAsks::New`), and `written` in place of `proofread_done`.
        pub fn proofread(&self, again: bool, rewrite: bool, words: &str, anew: bool) {
            self.call(
                "proofread",
                &[again.into(), rewrite.into(), words.into(), anew.into()],
            );
        }

        /// The same for a text an assistant suggests: for the whole message, whatever is
        /// selected, and in none of what the page tells of it until the user accepts it.
        pub fn suggest(&self, anew: bool) {
            self.call(
                "proofread",
                &[
                    false.into(),
                    true.into(),
                    "".into(),
                    anew.into(),
                    true.into(),
                ],
            );
        }

        /// The same bar, first, with a field for the user's words and the keyboard in it
        /// (`ProofreadAsks::Words`). `hint` is the field's, `go` the button's.
        pub fn ask_words(&self, hint: &str, go: &str) {
            self.call("askWords", &[hint.into(), go.into()]);
        }

        /// Puts a message written anew in (`html`, made from plain text), to keep or not.
        /// `note`: what the bar says of it, when it isn't all there.
        pub fn written(&self, html: &str, note: &str) {
            self.call("written", &[html.into(), note.into()]);
        }

        /// The change in the message waits for an answer before anything else.
        pub fn proofread_first(&self) {
            self.call("proofreadFirst", &[]);
        }

        /// Makes `edits` in the message, as `proofread_done` does.
        pub fn rewrite_done(&self, edits: &[crate::ai::rewrite::Edit], counts: Vec<String>) {
            self.call("rewriteDone", &[serde_json::json!(edits), counts.into()]);
        }

        /// Makes a proofread's `changes` in the message, marked and to accept or reject.
        /// `counts` is how many corrections in words, for each number from none.
        pub fn proofread_done(&self, changes: &[crate::ai::changes::Change], counts: Vec<String>) {
            self.call(
                "proofreadDone",
                &[serde_json::json!(changes), counts.into()],
            );
        }

        /// Ends a proofread with `text` in its bar, and what can be done about it: what the
        /// page asks for then ("again", "settings") and its label.
        pub fn proofread_says(&self, text: &str, buttons: Vec<(&str, String)>) {
            self.call("proofreadSays", &[text.into(), serde_json::json!(buttons)]);
        }

        /// Ends a proofread with its changes kept, as something else is asked.
        pub fn proofread_keep(&self) {
            self.call("proofreadKeep", &[]);
        }

        /// Puts a template's `html` into the message: where its cursor was, or in place of a
        /// message with nothing written. Never into the signature or the quote; one step
        /// Undo takes back.
        pub fn insert_template(&self, html: &str) {
            self.call("insertTemplate", &[html.into()]);
        }

        /// Inserts `text` at the cursor as plain text, with no formatting.
        pub fn insert_plain(&self, text: &str) {
            self.call("insertPlain", &[text.into()]);
        }

        /// Allows inline `data:` image pasting and loading (true in the composer, false in
        /// Settings' signature editor).
        pub fn allow_images(&self, on: bool) {
            self.call("allowImages", &[on.into()]);
        }

        /// A signature's pictures (Settings' signature editor): centred on their line, as
        /// the engine writes them, and one may stand beside the text.
        pub fn signature_pictures(&self, on: bool) {
            self.call("signaturePictures", &[on.into()]);
        }

        /// Drops any previously registered inline images from the page's cache.
        pub fn clear_images(&self) {
            self.call("clearImages", &[]);
        }

        /// Registers an inline image's `data:` URI under `id` before `load` resolves its
        /// placeholder.
        pub fn put_image(&self, id: &str, data_uri: &str) {
            self.call("putImage", &[id.into(), data_uri.into()]);
        }

        /// Inserts an inline image at the cursor (or at `at` in the page), backed by `id`
        /// for lightweight IPC, with the file's `name` as its alt text.
        pub fn insert_image(
            &self,
            id: &str,
            data_uri: &str,
            at: Option<(f32, f32)>,
            name: Option<&str>,
        ) {
            let at = at.map(|at| to_page(at, self.zoom.get()));
            let (x, y) = at.map_or((None, None), |(x, y)| (Some(x), Some(y)));
            let args = [id.into(), data_uri.into(), x.into(), y.into(), name.into()];
            self.call("insertImage", &args);
        }

        /// Pastes the last paste the page handed over (`EditorEvent::Paste`) as it pastes
        /// any text, formatting kept: the clipboard held no picture or file after all.
        pub fn paste_fallback(&self) {
            self.call("pasteFallback", &[]);
        }

        /// One of the page's formatting commands ("bold", "link", …).
        pub fn exec(&self, command: &str) {
            self.take_keyboard();
            self.call("exec", &[command.into()]);
        }

        /// Tab outside a list leaves the editor (`EditorEvent::Down`) instead of typing a tab.
        pub fn tab_leaves(&self) {
            self.call("tabLeaves", &[true.into()]);
        }

        /// Colours and layout, as CSS custom properties.
        pub fn theme(&self, vars: serde_json::Value) {
            self.call("theme", &[vars]);
        }

        pub fn focus(&self) {
            self.take_keyboard();
            self.call("focus", &[]);
        }

        /// Gives the keyboard back to the app's own view.
        pub fn blur(&self) {
            let _ = self.view.focus_parent();
        }

        /// Sizes what is written up or down with the mail text size (1 at Default), as the
        /// reader's emails are (`webview::zoom_for`). Only the view changes: the message
        /// sent is the same at any zoom.
        pub fn set_zoom(&self, zoom: f32) {
            if zoom > 0. && self.zoom.replace(zoom) != zoom {
                // Unsupported before macOS 11; the page then stays at its own size.
                let _ = self.view.zoom(f64::from(zoom));
            }
        }

        /// A place the page gave (`EditorEvent::SignatureMenu`) in the view's own points.
        pub fn view_point(&self, at: (f32, f32)) -> (f32, f32) {
            to_view(at, self.zoom.get())
        }

        /// Whether light mail is given a dark page (only the app's own editor shows any).
        pub fn set_dark_mail(&self, _: bool) {}

        /// The system scales the view with its window; Windows' drops are in pixels
        /// (`page_point`).
        pub fn set_scale(&self, _scale: f32) {
            #[cfg(target_os = "windows")]
            self.scale.set(_scale);
        }

        /// Where it is, in window points, cut short at the bottom of its clip; scrolled
        /// past its top, where it would cover what is drawn above, it hides until back.
        pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
            let (top, bottom) = self.clip.get();
            let height = height.min(bottom - y);
            let _ = self.view.set_bounds(Rect {
                position: LogicalPosition::new(x as f64, y as f64).into(),
                size: LogicalSize::new(width.max(1.) as f64, height.max(1.) as f64).into(),
            });
            let cut = y < top || height < 1.;
            if self.cut.replace(cut) != cut {
                let _ = self.view.set_visible(self.shown.get() && !cut);
            }
        }

        /// The part of the window, top to bottom, it shows in (window points): a native
        /// view is drawn over the app, so nothing else keeps it inside a scrolling column.
        pub fn set_clip(&self, top: f32, bottom: f32) {
            self.clip.set((top, bottom));
        }

        /// The app's notices open in windows of their own here, above the editor
        /// (`menus::NOTICES_IN_WINDOW`): nothing to cut for them.
        pub fn set_notches(&self, _: &[(f32, f32, f32, f32)]) {}

        pub fn set_visible(&self, visible: bool) {
            self.shown.set(visible);
            let _ = self.view.set_visible(visible && !self.cut.get());
            // By now WebView2 has made the window its page is drawn in.
            #[cfg(target_os = "windows")]
            if visible {
                self.drops.take();
            }
        }

        /// See-through (`false`) or not: the view stays on screen and keeps running (a
        /// hidden one stops drawing), but shows nothing until its page has drawn.
        pub fn set_opaque(&self, opaque: bool) {
            #[cfg(target_os = "macos")]
            {
                use objc2::msg_send;
                use wry::WebViewExtMacOS as _;
                let webview = self.view.webview();
                let alpha: f64 = if opaque { 1. } else { 0. };
                // SAFETY: main thread, the live WKWebView wry made (an NSView).
                unsafe {
                    let _: () = msg_send![&*webview, setAlphaValue: alpha];
                }
            }
            #[cfg(target_os = "windows")]
            let _ = opaque;
        }

        /// A native view draws itself: nothing for the app to draw (`EditorView::paint`).
        pub fn prepaint(&self, _: &mut gpui::Window, _: &mut gpui::App) -> Option<gpui::Hitbox> {
            None
        }
        pub fn paint(
            &self,
            _: Option<gpui::Hitbox>,
            _: &gpui::FocusHandle,
            _: &mut gpui::Window,
            _: &mut gpui::App,
        ) {
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod platform {
    use super::{EditorEvent, UnboundedSender};

    /// No web view here; the composer keeps its plain-text editor.
    pub struct NativeEditor;

    impl NativeEditor {
        pub fn new(_: &gpui::Window, _: UnboundedSender<EditorEvent>, _: bool) -> Option<Self> {
            None
        }
        pub fn load(&self, _: u64, _: &str, _: &str, _: bool) {}
        pub fn signature(&self, _: &str, _: &str, _: bool) {}
        pub fn preview(&self, _: &str) {}
        pub fn reveal(&self) {}
        pub fn source(&self, _: u64, _: &str) {}
        pub fn placeholder(&self, _: &str) {}
        pub fn label(&self, _: &str) {}
        pub fn exec(&self, _: &str) {}
        pub fn insert_plain(&self, _: &str) {}
        pub fn pin_selection(&self) {}
        pub fn replace_selection(&self, _: &str) {}
        pub fn replace_body(&self, _: &str) {}
        pub fn proofread(&self, _: bool, _: bool, _: &str, _: bool) {}
        pub fn suggest(&self, _: bool) {}
        pub fn ask_words(&self, _: &str, _: &str) {}
        pub fn written(&self, _: &str, _: &str) {}
        pub fn proofread_first(&self) {}
        pub fn rewrite_done(&self, _: &[crate::ai::rewrite::Edit], _: Vec<String>) {}
        pub fn proofread_done(&self, _: &[crate::ai::changes::Change], _: Vec<String>) {}
        pub fn proofread_says(&self, _: &str, _: Vec<(&str, String)>) {}
        pub fn proofread_keep(&self) {}
        pub fn insert_template(&self, _: &str) {}
        pub fn allow_images(&self, _: bool) {}
        pub fn signature_pictures(&self, _: bool) {}
        pub fn clear_images(&self) {}
        pub fn put_image(&self, _: &str, _: &str) {}
        pub fn insert_image(&self, _: &str, _: &str, _: Option<(f32, f32)>, _: Option<&str>) {}
        pub fn page_point(&self, at: (f32, f32)) -> (f32, f32) {
            at
        }
        pub fn view_point(&self, at: (f32, f32)) -> (f32, f32) {
            at
        }
        pub fn set_zoom(&self, _: f32) {}
        pub fn paste_fallback(&self) {}
        pub fn theme(&self, _: serde_json::Value) {}
        pub fn tab_leaves(&self) {}
        pub fn focus(&self) {}
        pub fn blur(&self) {}
        pub fn set_scale(&self, _: f32) {}
        pub fn set_dark_mail(&self, _: bool) {}
        pub fn set_bounds(&self, _: f32, _: f32, _: f32, _: f32) {}
        pub fn set_clip(&self, _: f32, _: f32) {}
        pub fn set_notches(&self, _: &[(f32, f32, f32, f32)]) {}
        pub fn set_visible(&self, _: bool) {}
        pub fn set_opaque(&self, _: bool) {}
        pub fn prepaint(&self, _: &mut gpui::Window, _: &mut gpui::App) -> Option<gpui::Hitbox> {
            None
        }
        pub fn paint(
            &self,
            _: Option<gpui::Hitbox>,
            _: &gpui::FocusHandle,
            _: &mut gpui::Window,
            _: &mut gpui::App,
        ) {
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub use platform::NativeEditor as EditorView;

#[cfg(target_os = "linux")]
pub use drawn::EditorView;

/// The editor `NIMBRA_EDITOR` (`native` or `wpe`, in any case) sets for this run, whatever
/// is chosen in Settings: `Some(true)` for Nimbra's own. A value that is neither is said
/// once and ignored.
#[cfg(target_os = "linux")]
pub fn forced() -> Option<bool> {
    static FORCED: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    *FORCED.get_or_init(|| {
        let value = std::env::var("NIMBRA_EDITOR").ok()?;
        match value.trim().to_ascii_lowercase().as_str() {
            "native" => Some(true),
            "wpe" => Some(false),
            "" => None,
            other => {
                eprintln!("nimbra: NIMBRA_EDITOR={other} is not native or wpe: ignored");
                None
            }
        }
    })
}

/// Tells screen readers that `element` (the one the message editor is drawn in) is a
/// multi-line text field, and what is in it. Only the app's own editor can: WebKit's page
/// has an accessibility tree of its own.
#[cfg(target_os = "linux")]
pub fn accessible<E: gpui::StatefulInteractiveElement>(
    element: E,
    editor: &Option<std::rc::Rc<EditorView>>,
) -> E {
    use gpui::accesskit::ActionData;
    let Some(editor) = editor.clone().filter(|e| e.is_native()) else {
        return element;
    };
    let (describe, select) = (editor.clone(), editor);
    element
        .role(gpui::Role::MultilineTextInput)
        .aria_label(crate::i18n::lookup("compose-editor-label", None))
        .a11y_synthetic_children(move |tree| describe.a11y(tree))
        .on_a11y_action(
            gpui::AccessibleAction::SetTextSelection,
            move |data, _, _| {
                if let Some(ActionData::SetTextSelection(selection)) = data {
                    select.a11y_select(*selection);
                }
            },
        )
}

#[cfg(not(target_os = "linux"))]
pub fn accessible<E>(element: E, _: &Option<std::rc::Rc<EditorView>>) -> E {
    element
}

/// The editor drawn by the app through WPE WebKit, on Linux: the same page, calls and
/// events as the native one, and the same rules (the module's header).
#[cfg(target_os = "linux")]
mod drawn {
    use super::{EditorEvent, UnboundedSender, nonce, page, parse, script, to_page, to_view};
    use crate::webview::wpe::WpeEditor;

    pub struct DrawnEditor {
        view: WpeEditor,
        /// The page's zoom (`set_zoom`).
        zoom: std::cell::Cell<f32>,
    }

    impl DrawnEditor {
        /// Creates the (hidden) editor for the app window, `None` where WPE WebKit is not
        /// used (`webview::wpe::chosen`): the composer keeps its plain editor. Events from
        /// the page arrive on `events`.
        pub fn new(window: &gpui::Window, events: UnboundedSender<EditorEvent>) -> Option<Self> {
            if !crate::webview::wpe::chosen() {
                return None;
            }
            let page = page(&nonce()?);
            // Every message is checked before it is used (`parse`).
            let view = WpeEditor::new(window, &page, move |body| {
                if let Some(event) = parse(body) {
                    let _ = events.unbounded_send(event);
                }
            })?;
            Some(Self {
                view,
                zoom: std::cell::Cell::new(1.),
            })
        }

        /// The body element once the page is bound (`webview::wpe::a11y::host`): the
        /// `accessibility_id` it takes, and whether Orca reads and follows the message
        /// there, so the element holds no copy of its text. `None` until bound.
        pub fn a11y_host(&self) -> Option<(gpui::SharedString, bool)> {
            self.view.a11y_host()
        }

        fn call(&self, function: &str, args: &[serde_json::Value]) {
            self.view.evaluate(&script(function, args));
        }

        pub fn load(&self, session: u64, html: &str, quoted: &str, focus: bool) {
            // The shortcuts in effect, which Settings may have changed since the last load.
            self.call("keys", &[crate::shortcuts::editor_keys()]);
            self.call(
                "load",
                &[session.into(), html.into(), quoted.into(), focus.into()],
            );
            if focus {
                self.view.focus();
            }
        }

        pub fn signature(&self, html: &str, name: &str, edited: bool) {
            self.call("signature", &[html.into(), name.into(), edited.into()]);
        }

        pub fn preview(&self, html: &str) {
            self.call("preview", &[html.into()]);
        }

        pub fn reveal(&self) {
            self.call("reveal", &[]);
        }

        pub fn source(&self, session: u64, text: &str) {
            self.call("source", &[session.into(), text.into()]);
        }

        pub fn placeholder(&self, text: &str) {
            self.call("placeholder", &[text.into()]);
        }

        /// What a screen reader calls the editable text: the message's (`compose-body-a11y`)
        /// unless given another, as Settings' signature editor does.
        pub fn label(&self, text: &str) {
            self.call("label", &[text.into()]);
        }

        pub fn pin_selection(&self) {
            self.call("pinSelection", &[]);
        }

        pub fn replace_selection(&self, html: &str) {
            self.call("replaceSelection", &[html.into()]);
        }

        pub fn replace_body(&self, html: &str) {
            self.call("replaceBody", &[html.into()]);
        }

        /// Starts a proofread in the message: the page answers with the text to read
        /// (`ProofreadAsks::Read`) and waits for one of the next two. `again`: of the same
        /// text as the last one. `rewrite`: any other change, so with the text's formatting
        /// (`ProofreadAsks::Lines`), and `rewrite_done` in place of `proofread_done`.
        /// `words`: what the user asked for, which the bar shows. `anew`: nothing to read
        /// (`ProofreadAsks::New`), and `written` in place of `proofread_done`.
        pub fn proofread(&self, again: bool, rewrite: bool, words: &str, anew: bool) {
            self.call(
                "proofread",
                &[again.into(), rewrite.into(), words.into(), anew.into()],
            );
        }

        /// The same for a text an assistant suggests: for the whole message, whatever is
        /// selected, and in none of what the page tells of it until the user accepts it.
        pub fn suggest(&self, anew: bool) {
            self.call(
                "proofread",
                &[
                    false.into(),
                    true.into(),
                    "".into(),
                    anew.into(),
                    true.into(),
                ],
            );
        }

        /// The same bar, first, with a field for the user's words and the keyboard in it
        /// (`ProofreadAsks::Words`). `hint` is the field's, `go` the button's.
        pub fn ask_words(&self, hint: &str, go: &str) {
            self.call("askWords", &[hint.into(), go.into()]);
        }

        /// Puts a message written anew in (`html`, made from plain text), to keep or not.
        /// `note`: what the bar says of it, when it isn't all there.
        pub fn written(&self, html: &str, note: &str) {
            self.call("written", &[html.into(), note.into()]);
        }

        /// The change in the message waits for an answer before anything else.
        pub fn proofread_first(&self) {
            self.call("proofreadFirst", &[]);
        }

        /// Makes `edits` in the message, as `proofread_done` does.
        pub fn rewrite_done(&self, edits: &[crate::ai::rewrite::Edit], counts: Vec<String>) {
            self.call("rewriteDone", &[serde_json::json!(edits), counts.into()]);
        }

        /// Makes a proofread's `changes` in the message, marked and to accept or reject.
        /// `counts` is how many corrections in words, for each number from none.
        pub fn proofread_done(&self, changes: &[crate::ai::changes::Change], counts: Vec<String>) {
            self.call(
                "proofreadDone",
                &[serde_json::json!(changes), counts.into()],
            );
        }

        /// Ends a proofread with `text` in its bar, and what can be done about it: what the
        /// page asks for then ("again", "settings") and its label.
        pub fn proofread_says(&self, text: &str, buttons: Vec<(&str, String)>) {
            self.call("proofreadSays", &[text.into(), serde_json::json!(buttons)]);
        }

        /// Ends a proofread with its changes kept, as something else is asked.
        pub fn proofread_keep(&self) {
            self.call("proofreadKeep", &[]);
        }

        pub fn insert_template(&self, html: &str) {
            self.call("insertTemplate", &[html.into()]);
        }

        pub fn insert_plain(&self, text: &str) {
            self.call("insertPlain", &[text.into()]);
        }

        pub fn allow_images(&self, on: bool) {
            self.call("allowImages", &[on.into()]);
        }

        /// A signature's pictures (Settings' signature editor): centred on their line, as
        /// the engine writes them, and one may stand beside the text.
        pub fn signature_pictures(&self, on: bool) {
            self.call("signaturePictures", &[on.into()]);
        }

        pub fn clear_images(&self) {
            self.call("clearImages", &[]);
        }

        pub fn put_image(&self, id: &str, data_uri: &str) {
            self.call("putImage", &[id.into(), data_uri.into()]);
        }

        pub fn insert_image(
            &self,
            id: &str,
            data_uri: &str,
            at: Option<(f32, f32)>,
            name: Option<&str>,
        ) {
            let at = at.map(|at| to_page(at, self.zoom.get()));
            let (x, y) = at.map_or((None, None), |(x, y)| (Some(x), Some(y)));
            let args = [id.into(), data_uri.into(), x.into(), y.into(), name.into()];
            self.call("insertImage", &args);
        }

        pub fn paste_fallback(&self) {
            self.call("pasteFallback", &[]);
        }

        /// The app takes drops itself here, in the page's own points (`EditorEvent::Dropped`).
        pub fn page_point(&self, at: (f32, f32)) -> (f32, f32) {
            at
        }

        pub fn exec(&self, command: &str) {
            self.view.focus();
            self.call("exec", &[command.into()]);
        }

        pub fn tab_leaves(&self) {
            self.call("tabLeaves", &[true.into()]);
        }

        pub fn theme(&self, vars: serde_json::Value) {
            // WebKit's own colour is the page's (`--bg`), where the page has not drawn.
            if let Some((r, g, b, _)) = vars["--bg"].as_str().and_then(super::rgba) {
                self.view.set_background((r, g, b));
            }
            self.call("theme", &[vars]);
        }

        pub fn focus(&self) {
            self.view.focus();
            self.call("focus", &[]);
        }

        pub fn blur(&self) {
            self.view.blur();
        }

        pub fn set_scale(&self, scale: f32) {
            self.view.set_scale(scale);
        }

        /// Sizes what is written with the mail text size (`NativeEditor::set_zoom`).
        pub fn set_zoom(&self, zoom: f32) {
            if zoom > 0. && self.zoom.replace(zoom) != zoom {
                self.view.set_zoom(zoom);
            }
        }

        pub fn view_point(&self, at: (f32, f32)) -> (f32, f32) {
            to_view(at, self.zoom.get())
        }

        pub fn set_dark_mail(&self, _: bool) {}

        pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
            self.view.set_bounds(x, y, width, height);
        }

        /// The app draws the editor, cut to where it draws it (a scrolling column).
        pub fn set_clip(&self, _: f32, _: f32) {}

        /// The app draws its notices over the editor itself: nothing to cut out.
        pub fn set_notches(&self, _: &[(f32, f32, f32, f32)]) {}

        pub fn set_visible(&self, visible: bool) {
            self.view.set_visible(visible);
        }

        pub fn set_opaque(&self, opaque: bool) {
            self.view.set_opaque(opaque);
        }

        pub fn prepaint(
            &self,
            window: &mut gpui::Window,
            _: &mut gpui::App,
        ) -> Option<gpui::Hitbox> {
            self.view.prepaint(window)
        }

        pub fn paint(
            &self,
            hitbox: Option<gpui::Hitbox>,
            focus: &gpui::FocusHandle,
            window: &mut gpui::Window,
            cx: &mut gpui::App,
        ) {
            self.view.paint(hitbox, focus, window, cx);
        }
    }

    /// The editor on Linux: WebKit's page drawn by the app, or the app's own editor
    /// (`rich_editor`), whichever the setting (and `NIMBRA_EDITOR`) says.
    pub enum EditorView {
        Wpe(DrawnEditor),
        Native(crate::rich_editor::view::NativeEditor),
    }

    macro_rules! each {
        ($self:ident, $e:ident => $call:expr) => {
            match $self {
                EditorView::Wpe($e) => $call,
                EditorView::Native($e) => $call,
            }
        };
    }

    impl EditorView {
        /// Use the same effective choice for creation and reuse: `native` is the
        /// setting's, `fits` whether the native editor can hold what is to be edited
        /// (`rich_editor::html::fits`); what it can't, the page edits. Without WPE
        /// the fallback stays native even when the preference is WebView.
        pub fn wants_native(native: bool, fits: impl FnOnce() -> bool) -> bool {
            if !crate::webview::wpe::chosen() {
                return true;
            }
            super::forced().unwrap_or_else(|| native && fits())
        }

        /// Creates the (hidden) editor for the app window: the native one, or the editor
        /// page, as `wants_native` says.
        pub fn new(
            window: &gpui::Window,
            events: UnboundedSender<EditorEvent>,
            native: bool,
        ) -> Option<Self> {
            if native {
                return crate::rich_editor::view::NativeEditor::new(window, events)
                    .map(EditorView::Native);
            }
            DrawnEditor::new(window, events).map(EditorView::Wpe)
        }

        pub fn is_native(&self) -> bool {
            matches!(self, EditorView::Native(_))
        }

        /// The WebKit page's body element once bound (`DrawnEditor::a11y_host`). The app's
        /// own editor has none: it tells a screen reader its text itself (`accessible`).
        pub fn a11y_host(&self) -> Option<(gpui::SharedString, bool)> {
            match self {
                EditorView::Wpe(e) => e.a11y_host(),
                EditorView::Native(_) => None,
            }
        }

        /// What a screen reader is told of the text (the app's own editor only).
        pub fn a11y(&self, tree: &mut gpui::A11ySubtreeBuilder) {
            if let EditorView::Native(e) = self {
                e.a11y(tree);
            }
        }

        pub fn a11y_select(&self, selection: gpui::accesskit::TextSelection) {
            if let EditorView::Native(e) = self {
                e.a11y_select(selection);
            }
        }

        pub fn load(&self, session: u64, html: &str, quoted: &str, focus: bool) {
            each!(self, e => e.load(session, html, quoted, focus))
        }
        pub fn signature(&self, html: &str, name: &str, edited: bool) {
            each!(self, e => e.signature(html, name, edited))
        }
        pub fn preview(&self, html: &str) {
            each!(self, e => e.preview(html))
        }
        pub fn reveal(&self) {
            each!(self, e => e.reveal())
        }
        pub fn source(&self, session: u64, text: &str) {
            each!(self, e => e.source(session, text))
        }
        pub fn placeholder(&self, text: &str) {
            each!(self, e => e.placeholder(text))
        }
        /// What a screen reader calls the page's text. The app's own editor is named where
        /// it is drawn (`accessible`).
        pub fn label(&self, text: &str) {
            if let EditorView::Wpe(e) = self {
                e.label(text);
            }
        }
        /// The app's own editor corrects words only (`proofread::corrects_only`): what else
        /// changes a message is never asked of it.
        pub fn proofread(&self, again: bool, rewrite: bool, words: &str, anew: bool) {
            match self {
                EditorView::Wpe(e) => e.proofread(again, rewrite, words, anew),
                EditorView::Native(e) => e.proofread(again),
            }
        }
        pub fn suggest(&self, anew: bool) {
            if let EditorView::Wpe(e) = self {
                e.suggest(anew);
            }
        }
        pub fn ask_words(&self, hint: &str, go: &str) {
            if let EditorView::Wpe(e) = self {
                e.ask_words(hint, go);
            }
        }
        pub fn written(&self, html: &str, note: &str) {
            if let EditorView::Wpe(e) = self {
                e.written(html, note);
            }
        }
        pub fn proofread_first(&self) {
            if let EditorView::Wpe(e) = self {
                e.proofread_first();
            }
        }
        pub fn rewrite_done(&self, edits: &[crate::ai::rewrite::Edit], counts: Vec<String>) {
            if let EditorView::Wpe(e) = self {
                e.rewrite_done(edits, counts);
            }
        }
        pub fn proofread_keep(&self) {
            each!(self, e => e.proofread_keep())
        }
        pub fn proofread_done(&self, changes: &[crate::ai::changes::Change], counts: Vec<String>) {
            each!(self, e => e.proofread_done(changes, counts))
        }
        pub fn proofread_says(&self, text: &str, buttons: Vec<(&str, String)>) {
            each!(self, e => e.proofread_says(text, buttons))
        }
        pub fn pin_selection(&self) {
            each!(self, e => e.pin_selection())
        }
        pub fn replace_selection(&self, html: &str) {
            each!(self, e => e.replace_selection(html))
        }
        pub fn replace_body(&self, html: &str) {
            each!(self, e => e.replace_body(html))
        }
        pub fn insert_template(&self, html: &str) {
            each!(self, e => e.insert_template(html))
        }
        pub fn insert_plain(&self, text: &str) {
            each!(self, e => e.insert_plain(text))
        }
        pub fn allow_images(&self, on: bool) {
            each!(self, e => e.allow_images(on))
        }
        pub fn signature_pictures(&self, on: bool) {
            each!(self, e => e.signature_pictures(on))
        }
        pub fn clear_images(&self) {
            each!(self, e => e.clear_images())
        }
        pub fn put_image(&self, id: &str, data_uri: &str) {
            each!(self, e => e.put_image(id, data_uri))
        }
        pub fn insert_image(
            &self,
            id: &str,
            data_uri: &str,
            at: Option<(f32, f32)>,
            name: Option<&str>,
        ) {
            each!(self, e => e.insert_image(id, data_uri, at, name))
        }
        pub fn paste_fallback(&self) {
            each!(self, e => e.paste_fallback())
        }
        pub fn page_point(&self, at: (f32, f32)) -> (f32, f32) {
            each!(self, e => e.page_point(at))
        }
        pub fn exec(&self, command: &str) {
            each!(self, e => e.exec(command))
        }
        pub fn tab_leaves(&self) {
            each!(self, e => e.tab_leaves())
        }
        pub fn theme(&self, vars: serde_json::Value) {
            each!(self, e => e.theme(vars))
        }
        pub fn focus(&self) {
            each!(self, e => e.focus())
        }
        pub fn blur(&self) {
            each!(self, e => e.blur())
        }
        pub fn set_scale(&self, scale: f32) {
            each!(self, e => e.set_scale(scale))
        }
        pub fn set_dark_mail(&self, darken: bool) {
            each!(self, e => e.set_dark_mail(darken))
        }
        pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
            each!(self, e => e.set_bounds(x, y, width, height))
        }
        pub fn set_zoom(&self, zoom: f32) {
            each!(self, e => e.set_zoom(zoom))
        }
        /// A place the editor gave (`EditorEvent::SignatureMenu`) in the view's own points:
        /// the native editor gives them so already.
        pub fn view_point(&self, at: (f32, f32)) -> (f32, f32) {
            match self {
                EditorView::Wpe(e) => e.view_point(at),
                EditorView::Native(_) => at,
            }
        }
        pub fn set_clip(&self, top: f32, bottom: f32) {
            match self {
                EditorView::Wpe(e) => e.set_clip(top, bottom),
                // Drawn by the app, cut to where it draws it.
                EditorView::Native(_) => {}
            }
        }
        pub fn set_notches(&self, notches: &[(f32, f32, f32, f32)]) {
            each!(self, e => e.set_notches(notches))
        }
        pub fn set_visible(&self, visible: bool) {
            each!(self, e => e.set_visible(visible))
        }
        pub fn set_opaque(&self, opaque: bool) {
            each!(self, e => e.set_opaque(opaque))
        }
        pub fn prepaint(
            &self,
            window: &mut gpui::Window,
            cx: &mut gpui::App,
        ) -> Option<gpui::Hitbox> {
            each!(self, e => e.prepaint(window, cx))
        }
        pub fn paint(
            &self,
            hitbox: Option<gpui::Hitbox>,
            focus: &gpui::FocusHandle,
            window: &mut gpui::Window,
            cx: &mut gpui::App,
        ) {
            each!(self, e => e.paint(hitbox, focus, window, cx))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_cross_between_view_and_zoomed_page() {
        // At the largest text size (1.6), a drop 160 points in lands 100 CSS pixels in,
        // and the signature handle's place comes back to where it is drawn.
        let zoom = crate::webview::zoom_for(crate::settings::TextSize::Largest);
        assert_eq!(to_page((160., 32.), zoom), (100., 20.));
        assert_eq!(to_view((100., 20.), zoom), (160., 32.));
        assert_eq!(to_page((40., 8.), 1.), (40., 8.));
        // A zoom never reached still gives a place, not infinity.
        assert!(to_page((10., 10.), 0.).0.is_finite());
    }

    #[test]
    fn the_page_only_runs_its_own_script() {
        let page = page("abc123");
        assert!(page.contains("script-src 'nonce-abc123'"));
        assert!(page.contains("<script nonce=\"abc123\">"));
        assert!(page.contains("default-src 'none'") && page.contains("img-src data:;"));
        assert_eq!(page.matches("<script").count(), 1);
        assert!(!page.contains("__"));
        assert!(page.contains("data-placeholder=\"Write your message…\""));
        assert!(page.contains("signature&#39;s HTML"));
        assert_eq!(
            html_escaped(r#"<a href="x">'&'</a>"#),
            "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;"
        );
        // Home and End scroll only on a Mac; elsewhere they move the cursor.
        assert!(page.contains(&format!("const MAC = {};", cfg!(target_os = "macos"))));
    }

    /// Reads the page's source only: no web view runs in these tests.
    #[test]
    fn writing_help_reads_the_selection_line_by_line() {
        let page = page("abc123");
        let (_, report) = page
            .split_once("function reportSelection() {")
            .expect("the page reports its selection");
        let (report, _) = report
            .split_once("document.addEventListener('selectionchange'")
            .expect("after each change");
        // A range's own `toString` runs paragraphs, list items and <br> lines together.
        assert!(report.contains("readText(aiRange).text"));
        assert!(!report.contains("aiRange.toString()"));
    }

    /// Reads the page's source only, as above: a quote made again took the list in it along.
    #[test]
    fn a_changed_line_takes_nothing_else_with_it() {
        let page = page("abc123");
        let (_, slots) = page
            .split_once("function lineSlots(")
            .expect("the page makes lines");
        let (slots, _) = slots.split_once("const lineFrom").expect("from pieces");
        assert!(slots.contains("if (gone.some((node) => others(node, olds))) return [];"));
        assert!(slots.contains("!others(box, olds)"));
    }

    #[test]
    fn page_colour_is_read() {
        assert_eq!(rgba("rgba(22,21,28,1.000)"), Some((22, 21, 28, 255)));
        assert_eq!(rgba("rgba(255, 0, 10, 0.500)"), Some((255, 0, 10, 128)));
        assert_eq!(rgba("#16151c"), None);
        assert_eq!(rgba("rgba(1,2,3)"), None);
    }

    #[test]
    fn page_messages_are_checked() {
        assert!(matches!(
            parse(r#"{"t":"open","url":"https://example.com/a"}"#),
            Some(EditorEvent::OpenLink(url)) if url == "https://example.com/a"
        ));
        assert!(parse(r#"{"t":"open","url":"javascript:alert(1)"}"#).is_none());
        assert!(matches!(
            parse(
                r#"{"t":"state","s":1,"b":true,"i":false,"u":false,"ul":false,"ol":false,"st":true}"#
            ),
            Some(EditorEvent::Format {
                state: [true, false, false, false, false, true, false, false],
                ..
            })
        ));
        assert!(matches!(
            parse(r#"{"t":"ready"}"#),
            Some(EditorEvent::Ready)
        ));
        assert!(matches!(
            parse(r#"{"t":"fix","s":2,"k":"text","text":"un chein"}"#),
            Some(EditorEvent::Proofread { session: 2, asks: ProofreadAsks::Read(text) }) if text == "un chein"
        ));
        assert!(parse(r#"{"t":"fix","s":2,"k":"else"}"#).is_none());
        let lines = r#"{"t":"fix","s":2,"k":"lines","lines":[{"kind":"h2","solo":true,"sel":[0,2],"runs":[{"t":"Hi","f":1,"a":null}]}]}"#;
        assert!(matches!(
            parse(lines),
            Some(EditorEvent::Proofread { session: 2, asks: ProofreadAsks::Lines(lines) })
                if lines[0].solo && lines[0].sel == Some((0, 2)) && lines[0].runs[0].t == "Hi"
        ));
        assert!(matches!(
            parse(r#"{"t":"change","s":3,"html":"<b>x</b>","text":"x"}"#),
            Some(EditorEvent::Content {
                session: 3,
                edited: true,
                ..
            })
        ));
        assert!(matches!(
            parse(r#"{"t":"key","k":"up"}"#),
            Some(EditorEvent::Up)
        ));
        assert!(parse(r#"{"t":"key","k":"rm -rf"}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"pointer","on":true}"#),
            Some(EditorEvent::Pointer(Some(gpui::CursorStyle::PointingHand)))
        ));
        assert!(parse(r#"{"t":"pointer","on":"yes"}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"wheel","dy":-120}"#),
            Some(EditorEvent::Overscroll(dy)) if dy == -120.
        ));
        assert!(parse(r#"{"t":"wheel","dy":1e300}"#).is_none());
        assert!(parse(r#"{"t":"wheel"}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"sigedit","s":4,"html":"<b>Luan</b>"}"#),
            Some(EditorEvent::SignatureEdited { session: 4, .. })
        ));
        assert!(matches!(
            parse(r#"{"t":"sig","s":2,"x":20.5,"y":180}"#),
            Some(EditorEvent::SignatureMenu {
                session: 2,
                at: (20.5, 180.)
            })
        ));
        assert!(parse(r#"{"t":"sig","s":2,"x":-5,"y":180}"#).is_none());
        assert!(parse(r#"{"t":"sig","s":2,"x":"20","y":180}"#).is_none());
        assert!(parse(r#"{"t":"sig","s":2,"x":1e300,"y":1}"#).is_none());
        assert!(parse(r#"{"t":"sig","s":2}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"source","s":4,"text":"<b>x</b>"}"#),
            Some(EditorEvent::Source { session: 4, .. })
        ));
        assert!(parse(r#"{"t":"source","s":4}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"quote","s":4,"html":"<div>x</div>","text":"x"}"#),
            Some(EditorEvent::Quoted { session: 4, .. })
        ));
        assert!(matches!(
            parse(r#"{"t":"paste","s":7}"#),
            Some(EditorEvent::Paste { session: 7 })
        ));
        assert!(parse(r#"{"t":"navigate","to":"https://x"}"#).is_none());
        assert!(parse("not json").is_none());
    }
}

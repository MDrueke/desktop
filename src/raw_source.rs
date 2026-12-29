//! Raw RFC 5322 message source viewer (.eml): fetches `mail::ORIGINAL` off the main thread
//! for the message's own account and shows the full message or just its headers in monospace,
//! with copy and save actions.

use super::*;

/// Maximum bytes laid out on screen at once so huge attachments do not stall GPUI text layout.
pub(super) const PREVIEW_LIMIT: usize = 256 * 1024;
/// Maximum bytes written to the clipboard in one copy action.
pub(super) const CLIPBOARD_LIMIT: usize = 10 * 1024 * 1024;

const COPY_FEEDBACK_MS: u64 = 1400;

/// The Whole message / Headers switch: its options' height, text size and padding beside
/// each label, and the space around and between them.
const SEG_H: f32 = 26.;
const SEG_TEXT: f32 = 12.5;
const SEG_PAD: f32 = 12.;
const SEG_INSET: f32 = 3.;
const SEG_GAP: f32 = 2.;

/// Which slice of the raw message the viewer shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SourceTab {
    Full,
    Headers,
}

/// Decoded previews and exact raw bytes of a downloaded RFC 5322 message.
///
/// The previews are built once, when the bytes arrive, as `SharedString`s: a frame clones a
/// handle to the text instead of copying up to `PREVIEW_LIMIT` bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RawMessage {
    pub(super) bytes: Arc<Vec<u8>>,
    /// Byte offset where the header block ends (before `\r\n\r\n` or `\n\n`).
    pub(super) header_end: usize,
    pub(super) full_preview: SharedString,
    pub(super) full_truncated: bool,
    pub(super) headers_preview: SharedString,
    pub(super) headers_truncated: bool,
}

impl RawMessage {
    pub(super) fn from_bytes(bytes: Vec<u8>) -> Self {
        let header_end = split_headers_end(&bytes);
        let (full_preview, full_truncated) = preview_slice(&bytes, PREVIEW_LIMIT);
        let (headers_preview, headers_truncated) =
            preview_slice(&bytes[..header_end], PREVIEW_LIMIT);
        Self {
            bytes: Arc::new(bytes),
            header_end,
            full_preview: full_preview.into(),
            full_truncated,
            headers_preview: headers_preview.into(),
            headers_truncated,
        }
    }

    pub(super) fn slice_for(&self, tab: SourceTab) -> &[u8] {
        match tab {
            SourceTab::Full => &self.bytes,
            SourceTab::Headers => &self.bytes[..self.header_end],
        }
    }

    pub(super) fn preview_for(&self, tab: SourceTab) -> (&SharedString, bool) {
        match tab {
            SourceTab::Full => (&self.full_preview, self.full_truncated),
            SourceTab::Headers => (&self.headers_preview, self.headers_truncated),
        }
    }

    pub(super) fn total_bytes(&self) -> u64 {
        self.bytes.len() as u64
    }
}

/// Loading state of the raw source viewer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SourceState {
    Loading,
    Ready(RawMessage),
    Failed(SharedString),
}

/// Open raw message viewer modal state.
pub(super) struct RawSource {
    /// Monotonic token so stale downloads are discarded if the viewer closes or switches.
    pub(super) id: u64,
    /// Window hosting this modal (`None` for the main window).
    pub(super) host: Option<gpui::AnyWindowHandle>,
    pub(super) key: String,
    pub(super) subject: String,
    pub(super) from: String,
    pub(super) tab: SourceTab,
    /// The tab shown before the last switch, when that was, and how many switches so far:
    /// the switch's highlight slides from the old tab once (`ui::sliding_pill`).
    pub(super) from_tab: SourceTab,
    pub(super) switched: Option<std::time::Instant>,
    pub(super) switches: usize,
    pub(super) state: SourceState,
    pub(super) notice: Option<(SharedString, bool)>,
    pub(super) scroll: gpui::ScrollHandle,
    pub(super) saving: bool,
}

/// Finds the byte offset where the RFC 5322 header block ends (before the first `\r\n\r\n`
/// or `\n\n` separator). Returns `bytes.len()` for header-only messages.
pub(super) fn split_headers_end(bytes: &[u8]) -> usize {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && i + 3 < bytes.len() && &bytes[i..i + 4] == b"\r\n\r\n" {
            return i;
        }
        if bytes[i] == b'\n' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
            return i;
        }
        i += 1;
    }
    bytes.len()
}

/// If `bytes` ends inside an incomplete multi-byte UTF-8 sequence, trims those trailing bytes
/// so truncation never inserts a spurious replacement character.
fn trim_incomplete_utf8(bytes: &[u8]) -> &[u8] {
    let tail_len = bytes.len().min(3);
    for len in (1..=tail_len).rev() {
        let start = bytes.len() - len;
        let expected = match bytes[start] {
            0xC2..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF4 => 4,
            _ => continue,
        };
        if len < expected && bytes[start + 1..].iter().all(|b| (0x80..0xC0).contains(b)) {
            return &bytes[..start];
        }
    }
    bytes
}

/// Returns a lossy UTF-8 preview capped at `limit` bytes and whether it was truncated.
pub(super) fn preview_slice(bytes: &[u8], limit: usize) -> (String, bool) {
    if bytes.len() <= limit {
        return (String::from_utf8_lossy(bytes).into_owned(), false);
    }
    let head = trim_incomplete_utf8(&bytes[..limit]);
    (String::from_utf8_lossy(head).into_owned(), true)
}

/// Formats a safe `.eml` filename from the message subject, falling back to the message key.
pub(super) fn eml_filename(subject: &str, key: &str) -> String {
    let clean = |text: &str| -> String {
        let mut out = String::new();
        let mut last_space = false;
        for ch in text.chars() {
            if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                if !out.is_empty() && !last_space {
                    out.push(' ');
                    last_space = true;
                }
                continue;
            }
            if ch.is_whitespace() {
                if !out.is_empty() && !last_space {
                    out.push(' ');
                    last_space = true;
                }
            } else {
                out.push(ch);
                last_space = false;
            }
            if out.chars().count() >= 60 {
                break;
            }
        }
        out.trim().trim_matches('.').to_string()
    };
    let stem = clean(subject);
    let stem = if stem.is_empty() { clean(key) } else { stem };
    let stem = if stem.is_empty() {
        "message".to_string()
    } else {
        stem
    };
    format!("{}.eml", not_reserved_on_windows(stem))
}

/// Windows won't create a file named after a device (CON, PRN, AUX, NUL, COM1-9, LPT1-9),
/// whatever its case and whatever follows its first dot ("nul.txt.eml" too), so `_` goes
/// after such a name: "CON.eml" is saved as "CON_.eml".
fn not_reserved_on_windows(stem: String) -> String {
    let (name, rest) = stem.split_at(stem.find('.').unwrap_or(stem.len()));
    let upper = name.trim_end().to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.len() == 4
            && matches!(upper.as_bytes()[3], b'1'..=b'9'));
    if reserved {
        format!("{name}_{rest}")
    } else {
        stem
    }
}

/// Converts raw bytes into clipboard text if within `CLIPBOARD_LIMIT`.
pub(super) fn clipboard_text(bytes: &[u8]) -> Option<String> {
    if bytes.len() > CLIPBOARD_LIMIT {
        return None;
    }
    Some(String::from_utf8_lossy(bytes).into_owned())
}

/// The whole message at `key`, or, when it is not there any more, where its Message-ID
/// finds it now (`reading::download_found`).
fn download_original(
    client: &mail::Client,
    key: &str,
    message_id: &str,
) -> anyhow::Result<Vec<u8>> {
    super::reading::download_found(client, key, message_id, mail::ORIGINAL)
}

fn copy_key(tab: SourceTab) -> &'static str {
    match tab {
        SourceTab::Full => "raw-source/full",
        SourceTab::Headers => "raw-source/headers",
    }
}

impl Nimbra {
    /// Whether the raw source modal is open over the main window.
    pub(super) fn raw_source_over_main(&self) -> bool {
        self.raw_source.as_ref().is_some_and(|s| s.host.is_none())
    }

    /// Whether the raw source modal is open in `window`.
    pub(super) fn raw_source_in(&self, window: gpui::AnyWindowHandle) -> bool {
        self.raw_source
            .as_ref()
            .is_some_and(|s| s.host == Some(window))
    }

    /// Opens the raw `.eml` viewer for the message at `at` in the currently selected thread.
    pub(super) fn view_message_source(
        &mut self,
        at: usize,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo() || (host.is_none() && self.mailbox.base() == View::Drafts) {
            return;
        }
        let Some(mail) = self.mails.get(self.selected) else {
            return;
        };
        let Some(header) = self.message_header_at(at) else {
            return;
        };
        if header.key.is_empty() {
            return;
        }
        let account = self.account_of(mail).to_string();
        let subject = mail.shown_subject().to_string();
        let from = header.from.label().to_string();
        self.open_raw_source(
            account,
            header.key,
            header.message_id,
            subject,
            from,
            host,
            cx,
        );
    }

    /// Opens the raw `.eml` viewer for a specific message and starts downloading `mail::ORIGINAL`
    /// off the main thread. Any earlier in-flight download is ignored when it finishes.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_raw_source(
        &mut self,
        account: String,
        key: String,
        message_id: String,
        subject: String,
        from: String,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        // An email from a file has its source with it (`eml_files`), in the sample mail too.
        let file = crate::eml_files::is_file(&key);
        if (self.is_demo() && !file) || key.is_empty() {
            return;
        }
        self.menu = None;
        self.raw_source_seq = self.raw_source_seq.wrapping_add(1);
        let id = self.raw_source_seq;
        let client = (!file).then(|| self.client_for(Some(&account))).flatten();
        let state = match crate::eml_files::raw_of(&key).filter(|_| file) {
            Some(raw) => SourceState::Ready(RawMessage::from_bytes(raw.to_vec())),
            None if client.is_some() => SourceState::Loading,
            None => SourceState::Failed(t!("reading-source-unavailable")),
        };
        self.raw_source = Some(RawSource {
            id,
            host,
            key: key.clone(),
            subject,
            from,
            tab: SourceTab::Full,
            from_tab: SourceTab::Full,
            switched: None,
            switches: 0,
            state,
            notice: None,
            scroll: gpui::ScrollHandle::new(),
            saving: false,
        });
        cx.notify();

        let Some(client) = client else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = within(cx.background_executor(), move || {
                let bytes = download_original(&*client, &key, &message_id)?;
                Ok::<RawMessage, anyhow::Error>(RawMessage::from_bytes(bytes))
            })
            .await;
            this.update(cx, |this, cx| {
                let Some(source) = this.raw_source.as_mut().filter(|s| s.id == id) else {
                    return;
                };
                source.state = match result {
                    Ok(raw) => SourceState::Ready(raw),
                    Err(error) => {
                        let detail = error_text(&error);
                        SourceState::Failed(t!("reading-source-failed", error = detail))
                    }
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Downloads the open message's raw `.eml` and copies it directly to the clipboard.
    pub(super) fn copy_message_source(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.is_demo() || self.mailbox.base() == View::Drafts {
            return;
        }
        let Some(mail) = self.mails.get(self.selected) else {
            return;
        };
        let Some(header) = self.message_header_at(at) else {
            return;
        };
        if header.key.is_empty() {
            return;
        }
        let account = self.account_of(mail).to_string();
        let Some(client) = self.client_for(Some(&account)) else {
            self.notice = Some(t!("reading-source-unavailable"));
            cx.notify();
            return;
        };
        let (key, message_id) = (header.key, header.message_id);
        cx.spawn(async move |this, cx| {
            let result = within(cx.background_executor(), move || {
                download_original(&*client, &key, &message_id)
            })
            .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(bytes) => match clipboard_text(&bytes) {
                        Some(text) => {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                            this.notice = Some(t!("reading-source-copied"));
                        }
                        None => {
                            this.notice = Some(t!("reading-source-too-large"));
                        }
                    },
                    Err(error) => {
                        let detail = error_text(&error);
                        this.say_failure(t!("reading-source-failed", error = detail));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn close_raw_source(&mut self, cx: &mut Context<Self>) {
        if self.raw_source.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn set_raw_source_tab(&mut self, tab: SourceTab, cx: &mut Context<Self>) {
        if let Some(source) = self.raw_source.as_mut()
            && source.tab != tab
        {
            source.from_tab = source.tab;
            source.tab = tab;
            source.switched = Some(std::time::Instant::now());
            source.switches += 1;
            source.notice = None;
            source.scroll.set_offset(gpui::point(px(0.), px(0.)));
            cx.notify();
        }
    }

    pub(super) fn copy_raw_source(&mut self, tab: SourceTab, cx: &mut Context<Self>) {
        let (id, text) = {
            let Some(source) = self.raw_source.as_ref() else {
                return;
            };
            let SourceState::Ready(raw) = &source.state else {
                return;
            };
            (source.id, clipboard_text(raw.slice_for(tab)))
        };
        let Some(text) = text else {
            if let Some(source) = self.raw_source.as_mut().filter(|s| s.id == id) {
                source.notice = Some((t!("reading-source-too-large"), true));
                cx.notify();
            }
            return;
        };
        if let Some(source) = self.raw_source.as_mut().filter(|s| s.id == id) {
            source.notice = None;
        }
        self.copy_text(copy_key(tab).to_string(), text, cx);
    }

    /// Saves the currently loaded raw `.eml` bytes using the user's Save preference (`saving.rs`).
    pub(super) fn save_raw_source(&mut self, cx: &mut Context<Self>) {
        let (id, bytes, name) = {
            let Some(source) = self.raw_source.as_ref() else {
                return;
            };
            if source.saving {
                return;
            }
            let SourceState::Ready(raw) = &source.state else {
                return;
            };
            (
                source.id,
                raw.bytes.clone(),
                eml_filename(&source.subject, &source.key),
            )
        };
        let downloads = match super::reading::downloads_dir() {
            Ok(dir) => dir,
            Err(error) => {
                if let Some(source) = self.raw_source.as_mut().filter(|s| s.id == id) {
                    source.notice =
                        Some((t!("reading-save-failed", error = error.to_string()), true));
                    cx.notify();
                }
                return;
            }
        };
        let place = self.save_to.place(&downloads);
        cx.spawn(async move |this, cx| {
            enum EmlTarget {
                Folder(std::path::PathBuf),
                Chosen(std::path::PathBuf),
            }
            let target = match place {
                crate::saving::Place::Folder { dir, missing } => {
                    if let Some(missing) = missing {
                        this.update(cx, |this, cx| {
                            if let Some(source) = this.raw_source.as_mut().filter(|s| s.id == id) {
                                source.notice = Some((
                                    t!("reading-saved-to-downloads", folder = &missing),
                                    false,
                                ));
                                cx.notify();
                            }
                        })
                        .ok();
                    }
                    EmlTarget::Folder(dir)
                }
                crate::saving::Place::Ask(dir) => {
                    let Ok(asked) =
                        this.update(cx, |_, cx| cx.prompt_for_new_path(&dir, Some(&name)))
                    else {
                        return;
                    };
                    match asked.await {
                        Ok(Ok(Some(path))) => EmlTarget::Chosen(path),
                        Ok(Ok(None)) | Err(_) => return,
                        Ok(Err(error)) => {
                            crate::picker::log(&error);
                            this.update(cx, |this, cx| {
                                if let Some(source) =
                                    this.raw_source.as_mut().filter(|s| s.id == id)
                                {
                                    source.notice = Some((
                                        t!("reading-ask-save-failed", error = error.to_string()),
                                        true,
                                    ));
                                    cx.notify();
                                }
                            })
                            .ok();
                            return;
                        }
                    }
                }
            };
            if this
                .update(cx, |this, cx| {
                    if let Some(source) = this.raw_source.as_mut().filter(|s| s.id == id) {
                        source.saving = true;
                        source.notice = None;
                        cx.notify();
                    }
                })
                .is_err()
            {
                return;
            }
            let save_name = name.clone();
            let result = within(cx.background_executor(), move || match target {
                EmlTarget::Folder(dir) => super::reading::save_new(&dir, &save_name, &bytes),
                EmlTarget::Chosen(path) => super::reading::save_at(&path, &bytes).map(|()| path),
            })
            .await;
            this.update(cx, |this, cx| {
                let saved_path = result.as_ref().ok().cloned();
                if let Some(source) = this.raw_source.as_mut().filter(|s| s.id == id) {
                    source.saving = false;
                    source.notice = match result {
                        Ok(path) => {
                            let saved = path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or(name);
                            Some((t!("reading-source-saved", name = saved), false))
                        }
                        Err(error) => {
                            Some((t!("reading-save-failed", error = error.to_string()), true))
                        }
                    };
                }
                if let Some(path) = saved_path
                    && cfg!(all(target_os = "macos", not(test)))
                {
                    cx.reveal_path(&path);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Renders the raw source modal if it is hosted in `window`.
    pub(super) fn hosted_raw_source(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.raw_source_in(window.window_handle()) {
            return None;
        }
        let size = crate::csd::content_size(window);
        let viewport = (from_screen(size.width), from_screen(size.height));
        Some(self.raw_source_view(t, viewport, cx).into_any_element())
    }

    /// Renders the raw RFC 5322 `.eml` viewer modal overlay.
    pub(super) fn raw_source_view(
        &self,
        t: &Theme,
        viewport: (f32, f32),
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(source) = self.raw_source.as_ref() else {
            return div().into_any_element();
        };
        let tab = source.tab;
        let ready = match &source.state {
            SourceState::Ready(raw) => Some(raw),
            _ => None,
        };
        let is_ready = ready.is_some();
        let size_label = ready
            .map(|raw| super::reading::file_size(raw.total_bytes()))
            .filter(|s| !s.is_empty());
        let subtitle = match (source.subject.is_empty(), size_label) {
            (false, Some(size)) => format!("{} ({size})", source.subject),
            (false, None) => source.subject.clone(),
            (true, Some(size)) => size,
            (true, None) => source.from.clone(),
        };
        let copied = |target: SourceTab| {
            let key = copy_key(target);
            self.copied.as_ref().is_some_and(|(k, at)| {
                k == key && at.elapsed().as_millis() < COPY_FEEDBACK_MS as u128
            })
        };
        let full_copied = copied(SourceTab::Full);
        let headers_copied = copied(SourceTab::Headers);
        let truncated = ready.is_some_and(|raw| raw.preview_for(tab).1);
        let hover = t.hover;
        let card_w = (viewport.0 - 64.).clamp(320., 860.);
        let card_h = (viewport.1 - 64.).clamp(240., 760.);

        // The switch's options, each as wide as its label and padding, so its highlight can
        // slide between known places (`ui::sliding_pill`), as the shortcuts' tabs do.
        let (full_label, headers_label) = (
            t!("reading-source-tab-full"),
            t!("reading-source-tab-headers"),
        );
        let seg_w = |label: &str| {
            (text_width(label, SEG_TEXT, crate::theme::SANS, cx) + 2. * SEG_PAD + 2.).ceil()
        };
        let seg_widths = [seg_w(&full_label), seg_w(&headers_label)];
        let spot = |tab: SourceTab| match tab {
            SourceTab::Full => (0., seg_widths[0]),
            SourceTab::Headers => (seg_widths[0] + SEG_GAP, seg_widths[1]),
        };
        let pill = crate::ui::sliding_pill(
            div()
                .absolute()
                .top(dp(SEG_INSET))
                .h(dp(SEG_H))
                .rounded(dp(7.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border)
                .shadow(vec![shadow(
                    c(0x000000, if t.dark { 0.25 } else { 0.08 }),
                    1.,
                    3.,
                    0.,
                )]),
            ("raw-source-tab-pill", source.switches),
            SEG_INSET,
            spot(source.from_tab),
            spot(tab),
            source.switched,
        );
        let seg_button = |id: &'static str, label: SharedString, target: SourceTab| {
            let active = tab == target;
            div()
                .id(id)
                .role(gpui::Role::Tab)
                .aria_label(label.clone())
                .aria_selected(active)
                .flex()
                .items_center()
                .justify_center()
                .w(dp(spot(target).1))
                .h(dp(SEG_H))
                .rounded(dp(7.))
                .cursor_pointer()
                .text_size(dp(SEG_TEXT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if active { t.text } else { t.text3 })
                .when(!active, |d| d.hover(move |s| s.text_color(t.text2)))
                .on_click(cx.listener(move |this, _, _, cx| this.set_raw_source_tab(target, cx)))
                .child(label)
        };

        let action_btn = |id: &'static str,
                          glyph: &'static str,
                          label: SharedString,
                          done: bool,
                          enabled: bool| {
            let color = if !enabled {
                t.faint
            } else if done {
                t.mint
            } else {
                t.text2
            };
            div()
                .id(id)
                .a11y_button(label.clone())
                .flex()
                .items_center()
                .gap(dp(6.))
                .h(dp(28.))
                .px(dp(10.))
                .rounded(dp(7.))
                .border_1()
                .border_color(t.border)
                .text_size(dp(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .when(enabled, |d| {
                    d.cursor_pointer().hover(move |s| s.bg(hover)).press(t)
                })
                .child(icon(if done { "done" } else { glyph }, 13., color))
                .child(label)
        };

        let content = match &source.state {
            SourceState::Loading => div()
                .id("raw-source-loading")
                .role(gpui::Role::Status)
                .aria_live(gpui::accesskit::Live::Polite)
                .aria_label(t!("reading-source-loading"))
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(t.text3)
                .text_size(dp(13.))
                .child(t!("reading-source-loading"))
                .into_any_element(),
            SourceState::Failed(message) => div()
                .id("raw-source-failed")
                .role(gpui::Role::Alert)
                .aria_live(gpui::accesskit::Live::Assertive)
                .aria_label(message.clone())
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .px(dp(24.))
                .text_color(t.error)
                .text_size(dp(13.))
                .child(message.clone())
                .into_any_element(),
            SourceState::Ready(raw) => {
                let (preview, _) = raw.preview_for(tab);
                div()
                    .id("raw-source-scroll")
                    // The source as text, for a screen reader to read line by line.
                    .role(gpui::Role::Document)
                    .aria_label(match tab {
                        SourceTab::Full => t!("reading-source-tab-full"),
                        SourceTab::Headers => t!("reading-source-tab-headers"),
                    })
                    .size_full()
                    .overflow_y_scroll()
                    .overflow_x_scroll()
                    .track_scroll(&source.scroll)
                    .p(dp(14.))
                    .child(
                        div()
                            .id("raw-source-text")
                            .role(gpui::Role::Label)
                            .aria_value(preview.clone())
                            .font_family(crate::theme::MONO)
                            .text_size(dp(11.5))
                            .line_height(dp(17.))
                            .text_color(t.text)
                            .whitespace_nowrap()
                            .child(preview.clone()),
                    )
                    .into_any_element()
            }
        };

        div()
            .id("raw-source-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_raw_source(cx)),
            )
            .child(
                div()
                    .id("raw-source-card")
                    .role(gpui::Role::Dialog)
                    .aria_label(t!("reading-source-title"))
                    .when(!subtitle.is_empty(), |d| {
                        d.aria_description(subtitle.clone())
                    })
                    .w(dp(card_w))
                    .h(dp(card_h))
                    .flex()
                    .flex_col()
                    .gap(dp(12.))
                    .p(dp(20.))
                    .rounded(dp(18.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(vec![shadow(
                        c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                        30.,
                        80.,
                        -10.,
                    )])
                    .own_press()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_start()
                            .gap(dp(10.))
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .size(dp(28.))
                                    .rounded(dp(8.))
                                    .bg(t.hover)
                                    .child(icon("file-code", 15., t.text2)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .flex()
                                    .flex_col()
                                    .gap(dp(2.))
                                    .child(
                                        div()
                                            .text_size(dp(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text)
                                            .child(t!("reading-source-title")),
                                    )
                                    .when(!subtitle.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .text_size(dp(12.5))
                                                .text_color(t.text3)
                                                .truncate()
                                                .child(subtitle),
                                        )
                                    }),
                            )
                            .child(
                                icon_button(t, "x")
                                    .id("raw-source-close")
                                    .press(t)
                                    .role(gpui::Role::Button)
                                    .labelled_tip(t.dark, t!("palette-hint-close"), "Esc")
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.close_raw_source(cx)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(dp(10.))
                            .child(
                                div()
                                    .id("raw-source-tabs")
                                    .role(gpui::Role::TabList)
                                    .aria_label(t!("reading-source-title"))
                                    .relative()
                                    .flex()
                                    .flex_none()
                                    .gap(dp(SEG_GAP))
                                    .p(dp(SEG_INSET))
                                    .rounded(dp(10.))
                                    .bg(t.hover)
                                    .border_1()
                                    .border_color(t.border)
                                    .child(pill)
                                    .child(seg_button(
                                        "raw-source-tab-full",
                                        full_label,
                                        SourceTab::Full,
                                    ))
                                    .child(seg_button(
                                        "raw-source-tab-headers",
                                        headers_label,
                                        SourceTab::Headers,
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(dp(6.))
                                    .child(
                                        action_btn(
                                            "raw-source-copy-headers",
                                            "copy",
                                            if headers_copied {
                                                t!("reading-copied")
                                            } else {
                                                t!("reading-source-copy-headers")
                                            },
                                            headers_copied,
                                            is_ready,
                                        )
                                        .when(
                                            is_ready,
                                            |d| {
                                                d.on_click(cx.listener(|this, _, _, cx| {
                                                    this.copy_raw_source(SourceTab::Headers, cx)
                                                }))
                                            },
                                        ),
                                    )
                                    .child(
                                        action_btn(
                                            "raw-source-copy-eml",
                                            "copy",
                                            if full_copied {
                                                t!("reading-copied")
                                            } else {
                                                t!("reading-source-copy-eml")
                                            },
                                            full_copied,
                                            is_ready,
                                        )
                                        .when(
                                            is_ready,
                                            |d| {
                                                d.on_click(cx.listener(|this, _, _, cx| {
                                                    this.copy_raw_source(SourceTab::Full, cx)
                                                }))
                                            },
                                        ),
                                    )
                                    .child(
                                        action_btn(
                                            "raw-source-save-eml",
                                            "download",
                                            t!("reading-source-save-eml"),
                                            false,
                                            is_ready && !source.saving,
                                        )
                                        .when(
                                            is_ready && !source.saving,
                                            |d| {
                                                d.on_click(cx.listener(|this, _, _, cx| {
                                                    this.save_raw_source(cx)
                                                }))
                                            },
                                        ),
                                    ),
                            ),
                    )
                    .when(truncated, |d| {
                        d.child(
                            div()
                                .id("raw-source-truncated")
                                .role(gpui::Role::Label)
                                .aria_value(t!("reading-source-truncated"))
                                .flex_none()
                                .px(dp(12.))
                                .py(dp(8.))
                                .rounded(dp(9.))
                                .bg(t.hover)
                                .border_1()
                                .border_color(t.border)
                                .text_size(dp(12.))
                                .text_color(t.text2)
                                .child(t!("reading-source-truncated")),
                        )
                    })
                    .when_some(source.notice.as_ref(), |d, (message, is_error)| {
                        d.child(
                            div()
                                // Said as it comes (an error, or Saved).
                                .id("raw-source-notice")
                                .role(if *is_error {
                                    gpui::Role::Alert
                                } else {
                                    gpui::Role::Status
                                })
                                .aria_live(if *is_error {
                                    gpui::accesskit::Live::Assertive
                                } else {
                                    gpui::accesskit::Live::Polite
                                })
                                .aria_label(message.clone())
                                .flex_none()
                                .px(dp(12.))
                                .py(dp(8.))
                                .rounded(dp(9.))
                                .bg(t.hover)
                                .border_1()
                                .border_color(if *is_error { t.rose } else { t.border })
                                .text_size(dp(12.))
                                .text_color(if *is_error { t.error } else { t.text2 })
                                .child(message.clone()),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_h(dp(0.))
                            .min_w(dp(0.))
                            .rounded(dp(12.))
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .overflow_hidden()
                            .child(content),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_end()
                            .gap(dp(6.))
                            .text_size(dp(12.))
                            .text_color(t.text3)
                            .child(kbd(t, "esc"))
                            .child(t!("palette-hint-close")),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_headers_handles_crlf_lf_and_header_only() {
        let crlf = b"From: a@example.com\r\nSubject: Hi\r\n\r\nBody\r\n\r\nMore";
        let end = split_headers_end(crlf);
        assert_eq!(&crlf[..end], b"From: a@example.com\r\nSubject: Hi");

        let lf = b"From: a@example.com\nSubject: Hi\n\nBody\n\nMore";
        let end = split_headers_end(lf);
        assert_eq!(&lf[..end], b"From: a@example.com\nSubject: Hi");

        // Whichever delimiter appears first wins.
        let mixed = b"From: a@example.com\nSubject: Hi\n\nBody\r\n\r\nMore";
        assert_eq!(
            &mixed[..split_headers_end(mixed)],
            b"From: a@example.com\nSubject: Hi"
        );

        let header_only = b"From: a@example.com\r\nSubject: Only headers";
        assert_eq!(split_headers_end(header_only), header_only.len());

        let empty_headers = b"\r\n\r\nBody";
        assert_eq!(split_headers_end(empty_headers), 0);

        assert_eq!(split_headers_end(b""), 0);
    }

    #[test]
    fn preview_slice_truncates_cleanly_on_utf8_and_lossy_bytes() {
        let lossy = b"Subject: \xff\xfe hi";
        let (preview, truncated) = preview_slice(lossy, 1024);
        assert!(!truncated);
        assert!(preview.contains("Subject: "));
        assert!(preview.contains('\u{fffd}'));
        assert!(preview.ends_with(" hi"));

        // Truncating inside a 4-byte emoji drops the incomplete trailing sequence.
        let emoji = "ab😀cd".as_bytes(); // 2 + 4 + 2 = 8 bytes
        let (preview, truncated) = preview_slice(emoji, 4);
        assert!(truncated);
        assert_eq!(preview, "ab");

        // Large payload truncates at PREVIEW_LIMIT.
        let huge = vec![b'A'; PREVIEW_LIMIT + 123];
        let (preview, truncated) = preview_slice(&huge, PREVIEW_LIMIT);
        assert!(truncated);
        assert_eq!(preview.len(), PREVIEW_LIMIT);
    }

    #[test]
    fn eml_filename_sanitizes_and_falls_back() {
        assert_eq!(
            eml_filename("Re: Q4 / Budget: *Draft*?", "k1"),
            "Re Q4 Budget Draft.eml"
        );
        assert_eq!(eml_filename("   ...  ", "18c2f"), "18c2f.eml");
        assert_eq!(eml_filename("", ""), "message.eml");
    }

    #[test]
    fn eml_filename_avoids_windows_device_names() {
        assert_eq!(eml_filename("CON", "k1"), "CON_.eml");
        assert_eq!(eml_filename("nul", "k1"), "nul_.eml");
        assert_eq!(eml_filename("Aux.txt", "k1"), "Aux_.txt.eml");
        assert_eq!(eml_filename("prn.tar.gz", "k1"), "prn_.tar.gz.eml");
        assert_eq!(eml_filename("com1", "k1"), "com1_.eml");
        assert_eq!(eml_filename("LPT9.log", "k1"), "LPT9_.log.eml");
        // The fallback to the message's key is checked as well.
        assert_eq!(eml_filename("", "con"), "con_.eml");
        // Only the exact device names: these are ordinary.
        assert_eq!(eml_filename("COM0", "k1"), "COM0.eml");
        assert_eq!(eml_filename("COM10", "k1"), "COM10.eml");
        assert_eq!(eml_filename("Console", "k1"), "Console.eml");
        assert_eq!(eml_filename("Re: nul pointer", "k1"), "Re nul pointer.eml");
    }

    #[test]
    fn clipboard_text_respects_size_limit() {
        assert_eq!(
            clipboard_text(b"From: a@example.com").as_deref(),
            Some("From: a@example.com")
        );
        let over = vec![b'x'; CLIPBOARD_LIMIT + 1];
        assert!(clipboard_text(&over).is_none());
    }

    #[test]
    fn raw_message_builds_full_and_header_previews() {
        let mut bytes = b"From: alice@example.com\r\nSubject: Test\r\n\r\n".to_vec();
        bytes.extend(std::iter::repeat_n(b'B', PREVIEW_LIMIT + 10));
        let raw = RawMessage::from_bytes(bytes);
        assert_eq!(
            raw.preview_for(SourceTab::Headers).0.as_str(),
            "From: alice@example.com\r\nSubject: Test"
        );
        assert!(!raw.preview_for(SourceTab::Headers).1);
        assert!(raw.preview_for(SourceTab::Full).1);
        assert_eq!(raw.preview_for(SourceTab::Full).0.len(), PREVIEW_LIMIT);
    }
}

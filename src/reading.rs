//! The reading pane: a thread and its messages, their headers and attachments, the original
//! HTML view beside the native one, printing and unsubscribing.

use super::attachment_picks::MessageFiles;
use super::mailbox::BodyFailure;
use super::reader_keys::AsStop;
use super::selection::BLOCK_IDS;
use super::*;
use crate::a11y::listening;
use crate::data::Header;
use crate::print;
use crate::ui::ATTACHED_GAP;

/// Remote images kept in memory across conversations: past this many they go as the next
/// conversation is opened (`Nimbra::images_on_open`).
const KEPT_IMAGES: usize = 200;

/// "Fri, Nov 21, 2026 at 9:41 PM", as the Mac shows dates (`when`); empty when unknown.
pub(super) fn long_date(timestamp_ms: i64) -> String {
    if timestamp_ms <= 0 {
        return String::new();
    }
    crate::when::millis(timestamp_ms, crate::when::LONG)
}

/// "Fri, Nov 21, 2026 at 9:41:07 PM": a message's exact date, to the second, for its
/// details, where two emails from the same minute can be told apart. Empty when unknown.
pub(super) fn exact_date(timestamp_ms: i64) -> String {
    if timestamp_ms <= 0 {
        return String::new();
    }
    crate::when::millis(timestamp_ms, crate::when::LONG_SECONDS)
}

pub(super) fn downloads_dir() -> anyhow::Result<std::path::PathBuf> {
    crate::folders::downloads().ok_or_else(|| anyhow::anyhow!("no home folder"))
}

/// Writes `bytes` to a new file in `dir` named `name` or, when that is taken, "Plan 2.pdf"
/// and on. Only a file it creates is opened: never one already there, nor through a link.
pub(crate) fn save_new(
    dir: &std::path::Path,
    name: &str,
    bytes: &[u8],
) -> anyhow::Result<std::path::PathBuf> {
    use std::io::Write as _;
    for file in numbered(name) {
        let path = dir.join(file);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = match options.open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        };
        quarantine(&file, &path);
        if let Err(e) = file.write_all(bytes) {
            let _ = std::fs::remove_file(&path);
            return Err(e.into());
        }
        return Ok(path);
    }
    anyhow::bail!("too many files with that name in {}", dir.display())
}

/// "Plan.pdf", then "Plan 2.pdf" and on, as names a disk takes (`storable`).
fn numbered(name: &str) -> impl Iterator<Item = String> {
    let (stem, ext) = storable(name, cfg!(target_os = "windows"));
    (1..1000).map(move |n| match n {
        1 => format!("{stem}{ext}"),
        n => format!("{stem} {n}{ext}"),
    })
}

/// The name and the extension (with its dot) of a file called `name`, as a disk takes them:
/// 255 bytes at most, room left for a number, which 120 Chinese characters are over. On
/// Windows without what it refuses, nor as one of its devices (what is written to `NUL` is
/// gone).
fn storable(name: &str, windows: bool) -> (String, String) {
    let mut name = name.to_string();
    if windows {
        name = name.replace(['<', '>', '"', '|', '?', '*'], "_");
        name.truncate(name.trim_end_matches(['.', ' ']).len());
        let first = name.split('.').next().unwrap_or_default().trim_end();
        let upper = first.to_uppercase();
        let numbered = |device: &str| {
            let n = upper.strip_prefix(device).unwrap_or_default();
            n.chars().count() == 1 && n.contains(|c| "123456789¹²³".contains(c))
        };
        if ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&upper.as_str())
            || numbered("COM")
            || numbered("LPT")
            || name.is_empty()
        {
            name.insert(0, '_');
        }
    }
    let cut = |text: &str, most: usize| -> String {
        let fits = |(at, c): &(usize, char)| at + c.len_utf8() <= most;
        text.char_indices()
            .take_while(fits)
            .map(|(_, c)| c)
            .collect()
    };
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && ext.len() <= 40 => {
            (cut(stem, 200), format!(".{ext}"))
        }
        _ => (cut(&name, 240), String::new()),
    }
}

/// `save_new`, unless the same file is in `dir` already, under the name or a numbered one:
/// whether it is new. On the disk (or the share) for good when this returns, as the mail it
/// is from may be put away next.
pub(super) fn save_unless_there(
    dir: &std::path::Path,
    name: &str,
    bytes: &[u8],
) -> anyhow::Result<bool> {
    for file in numbered(name) {
        let path = dir.join(file);
        let Ok(found) = std::fs::symlink_metadata(&path) else {
            break;
        };
        if found.is_file()
            && found.len() == bytes.len() as u64
            && std::fs::read(&path).is_ok_and(|there| there == bytes)
        {
            return Ok(false);
        }
    }
    let path = save_new(dir, name, bytes)?;
    let kept = || -> anyhow::Result<()> {
        use std::io::ErrorKind::{InvalidInput, Unsupported};
        let file = std::fs::OpenOptions::new().write(true).open(&path)?;
        match file.sync_all() {
            // Some network folders have no such thing.
            Err(error) if !matches!(error.kind(), InvalidInput | Unsupported) => Err(error)?,
            _ => {}
        }
        // Said as not saved by now (`checking::within`): then it isn't, or it would be there
        // twice the next time.
        nimbra_core::quota::go_on()?;
        Ok(())
    };
    if let Err(error) = kept() {
        std::fs::remove_file(&path).ok();
        return Err(error);
    }
    Ok(true)
}

/// What an attachment is fetched for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fetch {
    /// Quick Look, from a private temporary folder (the Mac's).
    Preview,
    /// Saved where Settings › General says; on the Mac also shown in Finder.
    Save,
    /// Saved there (or found where it was saved), then shown in its folder, selected: the
    /// eye's place on Windows and Linux, which have no Quick Look.
    Show,
    /// A calendar invitation (`is_calendar`), from a private temporary folder, opened with
    /// the system's app for it (Calendar on the Mac), which offers to add it: on every
    /// system, in the place of Quick Look or Show in Folder. Quick Look's calendar preview
    /// failed through qlmanage ("XPC error communicating with calaccessd").
    /// Also a PDF or an image (`viewable`) whose card is clicked on Windows and Linux: the
    /// system's viewer for it is their Quick Look.
    Open,
}

/// The name a PDF or an image is opened with in the system's viewer, `None` for any other
/// file. The system picks the app by the extension, so that is what decides, never the type
/// the sender claims alone: `invoice.pdf.exe` sent as a PDF is named `invoice.pdf.exe.pdf`.
/// SVG is left out: it opens in a browser, which runs the scripts in it. Decided on the name
/// the file is saved under, so the card and the copy it opens always agree.
pub(super) fn viewable(name: &str, mime: &str) -> Option<String> {
    const SHOWN: [&str; 11] = [
        "pdf", "png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff", "heic", "heif",
    ];
    let name = mail::safe_file_name(name);
    if let Some((_, ext)) = name.rsplit_once('.')
        && SHOWN.contains(&ext.to_ascii_lowercase().as_str())
    {
        return Some(name);
    }
    // An invitation is one whatever type it is sent as.
    if is_calendar(&name, mime) {
        return None;
    }
    let ext = match mime.to_ascii_lowercase().as_str() {
        "application/pdf" => "pdf",
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/bmp" => "bmp",
        "image/tiff" => "tiff",
        "image/heic" => "heic",
        "image/heif" => "heif",
        _ => return None,
    };
    Some(format!("{name}.{ext}"))
}

/// A PDF or an image whose bytes are something else (`is_what_it_says`): not opened.
#[derive(Debug)]
struct NotWhatItSays;

impl std::fmt::Display for NotWhatItSays {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the file is not what its name says")
    }
}

impl std::error::Error for NotWhatItSays {}

/// Whether a file's first bytes are what its extension says (`viewable`'s types). Some
/// Linux desktops pick the app from the contents, not the name, so a file sent as a PDF
/// that is something else would reach that something else's app: it is not opened.
pub(super) fn is_what_it_says(name: &str, bytes: &[u8]) -> bool {
    let ext = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => bytes.starts_with(b"%PDF-"),
        "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "jpg" | "jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
        "gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        "webp" => bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        "bmp" => bytes.starts_with(b"BM"),
        "tif" | "tiff" => bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*"),
        "heic" | "heif" => {
            bytes.len() >= 12
                && &bytes[4..8] == b"ftyp"
                && matches!(
                    &bytes[8..12],
                    b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1"
                )
        }
        _ => false,
    }
}

/// Whether an attachment is a calendar invitation or event (`.ics`, `text/calendar`).
pub(super) fn is_calendar(name: &str, mime: &str) -> bool {
    file_look(name, mime).0 == "calendar"
}

/// Where a downloaded attachment is written.
enum Target {
    /// A new file in this folder, or in a private preview folder (`None`).
    New(Option<std::path::PathBuf>),
    /// The file the Save dialog named; the dialog has asked about replacing one.
    Chosen(std::path::PathBuf),
}

/// Writes `bytes` to `path`, which the user named in the Save dialog (replacing what is
/// there, as they agreed to).
pub(super) fn save_at(path: &std::path::Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::io::Write as _;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    quarantine(&file, path);
    file.write_all(bytes)?;
    Ok(())
}

/// Marks a file as downloaded, as browsers and Mail do, so Gatekeeper checks it when it is
/// opened (and Archive Utility passes that on to what it unpacks). Without it, an app
/// mailed in a zip would run unchecked. The value is flags (0x81: downloaded), the time
/// in hex, and the agent; the event id that may follow is optional.
#[cfg(target_os = "macos")]
fn quarantine(file: &std::fs::File, _: &std::path::Path) {
    use std::ffi::{c_char, c_int, c_void};
    use std::os::fd::AsRawFd as _;
    unsafe extern "C" {
        fn fsetxattr(
            fd: c_int,
            name: *const c_char,
            value: *const c_void,
            size: usize,
            position: u32,
            options: c_int,
        ) -> c_int;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let value = format!("0081;{now:08x};Nimbra;");
    // SAFETY: `file` keeps the descriptor open for the call, the name is NUL-terminated and
    // `value` lives through the call with exactly `value.len()` bytes.
    let failed = unsafe {
        fsetxattr(
            file.as_raw_fd(),
            c"com.apple.quarantine".as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
            0,
        )
    } != 0;
    if failed {
        eprintln!("nimbra: a saved file could not be marked as downloaded");
    }
}

/// Marks a file as from the internet, as browsers and Outlook do, so SmartScreen checks a
/// program before it runs and Office opens a document in Protected View. The mark is a
/// stream of the file named `Zone.Identifier`; zone 3 is the internet. A disk that isn't
/// NTFS or ReFS (a USB stick's, say) can't hold it, and the file is saved all the same.
#[cfg(target_os = "windows")]
fn quarantine(_: &std::fs::File, path: &std::path::Path) {
    let mut stream = path.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    if std::fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n").is_err() {
        eprintln!("nimbra: a saved file could not be marked as downloaded");
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn quarantine(_: &std::fs::File, _: &std::path::Path) {}

#[cfg(not(test))]
fn previews_root() -> std::path::PathBuf {
    std::env::temp_dir().join("nimbra-previews")
}

/// The tests' own, so they never touch (or race) the app's copies.
#[cfg(test)]
fn previews_root() -> std::path::PathBuf {
    crate::folders::sandbox().join("previews")
}

/// The folder of an account's Quick Look copies.
fn account_previews(root: &std::path::Path, account: &str) -> Option<std::path::PathBuf> {
    mail::is_account_id(account).then(|| root.join(format!("account-{account}")))
}

/// The tile an attachment's icon sits on, `size` square, in its look's colours (`file_look`).
pub(super) fn file_tile(tint: (u32, u32), size: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(size))
        .rounded(dp(size * 4. / 15.))
        .bg(gradient(135., c(tint.0, 1.), c(tint.1, 1.)))
}

/// An attachment's look by what it is: the icon on its tile and the tile's two colours
/// (`0xRRGGBB`, top left to bottom right), from its name's extension or else its type.
/// Red for PDFs, green for spreadsheets, blue for documents, and so on, as people expect
/// them; anything else keeps the app's violet.
pub(super) fn file_look(name: &str, mime: &str) -> (&'static str, (u32, u32)) {
    const PDF: (&str, (u32, u32)) = ("file-text", (0xff7a7a, 0xd9363e));
    const IMAGE: (&str, (u32, u32)) = ("image", (0x7cc8ff, 0x2b7fe0));
    const VIDEO: (&str, (u32, u32)) = ("film", (0xff8fc6, 0xd9468c));
    const AUDIO: (&str, (u32, u32)) = ("music", (0xffc46b, 0xe5862e));
    const DOCUMENT: (&str, (u32, u32)) = ("file-text", (0x8fb2ff, 0x3f66e0));
    const SHEET: (&str, (u32, u32)) = ("sheet", (0x6fdca8, 0x17955f));
    const SLIDES: (&str, (u32, u32)) = ("presentation", (0xffa46b, 0xe0602e));
    const ARCHIVE: (&str, (u32, u32)) = ("archive", (0xa3a2ad, 0x55545f));
    const CALENDAR: (&str, (u32, u32)) = ("calendar", (0x9b8cff, 0x5b47e0));
    const CODE: (&str, (u32, u32)) = ("file-code", (0x6ee7c8, 0x169a86));
    const OTHER: (&str, (u32, u32)) = ("file", (0x8b7cff, 0x5b47e0));
    let ext = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => return PDF,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "heic" | "heif" | "bmp" | "tif" | "tiff"
        | "svg" => return IMAGE,
        "mov" | "mp4" | "m4v" | "webm" | "avi" | "mkv" => return VIDEO,
        "mp3" | "m4a" | "wav" | "aac" | "flac" | "ogg" | "aiff" => return AUDIO,
        "doc" | "docx" | "pages" | "rtf" | "odt" | "txt" | "md" => return DOCUMENT,
        "xls" | "xlsx" | "numbers" | "csv" | "ods" | "tsv" => return SHEET,
        "ppt" | "pptx" | "key" | "odp" => return SLIDES,
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "dmg" => return ARCHIVE,
        "ics" => return CALENDAR,
        "json" | "xml" | "html" | "htm" | "css" | "js" | "ts" | "rs" | "py" | "sh" | "swift"
        | "yml" | "yaml" | "toml" => return CODE,
        _ => {}
    }
    let mime = mime.to_ascii_lowercase();
    match mime.split('/').next().unwrap_or("") {
        _ if mime == "application/pdf" => PDF,
        "image" => IMAGE,
        "video" => VIDEO,
        "audio" => AUDIO,
        _ if mime == "text/calendar" => CALENDAR,
        "text" => DOCUMENT,
        _ if mime.contains("zip") || mime.contains("compressed") => ARCHIVE,
        _ => OTHER,
    }
}

/// The most of a message's text the reader lays out before "Show the whole message".
pub(super) const SHOWN_CHARS: usize = 200_000;

/// The start of a message too long to show at once: its first `SHOWN_CHARS` of text, cut
/// at the end of a line (inside a paragraph when one alone is that long, as a log sent as
/// text is). `None` when it is shown whole.
fn shown_start(blocks: &[Block]) -> Option<Vec<Block>> {
    let mut room = SHOWN_CHARS;
    for (i, block) in blocks.iter().enumerate() {
        if block.text.len() <= room {
            room -= block.text.len();
            continue;
        }
        let mut start = blocks[..i].to_vec();
        // The last whole line that fits, or the room itself when its first line is longer.
        let cut = block.text.floor_char_boundary(room);
        let cut = block.text[..cut]
            .rfind('\n')
            .filter(|&n| n > 0)
            .unwrap_or(cut);
        if cut > 0 {
            start.push(Block {
                text: block.text[..cut].to_string(),
                spans: block
                    .spans
                    .iter()
                    .filter(|span| span.range.end <= cut)
                    .cloned()
                    .collect(),
                ..block.clone()
            });
        }
        return Some(start);
    }
    None
}

/// The room between a message's recipients line and the focus ring round it, at its sides.
const RING_ROOM: f32 = 6.;

/// Follows a link in a message's text, clicked or pressed with Return on its stop: a
/// `mailto:` writes from `account`, anything else opens in the browser. Only http, https
/// and mailto links reach the reader's text. A link whose text (`shown`) is one web address
/// and which opens another site, not one of `allowed` (the message's own, `link_allowances`;
/// in mail not warned about, only a look-alike of the shown site),
/// asks first (`scam::link_warning`): Don't open or Open anyway. None: never asks.
pub(super) fn open_mail_link(
    link: &str,
    shown: &str,
    allowed: Option<&super::scam_card::LinkCheck>,
    account: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let from = Some(account.to_string());
    let here = Some(window.window_handle());
    if crate::integration::mailto_from_mail(link, from, here) {
        return;
    }
    let warning = allowed.and_then(|check| check.warning(shown, link));
    let Some((shown, opens)) = warning else {
        cx.open_url(link);
        return;
    };
    let detail = t!("scam-link-detail", shown = shown, opens = opens).to_string();
    let answers = [
        t!("scam-link-stay").to_string(),
        t!("scam-link-open").to_string(),
    ];
    let answer = window.prompt(
        gpui::PromptLevel::Warning,
        &t!("scam-link-title"),
        Some(&detail),
        &[answers[0].as_str(), answers[1].as_str()],
        cx,
    );
    window.refresh();
    let link = link.to_string();
    cx.spawn(async move |cx| {
        let open = answer.await == Ok(1);
        cx.update(|cx| {
            // The emails and the editor, aside while it asked (`question`), come back.
            cx.refresh_windows();
            if open {
                cx.open_url(&link);
            }
        });
    })
    .detach();
}

/// Under the start of a long message: that the rest is left out, with a button to show it.
fn clipped_note(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    stop: Option<super::reader_keys::Stop>,
    show: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    card(t)
        .flex()
        .items_center()
        .gap(dp(10.))
        .pl(dp(12.))
        .pr(dp(6.))
        .py(dp(6.))
        .text_size(dp(13.))
        .line_height(dp(18.))
        .child(icon("file-text", 16., t.text3))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .text_color(t.text3)
                .child(t!("reading-long-message")),
        )
        .child(
            button(
                t,
                ButtonKind::Secondary,
                &t!("reading-show-whole-message"),
                None,
            )
            .id(id)
            .reader_stop(stop, 9., t.violet)
            .a11y_button(t!("reading-show-whole-message"))
            .aria_description(t!("reading-long-message"))
            .flex_none()
            .press_soft()
            .on_click(show),
        )
}

/// Where a link goes, at the bottom left of the reader while the pointer is on it, as a
/// browser shows it: the text of a link can say anything, its address cannot. The host
/// stands out from the rest. `bottom` is how far up it sits: over a reply docked under
/// the conversation, never on it.
pub(super) fn link_peek(t: &Theme, link: &str, bottom: f32) -> Div {
    link_pill(t, link)
        .absolute()
        .left(dp(8.))
        .bottom(dp(bottom))
        .max_w(gpui::relative(0.8))
}

/// The address itself, wherever it is drawn (`link_peek`, `link_window`).
pub(crate) fn link_pill(t: &Theme, link: &str) -> Div {
    let (before, host, after) = link_parts(link);
    div()
        .flex()
        .overflow_hidden()
        .px(dp(10.))
        .py(dp(3.))
        .rounded_full()
        .bg(t.raised)
        .border_1()
        .border_color(t.border_strong)
        .text_size(dp(12.))
        .whitespace_nowrap()
        .text_color(t.text3)
        .child(div().flex_none().child(before))
        .child(div().flex_none().text_color(t.text).child(host))
        .child(div().min_w(dp(0.)).truncate().child(after))
}

/// `link_peek` for the link under the pointer in an email in its own formatting, noting
/// where it is drawn, for the window over the email that shows it (`link_window`) or the
/// hole the email leaves there.
pub(super) fn emails_link_peek(
    t: &Theme,
    views: &crate::mail_views::MailViews,
    bottom: f32,
) -> Option<Div> {
    let link = views.link()?;
    let (drawn, over) = (views.peek.drawn.clone(), views.peek.window.clone());
    let (goes_to, dark) = (link.to_string(), t.dark);
    Some(
        link_peek(t, link, bottom).child(
            gpui::canvas(
                // Moved: the hole follows at the next frame.
                move |bounds, window, cx| {
                    // All of the pill: `bounds` is what is inside its border.
                    let pill = bounds.dilate(px(1.));
                    crate::link_window::show(&over, Some((&goes_to, dark, pill)), window, cx);
                    if drawn.replace(Some(bounds)) != Some(bounds) {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            // Over the whole pill: with no inset it would start inside its border and
            // padding, and the hole would sit right of and below the pill.
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        ),
    )
}

/// A link as what comes before its host (scheme, and any name and password), the host
/// with its port, and the rest. One that names no host is all in the rest.
fn link_parts(link: &str) -> (String, String, String) {
    use url::Position::{AfterPort, BeforeHost};
    match url::Url::parse(link) {
        Ok(url) if url.has_host() => {
            let rest = &url[AfterPort..];
            let rest = if rest == "/" { "" } else { rest };
            (
                url[..BeforeHost].to_string(),
                url[BeforeHost..AfterPort].to_string(),
                rest.to_string(),
            )
        }
        // An email address: who it goes to stands out.
        Ok(url) if url.scheme() == "mailto" => (
            "mailto:".into(),
            url.path().to_string(),
            url.query().map(|q| format!("?{q}")).unwrap_or_default(),
        ),
        _ => (String::new(), String::new(), link.to_string()),
    }
}

/// Whether a message's remote images load without asking because its sender is one whose
/// images always load (Settings › Reading, `Settings::images_from`): only mail that arrived
/// and did not fail DMARC for its sender, a domain only for mail that passed
/// (`remote_images::trusted`), so a From forged where it can be told never loads a tracking
/// pixel in the name of someone trusted. The account's own copy (Sent, and
/// anything in Drafts) is not mail received: its images follow Load remote images alone.
/// Those of mail in Spam or Trash (`in_bin`) always wait. Both are `unlisted`: the list is not for
/// them. Mail that could be changed on the way (`changeable`) has to have passed DMARC.
pub(super) fn sender_trusted(images_from: &[String], header: &Header, unlisted: bool) -> bool {
    !(unlisted || header.own_copy)
        && (!changeable(header) || header.authenticity == mail::Authenticity::Pass)
        && nimbra_core::remote_images::trusted(
            images_from,
            &header.from.address,
            header.authenticity,
        )
}

/// Whether a conversation is in Spam, or a message of it is, or what is shown of it is all
/// in Trash, wherever it is shown (a search finds it too). Trash counts because spam is
/// deleted into it, and most servers then forget that it was spam. One with only some
/// message deleted does not, but where Trash lists that one.
pub(super) fn in_bin(mail: &Mail) -> bool {
    let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
    let shown = std::iter::once(&mail.header).chain(mail.earlier.iter().map(|e| &e.header));
    has(&mail.labels, "SPAM")
        || (!mail.message_labels.is_empty() && mail.message_labels.iter().all(|m| has(m, "TRASH")))
        || shown.into_iter().all(|header| header.bin.is_some())
}

/// Whether a message was decrypted with S/MIME, whose encryption does not show that it was
/// changed on the way: an image put around the secret text would send it to whoever changed
/// it as it loads (EFAIL). OpenPGP mail that was changed is never decrypted.
fn changeable(header: &Header) -> bool {
    let security = &header.security;
    security.encryption == crate::smime::Encryption::Decrypted
        && security.scheme == crate::smime::Scheme::Smime
}

/// Whether Load remote images leaves a conversation's images waiting to be asked for: in
/// Spam or Trash (`in_bin`), where loading one tells a spammer that someone reads the
/// address, and with a `changeable` message in it.
pub(super) fn images_wait(mail: &Mail) -> bool {
    in_bin(mail) || any_changeable(mail)
}

fn any_changeable(mail: &Mail) -> bool {
    changeable(&mail.header) || mail.earlier.iter().any(|e| changeable(&e.header))
}

/// Whether the remote images of a message of `mail` load without being asked for: as Load
/// remote images says (`images_wait`), or its sender's always do (`sender_trusted`, `own`:
/// in Drafts), never in Spam or Trash.
fn loads_unasked(
    settings: &nimbra_core::settings::Settings,
    mail: &Mail,
    header: &Header,
    own: bool,
) -> bool {
    settings.load_images && !images_wait(mail)
        || sender_trusted(&settings.images_from, header, own || in_bin(mail))
}

/// What the strip over a message with its images held back offers besides loading them
/// once (`always_offer`).
pub(super) enum Offer {
    /// Always loading those of its sender's address, and of its sender's domain, as the list
    /// keeps them (`remote_images::entry`). The domain only for mail that passed DMARC (the
    /// list lets a domain in for no other) and when the list takes it: never a personal
    /// mail provider's (gmail.com), which would let in everyone who writes from it.
    /// `verified` is false for mail nothing could be told of (`Authenticity::Unknown`): the
    /// strip says so.
    Always {
        address: String,
        domain: Option<String>,
        verified: bool,
    },
    /// Nothing, as the message failed DMARC for its sender: the list never lets it in, and
    /// the strip says why.
    Failed,
}

/// What the strip offers for `header`'s sender (`Offer`): nothing for the account's own
/// copy (Sent, and anything in Drafts), which is not mail received, nor for mail in Spam or Trash
/// (`unlisted`, as `sender_trusted` has it).
pub(super) fn always_offer(header: &Header, unlisted: bool) -> Option<Offer> {
    if unlisted || header.own_copy {
        return None;
    }
    let address = &header.from.address;
    let verified = match header.authenticity {
        mail::Authenticity::Fail => return Some(Offer::Failed),
        mail::Authenticity::Pass => true,
        // The list would not load them (`sender_trusted`).
        mail::Authenticity::Unknown if changeable(header) => return None,
        mail::Authenticity::Unknown => false,
    };
    Some(Offer::Always {
        address: nimbra_core::remote_images::entry(address, false)?,
        domain: verified
            .then(|| nimbra_core::remote_images::entry(address, true))
            .flatten(),
        verified,
    })
}

/// What choosing "Always from …" does, told whether it was the domain.
pub(super) type ChooseAlways = std::rc::Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The strip's offer to always load a sender's images (`Offer::Always`): the address and
/// the domain (when it can be kept), whether the message was verified, and what choosing
/// one does.
pub(super) struct Always {
    pub address: String,
    pub domain: Option<String>,
    pub verified: bool,
    pub choose: ChooseAlways,
}

/// What the strip over held images shows besides Load images: the offer to always load the
/// sender's, or why there is none (the message failed DMARC).
pub(super) enum Trust {
    Always(Always),
    Failed,
}

impl Trust {
    /// The strip's part for `offer`, its buttons doing `choose`.
    pub(super) fn of(offer: Offer, choose: ChooseAlways) -> Self {
        match offer {
            Offer::Always {
                address,
                domain,
                verified,
            } => Trust::Always(Always {
                address,
                domain,
                verified,
                choose,
            }),
            Offer::Failed => Trust::Failed,
        }
    }
}

/// The widest an "Always from" button is, its address cut to fit.
const ALWAYS_WIDEST: f32 = 280.;

/// The strip over an email whose remote images are held back (always in the reader view; in
/// the original view with Settings › Reading › Load remote images off), with the button that
/// loads them for that email, and with `trust` the buttons that load its sender's (or its
/// domain's) from now on, or why there are none.
pub(super) fn images_hidden(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    load: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    trust: Option<Trust>,
    cx: &App,
) -> Div {
    image_strip(
        t,
        id,
        &t!("reading-images-hidden"),
        &t!("reading-load-images"),
        load,
        trust,
        cx,
    )
}

/// The strip over an email in the reader whose images are left out, for plain reading
/// (`Settings::reader_images` off, or its Hide images), with the button that shows its
/// conversation's.
fn images_off(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    show: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    image_strip(
        t,
        id,
        &t!("reading-images-off"),
        &t!("reading-show-images"),
        show,
        None,
        cx,
    )
}

/// The strip over an email in the reader whose images are shown, with the button that
/// hides its conversation's.
fn images_on(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    hide: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    image_strip(
        t,
        id,
        &t!("reading-images-shown"),
        &t!("reading-hide-images"),
        hide,
        None,
        cx,
    )
}

/// A strip over an email's images: `says`, and the button `label` that does `press`.
fn image_strip(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    says: &str,
    label: &str,
    press: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    trust: Option<Trust>,
    cx: &App,
) -> Div {
    let id: gpui::ElementId = id.into();
    // One quiet line, its words wrapping as they need to.
    let link = |id: gpui::ElementId, words: String, shown: String| {
        let (hover, lit) = (t.hover, t.text);
        div()
            .id(id)
            .a11y_button(words)
            .flex_none()
            .px(dp(7.))
            .py(dp(3.))
            .rounded(dp(7.))
            .whitespace_nowrap()
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.text2)
            .cursor_pointer()
            .hover(move |s| s.bg(hover).text_color(lit))
            .press(t)
            .child(shown)
    };
    let quiet = || {
        div()
            .text_size(dp(12.))
            .line_height(dp(18.))
            .text_color(t.text3)
    };
    let line = quiet()
        .min_w(dp(0.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(dp(8.))
        .gap_y(dp(2.))
        .child(icon("image", 14., t.text3))
        .child(div().min_w(dp(0.)).child(says.to_string()))
        .child(
            link(id.clone(), label.to_string(), label.to_string())
                // What the line says is the button's description: the line has no node of
                // its own.
                .aria_description(says.to_string())
                .on_click(press),
        );
    let framed = div().min_w(dp(0.)).flex().flex_col().gap(dp(2.));
    let always = match trust {
        None => return framed.child(line),
        Some(Trust::Failed) => {
            return framed
                .child(line)
                .child(quiet().child(t!("reading-images-failed")));
        }
        Some(Trust::Always(always)) => always,
    };
    let choice = |whole: bool, entry: &str| {
        let says = t!("reading-images-always-from", sender = entry);
        let shown = fit_by(&says, ALWAYS_WIDEST, |s| {
            text_width_in(s, 12., crate::theme::SANS, FontWeight::MEDIUM, cx)
        });
        let choose = always.choose.clone();
        let part = if whole {
            "always-domain"
        } else {
            "always-address"
        };
        // Its whole words said, though it may show them cut short.
        link(
            gpui::ElementId::NamedChild(Arc::new(id.clone()), part.into()),
            says.to_string(),
            shown,
        )
        .on_click(move |_, window, cx| choose(whole, window, cx))
    };
    framed
        .child(
            line.child(choice(false, &always.address))
                .children(always.domain.as_deref().map(|domain| choice(true, domain))),
        )
        // Mail nothing could be told of: trusted by its address all the same, as most mail
        // apps do, and said so.
        .when(!always.verified, |d| {
            d.child(quiet().child(t!("reading-images-unverified")))
        })
}

/// An attachment card's widest.
const CARD_MAX: f32 = 360.;
/// The largest calendar invitation read for its card (`event_cards`): one is a few KB.
const MOST_INVITE: u64 = 1024 * 1024;
/// The room between an attachment's two buttons (Quick Look or Show in Folder, and Save).
const BUTTONS_GAP: f32 = 2.;

/// What an attachment card takes besides its name: the border, the padding (8 left, 6
/// right), the file's tile, Quick Look and Save (30 each), the gaps beside the name (10
/// each) and the one between the buttons.
const CARD_FIXED: f32 = 2. + 8. + 6. + 3. * 30. + 2. * 10. + BUTTONS_GAP;

/// The side of the file's tile, its icon on it.
const TILE: f32 = 30.;

/// The room between a message's attachment cards, across and down.
const FILES_GAP: f32 = 10.;
/// The padding at the sides of "+N more", after the attachments over a message's text.
pub(super) const MORE_PAD: f32 = 14.;
/// Save all's icon (`save_all_width`).
pub(super) const SAVE_ALL_ICON: f32 = 14.;

/// An attachment's kind (its extension, in capitals, or "File") and size, as its card
/// says them.
fn kind_and_size(att: &mail::Attachment) -> (String, String) {
    let kind = att
        .name
        .rsplit('.')
        .next()
        .filter(|e| *e != att.name)
        .map_or_else(
            || t!("reading-attachment-kind-file").to_string(),
            |e| e.to_uppercase(),
        );
    (kind, file_size(att.size))
}

/// `CARD_FIXED`, with the file's picture in its tile's place or not.
fn card_fixed(pictured: bool) -> f32 {
    CARD_FIXED
        + if pictured {
            super::file_pictures::SIDE - TILE
        } else {
            0.
        }
}

/// How wide an attachment's card is drawn in a row `width` wide: its fixed parts and the
/// wider of its cut name and its kind and size, at most the card's widest.
fn card_width(att: &mail::Attachment, pictured: bool, width: f32, cx: &App) -> f32 {
    let fixed = card_fixed(pictured);
    let room = width.min(CARD_MAX) - fixed;
    let (kind, size) = kind_and_size(att);
    let name = text_width_in(
        &fit_name(&att.name, room, cx),
        13.,
        crate::theme::SANS,
        FontWeight::MEDIUM,
        cx,
    );
    let about = text_width_in(
        &format!("{kind} · {size}"),
        12.,
        crate::theme::SANS,
        FontWeight::NORMAL,
        cx,
    );
    // A point to spare, so rounding never moves a card to another line.
    (fixed + name.max(about)).min(width.min(CARD_MAX)) + 1.
}

/// The outline and tint of the file chosen in Files, over its card's border and under what
/// the card holds: they fade out once seen.
fn file_flash(t: &Theme, att: &mail::Attachment) -> impl IntoElement {
    // How long it shows, and the part of that before it fades.
    const SHOWN: Duration = Duration::from_millis(2000);
    const FULL: f32 = 0.6;
    div()
        .absolute()
        .inset(px(-1.))
        .rounded(dp(12.))
        .border_1()
        .border_color(t.violet)
        .bg(t.selected)
        .with_animation(
            // Its own for each file, so another one chosen flashes too.
            SharedString::from(format!("file-flash-{}-{}", att.message_id, att.name)),
            gpui::Animation::new(SHOWN),
            |d, delta| d.opacity(1. - ((delta - FULL) / (1. - FULL)).max(0.)),
        )
}

/// The look of Save all and Select all, after a message's attachments: as tall as the cards,
/// also on a line of their own (their tile, padding and border).
pub(super) fn files_button(t: &Theme) -> Div {
    card(t)
        .flex()
        .items_center()
        .gap(dp(6.))
        .px(dp(MORE_PAD))
        .min_h(dp(30. + 12. + 2.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.text2)
}

/// How wide "+N more" is drawn, `says` being its words: its padding and border.
fn more_width(says: &str, cx: &App) -> f32 {
    2. * MORE_PAD + 2. + text_width_in(says, 13., crate::theme::SANS, FontWeight::MEDIUM, cx) + 1.
}

/// How wide Save all is drawn: "+N more"'s padding and border, and its icon.
fn save_all_width(cx: &App) -> f32 {
    more_width(&t!("reading-save-all"), cx) + SAVE_ALL_ICON + 6.
}

/// How many of the cards (their widths, in order) two lines `width` wide hold, `gap` apart
/// as a wrapping row lays them out: all when they fit, else as many as leave room on the
/// second line for the button showing the rest, `more(rest)` wide.
fn two_lines(cards: &[f32], width: f32, gap: f32, more: impl Fn(usize) -> f32) -> usize {
    let fits = |items: &mut dyn Iterator<Item = f32>| {
        let (mut lines, mut x) = (1, None::<f32>);
        for w in items {
            x = match x {
                Some(x) if x + gap + w <= width => Some(x + gap + w),
                Some(_) => {
                    lines += 1;
                    Some(w)
                }
                None => Some(w),
            };
        }
        lines <= 2
    };
    if fits(&mut cards.iter().copied()) {
        return cards.len();
    }
    (0..cards.len())
        .rev()
        .find(|&n| {
            let button = more(cards.len() - n);
            fits(&mut cards[..n].iter().copied().chain([button]))
        })
        .unwrap_or(0)
}

/// A message's attachments placed over its text or under it (`above`).
fn placed<T>(files: Option<T>, above: bool) -> (Option<T>, Option<T>) {
    if above { (files, None) } else { (None, files) }
}

/// An attachment's name cut with "…" to fit `room`, measured as it is drawn: 13 pt, in the
/// medium weight.
fn fit_name(name: &str, room: f32, cx: &App) -> String {
    fit_by(name, room, |s| {
        text_width_in(s, 13., crate::theme::SANS, FontWeight::MEDIUM, cx)
    })
}

/// The newest of a thread's messages that points at images on the web (its reader's blocks
/// say) and does not load them itself, as its sender is not `trusted` (`sender_trusted`):
/// the one the original view's strip speaks for. `None` when no image waits.
pub(super) fn first_held(m: &Mail, trusted: impl Fn(&Header) -> bool) -> Option<&Header> {
    std::iter::once((&m.header, &m.body[..]))
        .chain(m.earlier.iter().map(|e| (&e.header, &e.blocks[..])))
        .find(|(header, blocks)| !rich::image_sources(blocks).is_empty() && !trusted(header))
        .map(|(header, _)| header)
}

/// Whether any of a thread's messages has images (its reader's blocks say).
pub(super) fn has_images(m: &Mail) -> bool {
    std::iter::once(&m.body[..])
        .chain(m.earlier.iter().map(|e| &e.blocks[..]))
        .any(|blocks| !rich::image_sources(blocks).is_empty())
}

/// Opens a file in Quick Look, the system's preview panel: nothing else is opened. Only
/// the Mac shows the eye; elsewhere this does nothing.
fn quick_look(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    quick_look_macos::show(path);
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

#[cfg(target_os = "macos")]
mod quick_look_macos {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_foundation::{NSObject, NSURL};
    use std::cell::RefCell;

    #[link(name = "QuickLookUI", kind = "framework")]
    unsafe extern "C" {}

    define_class!(
        /// The panel's data source: the one file it shows.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "NimbraQuickLookSource"]
        #[ivars = Retained<NSURL>]
        struct Source;

        impl Source {
            #[unsafe(method(numberOfPreviewItemsInPreviewPanel:))]
            fn count(&self, _panel: &AnyObject) -> isize {
                1
            }

            #[unsafe(method(previewPanel:previewItemAtIndex:))]
            fn item(&self, _panel: &AnyObject, _index: isize) -> *const NSURL {
                Retained::as_ptr(self.ivars())
            }
        }
    );

    thread_local! {
        // The panel's data source is nonretaining (assign): this keeps it alive.
        static SHOWN: RefCell<Option<Retained<Source>>> = const { RefCell::new(None) };
    }

    pub(super) fn show(path: &std::path::Path) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let Some(url) = NSURL::from_file_path(path) else {
            return;
        };
        let source = Source::alloc(mtm).set_ivars(url);
        // SAFETY: NSObject's init, on an instance of a subclass that adds only ivars.
        let source: Retained<Source> = unsafe { msg_send![super(source), init] };
        // SAFETY: main thread; QLPreviewPanel's documented class method and setters, with a
        // data source answering its two required methods, kept alive in SHOWN. The source
        // is set directly, not through the responder chain's panel controller: nothing
        // else in Nimbra drives the panel.
        unsafe {
            let panel: Option<Retained<AnyObject>> =
                msg_send![objc2::class!(QLPreviewPanel), sharedPreviewPanel];
            let Some(panel) = panel else {
                return;
            };
            let _: () = msg_send![&panel, setDataSource: &*source];
            let _: () = msg_send![&panel, reloadData];
            let _: () = msg_send![&panel, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];
        }
        SHOWN.with(|shown| shown.replace(Some(source)));
    }
}

/// A private temporary folder for one Quick Look preview of `account`'s mail.
pub(crate) fn preview_dir(account: &str) -> anyhow::Result<std::path::PathBuf> {
    previews_in(&previews_root(), account)
}

/// A folder of its own for a picture opened from a mail of `account`; the sample mail's has
/// no account to keep it under.
pub(super) fn opened_dir(account: &str, demo: bool) -> anyhow::Result<std::path::PathBuf> {
    if demo {
        return private_folder_in(&previews_root());
    }
    preview_dir(account)
}

fn previews_in(root: &std::path::Path, account: &str) -> anyhow::Result<std::path::PathBuf> {
    let folder =
        account_previews(root, account).ok_or_else(|| anyhow::anyhow!("unexpected account id"))?;
    private(root)?;
    private_folder_in(&folder)
}

fn private_folder_in(root: &std::path::Path) -> anyhow::Result<std::path::PathBuf> {
    let mut id = [0u8; 8];
    getrandom::fill(&mut id).map_err(|e| anyhow::anyhow!("{e}"))?;
    let dir = root.join(id.iter().map(|b| format!("{b:02x}")).collect::<String>());
    private(root)?;
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&dir)?;
    Ok(dir)
}

/// Makes `folder` (and what leads to it) if it is not there, and only the user's.
fn private(folder: &std::path::Path) -> anyhow::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
        builder.mode(0o700);
        builder.create(folder)?;
        if std::fs::symlink_metadata(folder)?.file_type().is_symlink() {
            anyhow::bail!("the previews folder is a link");
        }
        // Made before this version kept it private.
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    builder.create(folder)?;
    Ok(())
}

/// The Quick Look copies there are now (they are mail, decrypted), to remove off the main
/// thread with `remove_previews`: none made after this is among them. At launch.
pub(crate) fn previews_now() -> Vec<std::path::PathBuf> {
    previews_now_in(&previews_root())
}

fn previews_now_in(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let children = |folder: &std::path::Path| -> Vec<std::path::PathBuf> {
        std::fs::read_dir(folder)
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default()
    };
    children(root)
        .into_iter()
        .flat_map(|path| {
            let is_folder = std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir());
            let of_account = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("account-"));
            // Earlier versions kept every preview right in the root.
            if is_folder && of_account {
                children(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

/// Blocking.
pub(crate) fn remove_previews(previews: Vec<std::path::PathBuf>) {
    for path in previews {
        let is_folder = std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir());
        let _ = if is_folder {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
    }
}

/// Removes an account's Quick Look copies, on signing out. Blocking.
pub(crate) fn forget_previews(account: &str) {
    forget_previews_in(&previews_root(), account);
}

fn forget_previews_in(root: &std::path::Path, account: &str) {
    if let Some(folder) = account_previews(root, account) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// A button on an attachment: its icon, a turning arrow while it downloads, or a green
/// check mark once saved.
pub(super) fn attachment_button(t: &Theme, name: &str, busy: bool, done: bool) -> Div {
    let hover = t.hover;
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(30.))
        .rounded(dp(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(if busy {
            crate::ui::spinning(icon("reload", 15., t.violet), Duration::from_millis(900))
                .into_any_element()
        } else {
            icon(name, 16., if done { t.mint } else { t.text2 }).into_any_element()
        })
}

/// Text made safe to put in HTML.
/// What the hidden print view tells the app.
pub(super) enum PrintEvent {
    /// A page has loaded.
    Loaded,
    /// The page's answer to `print::READY`.
    Ready(String),
}

/// An attachment's size (`storage::size`), or nothing where it is not known.
pub(crate) fn file_size(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    crate::storage::size(bytes)
}

impl Nimbra {
    /// Switches the open thread between the native reader and its original HTML.
    pub(super) fn toggle_original(&mut self, cx: &mut Context<Self>) {
        let has_html = self.open_mail().is_some_and(|mail| mail.has_html());
        if !self.original && !has_html {
            self.notice = Some(t!("reading-no-html"));
        } else {
            self.original = !self.original;
        }
        cx.notify();
    }

    /// The open conversation as it was, while its row waits to be read again (`held`).
    fn held_open(&self) -> Option<Mail> {
        let held = self.held.as_ref()?;
        let now = self.mails.get(self.selected).filter(|m| !m.loaded)?;
        let same = self.thread_key(held) == self.thread_key(now);
        if !same {
            return None;
        }
        // A draft in it may have been written on, or sent, since: its old text is not shown.
        // The reply written here is no message of it yet (`leave_out_own_drafts`): saved, or
        // on its way, it leaves the others as they are. One showing what its composer had
        // (`composer::stands_in`) is as new as it gets.
        if super::composer::stands_in(&held.header) {
            return crate::data::with_messages_of(held, now);
        }
        let messages = held.messages();
        let draft = self.mailbox.base() == View::Drafts
            || messages
                .iter()
                .any(|m| m.header.draft && !super::outgoing::on_its_way(&m.header))
            || (crate::data::has_draft(held) || crate::data::has_draft(now))
                && !self.answered_here(&self.thread_key(now), &messages);
        (!draft).then(|| crate::data::with_messages_of(held, now))?
    }

    /// Whether a reply to `thread` is being written here, is on its way, or was just sent:
    /// its own copy is among the conversation's `messages`.
    fn answered_here(&self, thread: &ThreadKey, messages: &[crate::data::Earlier]) -> bool {
        let (id, account) = thread;
        self.composers()
            .chain(self.parked.iter().map(|(_, c)| c))
            .filter_map(|c| c.answers.as_ref())
            .any(|(of, answered)| of == account && answered == id)
            || self.on_its_way_to(account, id)
            || messages.iter().any(|m| {
                let sent = &m.header.message_id;
                self.sent_copies.iter().any(|(_, copy)| copy == sent)
            })
    }

    /// The open conversation as the reader shows it: what a click in it is about. Its row
    /// has no messages while it is read again.
    pub(super) fn open_mail(&self) -> Option<std::borrow::Cow<'_, Mail>> {
        use std::borrow::Cow;
        match self.held_open() {
            Some(held) => Some(Cow::Owned(held)),
            None => self.mails.get(self.selected).map(Cow::Borrowed),
        }
    }

    /// Draws with the open conversation as it was, while it is read again (`held`): in its
    /// row for as long as `draw` runs and no longer, so nothing saves or copies the old
    /// content as the new. Not one showing a draft, whose old text may no longer be it.
    pub(super) fn with_held<R>(&mut self, draw: impl FnOnce(&mut Self) -> R) -> R {
        let row = self.selected;
        let Some(shown) = self.held_open() else {
            // Read again, or another conversation is open. One only not shown (a draft in
            // it) is kept until read again: which messages were open (`open_messages`).
            let waits = self.mails.get(row).is_some_and(|now| {
                !now.loaded
                    && self
                        .held
                        .as_ref()
                        .is_some_and(|held| self.thread_key(held) == self.thread_key(now))
            });
            if !waits {
                self.held = None;
            }
            return draw(self);
        };
        let now = std::mem::replace(&mut self.mails[row], shown);
        let drawn = draw(self);
        self.mails[row] = now;
        drawn
    }

    /// Whether the open thread's emails show in their own formatting right now. They are
    /// hidden whenever something is drawn over the reading pane where a native web view
    /// always sits on top of everything GPUI paints (`webview::OVER_THE_APP`); on Linux
    /// they stay, with it drawn over them.
    pub(super) fn original_shown(&self) -> bool {
        // (A toolbar menu does not hide them: menus open in a window of their own.)
        let under = self.palette
            || self.finder_open
            || self.new_label.is_some()
            || self.space_sheet_here()
            || self.rule_sheet_here()
            || self.smart_sheet_here()
            || self.space_menu.is_some()
            || self.home_menu.is_some()
            || self.news.is_some()
            || self.account_sheet_over_main()
            || self.confirm.is_some()
            || self.raw_source_over_main();
        // The reading pane shows something else, or is not there.
        let away = self.picked.len() >= 2
            || self.list_fills()
            // Its reader shows nothing: the thread still open is the Space left's.
            || self.in_empty_space();
        !(under && crate::webview::OVER_THE_APP) && !away && self.visible().contains(&self.selected)
    }

    /// Whether the open thread is read in its original formatting (its messages with HTML
    /// as web views), shown or not. A draft too, so its signature shows as it will be sent:
    /// Edit draft and O open it in the editor.
    pub(super) fn original_on(&self) -> bool {
        self.original
            && matches!(self.status, Status::Demo | Status::Ready)
            && self.open_mail().is_some_and(|mail| mail.has_html())
    }

    /// The open thread's key among the web views: its account and id, not its row (new
    /// mail would load the emails again, undoing Block images).
    pub(super) fn original_thread(&self, mail: &Mail) -> String {
        let (thread, account) = self.thread_key(mail);
        format!("{account}:{thread}")
    }

    /// Whether light emails are given a dark page right now (Settings › Appearance).
    pub(super) fn darkens_mail(&self) -> bool {
        self.dark && self.settings.dark_emails
    }

    /// Creates, loads, shows or hides the web view to match the current state.
    pub(super) fn sync_html_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle_folds();
        self.fold_lead.set(None);
        // A print job has a view of its own, so the email shown does not replace it, and it
        // is light whatever the theme.
        if let Some(doc) = self.print_pending.take() {
            if self.print_view.is_none() {
                let events = self.print_events.clone();
                self.print_view = HtmlView::with_loaded(window, move || {
                    let _ = events.unbounded_send(PrintEvent::Loaded);
                });
            }
            if let Some(view) = &self.print_view {
                view.set_dark(false, false);
                // Never shown, but it needs a page's size to lay the document out.
                view.set_bounds(0., 0., 800., 1000.);
                view.show_page(&doc);
            }
        }
        let Some(mail) = self
            .mails
            .get(self.selected)
            .filter(|_| self.original_on() && !self.reader_waits())
        else {
            // A mail is open that has no HTML, or whose content is not here yet.
            if self.original
                && matches!(self.status, Status::Demo | Status::Ready)
                && !self.reader_waits()
                && self.selected < self.mails.len()
            {
                self.mail_views.rest(window, cx);
            } else {
                self.mail_views.clear();
            }
            return;
        };
        let thread = self.original_thread(mail);
        // A different thread starts with its own images setting, and so does one that a
        // `changeable` message came to.
        let bin = in_bin(mail);
        let shown = (thread.clone(), any_changeable(mail));
        if self.html_shown.as_ref() != Some(&shown) {
            self.original_images = self.settings.load_images && !images_wait(mail);
            self.html_shown = Some(shown);
        }
        // Each message's images load as the thread's setting says, or by its sender's.
        let (images_from, drafts) = (&self.settings.images_from, self.in_drafts());
        let trusted = |header: &Header| sender_trusted(images_from, header, drafts || bin);
        let latest_images = trusted(&mail.header);
        let mut wanted = crate::mail_views::wanted(
            mail,
            &thread,
            false,
            &self.history_shown,
            &self.light_shown,
            trusted,
        );
        // The draft open in the composer: its email stays ready, not shown.
        if let Some(at) = self.draft_written(mail) {
            let key = crate::mail_views::message_key(&thread, mail, at);
            for view in wanted.iter_mut().filter(|w| !w.history && w.key == key) {
                view.open = false;
            }
        }
        // The conversations beside it in the list: their latest email loaded and laid out,
        // hidden, so that moving to one (J, K, a click) shows it at once. The next first,
        // as the list is read down.
        let visible = self.shown_rows();
        if let Some(at) = visible.iter().position(|row| *row == self.selected) {
            let near = [at.checked_add(1), at.checked_sub(1)];
            for row in near.into_iter().flatten().filter_map(|at| visible.get(at)) {
                let Some(other) = self.mails.get(*row) else {
                    continue;
                };
                let Some(html) = other.html.as_deref() else {
                    continue;
                };
                let key = crate::mail_views::message_key(&self.original_thread(other), other, 0);
                wanted.push(crate::mail_views::Wanted {
                    light: self.light_shown.contains(&key),
                    key,
                    html,
                    open: false,
                    latest: true,
                    // By field (not `account_of`): the views are changed below.
                    account: Some(other.account.as_deref().unwrap_or(&self.account_id)),
                    history: false,
                    images: sender_trusted(images_from, &other.header, drafts || in_bin(other)),
                    ahead: true,
                });
            }
        }
        let look = crate::mail_views::Look {
            images: self.original_images,
            dark: self.dark,
            darkened: self.darkens_mail().then(crate::theme::Theme::dark_surface),
        };
        // The window's first frame: last time's picture of the email, its view made at
        // the next one (making one takes a while).
        let zoom = crate::webview::zoom_for(self.settings.reader_text);
        // Last time's picture is of the open email as it was shown, its sender's images in.
        let first = crate::mail_views::Look {
            images: look.images || latest_images,
            ..look
        };
        let lit: &[String] = if self.mailbox.base() == View::Search {
            &self.search_words
        } else {
            &[]
        };
        self.mail_views.set_lit(lit);
        if self.mail_views.defer_first(first, zoom) {
            window.request_animation_frame();
            return;
        }
        // The emails are above all the app draws, so they are clipped short of the floating
        // sidebar, a frame ahead while it moves (see `pane_lead`).
        let ahead = if crate::webview::placed_a_frame_ahead()
            && (self.peek.moving() || self.sidebar_sliding())
        {
            self.frame_interval.get()
        } else {
            0.
        };
        // A message floating over them: they show around it, as in a message window.
        let floating = self
            .compose
            .as_ref()
            .filter(|_| self.compose_host.is_none() && !self.compose_docked())
            .and_then(|c| c.position.map(|(x, y)| (x, y, c.size.0, c.size.1)));
        let cover = match floating {
            Some(card) => Some(crate::mail_views::Cover::Hole(card)),
            None => self
                .sidebar_place(ahead)
                .filter(|place| place.inset > 0.)
                .map(|place| crate::mail_views::Cover::Left(place.x + self.side_w())),
        };
        let account = self.account_of(mail).to_string();
        // A question asked in the window (`question`) shows over them.
        let asked = window.has_active_prompt() && crate::webview::OVER_THE_APP;
        let shown = self.original_shown() && !asked;
        if asked {
            self.mail_views.release_keyboard();
        }
        // The notices drawn in the window are cut out of the emails under them.
        let viewport = window.viewport_size();
        let viewport = (
            crate::ui::from_screen(viewport.width),
            crate::ui::from_screen(viewport.height),
        );
        let notches = self.notches(viewport);
        self.mail_views.set_notches(notches);
        self.mail_views.take_over(&self.sent_copies);
        self.mail_views
            .hand_over(&std::mem::take(&mut self.stood_in));
        if !self
            .mail_views
            .sync(wanted, look, &account, zoom, shown, cover, window)
        {
            // No web view on this platform: the native reader.
            self.original = false;
            self.mail_views.clear();
            // The user flows have no web view, which their pictures need not say.
            #[cfg(test)]
            if flow_tests::playing() {
                return;
            }
            self.notice = Some(t!("reading-original-unavailable"));
            return;
        }
        // An email shows once its text is laid out, without waiting for its images.
        self.mail_views.measure_waiting();
        self.mail_views.follow_press(&self.reader_scroll, window);
        // Pictures of the open emails, for while the conversation moves (`email_frame`).
        self.reader_scrolled.note(self.reader_scroll.offset());
        if self.reader_scrolled.scrolling() {
            // Once it holds still, a frame gives the emails their views back and takes
            // the pictures put off meanwhile. Only the reading pane's: the scroll moved
            // nothing else.
            self.reader_frame(window);
        }
        self.mail_views.take_snapshots(
            self.folds_moving() || self.reader_scrolled.scrolling(),
            window.scale_factor(),
            cx,
        );
    }

    /// ⌘P, ⇧⌘P and the More menu: prints the open conversation, or the message being read,
    /// on Nimbra's page (`print.rs`). Each email prints as it is shown: its own HTML in the
    /// original view, the reader's text otherwise. A thread of one message prints it with
    /// its full headers either way.
    pub(super) fn print_selected(&mut self, scope: print::Scope, cx: &mut Context<Self>) {
        self.print_chosen(scope, None, cx)
    }

    /// `print_selected`, where a message alone is the one at `at` (its place in the reader:
    /// 0 the latest, k + 1 is `earlier[k]`) when given, else the latest.
    pub(super) fn print_chosen(
        &mut self,
        scope: print::Scope,
        at: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let Some(mail) = self
            .open_mail()
            .filter(|_| self.visible().contains(&self.selected))
            .map(std::borrow::Cow::into_owned)
        else {
            return;
        };
        let original = self.original_on();
        self.print_mail(&mail, scope, at, original, cx);
    }

    /// Prints `mail` as `print_chosen` does: in the main window the open conversation, or
    /// an email from a file in its own window (`MessageWindow::print`). `original`: its
    /// emails are shown in their own formatting.
    pub(super) fn print_mail(
        &mut self,
        mail: &Mail,
        scope: print::Scope,
        at: Option<usize>,
        original: bool,
        cx: &mut Context<Self>,
    ) {
        if !mail.loaded {
            self.notice = Some(t!("reading-still-loading"));
            cx.notify();
            return;
        }
        // Messages by their place in the reader: 0 is the latest, k + 1 is `earlier[k]`.
        let count = mail.earlier.len() + 1;
        let chosen: Vec<usize> = match scope {
            // Oldest first: `earlier` is newest first, and the latest ends it.
            print::Scope::Conversation if count > 1 => (1..count).rev().chain([0]).collect(),
            _ => vec![at.filter(|&k| k < count).unwrap_or(0)],
        };
        let scope = if chosen.len() > 1 {
            print::Scope::Conversation
        } else {
            print::Scope::Message
        };
        let messages: Vec<print::Message> = chosen
            .iter()
            .map(|&index| self.print_message(mail, index, original))
            .collect();
        let images = self.prints_images(mail, &messages, original);
        self.print_job += 1;
        let job = self.print_job;
        let subject = mail.shown_subject();
        let page = print::Page {
            job,
            subject: &subject,
            scope,
            place: (count - chosen[0], count),
            messages,
            printed: t!(
                "reading-printed-on",
                date = crate::when::local(chrono::Local::now(), crate::when::LONG)
            )
            .to_string(),
            images,
        };
        // On Linux a PDF of the page goes to the desktop's print dialog (`print_linux`), made
        // by WPE WebKit with no web view of the app's; without WPE nothing can make it.
        #[cfg(target_os = "linux")]
        {
            if crate::webview::wpe::chosen() {
                self.print_with_wpe(print::document(&page), subject.to_string(), cx);
            } else {
                self.say_failure(t!("reading-print-failed"));
                cx.notify();
            }
        }
        // Elsewhere the page loads in a web view of its own, which prints it.
        #[cfg(not(target_os = "linux"))]
        {
            self.print_pending = Some(print::document(&page));
            self.print_waiting = Some(job);
            cx.notify();
            // The page says when it has loaded (`print_event`). One that never does (an
            // image that never arrives) is printed as it is after a while.
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(8)).await;
                this.update(cx, |this, _| {
                    if this.print_waiting == Some(job) {
                        this.print_waiting = None;
                        if let Some(view) = &this.print_view {
                            view.print();
                        }
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    /// Prints `page` (`print::document`) through WPE and the desktop's print dialog, over
    /// the window in front, and shows a notice when it could not.
    #[cfg(target_os = "linux")]
    fn print_with_wpe(&mut self, page: String, title: String, cx: &mut Context<Self>) {
        let (sent, outcome) = futures::channel::oneshot::channel();
        // After this event, when the window that asked is free to be read.
        cx.spawn(async move |this, cx| {
            let started = cx.update(|cx| {
                // A pop-up (the menu Print was picked in) is no toplevel: the main window.
                let parent = cx
                    .active_window()
                    .filter(|handle| !crate::popup::anchored_popup(*handle))
                    .or_else(|| crate::main_window(cx).map(Into::into))
                    .and_then(|handle| {
                        handle
                            .update(cx, |_, window, _| crate::print_linux::parent(window))
                            .ok()
                    })
                    .flatten();
                crate::print_linux::print_with_wpe(page, title, parent, move |outcome| {
                    let _ = sent.send(outcome);
                })
            });
            let notice = if started {
                outcome.await.ok().and_then(|outcome| outcome.notice())
            } else {
                Some(t!("reading-print-failed"))
            };
            if let Some(notice) = notice {
                this.update(cx, |this, cx| {
                    this.notice = Some(notice);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Whether `messages` of `mail` print with their remote images: as the reading view has
    /// them. In the original view that is its setting (or every one printed from a sender
    /// whose images always load: the page allows them all or none), in the reader only when
    /// every one printed has been loaded already. An email from a file prints without its
    /// remote images: no one vouches for it.
    pub(super) fn prints_images(
        &self,
        mail: &Mail,
        messages: &[print::Message],
        original: bool,
    ) -> bool {
        if crate::eml_files::is_file_mail(mail) {
            false
        } else if original {
            let (bin, drafts) = (in_bin(mail), self.in_drafts());
            // Asked for in the open conversation, not in one printed from its own window.
            let open = self.html_shown.as_ref().map(|(thread, _)| thread);
            let shown = if open == Some(&self.original_thread(mail)) {
                self.original_images
            } else {
                self.settings.load_images && !images_wait(mail)
            };
            shown
                || messages
                    .iter()
                    .all(|m| sender_trusted(&self.settings.images_from, m.header, drafts || bin))
        } else {
            let mut remote = messages
                .iter()
                .filter_map(|m| match m.body {
                    print::Body::Blocks(blocks) => Some(blocks),
                    print::Body::Html(_) => None,
                })
                .flatten()
                .filter_map(|block| match &block.kind {
                    Kind::Image { src, .. } if src.starts_with("https:") => Some(src),
                    _ => None,
                })
                .peekable();
            self.reader_images_shown(&self.original_thread(mail))
                && remote.peek().is_some()
                && remote.all(|src| self.images.contains_key(src))
        }
    }

    /// One message of `mail` for the printed page (`index` as in `print_selected`).
    pub(super) fn print_message<'a>(
        &self,
        mail: &'a Mail,
        index: usize,
        original: bool,
    ) -> print::Message<'a> {
        let (header, blocks, html, sender, tone, initials, time) = match index {
            0 => (
                &mail.header,
                &mail.body[..],
                mail.html.as_deref(),
                self.latest_from(mail).to_string(),
                mail.tone,
                mail.initials.to_string(),
                mail.time.to_string(),
            ),
            k => {
                let e = &mail.earlier[k - 1];
                let (tone, initials, when) = mail.earlier_look(k - 1);
                (
                    &e.header,
                    &e.blocks[..],
                    e.html.as_deref(),
                    e.sender.clone(),
                    tone,
                    initials.to_string(),
                    when.to_string(),
                )
            }
        };
        let body = match html.filter(|_| original) {
            Some(html) => print::Body::Html(html),
            None => print::Body::Blocks(blocks),
        };
        let date = long_date(header.date_ms);
        print::Message {
            header,
            sender,
            initials,
            tone: crate::data::picked_tone(&header.from.address)
                .unwrap_or(tone)
                .stops(),
            date: if date.is_empty() { time } else { date },
            body,
        }
    }

    /// What the print view says. Once the page of the job waiting has loaded and given its
    /// emails their shadow roots, the print panel opens.
    pub(super) fn print_event(&mut self, event: PrintEvent, cx: &mut Context<Self>) {
        let (Some(job), Some(view)) = (self.print_waiting, &self.print_view) else {
            return;
        };
        match event {
            PrintEvent::Loaded => {
                let events = self.print_events.clone();
                view.when_ready(move |answer| {
                    let _ = events.unbounded_send(PrintEvent::Ready(answer));
                });
            }
            PrintEvent::Ready(answer) => {
                // Another page (the empty one a new view starts with, or an earlier job).
                if print::ready(&answer).map(|(ready, _)| ready) != Some(job) {
                    return;
                }
                self.print_waiting = None;
                let attached = print::ready(&answer).is_some_and(|(_, attached)| attached);
                if !attached {
                    view.print();
                    return;
                }
                // Emails given their shadow roots just now still load their images.
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(600))
                        .await;
                    this.update(cx, |this, _| {
                        if let Some(view) = &this.print_view {
                            view.print();
                        }
                    })
                    .ok();
                })
                .detach();
            }
        }
    }

    /// Shows a file being attached to a message with Quick Look, from the account's private
    /// preview folder, as an attachment in received mail is.
    pub(super) fn preview_file(&mut self, name: String, bytes: Vec<u8>, cx: &mut Context<Self>) {
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        self.preview_file_of(account, name, bytes, cx);
    }

    /// Shows a file with Quick Look, from `account`'s private preview folder.
    pub(super) fn preview_file_of(
        &mut self,
        account: String,
        name: String,
        bytes: Vec<u8>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    save_new(
                        &preview_dir(&account)?,
                        &mail::safe_file_name(&name),
                        &bytes,
                    )
                })
                .await;
            this.update(cx, |this, cx| match result {
                Ok(path) => quick_look(&path),
                Err(error) => {
                    this.say_failure(t!("reading-preview-failed", error = error.to_string()));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Downloads an attachment and does `what` with it: Quick Look from a private temporary
    /// folder (the Mac's), or saves it where Settings › General says and shows it in its
    /// folder (`Fetch`). Only an invitation, a PDF or an image is opened with another app.
    /// What goes wrong is said in the window it was asked in (`shown_in`, a message window;
    /// `None` is the main one, `say_in`).
    pub(super) fn fetch_attachment(
        &mut self,
        att: mail::Attachment,
        account: Option<&str>,
        what: Fetch,
        shown_in: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let key = attachment_key(&att);
        if self.attachment_busy.contains_key(&key) {
            return;
        }
        // Shown again where it was saved this session, rather than saved twice.
        if what == Fetch::Show
            && let Some(path) = self.attachment_files.get(&key).filter(|p| p.is_file())
        {
            cx.reveal_path(path);
            return;
        }
        // A message attached to this one opens in a window of its own (`opened_emails`).
        if what == Fetch::Open && crate::eml_files::is_message(&att.name, &att.mime) {
            self.open_attached_message(att, account, shown_in, cx);
            return;
        }
        // An email from a file has its files with it (`eml_files`), in no account.
        let local = crate::eml_files::is_file(&att.message_id);
        // The sample mail's invitation, with no account to fetch it from, is made here.
        if what == Fetch::Open && self.is_demo() && !local && is_calendar(&att.name, &att.mime) {
            let path = private_folder_in(&previews_root()).and_then(|dir| {
                save_new(&dir, "invite.ics", crate::data::SAMPLE_INVITE.as_bytes())
            });
            match path {
                Ok(path) => cx.open_with_system(&path),
                Err(error) => {
                    self.say_failure_in(
                        shown_in,
                        t!("reading-preview-failed", error = error.to_string()),
                    );
                    cx.notify();
                }
            }
            return;
        }
        // Through the account of the conversation it is in.
        let client = if local {
            None
        } else {
            let Some(client) = self.client_for(account) else {
                self.say_in(shown_in, t!("reading-attachments-need-account"));
                cx.notify();
                return;
            };
            Some(client)
        };
        let from = account.unwrap_or(&self.account_id).to_string();
        let mut name = mail::safe_file_name(&att.name);
        // The system picks the app by the extension: an invitation sent without one opens
        // as one all the same, and so does a PDF or an image, once its bytes say it is one.
        // Nothing else is opened with another app.
        let mut check = false;
        if what == Fetch::Open {
            if let Some(shown) = viewable(&att.name, &att.mime) {
                name = shown;
                check = true;
            } else if is_calendar(&att.name, &att.mime) {
                if !name.to_ascii_lowercase().ends_with(".ics") {
                    name.push_str(".ics");
                }
            } else {
                return;
            }
        }
        let place = match what {
            Fetch::Preview | Fetch::Open => None,
            Fetch::Save | Fetch::Show => match downloads_dir() {
                Ok(downloads) => Some(self.save_to.place(&downloads)),
                Err(error) => {
                    self.say_failure_in(
                        shown_in,
                        t!("reading-save-failed", error = error.to_string()),
                    );
                    cx.notify();
                    return;
                }
            },
        };
        cx.spawn(async move |this, cx| {
            // The Save dialog first, before anything is downloaded.
            let target = match place {
                None => Target::New(None),
                Some(crate::saving::Place::Folder { dir, missing }) => {
                    if let Some(missing) = missing {
                        this.update(cx, |this, cx| {
                            this.say_in(
                                shown_in,
                                t!("reading-saved-to-downloads", folder = &missing),
                            );
                            cx.notify();
                        })
                        .ok();
                    }
                    Target::New(Some(dir))
                }
                Some(crate::saving::Place::Ask(dir)) => {
                    let Ok(asked) =
                        this.update(cx, |_, cx| cx.prompt_for_new_path(&dir, Some(&name)))
                    else {
                        return;
                    };
                    match asked.await {
                        Ok(Ok(Some(path))) => Target::Chosen(path),
                        Ok(Ok(None)) | Err(_) => return,
                        Ok(Err(error)) => {
                            crate::picker::log(&error);
                            this.update(cx, |this, cx| {
                                this.say_failure_in(
                                    shown_in,
                                    t!("reading-ask-save-failed", error = error.to_string()),
                                );
                                cx.notify();
                            })
                            .ok();
                            return;
                        }
                    }
                }
            };
            let busy = key.clone();
            if this
                .update(cx, |this, cx| {
                    this.attachment_busy.insert(busy, what);
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            let result = within(cx.background_executor(), move || {
                let bytes = attachment_bytes(client.as_deref(), &att)?;
                if check && !is_what_it_says(&name, &bytes) {
                    return Err(anyhow::Error::new(NotWhatItSays));
                }
                match target {
                    Target::New(Some(dir)) => save_new(&dir, &name, &bytes),
                    Target::New(None) => save_new(&preview_dir(&from)?, &name, &bytes),
                    Target::Chosen(path) => save_at(&path, &bytes).map(|()| path),
                }
            })
            .await;
            this.update(cx, |this, cx| {
                this.attachment_busy.remove(&key);
                match result {
                    Ok(path) if what == Fetch::Preview => quick_look(&path),
                    Ok(path) if what == Fetch::Open => cx.open_with_system(&path),
                    Ok(path) => {
                        // The Mac shows a saved file in Finder, as Mail does; elsewhere the
                        // folder button shows it, and Save only says it is done. (GPUI's
                        // test platform has no Finder to show it in.)
                        if what == Fetch::Show || cfg!(all(target_os = "macos", not(test))) {
                            cx.reveal_path(&path);
                        }
                        this.attachment_files.insert(key.clone(), path);
                        if what == Fetch::Save {
                            this.flash_saved(key.clone(), cx);
                        }
                    }
                    Err(error) if error.is::<NotWhatItSays>() => {
                        this.say_in(shown_in, t!("reading-open-not-what-it-says"))
                    }
                    Err(error) => this.say_failure_in(
                        shown_in,
                        t!("reading-download-failed", error = error.to_string()),
                    ),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Leaves a mailing list that takes it in one click (`Header::one_click`): Nimbra asks
    /// it, and no page opens. What came of it is said in the window the button was in.
    pub(super) fn leave_list(
        &mut self,
        link: &str,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        if matches!(
            self.unsubscribing.get(link),
            Some(Leaving::Asked | Leaving::Left)
        ) {
            return;
        }
        self.unsubscribing.insert(link.to_string(), Leaving::Asked);
        cx.notify();
        let link = link.to_string();
        cx.spawn(async move |this, cx| {
            let asked = link.clone();
            let result = within(cx.background_executor(), move || {
                nimbra_core::unsubscribe::leave(&asked)
            })
            .await;
            this.update(cx, |this, cx| this.list_answered(link, result, host, cx))
                .ok();
        })
        .detach();
    }

    /// What a list said to `leave_list`. After a no, the button opens its page instead;
    /// when it could not be reached, the button asks again.
    pub(super) fn list_answered(
        &mut self,
        link: String,
        result: anyhow::Result<()>,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let site = site_of(&link);
        let no = result.as_ref().err().map(|error| {
            if error.is::<nimbra_core::unsubscribe::Refused>() {
                subscriptions::Why::Refused
            } else {
                subscriptions::Why::Unreached
            }
        });
        // Asked from the Subscriptions page, its line there says what came of it.
        let alone = !self.subscription_answered(&link, no, cx);
        match result {
            Ok(()) => {
                if alone {
                    self.say_in(host, t!("reading-unsubscribe-sent", host = site));
                }
                self.unsubscribing.insert(link, Leaving::Left);
            }
            Err(error) if error.is::<nimbra_core::unsubscribe::Refused>() => {
                if alone {
                    self.say_failure_in(host, t!("reading-unsubscribe-refused", host = site));
                }
                self.unsubscribing.insert(link, Leaving::Refused);
            }
            Err(error) => {
                if alone {
                    self.say_failure_in(host, crate::app::error_text(&error));
                }
                self.unsubscribing.remove(&link);
            }
        }
        cx.notify();
    }

    /// Leaves a mailing list: an https link opens in the browser (where the list asks for
    /// confirmation); a mailto address opens a prepared message, from the account the mail
    /// came to, in the window the button was in (`host`; `None` is the main window).
    pub(super) fn unsubscribe(
        &mut self,
        link: &str,
        account: Option<String>,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        // In the composer of the window it is written in (`desk.rs`).
        self.on_desk(host, cx, |this, cx| {
            this.unsubscribe_here(link, account, host, cx)
        });
    }

    fn unsubscribe_here(
        &mut self,
        link: &str,
        account: Option<String>,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        if link.to_ascii_lowercase().starts_with("https://") {
            cx.open_url(link);
            return;
        }
        let Some(mail) = mail::unsubscribe_mail(link) else {
            self.notice = Some(t!("reading-unsubscribe-invalid"));
            cx.notify();
            return;
        };
        // Never into a message that is being written: it would gain the list as a recipient.
        if self.compose.is_some() || self.palette {
            self.notice = Some(t!("reading-unsubscribe-busy"));
            cx.notify();
            return;
        }
        self.open_compose_from(ComposeKind::New, None, cx);
        // From one of that account's own addresses: the one it opened with can be an alias
        // of the account shown, which this list has never seen.
        let from = self.new_message_from(account.as_deref().unwrap_or(&self.account_id));
        let Some(composer) = &mut self.compose else {
            return;
        };
        composer.account = account;
        composer.from = from;
        composer
            .to
            .update(cx, |input, cx| input.set(mail.to, usize::MAX, cx));
        composer.chipify(Field::To, true, cx);
        composer
            .subject
            .update(cx, |input, cx| input.set(mail.subject, usize::MAX, cx));
        // A program reads it: exactly what the list asked for, and no signature.
        composer.signature = None;
        if composer.rich {
            composer.load = Some(if mail.body.is_empty() {
                "<div><br></div>".to_string()
            } else {
                crate::editor::text_to_html(&mail.body)
            });
        }
        // In the plain field too, as a draft's is: the editor may turn out not to start.
        if let Some(line) = composer.lines.first() {
            line.update(cx, |input, cx| {
                input.set(mail.body.replace('\n', " "), usize::MAX, cx)
            });
        }
        if host.is_some() {
            self.compose_host = host;
            self.compose_detached = false;
        }
    }

    /// The strip's offer to always load `header`'s sender's images (`always_offer`), its
    /// buttons working on this window's settings.
    pub(super) fn always_from(
        &self,
        header: &Header,
        unlisted: bool,
        cx: &mut Context<Self>,
    ) -> Option<Trust> {
        let offer = always_offer(header, unlisted)?;
        let sender = header.from.address.clone();
        let owner = cx.entity().downgrade();
        Some(Trust::of(
            offer,
            std::rc::Rc::new(move |whole, _, cx| {
                owner
                    .update(cx, |this, cx| this.always_load_images(&sender, whole, cx))
                    .ok();
            }),
        ))
    }

    /// "Always from …" by a message's held images: its sender's address (or with
    /// `whole_domain` its domain) joins the senders whose images always load, saved. Its
    /// images load at once, and from then on those of its mail that doesn't fail DMARC (a
    /// domain's only of mail that passes).
    pub(super) fn always_load_images(
        &mut self,
        address: &str,
        whole_domain: bool,
        cx: &mut Context<Self>,
    ) {
        if self
            .settings
            .always_load_images(address, whole_domain)
            .is_none()
        {
            eprintln!("nimbra: the senders whose images always load are full");
            return;
        }
        self.save_settings(cx);
        cx.notify();
    }

    /// Images in the reader off, or on again (`Settings::reader_images`), kept. Turning
    /// them off forgets a conversation shown with them, so it is left plain too.
    pub(super) fn toggle_reader_images(&mut self, cx: &mut Context<Self>) {
        self.settings.reader_images = !self.settings.reader_images;
        self.reader_images_in = None;
        self.save_settings(cx);
        cx.notify();
    }

    /// Shows `thread`'s images in the reader if they are hidden, or hides them: for that
    /// conversation only. Back to Settings' way, nothing is kept.
    pub(super) fn flip_reader_images(&mut self, thread: String, cx: &mut Context<Self>) {
        let show = !self.reader_images_shown(&thread);
        self.reader_images_in = (show != self.settings.reader_images).then_some((thread, show));
        cx.notify();
    }

    /// ⋯ Hide images or Show images: the open conversation's, in the reader.
    pub(super) fn flip_open_images(&mut self, cx: &mut Context<Self>) {
        if let Some(mail) = self.mails.get(self.selected) {
            let thread = self.original_thread(mail);
            self.flip_reader_images(thread, cx);
        }
    }

    /// Whether the reader shows `thread`'s images: as its strip or ⋯ menu last chose, else
    /// as Settings says.
    pub(super) fn reader_images_shown(&self, thread: &str) -> bool {
        match &self.reader_images_in {
            Some((chosen, shown)) if chosen == thread => *shown,
            _ => self.settings.reader_images,
        }
    }

    /// Fetches the remote images of a message after the user asked for them.
    fn load_images(&mut self, sources: Vec<String>, cx: &mut Context<Self>) {
        // At most 16 more each time: a message drawn again asks for the next ones. One
        // that failed waits for a conversation to be opened (`images_on_open`): asked
        // again at each drawing, an image that cannot load would be fetched without end.
        let new: Vec<String> = sources
            .into_iter()
            .filter(|url| self.image_waits(url))
            .take(16)
            .collect();
        for url in new {
            if !self.image_requests.insert(url.clone()) {
                continue;
            }
            cx.spawn(async move |this, cx| {
                let fetch_url = url.clone();
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let (kind, bytes) = rich::fetch_image(&fetch_url)?;
                        crate::app::pictures::within_memory(kind, bytes)
                            .ok_or_else(|| anyhow::anyhow!("too large a picture to draw"))
                    })
                    .await;
                this.update(cx, |this, cx| this.image_fetched(url, result, cx))
                    .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// A remote image fetched, or not: kept to draw, or left to be asked for again once a
    /// conversation is opened.
    pub(super) fn image_fetched(
        &mut self,
        url: String,
        result: anyhow::Result<(rich::ImageKind, Vec<u8>)>,
        cx: &mut Context<Self>,
    ) {
        let Ok((kind, bytes)) = result else {
            self.image_requests.remove(&url);
            self.image_failed.insert(url);
            return;
        };
        let format = match kind {
            rich::ImageKind::Png => gpui::ImageFormat::Png,
            rich::ImageKind::Jpeg => gpui::ImageFormat::Jpeg,
            rich::ImageKind::Gif => gpui::ImageFormat::Gif,
            rich::ImageKind::Webp => gpui::ImageFormat::Webp,
        };
        self.images
            .insert(url, Arc::new(gpui::Image::from_bytes(format, bytes)));
        cx.notify();
    }

    /// Whether the remote image `url` is still to be fetched: not asked for yet, and not
    /// failed since a conversation was last opened.
    pub(super) fn image_waits(&self, url: &str) -> bool {
        !self.image_requests.contains(url) && !self.image_failed.contains(url)
    }

    /// A conversation is opened: images that failed may load now, and past `KEPT_IMAGES`
    /// the images kept so far go (fetched again if shown again), with what GPUI decoded of
    /// them to draw them. Let go only here, never while a conversation is drawn, which
    /// would ask again for the ones it shows.
    pub(super) fn images_on_open(&mut self, cx: &mut App) {
        self.image_failed.clear();
        if self.images.len() > KEPT_IMAGES {
            for (_, image) in self.images.drain() {
                image.remove_asset(cx);
            }
            self.image_requests.clear();
        }
    }

    /// Where the first word a search found is, `y` down its element: once a search has
    /// opened its conversation (`found_scroll`), the reader brings it a third down the pane.
    fn found_mark(&self, y: f32) -> Div {
        let pending = self.found_scroll.clone();
        let handle = self.reader_scroll.clone();
        div()
            .absolute()
            .top(px(y))
            .left_0()
            .size_0()
            .child(gpui::canvas(
                move |bounds, window, _| {
                    let view = handle.bounds();
                    if !pending.get() || view.size.height <= px(0.) {
                        return;
                    }
                    let offset = handle.offset();
                    let want = view.origin.y + view.size.height / 3.;
                    let max = handle.max_offset().y;
                    let y = (offset.y - (bounds.origin.y - want)).clamp(-max, px(0.));
                    handle.set_offset(gpui::point(offset.x, y));
                    pending.set(false);
                    window.refresh();
                },
                |_, _, _, _| {},
            ))
    }

    /// Has an email mark what the find bar looks for (`Slot::find`), and brings the one the
    /// reader is taken to into view when it is in it.
    fn sought_in(&self, slot: &crate::mail_views::Slot, key: &str) -> Option<Div> {
        let finding = self.finding.borrow().clone();
        let Some(finding) = finding else {
            slot.find("", None);
            return None;
        };
        let nth = finding.in_page(key);
        slot.find(&finding.words, nth);
        finding.mark(super::find_bar::Spot::Down(slot.find_at(nth?)?))
    }

    /// The reader's scroll is one for every conversation: when another is shown, it goes
    /// back to the top. Most of the time the new one's first, short drawing (loading, its
    /// emails not yet measured) brought it there anyway, but one already loaded (the next
    /// after Done) was drawn at once at its full height, part-way down. Before the drawing,
    /// so a search still brings its found word into view after (`found_mark`).
    pub(super) fn reader_follow(&mut self) {
        let open = self.mails.get(self.selected).map(|m| self.thread_key(m));
        if open != self.reader_scrolled_for {
            self.reader_scroll.set_offset(gpui::point(px(0.), px(0.)));
            self.reader_scrolled_for = open;
            // What was looked for was in the one before.
            self.find = None;
        }
    }

    /// Space and Shift-Space: the conversation a page further or back. With Space opens the
    /// next unread on (`Settings::space_next_unread`), Space at the bottom opens the next
    /// unread conversation instead, and with none open yet, the one lit for it
    /// (`space_start`).
    pub(super) fn page_message(&mut self, down: bool, cx: &mut Context<Self>) {
        if self.palette
            || self.pane == Pane::Sidebar
            || self.visible().is_empty()
            || self.subscriptions.is_open()
        {
            return;
        }
        // Files, its list in view: Space looks at the file the keys are on.
        if down && self.files_look(cx) {
            return;
        }
        // Nothing open to page through.
        if self.space_lights() {
            if down && let Some(row) = self.space_start() {
                self.show_list(false, cx);
                self.open_unread(row, cx);
            } else if down && self.aim_at_group() {
                cx.notify();
            }
            return;
        }
        let handle = &self.reader_scroll;
        let page = f32::from(handle.bounds().size.height) * 0.9;
        let max = f32::from(handle.max_offset().y);
        let offset = handle.offset();
        // Already at the bottom before this press (so the press that reaches it never
        // also jumps), with the setting on: on to the next unread conversation.
        if down && self.settings.space_next_unread && at_the_bottom(f32::from(offset.y), max) {
            self.open_next_unread(cx);
            return;
        }
        let y = (f32::from(offset.y) + if down { -page } else { page }).clamp(-max, 0.);
        handle.set_offset(gpui::point(offset.x, px(y)));
        self.notify_reader(cx);
    }

    /// One message drawn natively from its blocks. `base` keeps element ids unique when
    /// several messages are on screen.
    /// A message's text, selectable where it is drawn (`selectable`).
    /// `header` is its message's. Remote images load as in the message's own formatting:
    /// by themselves when Settings loads them (`load_images`) or the sender's always do
    /// (`sender_trusted`), otherwise, and always in Spam and Trash (`mail`, the conversation it is
    /// of), with the button. With images left out of the reader
    /// (`Settings::reader_images` off), none is fetched or drawn, and a strip offers its
    /// conversation's (`thread`, as `original_thread` names it): asking for them is asking
    /// for them to load as well.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn message_body(
        &self,
        t: &Theme,
        blocks: &[Block],
        base: usize,
        selectable: &super::selection::Selectable,
        account: &str,
        mail: &Mail,
        header: &Header,
        thread: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let sources = rich::image_sources(blocks);
        // Where its links may go without asking (`open_mail_link`).
        let allowed = self.link_allowances(account, header, self.scam_verdict(mail).is_some());
        let shown = self.reader_images_shown(thread);
        let asked = shown && !self.settings.reader_images;
        let mut pending = shown && sources.iter().any(|src| self.image_waits(src));
        let drafts = self.in_drafts();
        if pending && (asked || loads_unasked(&self.settings, mail, header, drafts)) {
            // Fetched as the button would, once this frame is drawn (drawing cannot).
            let sources = sources.clone();
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| this.load_images(sources, cx))
                    .ok();
            })
            .detach();
            pending = false;
        }
        let always = pending
            .then(|| self.always_from(header, drafts || in_bin(mail), cx))
            .flatten();
        // A strip only where the images are not as usual: hidden (by Settings or ⋯ Hide
        // images), or shown against Settings, with the way back. Never with the privacy
        // strip, which comes first and is the only one.
        let switch =
            !sources.is_empty() && !pending && (!shown || shown != self.settings.reader_images);
        div()
            // The message's text, block by block (`block`), for a screen reader.
            .id(("message-text", base))
            .role(gpui::Role::Group)
            .aria_label(t!("reading-print-message"))
            .flex()
            .flex_col()
            .gap(dp(12.))
            .text_size(dp(self.settings.reader_text.metrics().0))
            .line_height(dp(self.settings.reader_text.metrics().1))
            .text_color(t.text2)
            .when(switch, |d| {
                let thread = thread.to_string();
                // The other way for this conversation; back to Settings' way, nothing kept.
                let flip = cx.listener(move |this, _, _, cx| {
                    // Not a click on a draft's text, which would open it.
                    cx.stop_propagation();
                    this.flip_reader_images(thread.clone(), cx)
                });
                d.child(if shown {
                    images_on(t, ("hide-images", base), flip, cx)
                } else {
                    images_off(t, ("show-images", base), flip, cx)
                })
            })
            .when(pending, |d| {
                d.child(images_hidden(
                    t,
                    ("load-images", base),
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.load_images(sources.clone(), cx)
                    }),
                    always,
                    cx,
                ))
            })
            .children(blocks.iter().enumerate().map(|(i, block)| {
                self.block(t, block, base + i, selectable, account, &allowed, shown, cx)
            }))
    }

    /// Where text laid out as `layout` is drawn, as block `id` of `selectable`: pressing
    /// on it starts a selection there, dragging carries it across blocks (`selection.rs`),
    /// Shift extends it.
    pub(super) fn select_on_press(
        &self,
        id: usize,
        layout: gpui::TextLayout,
        selectable: &super::selection::Selectable,
        cx: &Context<Self>,
    ) -> Div {
        selectable.layouts.borrow_mut().push((id, layout.clone()));
        let place = selectable.place.clone();
        let (right, menu_place) = (layout.clone(), place.clone());
        div()
            .cursor(gpui::CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    let offset = layout
                        .index_for_position(event.position)
                        .unwrap_or_else(|nearest| nearest);
                    // A double-click picks the word there, a triple-click the whole block
                    // (all of the subject, or a paragraph), as macOS text does.
                    if event.click_count >= 2 {
                        let text = layout.text();
                        let range = if event.click_count == 2 {
                            super::selection::word_at(&text, offset)
                        } else {
                            0..text.len()
                        };
                        this.select_range(place.clone(), id, range, cx);
                        return;
                    }
                    let point = super::selection::Point { block: id, offset };
                    this.select_from(place.clone(), point, event.modifiers.shift, cx);
                }),
            )
            // Right-click: a menu with Copy, for what is picked (or the word there).
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    let offset = right
                        .index_for_position(event.position)
                        .unwrap_or_else(|nearest| nearest);
                    let at = (from_screen(event.position.x), from_screen(event.position.y));
                    let text = right.text();
                    this.copy_menu_at(menu_place.clone(), id, &text, offset, at, window, cx);
                    cx.stop_propagation();
                }),
            )
    }

    /// Notes the link under the pointer in text block `id` of `place` (`None`: none there).
    fn peek_link(
        &mut self,
        place: &super::selection::Place,
        id: usize,
        link: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let ours =
            |(at, block, _): &(super::selection::Place, usize, String)| at == place && *block == id;
        let next = match link {
            Some(link) => Some((place.clone(), id, link.to_string())),
            // Only its own block takes it away: the next block may have set its link first.
            None if self.link_peek.as_ref().is_some_and(ours) => None,
            None => return,
        };
        if self.link_peek != next {
            self.link_peek = next;
            cx.notify();
        }
    }

    /// The link under the pointer in `place`, while there is one.
    pub(super) fn peeked_link(&self, place: &super::selection::Place) -> Option<&str> {
        let (at, _, link) = self.link_peek.as_ref()?;
        (at == place).then_some(link.as_str())
    }

    /// One block of a message. `images`: whether its images may be drawn (`message_body`).
    #[allow(clippy::too_many_arguments)]
    fn block(
        &self,
        t: &Theme,
        block: &Block,
        id: usize,
        selectable: &super::selection::Selectable,
        account: &str,
        allowed: &Option<std::rc::Rc<super::scam_card::LinkCheck>>,
        images: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // What a screen reader is told the block is: its text, a heading under the
        // subject's level 1, or a paragraph whose links follow its text (`spoken`).
        let words: SharedString = block.text.clone().into();
        let heading = match block.kind {
            Kind::Heading(level) => Some(usize::from(level).clamp(1, 5) + 1),
            _ => None,
        };
        // A list item's text after its marker ("1.", "•"), as it is drawn.
        let said: SharedString = match &block.kind {
            Kind::Item { marker, .. } if listening() => format!("{marker} {words}").into(),
            _ => words.clone(),
        };
        let text = |color: Hsla| {
            let highlights: Vec<_> = block
                .spans
                .iter()
                .map(|span| {
                    let style = HighlightStyle {
                        font_weight: span.bold.then_some(FontWeight::SEMIBOLD),
                        font_style: span.italic.then_some(FontStyle::Italic),
                        color: span
                            .link
                            .is_some()
                            .then_some(t.violet)
                            .or(span.bold.then_some(color)),
                        background_color: span.code.then_some(t.hover),
                        underline: span.link.is_some().then(|| gpui::UnderlineStyle {
                            thickness: px(1.),
                            color: Some(t.violet.opacity(0.5)),
                            wavy: false,
                        }),
                        ..Default::default()
                    };
                    (span.range.clone(), style)
                })
                .collect();
            // What the search found, lit as in the list (`finder::found_ranges`).
            let found: &[String] = if self.mailbox.base() == View::Search {
                &self.search_words
            } else {
                &[]
            };
            let lit = super::finder::found_ranges(&block.text, found);
            let mark = (!lit.is_empty() && self.found_scroll.get()).then(|| self.found_mark(0.));
            let highlights = lit.into_iter().fold(highlights, |lit, range| {
                super::selection::with_selection(lit, Some(range), t.amber.opacity(0.4))
            });
            // What the find bar found, and the one it takes the reader to.
            let finding = self.finding.borrow().clone();
            let at = finding.as_ref().and_then(|f| f.in_block(id));
            let highlights = match &finding {
                Some(f) => {
                    let found = f.marked_in(id, &block.text);
                    super::selection::with_found(highlights, &found, |range, mut style| {
                        let here = at.as_ref() == Some(range);
                        style.background_color = Some(t.amber.opacity(if here { 1. } else { 0.4 }));
                        // On the solid amber, ink that reads on it in either theme.
                        if here {
                            style.color = Some(c(0x111111, 1.));
                        }
                        style
                    })
                }
                None => highlights,
            };
            // The selection (see `selection.rs`), over the spans.
            let selected = self
                .selection_in(&selectable.place)
                .and_then(|s| s.in_block(id, block.text.len()));
            let highlights =
                super::selection::with_selection(highlights, selected, t.violet.opacity(0.3));
            let styled = StyledText::new(words.clone()).with_highlights(highlights);
            let layout = styled.layout().clone();
            // After the text, which has to be laid out first.
            let found_here = finding
                .zip(at)
                .and_then(|(f, at)| f.mark(super::find_bar::Spot::Text(layout.clone(), at.start)));
            let links: Vec<(std::ops::Range<usize>, String)> = block
                .spans
                .iter()
                .filter_map(|span| Some((span.range.clone(), span.link.clone()?)))
                .collect();
            // Each link's text, for the warning when it shows one site and opens another.
            let texts: Vec<String> = links
                .iter()
                .map(|(range, _)| super::scam_card::whole_link(block, range))
                .collect();
            let spoken_links = if !links.is_empty() && listening() {
                spoken(std::slice::from_ref(block))
            } else {
                Vec::new()
            };
            let block = self
                .select_on_press(id, layout.clone(), selectable, cx)
                .relative()
                .children(mark);
            if links.is_empty() {
                // A paragraph's text, or a heading with its level.
                let block = block.id(("text-block", id));
                let block = match heading {
                    Some(level) => block
                        .role(gpui::Role::Heading)
                        .aria_level(level)
                        .aria_label(words.clone()),
                    None => block.role(gpui::Role::Label).aria_value(said.clone()),
                };
                return block.child(styled).children(found_here).into_any_element();
            }
            // Links open in the system browser; only http, https and mailto get this far.
            let (ranges, urls): (Vec<_>, Vec<_>) = links.iter().cloned().unzip();
            let account = account.to_string();
            let allowed = allowed.clone();
            // Each link is a stop for the keyboard of its own (`reader_keys`), which Return
            // follows as a click does; a screen reader then has the stops as its links.
            let stops = self.stops_now.borrow().clone();
            let link_stops: Vec<AnyElement> = stops
                .as_ref()
                .map(|stops| {
                    links
                        .iter()
                        .enumerate()
                        .map(|(k, (range, link))| {
                            let label = words
                                .get(range.clone())
                                .map(str::trim)
                                .filter(|l| !l.is_empty())
                                .unwrap_or(link.as_str());
                            let label: String = label.chars().take(300).collect();
                            let (link, account) = (link.clone(), account.clone());
                            let shown = texts.get(k).cloned().unwrap_or_default();
                            super::reader_keys::link_stop(
                                stops,
                                gpui::ElementId::NamedChild(
                                    Arc::new(("link", id).into()),
                                    k.to_string().into(),
                                ),
                                label.into(),
                                range.clone(),
                                layout.clone(),
                                {
                                    let allowed = allowed.clone();
                                    std::rc::Rc::new(move |window, cx| {
                                        let allowed = allowed.as_deref();
                                        open_mail_link(&link, &shown, allowed, &account, window, cx)
                                    })
                                },
                                t.violet,
                                cx,
                            )
                            .into_any_element()
                        })
                        .collect()
                })
                .unwrap_or_default();
            let inner = gpui::InteractiveText::new(("link-text", id), styled).on_click(
                ranges,
                move |index, window, cx| {
                    let allowed = allowed.as_deref();
                    open_mail_link(&urls[index], &texts[index], allowed, &account, window, cx)
                },
            );
            // Where the link under the pointer goes, shown at the foot of the pane.
            let place = selectable.place.clone();
            // Its text is the `InteractiveText`'s node; its links follow it, saying where
            // they go (the reader's own text opens them).
            let links_only: Vec<Spoken> = spoken_links
                .into_iter()
                .filter(|piece| piece.role == gpui::Role::Link && link_stops.is_empty())
                .collect();
            block
                .id(("link-block", id))
                .map(|d| match heading {
                    Some(level) => d
                        .role(gpui::Role::Heading)
                        .aria_level(level)
                        .aria_label(words.clone()),
                    None => d.role(gpui::Role::Paragraph),
                })
                .a11y_synthetic_children(move |builder| speak(builder, &links_only))
                .on_mouse_move(cx.listener({
                    let place = place.clone();
                    move |this, event: &gpui::MouseMoveEvent, _, cx| {
                        let at = layout.index_for_position(event.position).ok();
                        let link =
                            at.and_then(|at| links.iter().find(|(range, _)| range.contains(&at)));
                        this.peek_link(&place, id, link.map(|(_, link)| link.as_str()), cx);
                    }
                }))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if !*hovered {
                        this.peek_link(&place, id, None, cx);
                    }
                }))
                .child(inner)
                .children(link_stops)
                .children(found_here)
                .into_any_element()
        };

        let element: AnyElement = match &block.kind {
            Kind::Paragraph => div().child(text(t.text)).into_any_element(),
            Kind::Heading(level) => {
                let size = match level {
                    1 => 24.,
                    2 => 20.,
                    _ => 17.,
                };
                div()
                    .pt(dp(6.))
                    .text_size(dp(size))
                    .line_height(dp(size * 1.35))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .child(text(t.text))
                    .into_any_element()
            }
            Kind::Item { marker, depth } => div()
                .flex()
                .gap(dp(10.))
                .pl(dp(4. + 20. * *depth as f32))
                .child(
                    div()
                        .flex_none()
                        .min_w(dp(14.))
                        .text_color(t.text3)
                        .child(marker.clone()),
                )
                .child(div().flex_1().min_w(dp(0.)).child(text(t.text)))
                .into_any_element(),
            Kind::Code => div()
                .px(dp(14.))
                .py(dp(10.))
                .rounded(dp(10.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .font_family(crate::theme::MONO)
                .text_size(dp(12.5))
                .line_height(dp(20.))
                .child(text(t.text))
                .into_any_element(),
            Kind::Rule => div().h(dp(1.)).my(dp(6.)).bg(t.border).into_any_element(),
            Kind::Image {
                src,
                alt,
                width,
                height,
            } => match self.images.get(src).filter(|_| images) {
                // At the size the mail gave it (a signature's icons are small), else its
                // own; never wider than the column.
                Some(image) => {
                    let mut picture = gpui::img(image.clone()).max_w(dp(560.)).rounded(dp(10.));
                    if let Some(width) = width {
                        picture = picture.w(dp(*width as f32));
                    }
                    if let Some(height) = height {
                        picture = picture.h(dp(*height as f32));
                    }
                    let menu = std::rc::Rc::new({
                        let (src, alt) = (src.clone(), alt.clone());
                        let account = Some(account.to_string()).filter(|id| !id.is_empty());
                        move |this: &mut Self,
                              at: gpui::Point<gpui::Pixels>,
                              window: &mut Window,
                              cx: &mut Context<Self>| {
                            let image = super::image_menu::MailImage {
                                src: src.clone(),
                                alt: alt.clone(),
                                account: account.clone(),
                                window: window.window_handle(),
                            };
                            this.open_image_menu(image, at, window, cx);
                        }
                    });
                    let (right, press, key, show) =
                        (menu.clone(), menu.clone(), menu.clone(), menu);
                    // Where it is drawn: a menu opened without the pointer goes under it.
                    let drawn = std::rc::Rc::new(std::cell::Cell::new(gpui::Point::default()));
                    let (noted, key_at, show_at) = (drawn.clone(), drawn.clone(), drawn);
                    // A picture, named by its description when it has one. Its menu opens
                    // with a right-click, and from the keyboard as one of the reader's stops.
                    let picture = div()
                        .id(("image-block", id))
                        .role(gpui::Role::Image)
                        .when(!alt.trim().is_empty(), |d| {
                            d.aria_label(alt.trim().to_string())
                        })
                        .reader_stop(self.key_stop(("image-block", id), cx), 10., t.violet)
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                                right(this, event.position, window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .on_click(
                            cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                                // Return or Space; a plain click does nothing.
                                if let gpui::ClickEvent::Keyboard(_) = event {
                                    press(this, event.position(), window, cx);
                                }
                            }),
                        )
                        // Shift+F10 or the Menu key on it.
                        .on_action(cx.listener(
                            move |this, _: &super::keyboard_menus::ContextMenu, window, cx| {
                                key(this, key_at.get(), window, cx);
                            },
                        ))
                        .relative()
                        .min_w(dp(0.))
                        .child(picture)
                        .child(
                            gpui::canvas(
                                move |bounds, _, _| noted.set(bounds.bottom_left()),
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        );
                    let picture = super::keyboard_menus::on_show_menu(
                        picture,
                        cx,
                        move |this, window, cx| show(this, show_at.get(), window, cx),
                    );
                    // No wider than the picture, so only the picture itself has the menu.
                    div().flex().child(picture).into_any_element()
                }
                // Not loaded (held back, on its way or failed): nothing, unless it has
                // words of its own. The strip above says the images are held back.
                None if alt.trim().is_empty() => div().into_any_element(),
                // A long description wraps in the column, under itself, beside the icon
                // (set on its first line).
                None => div()
                    .id(("image-block", id))
                    .role(gpui::Role::Image)
                    .aria_label(alt.trim().to_string())
                    .flex()
                    .items_start()
                    .gap(dp(8.))
                    .text_size(dp(13.))
                    .line_height(dp(18.))
                    .text_color(t.text3)
                    .child(
                        div()
                            .flex_none()
                            .mt(dp(1.5))
                            .child(icon("image", 15., t.text3)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .child(t!("reading-image-alt", alt = alt)),
                    )
                    .into_any_element(),
            },
        };
        // Quoted text gets a bar on the left, one step per nesting level.
        if block.quote > 0 {
            div()
                .ml(dp(14. * (block.quote.min(4) - 1) as f32))
                .pl(dp(14.))
                .border_l_2()
                .border_color(t.border_strong)
                .text_color(t.text3)
                .child(element)
                .into_any_element()
        } else {
            element
        }
    }

    fn brief(&self, t: &Theme, m: &Mail) -> impl IntoElement {
        let todo = |text: &str, due: &str| {
            div()
                .flex()
                .items_center()
                .gap(dp(10.))
                .child(
                    div()
                        .size(dp(16.))
                        .flex_none()
                        .rounded(dp(5.))
                        .border_1()
                        .border_color(t.border_strong),
                )
                .child(div().flex_1().child(text.to_string()))
                .child(mono(due.to_string(), t.amber))
        };
        help_frame(
            t,
            div()
                .flex()
                .flex_col()
                .gap(dp(12.))
                // However narrow the card: the count gives way first (cut short), then the
                // keys go under the title, so nothing leaves the card.
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(dp(8.))
                        .child(
                            // Never narrower than the sparkle and the title: below that the
                            // keys go under it rather than over it.
                            div()
                                .flex()
                                .flex_1()
                                .items_center()
                                .gap(dp(8.))
                                .child(div().flex_none().child(icon("sparkles", 16., t.mint)))
                                .child(
                                    div()
                                        .flex_none()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(t!("reading-brief")),
                                )
                                .child(
                                    meta(
                                        match m.thread.as_deref().map(str::parse::<u64>) {
                                            Some(Ok(n)) => t!("reading-brief-from", n = n),
                                            Some(Err(_)) => t!(
                                                "reading-brief-from",
                                                n = m.thread.as_deref().unwrap_or_default()
                                            ),
                                            None => t!("reading-brief-from", n = 1),
                                        },
                                        t.text3,
                                    )
                                    .flex_1()
                                    .min_w_0()
                                    .truncate(),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .gap(dp(8.))
                                .child(kbd(t, "⌘"))
                                .child(kbd(t, "J")),
                        ),
                )
                // At the reader's text size, as the email under it is.
                .child(
                    div()
                        .text_size(dp(self.settings.reader_text.metrics().0))
                        .line_height(dp(self.settings.reader_text.metrics().1))
                        .text_color(t.text2)
                        .child(m.brief.clone()),
                )
                .when(m.rich, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(dp(8.))
                            .child(todo("Confirm pricing tiers on slide 14", "Fri"))
                            .child(todo("Sign off on the press embargo date", "Fri")),
                    )
                }),
        )
    }

    /// A message folded to one line, as in a thread: avatar, sender, the start of its text,
    /// a paperclip when files are attached to it (`files`) and its time. Mail text, sized as
    /// the list's rows are; `column` is the width it has.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn folded_line(
        &self,
        t: &Theme,
        column: f32,
        face: AnyElement,
        name: AnyElement,
        name_chars: usize,
        snippet: &str,
        files: Attached,
        when: &str,
        turn: f32,
        chip: Option<Div>,
    ) -> Div {
        // As the list's rows: the mail text size is for the emails' own text.
        let row_text = super::list::RowText::of(crate::settings::TextSize::Default);
        let chip_shown = chip.is_some();
        div()
            .flex()
            .items_center()
            .gap(dp(12.))
            .py(dp(self.look.density.space(FOLD_LINE_PAD)))
            .text_size(dp(row_text.size))
            .line_height(dp(row_text.line))
            .border_t_1()
            .border_color(t.border)
            // As large as an open message's, so the names line up.
            .child(face)
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text2)
                    .child(name),
            )
            .children(chip.map(|chip| chip.ml(dp(-4.))))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_color(t.text3)
                    // Cut by characters to what the column leaves beside the name, the
                    // paperclip and the time, so it ends with an ellipsis rather than
                    // mid-letter.
                    .child(short(snippet, {
                        let scale = row_text.size / 13.;
                        let taken = 8. * scale * name_chars as f32
                            + 7.5 * when.chars().count() as f32
                            + if files.any() {
                                files.glyphs() * (MESSAGE_CLIP + ATTACHED_GAP) - ATTACHED_GAP + 12.
                            } else {
                                0.
                            }
                            + if chip_shown { 80. } else { 0. };
                        ((column - 160. - taken) / (7. * scale)).clamp(8., 110.) as usize
                    })),
            )
            .when(files.any(), |d| d.child(message_clip(t.faint, files)))
            .child(mono(when.to_string(), t.faint))
            .child(fold_arrow(turn, t.faint))
    }

    /// How far a message's arrow has turned: 0 folded, 1 open, and in between while it
    /// opens or folds, on the same curve (`fold_block`).
    pub(super) fn fold_turn(&self, key: &(ThreadKey, usize), open: bool) -> f32 {
        let folds = self.folds.borrow();
        match folds.get(key).filter(|f| !f.done) {
            Some(fold) => {
                let eased =
                    ease_in_out((fold.start.elapsed().as_secs_f32() / FOLD_TIME).clamp(0., 1.));
                if fold.closing { 1. - eased } else { eased }
            }
            None if open => 1.,
            None => 0.,
        }
    }

    /// Done, Delete and Snooze (as words unless `narrow`): the reading toolbar's first
    /// actions, for the open thread or the picked ones. In Drafts only Discard: the others
    /// are for mail received.
    pub(super) fn first_actions(
        &self,
        d: Div,
        t: &Theme,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let targets = self.targets();
        // Where Done would not archive, it says what it does (`done_instead`); E does it
        // too, unless it moves threads already out of the inbox.
        let (icon, word, tip, key) = match self.done_instead(&targets) {
            Some((icon, word)) => {
                let key = if self.back_to_inbox(&targets) {
                    SharedString::default()
                } else {
                    crate::shortcuts::label("mark-done")
                };
                (icon, word.clone(), word, key)
            }
            None => (
                "done",
                self.done_said(),
                t!("reading-mark-done"),
                crate::shortcuts::label("mark-done"),
            ),
        };
        let drafts = self.in_drafts();
        d.when(!drafts, |d| {
            d.child(
                action_button_moving(t, icon, &word, !narrow, self.icon_moves.of(Act::Done))
                    .id("mark-done")
                    .accessibility_id("reader-mark-done")
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, tip, key)
                    .on_click(cx.listener(|this, _, _, cx| this.press_done(cx))),
            )
        })
        .child({
            // In Drafts it deletes the draft itself (`sync`), and says so.
            let trash = if drafts {
                "reading-discard-draft"
            } else {
                "reading-move-to-trash"
            };
            let motion = self.icon_moves.of(Act::Trash);
            action_button_moving(t, "trash", &trash_word(drafts), !narrow, motion)
                .id("trash")
                .accessibility_id("reader-trash")
                .press(t)
                .role(gpui::Role::Button)
                .labelled_tip(
                    t.dark,
                    crate::i18n::lookup(trash, None),
                    crate::shortcuts::label("trash"),
                )
                .on_click(cx.listener(|this, _, _, cx| this.trash(cx)))
        })
        .when(!drafts, |d| {
            d.child({
                // Where the Snooze menu drops from, also when opened with H.
                let anchor = self.snooze_anchor.clone();
                let motion = targets
                    .iter()
                    .filter_map(|&row| self.mails.get(row))
                    .find_map(|mail| self.icon_moves.on(Act::Snooze, &self.thread_key(mail)));
                action_button_moving(t, "clock", &t!("reading-snooze"), !narrow, motion)
                    .id("snooze")
                    .accessibility_id("reader-snooze")
                    .relative()
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(
                        t.dark,
                        t!("reading-snooze"),
                        crate::shortcuts::label("snooze"),
                    )
                    .child(
                        gpui::canvas(
                            move |bounds, _, _| {
                                anchor.set(Some(gpui::point(
                                    bounds.left(),
                                    bounds.bottom() + to_screen(6.),
                                )))
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_snooze(this.snooze_anchor.get(), window, cx)
                    }))
            })
        })
    }

    /// Reply, Reply all and Forward on the reading toolbar, after a line: the open
    /// conversation's latest message, as their keys do (`ToolbarWords`).
    fn answers(&self, d: Div, t: &Theme, cx: &mut Context<Self>) -> Div {
        d.child(toolbar_rule(t, 9., 9.))
            .children(ANSWERS.into_iter().map(|(name, shortcut, kind)| {
                let word = answer_word(kind);
                action_button(t, name, &word, true)
                    .id(SharedString::from(format!("toolbar-{name}")))
                    .accessibility_id(SharedString::from(format!("reader-{name}")))
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, word, crate::shortcuts::label(shortcut))
                    .on_click(cx.listener(move |this, _, _, cx| this.open_compose(kind, cx)))
            }))
    }

    /// The word of the button for the labels of the open thread or the picked ones, where they
    /// have labels beside their folders.
    pub(super) fn label_word(&self) -> Option<SharedString> {
        (!self.targets_in_folders()).then(|| menus::label_menu_words(self.targets_keep_tags()))
    }

    /// Which of the reading toolbar's buttons have their words in a pane `pane_w` wide.
    pub(super) fn toolbar_words(&self, pane_w: f32, cx: &App) -> ToolbarWords {
        let drafts = self.in_drafts();
        let first = worded_toolbar(drafts, &self.done_word(), cx)
            + if self.quick_button() { 32. } else { 0. }
            + if self.asks() { 32. } else { 0. };
        let wanted = self.look.worded_buttons && !drafts && !self.in_scheduled();
        let answers = first + worded_answers(cx);
        ToolbarWords {
            first: pane_w >= first,
            answers: wanted && pane_w >= answers,
            last: wanted && pane_w >= answers + worded_last(self.label_word(), cx),
        }
    }

    /// Mark as read or unread, Star (lit when `starred`), Label, Move to, quick actions (once there is one)
    /// and More: the reading toolbar's icons on its right, for the open thread or the picked ones. No
    /// Label where they are in folders. The first four with their words when `worded`.
    pub(super) fn last_actions(
        &self,
        d: Div,
        t: &Theme,
        starred: bool,
        worded: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        // Mark as unread for what is read (an open conversation, nearly always), else Mark as
        // read; for several, as `toggle_unread` does to them.
        let unread = if self.picked.len() >= 2 {
            self.targets().iter().all(|i| self.mails[*i].unread)
        } else {
            self.mails.get(self.selected).is_some_and(|m| m.unread)
        };
        let (read_icon, read_key, read_word) = if unread {
            (
                "mail-open",
                "actions-menu-mark-read",
                t!("reading-word-read"),
            )
        } else {
            (
                "mail-dot",
                "actions-menu-mark-unread",
                t!("reading-word-unread"),
            )
        };
        let button = |name: &str, word: SharedString, motion: Option<Motion>| {
            if worded {
                action_button_moving(t, name, &word, true, motion)
            } else {
                icon_button_moved(t, name, |glyph| with_motion(glyph, motion))
            }
        };
        let star_moves = (self.targets().iter())
            .filter_map(|&row| self.mails.get(row))
            .find_map(|mail| self.icon_moves.on(Act::Star, &self.thread_key(mail)));
        let star = if starred {
            "reading-remove-star"
        } else {
            "reading-star"
        };
        d.when(!self.in_scheduled() && !self.in_drafts(), |d| {
            d.child(
                button(read_icon, read_word, None)
                    .id("toggle-read")
                    .accessibility_id("reader-toggle-read")
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(
                        t.dark,
                        crate::i18n::lookup(read_key, None),
                        crate::shortcuts::label("mark-unread"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_unread(cx))),
            )
        })
        .child(
            button(
                crate::flags::icon(if starred { "star-fill" } else { "star" }),
                t!("reading-star"),
                star_moves,
            )
            .id("star")
            .accessibility_id("reader-star")
            .press(t)
            .role(gpui::Role::Button)
            .labelled_tip(
                t.dark,
                crate::i18n::lookup(star, None),
                crate::shortcuts::label("toggle-star"),
            )
            .when(starred, |d| d.bg(t.selected))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_star(cx))),
        )
        .when(!self.targets_in_folders(), |d| {
            d.child(
                button(
                    "tag",
                    menus::label_menu_words(self.targets_keep_tags()),
                    None,
                )
                .id("label")
                .accessibility_id("reader-label")
                .aria_expanded(self.menu == Some(Menu::Labels))
                .relative()
                .child(menus::anchor_for(&self.menu_anchors, Menu::Labels))
                .press(t)
                .role(gpui::Role::Button)
                .labelled_tip(
                    t.dark,
                    menus::label_menu_words(self.targets_keep_tags()),
                    crate::shortcuts::label("label"),
                )
                .when(self.menu == Some(Menu::Labels), |d| d.bg(t.selected))
                .on_click(
                    cx.listener(|this, _, window, cx| this.toggle_menu(Menu::Labels, window, cx)),
                ),
            )
        })
        .child(
            button("folder-input", t!("reading-word-move"), None)
                .id("move-to")
                .accessibility_id("reader-move-to")
                .aria_expanded(self.menu == Some(Menu::MoveTo))
                .relative()
                .child(menus::anchor_for(&self.menu_anchors, Menu::MoveTo))
                .press(t)
                .role(gpui::Role::Button)
                .labelled_tip(
                    t.dark,
                    t!("reading-move-to"),
                    crate::shortcuts::label("move-to"),
                )
                .on_click(
                    cx.listener(|this, _, window, cx| this.toggle_menu(Menu::MoveTo, window, cx)),
                ),
        )
        .when(self.quick_button(), |d| {
            d.child(
                icon_button(t, "zap")
                    .id("quick-actions")
                    .accessibility_id("reader-quick-actions")
                    .aria_expanded(self.menu == Some(Menu::Quick))
                    .relative()
                    .child(menus::anchor_for(&self.menu_anchors, Menu::Quick))
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("settings-quick-actions"), "")
                    .when(self.menu == Some(Menu::Quick), |d| d.bg(t.selected))
                    .on_click(
                        cx.listener(|this, _, window, cx| {
                            this.toggle_menu(Menu::Quick, window, cx)
                        }),
                    ),
            )
        })
        // Several drafts picked: it would have nothing in it.
        .when(!(self.in_drafts() && self.picked.len() >= 2), |d| {
            d.child(
                icon_button(t, "more")
                    .id("more")
                    .accessibility_id("reader-more")
                    .aria_expanded(self.menu == Some(Menu::More))
                    .relative()
                    .child(menus::anchor_for(&self.menu_anchors, Menu::More))
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("reading-more-actions"), "")
                    .when(self.menu == Some(Menu::More), |d| d.bg(t.selected))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.toggle_menu(Menu::More, window, cx)),
                    ),
            )
        })
    }

    pub(super) fn reading(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let m = &self.mails[self.selected];
        // The subject is broken into lines by hand (see `balance_title`), for the width the
        // reader gives it.
        let pane_w = self.reader_w();
        // Done, Delete and Snooze have their words (a narrow pane keeps every action but
        // drops them); replying is each message's own (its header's buttons, R, A and F). A narrow
        // pane also drops the previous and next arrows (the list, J and K do that too). Show
        // original is in More actions (and V).
        let words = self.toolbar_words(pane_w, cx);
        let narrow = !words.first;
        // Edit draft leaves no room for Ask in the narrowest pane; its keys still open it.
        let ask_fits = self.mailbox.base() != View::Drafts || pane_w >= list::READER_MIN + 32.;
        let stops = self.stops();
        let pos = self.cursor_in(&stops).unwrap_or(0) + 1;
        let is_draft = self.mailbox.base() == View::Drafts && !self.is_demo();
        let scheduled = self.in_scheduled() && self.open_waiting().is_some();
        let original = self.original_on();
        let thread = self.original_thread(m);
        // Full view keeps every column narrow; the reader keeps its lines a comfortable
        // length in any pane (an email in its own formatting takes the pane's width).
        let widest = if self.focus_restore.is_some() {
            Some(FULL_VIEW_WIDEST)
        } else {
            (!original).then_some(READER_WIDEST)
        };
        let column = widest.map_or(pane_w, |widest| pane_w.min(widest));
        let viewport = self.frame.map_or((0., 0.), |f| {
            (from_screen(f.size.width), from_screen(f.size.height))
        });
        // Until the message has been fetched we cannot know whether it has an original
        // (HTML) version, so show a loader, not the reader view that would flash by first.
        let loading = self.original && !m.loaded;

        // The text blocks drawn this time, for selecting (`selection.rs`).
        self.reader_layouts.borrow_mut().clear();
        let selectable = super::selection::Selectable {
            place: super::selection::Place::Main(self.thread_key(m)),
            layouts: self.reader_layouts.clone(),
        };
        let mut conversation = Conversation {
            finding: None,
            stops: &self.reader_stops,
            mail: m,
            emails: original.then_some((&self.mail_views, thread.as_str())),
            selectable: &selectable,
            column,
            widest,
            lead: self.pane_lead(),
            fold_lead: &self.fold_lead,
            scrolling: self.reader_scrolled.moving() && !self.mail_views.selecting(),
            to_latest: (&self.reader_scroll, &self.reader_to_latest),
            written: self.draft_written(m),
        };
        let find = self.find.as_ref().map(|(bar, _)| bar);
        conversation.finding = find.and_then(|bar| self.find_in(bar, &conversation, cx));
        // A reply to an earlier message is written under it, in the conversation, its
        // rows as far in as the messages' text (`reply_place`).
        let reply = self.reply_place(m).map(|place| {
            // Across the column: the reader's messages are inset from it, the original
            // view's run across it already.
            let (side, out) = if original {
                (ORIGINAL_SIDE, 0.)
            } else {
                (READER_SIDE, READER_SIDE)
            };
            let view = self.compose_view(t, viewport, Some((column, side)), true, cx);
            (place, div().mx(dp(-out)).child(view).into_any_element())
        });
        let inline = reply.is_some();
        // Over the conversation: a new sender's Accept and Block. Over its latest message's
        // text: what the writing help says of it all, and its images held back.
        let mut under = Vec::new();
        let mut over = Vec::new();
        if self.in_screener() {
            under.push(self.screener_card(t, m, cx).into_any_element());
        }
        // The writing help's card, in either view, in the place of the sample's Brief.
        match self.ai_card_view(t, m, None, &selectable, cx) {
            Some(card) => over.push(card),
            None if self.brief_shown && !m.brief.is_empty() => {
                over.push(self.brief(t, m).into_any_element());
            }
            None => {}
        }
        // In its own formatting, with remote images held back: the button that loads them
        // for this conversation (the next one starts held back again), and the ones that
        // load its newest held message's sender's from now on. Those of senders whose
        // images always load are in already.
        let unlisted = self.in_drafts() || in_bin(m);
        let held = (original && !self.original_images)
            .then(|| {
                first_held(m, |header| {
                    sender_trusted(&self.settings.images_from, header, unlisted)
                })
            })
            .flatten();
        if let Some(header) = held {
            over.push(
                images_hidden(
                    t,
                    "load-original-images",
                    cx.listener(|this, _, _, cx| {
                        this.original_images = true;
                        cx.notify();
                    }),
                    self.always_from(header, unlisted, cx),
                    cx,
                )
                .into_any_element(),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .bg(t.surface)
            .relative()
            .child(self.selection_watch(
                self.reader_layouts.clone(),
                self.reader_scroll.clone(),
                cx,
            ))
            // While a panel slides, the email keeps one width and the extra is cut off here.
            .overflow_hidden()
            // Toolbar
            .child(
                toolbar(t)
                    // Under the list, whose bar is the one the window's buttons are on.
                    .when(self.below() && self.list_open, |d| {
                        d.pr(dp(LIST_RIGHT - 7.))
                    })
                    .child({
                        // No split: back to the list it replaced (Esc). `what` is a
                        // message key.
                        let (glyph, what, keys) = if self.no_split() {
                            ("back", "reading-back-to-list", "esc".into())
                        } else {
                            (
                                "list",
                                "reading-toggle-list",
                                crate::shortcuts::label("toggle-list"),
                            )
                        };
                        icon_button(t, glyph)
                            .id("toggle-list")
                            .accessibility_id("reader-toggle-list")
                            .press(t)
                            .role(gpui::Role::Button)
                            .labelled_tip(t.dark, crate::i18n::lookup(what, None), keys)
                            .when(!self.list_open && !self.no_split(), |d| d.bg(t.selected))
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_list(cx)))
                    })
                    // A message waiting to be sent: what can be done to it, and no more.
                    .when(scheduled, |d| self.scheduled_actions(d, t, pane_w, cx))
                    .when(!scheduled, |d| {
                        d.when(is_draft, |d| {
                            d.child(div().w(dp(6.)))
                                .child(crate::ui::glow(
                                    button(t, ButtonKind::Primary, &t!("reading-edit-draft"), None)
                                        .id("edit-draft")
                                        .accessibility_id("reader-edit-draft")
                                        .a11y_button(t!("reading-edit-draft"))
                                        .aria_description(t!("reading-edit-draft-tip"))
                                        .press_soft()
                                        .tooltip(tip(t.dark, t!("reading-edit-draft-tip"), ""))
                                        .on_hover(|hovered: &bool, window, _| {
                                            crate::ui::glow_hovered("edit-draft", *hovered, window)
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open_draft(this.selected, false, cx)
                                        })),
                                    "edit-draft",
                                    false,
                                ))
                                // As far from the line after it as from the glyph before it: that
                                // is the icon's 7 and the glyph's inset, then 6; the line itself
                                // starts `toolbar_rule`'s margin (with 7 before) further on.
                                .child(
                                    div().w(dp(7. + GLYPH_INSET + 6.
                                        - (LIST_RIGHT - 7. - 2. - GLYPH_INSET))),
                                )
                        })
                        .child(toolbar_rule(t, 7., if narrow { 7. } else { 9. }))
                        .map(|d| self.first_actions(d, t, narrow, cx))
                        .when(words.answers, |d| self.answers(d, t, cx))
                        .child(div().flex_1())
                        .map(|d| self.last_actions(d, t, m.starred, words.last, cx))
                        // The previous and next thread (also J and K, and the list).
                        .when(!narrow, |d| {
                            d.child(toolbar_rule(t, 7., 7.))
                                .child(
                                    icon_button(t, "up")
                                        .id("prev")
                                        .accessibility_id("reader-prev")
                                        .press(t)
                                        .role(gpui::Role::Button)
                                        .labelled_tip(
                                            t.dark,
                                            t!("reading-previous-thread"),
                                            crate::shortcuts::label("prev"),
                                        )
                                        .when(pos <= 1, |d| d.opacity(0.4))
                                        .aria_disabled(pos <= 1)
                                        .on_click(cx.listener(|this, _, _, cx| this.step(-1, cx))),
                                )
                                .child(
                                    icon_button(t, "down")
                                        .id("next")
                                        .accessibility_id("reader-next")
                                        .press(t)
                                        .role(gpui::Role::Button)
                                        .labelled_tip(
                                            t.dark,
                                            t!("reading-next-thread"),
                                            crate::shortcuts::label("next"),
                                        )
                                        .when(pos >= stops.slots.len(), |d| d.opacity(0.4))
                                        .aria_disabled(pos >= stops.slots.len())
                                        .on_click(cx.listener(|this, _, _, cx| this.step(1, cx))),
                                )
                        })
                    })
                    .children(self.ask_button(t, cx).filter(|_| ask_fits))
                    // The conversation's actions, for a screen reader.
                    .id("reader-toolbar")
                    .role(gpui::Role::Toolbar)
                    .aria_label(t!("actions-menu-conversation-a11y")),
            )
            // While the message loads, the line the list has while mail is checked.
            .child(self.reader_line.view(t, "reader-loading"))
            .when(
                !self.list_open && !self.list_moving() && self.later_running(),
                |d| {
                    d.children(
                        self.later_heading(t, cx)
                            .map(|h| h.border_b_1().border_color(t.border)),
                    )
                },
            )
            .children(find.map(|bar| super::find_bar::FindBar::view(bar, t, cx)))
            // Conversation (native reader)
            .when(loading, |d| d.child(self.loading_pane(t, m, cx.entity())))
            .when(!loading, |d| {
                d.child(
                    div()
                        .id("conversation")
                        .flex_1()
                        .min_h(dp(0.))
                        // Before the first frame its width is not known.
                        .when(pane_w > 0., |d| d.w(dp(pane_w)))
                        .overflow_y_scroll()
                        .track_scroll(&self.reader_scroll)
                        // A column kept narrow is centred in the pane.
                        .when(widest.is_some(), |d| d.flex().flex_col().items_center())
                        // Clicking the text of a thread counts as opening it: it is marked read.
                        // (Not when it was just marked unread: that stays until you move on.)
                        .when(!is_draft, |d| {
                            d.on_click(cx.listener(|this, _, _, cx| {
                                let id = this.mails.get(this.selected).and_then(|m| m.id.clone());
                                if id.is_none() || this.kept_unread != id {
                                    this.open_selected(cx)
                                }
                            }))
                        })
                        // (A draft's own text opens it in the editor: `edits_on_click`.)
                        .child(self.conversation(t, &conversation, under, over, reply, cx)),
                )
                .child(crate::scrollbars::bar(t, &self.reader_scroll))
            })
            // A reply being written, under the conversation it answers (or in it, under
            // the message it answers: `reply`).
            .when(self.compose_docked(), |d| {
                d.on_mouse_move(
                    cx.listener(move |this, event, _, cx| this.drag_composer(event, viewport, cx)),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.release_composer(cx)),
                )
                // Across the whole pane, its rows as far in as an email's in the original
                // view (in line with its attachments), in the reader too.
                .when(!inline, |d| {
                    d.child(
                        div()
                            .flex_none()
                            .w_full()
                            .when(pane_w > 0., |d| d.w(dp(pane_w)))
                            .child(self.compose_view(
                                t,
                                viewport,
                                Some((pane_w, ORIGINAL_SIDE)),
                                false,
                                cx,
                            )),
                    )
                })
            })
            .children(self.menu_view(t, cx))
            .children({
                let bottom = self.link_peek_bottom();
                self.peeked_link(&selectable.place)
                    .map(|link| link_peek(t, link, bottom))
                    .or_else(|| emails_link_peek(t, &self.mail_views, bottom))
            })
    }

    /// A conversation as the reader draws it, in the main window's reading pane and in a
    /// window of its own alike: the subject and the thread's banners, then its messages,
    /// which fold to their lines and open again (a single message is drawn on its own).
    /// `under` goes under the banners (what only the reading pane shows), `over` between the
    /// latest message's header and its text, and `reply`, a
    /// reply being written, under the message at its place (`reply_place`).
    ///
    /// What can be pressed in it is a stop for the keyboard of the place's (`conv.stops`,
    /// `reader_keys`): Tab walks them.
    pub(super) fn conversation(
        &self,
        t: &Theme,
        conv: &Conversation,
        under: Vec<AnyElement>,
        over: Vec<AnyElement>,
        reply: Option<(ReplyPlace, AnyElement)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let in_pane = matches!(conv.selectable.place, super::selection::Place::Main(_));
        if !in_pane || self.opened_in_pane(conv.mail) {
            self.note_shown(conv.mail);
        }
        let (id, account) = self.thread_key(conv.mail);
        conv.stops
            .begin(&format!("{account}\n{id}"), conv.to_latest.0);
        let before = self.stops_now.replace(Some(conv.stops.clone()));
        let finding = self.finding.replace(conv.finding.clone());
        let drawn = self.conversation_drawn(t, conv, under, over, reply, cx);
        *self.stops_now.borrow_mut() = before;
        *self.finding.borrow_mut() = finding;
        drawn
    }

    fn conversation_drawn(
        &self,
        t: &Theme,
        conv: &Conversation,
        under: Vec<AnyElement>,
        over: Vec<AnyElement>,
        reply: Option<(ReplyPlace, AnyElement)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let m = conv.mail;
        let original = conv.emails.is_some();
        let column = conv.column;
        // The spaces over and under things follow the list's density.
        let space = |default| self.look.density.space(default);
        let gap = space(ORIGINAL_GAP);
        // The width the messages' text has, as the subject's: the column less its sides. A
        // row of attachments has it, less its indent.
        let content_width = column - 2. * if original { ORIGINAL_SIDE } else { READER_SIDE };
        // Attachments between a message's sender and its text (Settings › Reading), else
        // under its text.
        let above = self.settings.attachments_above;
        // In the original view the latest email runs to the bottom of the pane unless
        // something follows it (its attachments, the sample's extras).
        let trailing = !above && (!m.header.attachments.is_empty() || m.rich);
        let email_last = original && !trailing;
        let divider = || div().h(dp(1.)).bg(t.border);
        // In line with the text under it, which the reader sets in from its header.
        let mut over = Some(over).filter(|over| !over.is_empty()).map(|over| {
            div()
                .flex()
                .flex_col()
                .gap(dp(10.))
                .when(!original, |d| d.ml(dp(40.)))
                .children(over)
        });
        // The conversation's order (Settings › Appearance), and whether the message the
        // stack ends with is folded: only the oldest can, when it comes last.
        let newest_first = self.settings.newest_first;
        let last_folded = newest_first && m.earlier.last().is_some_and(|e| !e.expanded);
        // A reply just docked under it: the message it answers starts at the top. Only when
        // that message comes after others; a single one, or the latest first, starts just
        // under the subject, already in view.
        let (scroll, to_latest) = conv.to_latest;
        let mark_latest = to_latest.get() && !m.earlier.is_empty() && !newest_first;
        if to_latest.get() && !mark_latest {
            to_latest.set(false);
        }
        let target = self.thread_key(m);
        let hidden = hidden(m, self.revealed.contains(&target));
        // The draft open in the composer is not shown as a message too.
        let written = conv.written;
        let mut reply = reply;
        let mut top = reply
            .take_if(|(place, _)| *place == ReplyPlace::Top)
            .map(|(_, reply)| reply);
        // The one message left beside a draft written again has no stack to put it in.
        let over_one = top.take_if(|_| m.earlier.is_empty()).map(|top| {
            let across = if original { ORIGINAL_SIDE } else { 0. };
            div().mx(dp(-across)).child(top)
        });

        let earlier = |face: AnyElement,
                       name: AnyElement,
                       name_chars: usize,
                       snippet: &str,
                       files: Attached,
                       when: &str,
                       turn: f32,
                       chip: Option<Div>| {
            self.folded_line(
                t, column, face, name, name_chars, snippet, files, when, turn, chip,
            )
        };

        let attachment = |name: &'static str, info: &'static str, from: u32, to: u32| {
            card(t)
                .id(name)
                .role(gpui::Role::ListItem)
                .aria_label(name)
                .aria_description(info)
                .flex()
                .items_center()
                .gap(dp(10.))
                .pl(dp(8.))
                .pr(dp(14.))
                .py(dp(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(dp(30.))
                        .rounded(dp(8.))
                        .bg(gradient(135., c(from, 1.), c(to, 1.)))
                        .child(icon("file", 16., gpui::white())),
                )
                .child(
                    div()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(name.to_string()),
                        )
                        .child(meta(info.to_string(), t.text3)),
                )
        };
        // The sample's files, under its latest message.
        let sample_files = || {
            div()
                .id("sample-files")
                .role(gpui::Role::List)
                .aria_label(t!("reading-attachments-a11y"))
                .flex()
                .gap(dp(10.))
                .pl(dp(attachments_indent(
                    original && m.html.is_some() && !above,
                )))
                .child(attachment(
                    "Q4-Launch-Plan.pdf",
                    "PDF · 4.2 MB",
                    0xff7ab6,
                    0xff4f7b,
                ))
                .child(attachment(
                    "Pricing-tiers.fig",
                    "Figma · 1.1 MB",
                    0x8b7cff,
                    0x5b47e0,
                ))
        };

        div()
            .flex()
            .flex_col()
            .gap(dp(if original { gap } else { space(22.) }))
            // The original view takes the pane's whole width, as an email in its own
            // formatting does, under a compact head.
            .px(dp(if original { ORIGINAL_SIDE } else { READER_SIDE }))
            .when_some(conv.widest, |d, widest| d.w_full().max_w(dp(widest)))
            .pt(dp(space(if original { 16. } else { 40. })))
            // As much space under the conversation as over it.
            .pb(dp(if email_last {
                0.
            } else if original {
                // A thread's latest message, last, has its own 14 under it: what follows the
                // email (its attachments) has as much room under it as at its side.
                ORIGINAL_SIDE
                    - if !m.earlier.is_empty() && !newest_first {
                        space(LATEST_PAD)
                    } else {
                        0.
                    }
            } else {
                space(40.)
            }))
            .child(if original {
                // As much space under the subject as over it (the column's top), to
                // the eye: GPUI sets Geist a point lower in its line than the font's metrics
                // say, so a point more goes under it.
                self.subject_row(t, m, 20., column - 2. * ORIGINAL_SIDE, conv.selectable, cx)
                    .pb(dp(space(16.) - gap + 1.))
            } else {
                self.subject_row(t, m, 24., column - 2. * READER_SIDE, conv.selectable, cx)
            })
            .children(self.thread_banners(t, m, cx))
            .children(self.scam_card(t, m, cx))
            .children(self.note_card(
                t,
                m,
                column - 2. * if original { ORIGINAL_SIDE } else { READER_SIDE },
                &conv.selectable.place,
                cx,
            ))
            .children(self.code_card(t, m, cx))
            .children(self.event_cards(t, m, cx))
            .children(under)
            .children(over_one)
            // A conversation's messages, each under a line, oldest first and the latest
            // last (or the latest first, Settings › Appearance): the earlier ones fold to
            // their lines and open again, the latest stays open (a single message is drawn
            // on its own below).
            .when(!m.earlier.is_empty(), |d| {
                // In the original view the lines run across the pane, as the one over each
                // email does.
                let across = if original { ORIGINAL_SIDE } else { 0. };
                d.child(
                    div()
                        .mx(dp(-across))
                        // A line closes the stack when the message it ends with is folded
                        // too.
                        .when(last_folded, |d| d.border_b_1())
                        .border_color(t.border)
                        .children({
                            // `earlier` is newest first.
                            let mut earlier_entries: Vec<Option<AnyElement>> = m
                                .earlier
                                .iter()
                                .enumerate()
                                .map(|(k, e)| {
                                    if hidden.contains(&k) || written == Some(k + 1) {
                                        return None;
                                    }
                                    let (tone, initials, when) = m.earlier_look(k);
                                    // Click a folded message to read it in full; open, its
                                    // header stands in for its line, and the change is
                                    // animated.
                                    let turn = self.fold_turn(&(self.thread_key(m), k), e.expanded);
                                    let face = self.face_held(
                                        &e.header.from.address,
                                        super::pictures::held(
                                            e.header.own_copy,
                                            e.header.authenticity,
                                        ),
                                        tone,
                                        &initials,
                                        28.,
                                    );
                                    let line = earlier(
                                        face,
                                        self.folded_name(t, m, k, cx),
                                        e.sender.chars().count(),
                                        &e.snippet,
                                        attached(&e.header),
                                        &when,
                                        turn,
                                        state_chip(t, &e.header, m.listed_in, true),
                                    )
                                    .px(dp(across));
                                    if !e.expanded {
                                        return Some(
                                            self.folded_message(line, &target, k, cx)
                                                // A folded message: a button that opens
                                                // it, saying whose it is and its start.
                                                .role(gpui::Role::Button)
                                                .aria_label(self.message_said(m, k + 1))
                                                .when(listening(), |d| {
                                                    d.aria_description(e.snippet.clone())
                                                })
                                                .aria_expanded(false)
                                                .into_any_element(),
                                        );
                                    }
                                    let (files_over, files_under) = placed(
                                        self.message_files(
                                            t,
                                            m,
                                            &e.header,
                                            (k + 1) * 100,
                                            content_width,
                                            original && e.html.is_some(),
                                            cx,
                                        ),
                                        above,
                                    );
                                    let body = div()
                                        // An open message: an article, folding again from
                                        // its header (`message_header`).
                                        .id(("message", k + 1))
                                        .role(gpui::Role::Article)
                                        .aria_label(self.message_said(m, k + 1))
                                        .aria_expanded(true)
                                        .flex()
                                        .flex_col()
                                        .gap(dp(gap))
                                        // Where its line has its text, so it opens without
                                        // anything in it moving.
                                        .pt(dp(space(FOLD_LINE_PAD)))
                                        .pb(dp(space(LATEST_PAD)))
                                        .px(dp(across))
                                        .border_t_1()
                                        .border_color(t.border)
                                        .child(self.message_header(
                                            t,
                                            m,
                                            k + 1,
                                            original,
                                            conv.selectable,
                                            cx,
                                        ))
                                        .children(files_over)
                                        .child(self.message_text(
                                            t,
                                            conv,
                                            k + 1,
                                            // The gap or padding under it.
                                            if files_under.is_none() {
                                                space(LATEST_PAD)
                                            } else {
                                                gap - ORIGINAL_SIDE
                                            },
                                            cx,
                                        ))
                                        .children(files_under);
                                    Some(self.fold_block(
                                        (self.thread_key(m), k),
                                        body,
                                        line,
                                        conv.fold_lead,
                                    ))
                                })
                                .collect();
                            // The latest, always open, laid out as the earlier ones are.
                            let (files_over, files_under) = placed(
                                self.message_files(
                                    t,
                                    m,
                                    &m.header,
                                    0,
                                    content_width,
                                    original && m.html.is_some(),
                                    cx,
                                ),
                                above,
                            );
                            let latest_entry = (written != Some(0)).then(|| {
                                div()
                                    .id(("message", 0usize))
                                    .role(gpui::Role::Article)
                                    .aria_label(self.message_said(m, 0))
                                    .flex()
                                    .flex_col()
                                    .gap(dp(gap))
                                    .pt(dp(space(FOLD_LINE_PAD)))
                                    .pb(dp(space(LATEST_PAD)))
                                    .px(dp(across))
                                    .border_t_1()
                                    .border_color(t.border)
                                    .child(self.message_header(
                                        t,
                                        m,
                                        0,
                                        original,
                                        conv.selectable,
                                        cx,
                                    ))
                                    .children(files_over)
                                    .children(over.take())
                                    .when(m.rich && above, |d| d.child(sample_files()))
                                    .child(
                                        self.message_text(
                                            t,
                                            conv,
                                            0,
                                            if trailing {
                                                gap - ORIGINAL_SIDE
                                            } else {
                                                space(LATEST_PAD)
                                            },
                                            cx,
                                        )
                                        .when(!m.loaded, |d| {
                                            d.child(self.loading_line(
                                                t,
                                                m,
                                                cx.entity(),
                                                self.key_stop("message-retry", cx),
                                            ))
                                        })
                                        .when(no_content(m), |d| d.child(no_content_line(t))),
                                    )
                                    .children(files_under)
                                    .when(m.rich && !above, |d| d.child(sample_files()))
                                    .when(mark_latest, |d| {
                                        d.relative().child(latest_mark(scroll, to_latest))
                                    })
                                    .into_any_element()
                            });
                            let mut latest_entry = latest_entry;
                            // With the latest being written under it, the one before is the
                            // last shown.
                            if mark_latest
                                && written == Some(0)
                                && let Some(entry) =
                                    earlier_entries.first_mut().and_then(Option::take)
                            {
                                earlier_entries[0] = Some(
                                    div()
                                        .relative()
                                        .child(entry)
                                        .child(latest_mark(scroll, to_latest))
                                        .into_any_element(),
                                );
                            }
                            // What is said over the latest's text (the summary, its images held
                            // back) goes over the newest message still shown.
                            if written == Some(0)
                                && let Some(shown) =
                                    earlier_entries.iter_mut().find(|e| e.is_some())
                                && let Some(over) = over.take()
                            {
                                let entry = div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .px(dp(across))
                                            .pb(dp(12.))
                                            .debug_selector(|| "over-shown".into())
                                            .child(over),
                                    )
                                    .children(shown.take());
                                *shown = Some(entry.into_any_element());
                            }
                            // The hidden messages' line, where the first of them would be.
                            let mut hidden_entry = (!hidden.is_empty()).then(|| {
                                self.hidden_line(t, m, hidden.clone(), cx)
                                    .px(dp(across))
                                    .into_any_element()
                            });
                            let stack = stack_order(m.earlier.len(), newest_first)
                                .into_iter()
                                .flat_map(|index| {
                                    let entry = match index {
                                        0 => latest_entry.take(),
                                        k if hidden.contains(&(k - 1)) => hidden_entry.take(),
                                        k => earlier_entries[k - 1].take(),
                                    };
                                    let under = reply
                                        .take_if(|(place, _)| *place == ReplyPlace::Under(index))
                                        .map(|(_, reply)| reply);
                                    [entry, under]
                                })
                                .flatten();
                            top.into_iter().chain(stack).collect::<Vec<_>>()
                        }),
                )
            })
            .when(m.earlier.is_empty() && !original, |d| d.child(divider()))
            .when(m.earlier.is_empty(), |d| {
                let (files_over, files_under) = placed(
                    self.message_files(
                        t,
                        m,
                        &m.header,
                        0,
                        content_width,
                        original && m.html.is_some(),
                        cx,
                    ),
                    above,
                );
                let body = div()
                    .id(("message", 0usize))
                    .role(gpui::Role::Article)
                    .aria_label(self.message_said(m, 0))
                    .flex()
                    .flex_col()
                    .gap(dp(if original { gap } else { space(22.) }))
                    .child(self.message_header(t, m, 0, original, conv.selectable, cx))
                    .children(files_over)
                    .children(over.take())
                    .when(m.rich && above, |d| d.child(sample_files()))
                    .child(
                        self.message_text(
                            t,
                            conv,
                            0,
                            // The column's gap under it (emails show only in the original
                            // view).
                            if trailing { gap - ORIGINAL_SIDE } else { 0. },
                            cx,
                        )
                        .when(!m.loaded, |d| {
                            d.child(self.loading_line(
                                t,
                                m,
                                cx.entity(),
                                self.key_stop("message-retry", cx),
                            ))
                        })
                        .when(no_content(m), |d| d.child(no_content_line(t))),
                    )
                    .children(files_under)
                    .when(m.rich && !above, |d| d.child(sample_files()));
                // A single message does not fold.
                d.child(body)
            })
    }

    /// Control `id`'s stop for the keyboard in the conversation being drawn
    /// (`reader_keys`); none outside one.
    pub(super) fn key_stop(
        &self,
        id: impl Into<gpui::ElementId>,
        cx: &App,
    ) -> Option<super::reader_keys::Stop> {
        self.stops_now
            .borrow()
            .as_ref()
            .map(|stops| stops.stop(id, cx))
    }

    /// The links of an email shown in its own formatting, as stops for the keyboard in the
    /// conversation being drawn (`reader_keys::page_link_stop`): Return follows one as a
    /// click on it does, from the account of `mail`. `spoken`: named for a screen reader,
    /// while the page itself isn't read in its place (`hosted`).
    fn page_link_stops(
        &self,
        slot: &std::rc::Rc<crate::mail_views::Slot>,
        id: (&'static str, usize),
        spoken: bool,
        mail: &Mail,
        cx: &App,
    ) -> Vec<AnyElement> {
        let Some(stops) = self.stops_now.borrow().clone() else {
            return Vec::new();
        };
        let zoom = slot.zoom().max(0.1);
        let account = SharedString::from(self.account_of(mail).to_string());
        // An email the app draws (Blitz's) gets the app's own ring round a link.
        let own_ring = slot.drawn_by_app().then(|| self.theme().violet);
        let scrolled = slot.scrolled_sideways();
        let violet = self.theme().violet.to_rgb();
        let color = (
            (violet.r * 255.).round() as u8,
            (violet.g * 255.).round() as u8,
            (violet.b * 255.).round() as u8,
        );
        slot.links()
            .iter()
            .map(|link| {
                let at = gpui::Bounds::new(
                    gpui::point(px(link.x * zoom - scrolled), px(link.y * zoom)),
                    gpui::size(px(link.width * zoom), px(link.height * zoom)),
                );
                // Only for a screen reader; a pointer's copy either way.
                let label = spoken.then(|| {
                    if link.text.is_empty() {
                        link.href.clone()
                    } else {
                        link.text.clone()
                    }
                });
                let (index, ring_slot) = (link.index, slot.clone());
                let ring = std::rc::Rc::new(move |on: bool| {
                    if on {
                        ring_slot.mark_link(Some(index), color);
                    } else if ring_slot.marked_link() == Some(index) {
                        ring_slot.mark_link(None, color);
                    }
                });
                let (href, account) = (link.href.clone(), account.clone());
                let open = std::rc::Rc::new(move |window: &mut Window, _: &mut App| {
                    crate::webview::follow_pressed_link(
                        &href,
                        Some(account.to_string()),
                        window.window_handle(),
                    )
                });
                super::reader_keys::page_link_stop(
                    &stops,
                    gpui::ElementId::NamedChild(Arc::new(id.into()), link.index.to_string().into()),
                    label,
                    at,
                    ring,
                    own_ring,
                    open,
                    cx,
                )
                .into_any_element()
            })
            .collect()
    }

    /// Shown while an email's content is on its way, or could not be fetched.
    pub(super) fn loading_pane(&self, t: &Theme, mail: &Mail, owner: gpui::Entity<Self>) -> Div {
        let pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .items_center()
            .justify_center()
            .gap(dp(12.));
        // On its way, the line under the toolbar says so (`reader_loading`).
        if self.body_failed.contains(&self.thread_key(mail)) {
            return pane.px(dp(ORIGINAL_SIDE)).child(
                self.loading_line(t, mail, owner, None)
                    .justify_center()
                    .text_center(),
            );
        }
        pane
    }

    /// Whether the open message is on its way: its content not fetched yet, or its email
    /// (the latest, in its own formatting) not drawn yet. The line under the reader's
    /// toolbar shows while it is.
    pub(super) fn reader_loading(&self) -> bool {
        if self.reader_waits() {
            return false;
        }
        let Some(m) = self.mails.get(self.selected) else {
            return false;
        };
        if self.body_failed.contains(&self.thread_key(m)) {
            return false;
        }
        if !m.loaded || self.draft_wanted.is_some() {
            return true;
        }
        self.original_on()
            && self
                .mail_views
                .slot(&crate::mail_views::message_key(
                    &self.original_thread(m),
                    m,
                    0,
                ))
                .is_some_and(|slot| slot.waiting())
    }

    /// The same in words, with a way to try again when it failed.
    /// `stop`: the button's stop for the keyboard, in a conversation (`reader_keys`).
    fn loading_line(
        &self,
        t: &Theme,
        mail: &Mail,
        owner: gpui::Entity<Self>,
        stop: Option<super::reader_keys::Stop>,
    ) -> Div {
        // The button goes under the words where they take the line (a narrow pane, a longer
        // language), and the words wrap.
        let line = div()
            .flex()
            .flex_wrap()
            .max_w_full()
            .items_center()
            .gap(dp(12.))
            .text_color(t.text3);
        let key = self.thread_key(mail);
        // Still on its way: the line under the toolbar says so.
        if !self.body_failed.contains(&key) {
            return line;
        }
        let failed = t!("reading-load-failed");
        let (said, again) = match self.body_why.get(&key) {
            Some(BodyFailure::Gone) => (t!("reading-message-gone"), false),
            Some(BodyFailure::TooLarge) => (t!("errors-too-large"), false),
            Some(BodyFailure::Said(why)) => (format!("{failed}\n{why}").into(), true),
            None => (failed, true),
        };
        // Said, also to a screen reader.
        let line = line.child(
            div()
                .id("message-failed")
                .role(gpui::Role::Status)
                .aria_live(gpui::Live::Polite)
                .aria_label(said.clone())
                .min_w(dp(0.))
                .child(said.clone()),
        );
        // Nothing to try again: it would end the same.
        if !again {
            return line;
        }
        line.child(
            button(t, ButtonKind::Secondary, &t!("reading-try-again"), None)
                .id("message-retry")
                .reader_stop(stop, 9., t.violet)
                .a11y_button(t!("reading-try-again"))
                .aria_description(said)
                .press_soft()
                .on_click(move |_, _, cx| {
                    let (id, account) = key.clone();
                    owner.update(cx, |n, cx| n.load_body(id, account, cx));
                }),
        )
    }

    /// Reply, Reply all or Forward from message `index` of the conversation `window` shows:
    /// its header's buttons, or its ⋯ where they are in it (`header_fit`).
    pub(super) fn answer_message(
        &mut self,
        kind: ComposeKind,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = |mail: &Mail| match index {
            0 => Some(Source::latest(mail)),
            k => Source::earlier(mail, k - 1),
        };
        // In a message window, written there, to its thread.
        match window.root::<MessageWindow>().flatten() {
            Some(host) => {
                let mail = host.read(cx).current(self);
                let here = window.window_handle();
                self.reply_in_window(kind, source(&mail), here, cx);
            }
            None => {
                let source = self.open_mail().and_then(|mail| source(&mail));
                self.open_compose_from(kind, source, cx);
            }
        }
    }

    /// Opens a menu of one message in the reader. In a message window, for its thread,
    /// made the open one first (`MessageWindow::on_thread`), once this click is over.
    pub(super) fn menu_from_reader(
        &mut self,
        menu: Menu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(host) = window.root::<MessageWindow>().flatten() else {
            self.toggle_menu(menu, window, cx);
            return;
        };
        let here = window.window_handle();
        cx.defer(move |cx| {
            here.update(cx, |_, window, cx| {
                host.update(cx, |host, cx| {
                    host.on_thread(window, cx, |n, window, cx| n.toggle_menu(menu, window, cx))
                })
            })
            .ok();
        });
    }

    /// Summarizes the conversation `window` shows, or closes its summary. In a message window,
    /// its own conversation, once this click is over.
    pub(super) fn summarize_from_reader(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let summarize = |n: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            n.ai_message = None;
            n.ai_summarize(Some(window.window_handle()), cx)
        };
        let Some(host) = window.root::<MessageWindow>().flatten() else {
            summarize(self, window, cx);
            return;
        };
        let here = window.window_handle();
        cx.defer(move |cx| {
            here.update(cx, |_, window, cx| {
                host.update(cx, |host, cx| host.on_thread(window, cx, summarize))
            })
            .ok();
        });
    }

    /// Opens the card of who wrote message `at` in the reader (`person_card.rs`). In a message
    /// window, of its own conversation, once this click is over.
    pub(super) fn person_from_reader(
        &mut self,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(host) = window.root::<MessageWindow>().flatten() else {
            self.open_person(at, window, cx);
            return;
        };
        let here = window.window_handle();
        cx.defer(move |cx| {
            here.update(cx, |_, window, cx| {
                host.update(cx, |host, cx| host.open_person(at, window, cx))
            })
            .ok();
        });
    }

    /// One message's header: sender, a one-line recipient summary that expands into every
    /// field (From, To, Cc, Reply-To, Date), and its reply actions. `original`: the
    /// conversation shows its emails in their own formatting.
    pub(super) fn message_header(
        &self,
        t: &Theme,
        mail: &Mail,
        index: usize,
        original: bool,
        selectable: &super::selection::Selectable,
        cx: &mut Context<Self>,
    ) -> Div {
        let place = &selectable.place;
        let (header, sender, tone, initials, time) = match index {
            0 => {
                let (tone, initials) = self.latest_look(mail);
                let sender = self.latest_from(mail);
                (&mail.header, sender, tone, initials, mail.latest_time())
            }
            k => {
                let e = &mail.earlier[k - 1];
                let (tone, initials, when) = mail.earlier_look(k - 1);
                (
                    &e.header,
                    SharedString::from(e.sender.clone()),
                    tone,
                    initials,
                    when,
                )
            }
        };
        let thread = mail.id.clone().unwrap_or_default();
        let open = self.details.as_ref() == Some(&(thread.clone(), index));
        let card_thread = thread.clone();
        let label = |p: &mail::Person| {
            if self.shown_owns(&p.address) {
                t!("reading-recipient-me").to_string()
            } else {
                p.label().to_string()
            }
        };
        let recipients: Vec<String> = header.to.iter().chain(&header.cc).map(label).collect();
        let summary = match recipients.len() {
            0 if header.from.address.is_empty() => t!("reading-to-you").to_string(),
            0 => t!("reading-to-undisclosed").to_string(),
            1..=3 => t!("reading-to", names = recipients.join(", ")).to_string(),
            n => t!(
                "reading-to-more",
                first = &recipients[0],
                second = &recipients[1],
                n = n - 2
            )
            .to_string(),
        };
        // The main window and a message window show the same thread at their own widths.
        let room_at = match place {
            super::selection::Place::Main(_) => format!("main/{thread}/{index}"),
            super::selection::Place::Window(key) => format!("window/{key}/{index}"),
        };
        // What the row has room for, from the width it was last drawn at; a message not drawn
        // yet has the last one's in this window.
        let row_key = format!("{room_at}/row");
        let any_row = match place {
            super::selection::Place::Main(_) => format!("main/row/{original}"),
            super::selection::Place::Window(_) => format!("window/row/{original}"),
        };
        let row = {
            let rooms = self.address_room.borrow();
            rooms.get(&row_key).or(rooms.get(&any_row)).copied()
        };
        // For a screen reader: who sent it, when, and everyone it went to by name and
        // address (the line under the name is cut short to fit; these are not).
        let (from_said, date_said, to_said) = if listening() {
            let whole = |p: &mail::Person| {
                let name = label(p);
                match p.address.trim() {
                    "" => name,
                    address if name.is_empty() || name == address => address.to_string(),
                    address => format!("{name} <{address}>"),
                }
            };
            let names =
                |people: &[mail::Person]| people.iter().map(whole).collect::<Vec<_>>().join(", ");
            let from = if header.from.address.is_empty() {
                sender.to_string()
            } else {
                format!("{sender} <{}>", header.from.address.trim())
            };
            let to = [
                (!header.to.is_empty())
                    .then(|| t!("reading-copied-to", value = names(&header.to)).to_string()),
                (!header.cc.is_empty())
                    .then(|| t!("reading-copied-cc", value = names(&header.cc)).to_string()),
            ];
            (
                t!("reading-copied-from", value = from),
                t!("reading-copied-date", value = time.clone()),
                SharedString::from(to.into_iter().flatten().collect::<Vec<_>>().join("\n")),
            )
        } else {
            Default::default()
        };
        // Beside the Draft chip, but in Drafts, whose toolbar has it.
        let edits = (!self.in_drafts() && self.draft_message(mail) == Some(index))
            .then(|| t!("app-assistant-edit"));
        let edit_chip = edits
            .clone()
            .map(|label| self.edit_chip(t, label, index, cx));
        // An open message in a conversation folds again from its header row, as it opened
        // from its line (its buttons and recipients keep their own clicks).
        let foldable = index > 0;
        let sender_id = super::selection::sender_block(index * BLOCK_IDS);
        let target = self.thread_key(mail);
        let middle = (2..mail.earlier.len()).contains(&index);
        // The details card needs an address to show.
        let has_details = !header.from.address.is_empty();
        // Reply all where there is someone to answer besides one person: the sender and the
        // other recipients, not counting yourself.
        let reply_all = {
            let mut others: Vec<String> = std::iter::once(&header.from)
                .chain(&header.to)
                .chain(&header.cc)
                .map(|p| p.address.trim().to_lowercase())
                .filter(|a| !a.is_empty() && !self.shown_owns(a))
                .collect();
            others.sort();
            others.dedup();
            others.len() > 1
        };
        let mut what = attached(header);
        what.files |= index == 0 && mail.rich;
        let state = state_word(header, mail.listed_in);
        // An email from a file is in no account: it has no ⋯ (its window's toolbar prints it
        // and shows its source).
        let seal = super::certificates::security_seal(t, &header.security, index);
        let has_menu = !crate::eml_files::is_file_mail(mail);
        let brief_time = mail.brief_time(index);
        // The address beside the name when who it is has to be checked: on mail warned about,
        // and from someone new. Else it is in their card, and whom it went to is there.
        let warned = (self.scam_place(mail) == Some(index))
            .then(|| self.scam_verdict(mail))
            .flatten();
        let opens = self.opens_person(mail, header);
        let count = opens.then(|| self.person_count(mail, header, cx)).flatten();
        let shows_address = self.address_to_check(mail, index, header, count);
        let arrow_w = if has_details { 4. + 12. } else { 0. };
        let beside_w = if shows_address {
            text_width(&header.from.address, 12., crate::theme::SANS, cx)
        } else {
            // A little over what is measured, so with room for it it is whole.
            text_width(&short(&summary, 90), 12., crate::theme::SANS, cx).ceil() + 2.
        };
        // The conversation's summary, asked for from its latest message.
        let summarizes = index == 0 && self.summarizes(mail);
        let fit = {
            let answers = 2 + usize::from(reply_all) + usize::from(summarizes);
            header_fit(
                row,
                &HeaderParts {
                    // A little over what is measured, so a name with room for it is whole.
                    name: text_width_in(&sender, 13., crate::theme::SANS, FontWeight::SEMIBOLD, cx)
                        .ceil()
                        + 2.,
                    address: beside_w,
                    checked: shows_address,
                    seal: if seal.is_some() { 15. } else { 0. },
                    state: state
                        .as_ref()
                        // Its padding, icon and gap, then its word.
                        .map(|(_, word, _)| (28. + mono_width(word, cx), 23.))
                        // Edit goes with the chip's word: the ⋯ has it too.
                        .map(|(word, icon)| {
                            let edit = edits.as_ref().map_or(0., |label| {
                                NAME_GAP
                                    + 2. * EDIT_PAD
                                    + text_width(label, 12., crate::theme::SANS, cx)
                            });
                            (word + edit, icon)
                        }),
                    answers: answers as f32 * ICON_BUTTON
                        + (answers - 1 + usize::from(has_menu)) as f32 * 2.,
                    menu: has_menu.then_some(ICON_BUTTON),
                    clip: if what.any() {
                        what.glyphs() * (MESSAGE_CLIP + ATTACHED_GAP) - ATTACHED_GAP
                    } else {
                        0.
                    },
                    time: (mono_width(&time, cx), mono_width(&brief_time, cx)),
                    arrow: if foldable { 14. } else { 0. },
                },
            )
        };
        let folded: Vec<ComposeKind> = [
            Some(ComposeKind::Reply),
            reply_all.then_some(ComposeKind::ReplyAll),
            Some(ComposeKind::Forward),
        ]
        .into_iter()
        .flatten()
        .filter(|_| fit.folded)
        .collect();
        // Under the name, the lines have the row to its end, the buttons being on the name's.
        let under_name = row.map(|row| (row - HEADER_FACE).max(0.));
        // Shortened, the whole of it is said under the pointer.
        let time = {
            let short = fit.short_time && brief_time != time;
            let shown = if short {
                brief_time.clone()
            } else {
                time.clone()
            };
            mono(shown, t.text3)
                .id(("message-time", index))
                .when(short, |d| d.tooltip(tip(t.dark, time, "")))
        };
        let (time_beside, time_under) = if fit.time_under {
            (None, Some(time))
        } else {
            (Some(time), None)
        };
        let recipients_w = under_name.map(|w| {
            let time = match time_under {
                Some(_) => mono_width(&brief_time, cx) + HEADER_GAP,
                None => 0.,
            };
            (w - time).max(0.)
        });
        // Who it went to, opening the details, in the room it has: beside the name, else on
        // a line of its own under it.
        let recipients = |room: Option<f32>, wide: bool, cx: &mut Context<Self>| {
            let whole = short(&summary, 90);
            // The arrow, on a line of its own, and beside the name when some are cut: it
            // says there is more to read.
            let arrow = has_details
                && (wide || room.is_some_and(|room| fit_meta(&whole, room, cx) != *whole));
            let summary_shown = match room {
                Some(room) => fit_meta(&whole, room - if arrow { arrow_w } else { 0. }, cx),
                None => whole.to_string(),
            };
            let thread = thread.clone();
            let to_said = to_said.clone();
            div()
                .id(("recipients", index))
                .reader_stop(self.key_stop(("recipients", index), cx), 7., t.violet)
                // Who it went to; with an address, a button that
                // opens the details card.
                .map(|d| {
                    let said = d.aria_label(summary.clone());
                    let said = if to_said.is_empty() {
                        said
                    } else {
                        said.aria_description(to_said)
                    };
                    if has_details {
                        said.role(gpui::Role::Button).aria_expanded(open)
                    } else {
                        said.role(gpui::Role::Label)
                    }
                })
                .relative()
                .flex()
                .items_center()
                .gap(dp(4.))
                // Shrinks with the column (a narrow pane, a large interface
                // size) instead of running under the reply buttons. Its
                // words clip themselves: clipped here, the line would cut
                // off its own focus ring, which goes round it with some
                // room beside the words.
                .min_w(dp(0.))
                .when_some(room.filter(|_| wide), |d, w| d.w(dp(w + 2. * RING_ROOM)))
                .mx(dp(-RING_ROOM))
                .px(dp(RING_ROOM))
                .when(has_details, |d| d.cursor_pointer())
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !has_details {
                        return;
                    }
                    cx.stop_propagation();
                    let key = (thread.clone(), index);
                    this.details = if this.details.as_ref() == Some(&key) {
                        None
                    } else {
                        Some(key)
                    };
                    cx.notify();
                }))
                .child(
                    div()
                        .min_w(dp(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(meta(summary_shown, t.text3)),
                )
                .when(arrow, |d| {
                    d.child(icon(if open { "up" } else { "down" }, 12., t.text3))
                })
        };
        let address_beside = fit.address.filter(|_| shows_address);
        let to_beside = fit
            .address
            .filter(|_| !shows_address)
            .map(|room| recipients(Some(room), false, cx));
        let to_under = to_beside
            .is_none()
            .then(|| recipients(recipients_w, true, cx));
        let count_said = count.map(super::person_line::Count::said);
        let line = self.person_line(t, mail, index, header, count, cx);
        let summary = (summarizes && !fit.folded).then(|| self.summary_button(t, mail, place, cx));
        let reply_button =
            |name: &'static str, tip_text: SharedString, kind: ComposeKind, id: usize| {
                // The keys answer the latest message: only its buttons show them.
                let key = if index > 0 || self.in_scheduled() {
                    SharedString::default()
                } else {
                    crate::shortcuts::label(match kind {
                        ComposeKind::ReplyAll => "reply-all",
                        ComposeKind::Forward => "forward-message",
                        _ => "reply",
                    })
                };
                icon_button(t, name)
                    .id(("message-action", id))
                    .reader_stop(self.key_stop(("message-action", id), cx), 8., t.violet)
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, tip_text, key)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        // Not a click on the header row (which folds the message).
                        cx.stop_propagation();
                        this.answer_message(kind, index, window, cx)
                    }))
            };
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(
                div()
                    .id(("header-row", index))
                    .relative()
                    .child(self.measure_row(row_key, any_row))
                    .reader_stop(self.key_stop(("header-row", index), cx), 8., t.violet)
                    // From whom and when; an open earlier message folds from here.
                    .role(gpui::Role::Group)
                    .aria_label(from_said)
                    .aria_description(date_said)
                    .flex()
                    // The avatar, the buttons and the time are in line with the name, as in
                    // a folded message's line, so a message opens without them moving.
                    .items_start()
                    .gap(dp(12.))
                    .when(foldable, |d| {
                        let place = place.clone();
                        let sender_len = sender.len();
                        d.cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                // A drag across the sender's name picked some of it.
                                if this
                                    .selection_in(&place)
                                    .and_then(|s| s.in_block(sender_id, sender_len))
                                    .is_some()
                                {
                                    return;
                                }
                                // A middle message open as it came (unread) stays in sight
                                // folded, with the hidden ones around it.
                                if middle {
                                    this.revealed.insert(target.clone());
                                }
                                this.fold(&target, index - 1, true, cx)
                            }))
                    })
                    // The latest message's own sender, as the others', not the row's: a
                    // reply drafted in the conversation makes the row's yours until the next
                    // check, also once the draft is discarded, and in Drafts the row names
                    // the draft's recipient. A message not read yet has no sender of its own.
                    .child({
                        // A warned message's sender wears no logo or site icon: a shield for
                        // a strong sign, initials for a quiet one (`scam_card`).
                        let strong = warned
                            .as_ref()
                            .is_some_and(|v| v.level == nimbra_core::scam::Level::Strong);
                        let face = if strong {
                            super::scam_card::shield_face(t, 28.)
                        } else if index == 0 && header.from.address.is_empty() {
                            self.sender_avatar(mail, self.in_drafts(), 28.)
                        } else {
                            self.face_held(
                                &header.from.address,
                                if warned.is_some() {
                                    super::pictures::held(false, mail::Authenticity::Fail)
                                } else {
                                    super::pictures::held(header.own_copy, header.authenticity)
                                },
                                tone,
                                &initials,
                                28.,
                            )
                        };
                        // A click opens their card, as on their name. The keys and a screen
                        // reader have the name.
                        div()
                            .id(("message-face", index))
                            .debug_selector(move || format!("message-face-{index}"))
                            .relative()
                            .flex_none()
                            .rounded_full()
                            .child(face)
                            .child(menus::anchor_for(
                                &self.menu_anchors,
                                Menu::AvatarColor(index),
                            ))
                            .when(opens, |d| {
                                d.cursor_pointer()
                                    .hover(|s| s.opacity(0.85))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        // Not a click on the header row (which folds it).
                                        cx.stop_propagation();
                                        this.person_from_reader(index, window, cx)
                                    }))
                            })
                            // The user's own have no card: a click picks their colour.
                            .when(!opens && self.avatar_address_at(index).is_some(), |d| {
                                let words = t!("actions-menu-avatar-color");
                                d.cursor_pointer()
                                    .role(gpui::Role::Button)
                                    .aria_label(words.clone())
                                    .tooltip(tip(t.dark, words, ""))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.menu_from_reader(Menu::AvatarColor(index), window, cx)
                                    }))
                            })
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .relative()
                            // Level with the recipients, at the row's end, past the column's.
                            .children(time_under.zip(under_name).map(|(time, w)| {
                                time.absolute()
                                    // Past the name's own column, which would wrap it.
                                    .whitespace_nowrap()
                                    .top(dp(HEADER_LINE + 2.))
                                    .left(dp((w - mono_width(&brief_time, cx)).max(0.)))
                            }))
                            // The address gives way first, then what is beside them
                            // (`header_fit`), and only then is the name cut with "…".
                            .child({
                                // Picked as the subject is, ahead of the message's text: a
                                // drag selects, a click opens their card (`person_name`), or
                                // folds where they have none.
                                let id = sender_id;
                                let selected = self
                                    .selection_in(place)
                                    .and_then(|s| s.in_block(id, sender.len()));
                                let styled = StyledText::new(sender.clone());
                                let layout = styled.layout().clone();
                                let name = self
                                    .select_on_press(id, layout.clone(), selectable, cx)
                                    .relative()
                                    .child(super::selection::wash(
                                        layout,
                                        selected,
                                        t.violet.opacity(0.3),
                                    ))
                                    .flex_shrink_0()
                                    .max_w(dp(fit.name))
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(styled);
                                let name = if opens {
                                    let (place, len) = (place.clone(), sender.len());
                                    self.person_name(
                                        t,
                                        ("person-name", index),
                                        sender.to_string(),
                                        index,
                                        name.cursor_pointer(),
                                        move |this| {
                                            this.selection_in(&place)
                                                .and_then(|s| s.in_block(id, len))
                                                .is_none()
                                        },
                                        cx,
                                    )
                                    .when_some(count_said, |d, said| d.aria_description(said))
                                    // From the edge the recipients under it start at: Tab
                                    // goes to the name first (`reading_order`).
                                    .mx(dp(-RING_ROOM))
                                    .px(dp(RING_ROOM))
                                    .flex_shrink_0()
                                    .into_any_element()
                                } else {
                                    // Where its card opens all the same (`show_person`, for
                                    // whom the user wrote to).
                                    name.child(menus::anchor_for(
                                        &self.menu_anchors,
                                        Menu::Person(index),
                                    ))
                                    .into_any_element()
                                };
                                div()
                                    .flex()
                                    .items_center()
                                    .h(dp(HEADER_LINE))
                                    .gap(dp(NAME_GAP))
                                    // Room for the ring round the name.
                                    .ml(dp(-RING_ROOM))
                                    .pl(dp(RING_ROOM))
                                    .min_w(dp(0.))
                                    .overflow_hidden()
                                    .child(name)
                                    .children(seal)
                                    // Cut to fit with "…" by hand: GPUI's own truncation lays
                                    // the text out before the row has its width, and crops it.
                                    .children(address_beside.map(|room| {
                                        let shown = fit_meta(&header.from.address, room, cx);
                                        div()
                                            .debug_selector(|| "header-address".into())
                                            .flex_none()
                                            .whitespace_nowrap()
                                            .child(meta(shown, t.text3))
                                    }))
                                    .children(to_beside)
                                    // Always whole, a draft's or a deleted message's.
                                    .children(state_chip(t, header, mail.listed_in, fit.state_word))
                                    .children(edit_chip.filter(|_| fit.state_word))
                            })
                            .children(to_under),
                    )
                    // As close together as the toolbar's icons. With no room for them beside
                    // the name, the answers are in the ⋯ (`message_menu`).
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .h(dp(HEADER_LINE))
                            .items_center()
                            .gap(dp(2.))
                            .children(summary)
                            .when(!fit.folded, |d| {
                                d.child(reply_button(
                                    "reply",
                                    t!("reading-reply-to-message"),
                                    ComposeKind::Reply,
                                    index * 3,
                                ))
                            })
                            // Only with someone besides the sender to answer too.
                            .when(reply_all && !fit.folded, |d| {
                                d.child(reply_button(
                                    "reply-all",
                                    t!("reading-reply-all-to-message"),
                                    ComposeKind::ReplyAll,
                                    index * 3 + 1,
                                ))
                            })
                            .when(!fit.folded, |d| {
                                d.child(reply_button(
                                    "forward",
                                    t!("reading-forward-message"),
                                    ComposeKind::Forward,
                                    index * 3 + 2,
                                ))
                            })
                            // The message's own ⋯: what is done to it alone (`message_menu`).
                            // Text size drops from under it.
                            .when(has_menu, |d| {
                                d.child(
                                    icon_button(t, "more")
                                        .id(("message-more", index))
                                        .reader_stop(
                                            self.key_stop(("message-more", index), cx),
                                            8.,
                                            t.violet,
                                        )
                                        .relative()
                                        .child(menus::anchor_for(
                                            &self.menu_anchors,
                                            Menu::Message(index),
                                        ))
                                        .child(text_size::anchor(&self.text_size_anchors, index))
                                        .press(t)
                                        .role(gpui::Role::Button)
                                        .labelled_tip(t.dark, t!("reading-message-actions"), "")
                                        .aria_expanded(self.menu == Some(Menu::Message(index)))
                                        .when(
                                            self.menu == Some(Menu::Message(index))
                                                || (self.text_size_window.is_some()
                                                    && self.text_size_for == Some(index)),
                                            |d| d.bg(t.selected),
                                        )
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            // Not a click on the header row (which folds it).
                                            cx.stop_propagation();
                                            this.message_answers.clone_from(&folded);
                                            this.menu_from_reader(Menu::Message(index), window, cx)
                                        })),
                                )
                            }),
                    )
                    // Where its folded line has it, so nothing moves as the message opens.
                    .when(what.any() && fit.clip, |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .h(dp(HEADER_LINE))
                                .child(message_clip(t.text3, what)),
                        )
                    })
                    .children(time_beside.map(|time| time.flex().items_center().h(dp(HEADER_LINE))))
                    // Folds as its line opened it: the arrow turns back as it does.
                    .when(foldable, |d| {
                        let key = (self.thread_key(mail), index - 1);
                        d.child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .h(dp(HEADER_LINE))
                                .child(fold_arrow(self.fold_turn(&key, true), t.text3)),
                        )
                    }),
            )
            // Over the row's whole width, under its buttons: beside them, the little the name
            // leaves would cut it in a small window. In line with the name, with no gap.
            .children(line.map(|line| line.mt(dp(-8.)).ml(dp(40.))))
            // As far from what is over and under it as from the pane's side: 8 is the
            // header's own gap over it, and the gap is under the header to the email's line.
            .when(open && !header.from.address.is_empty(), |d| {
                let raw_target = (!self.is_demo()
                    && !header.key.is_empty()
                    && self.mailbox.base() != View::Drafts)
                    .then(|| {
                        (
                            self.account_of(mail).to_string(),
                            mail.shown_subject().to_string(),
                        )
                    });
                d.child(
                    self.details_card(t, header, &card_thread, index, raw_target, cx)
                        .mt(dp(ORIGINAL_SIDE - 8.))
                        .when(original, |card| {
                            card.mb(dp(ORIGINAL_SIDE - self.look.density.space(ORIGINAL_GAP)))
                        }),
                )
            })
            // Encrypted to a certificate (or OpenPGP key) that is not here: why there is
            // nothing to read.
            .when(
                header.security.encryption == crate::smime::Encryption::Locked,
                |d| {
                    d.child(
                        div()
                            .mt(dp(12.))
                            .child(super::certificates::locked_note(t, header.security.scheme)),
                    )
                },
            )
            // Signed with an OpenPGP key that replaced the one the sender had: say so.
            .children(
                self.changed_key_note(t, &header.security, index)
                    .map(|note| div().mt(dp(12.)).child(note)),
            )
            // An OpenPGP key attached: Add key, to write to its owner encrypted.
            .children(
                self.attached_key_note(t, mail, header, index, cx)
                    .map(|note| div().mt(dp(12.)).child(note)),
            )
            // Writing help asked from this message's own ⋯: at the top of the message.
            .children(self.ai_message_card(t, mail, index, selectable, cx))
    }

    /// A details chip was hovered or left: its copy button opens or closes (`copy_button`).
    fn hover_copy(&mut self, key: &str, hovered: bool, cx: &mut Context<Self>) {
        let now = std::time::Instant::now();
        // Turned back part-way: from where it is, so it does not jump.
        let started = match self.copy_hover.get(key) {
            Some((was, since)) if *was != hovered => {
                let gone = since.elapsed().as_secs_f32().min(COPY_TIME);
                now.checked_sub(std::time::Duration::from_secs_f32(COPY_TIME - gone))
                    .unwrap_or(now)
            }
            _ => now,
        };
        self.copy_hover.insert(key.to_string(), (hovered, started));
        cx.notify();
    }

    /// A details chip's copy button, in the chip after what it copies: the copy icon, which
    /// opens as the chip is hovered (and closes as it is left), or "Copied" for a moment
    /// after a copy. The chip grows for it, which pushes the chips after it along its line
    /// (each line has room for it: `chip_lines`). `None` while closed.
    fn copy_button(&self, t: &Theme, key: &str, done: bool, said: &str) -> Option<Div> {
        if done {
            // Its width noted, for breaking the lines while one shows (`COPIED_KEY`).
            let sizes = self.chip_sizes.clone();
            let button = div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .pl(dp(COPY_GAP))
                .child(icon("done", 12., t.mint))
                .child(div().text_color(t.mint).child(said.to_string()))
                .child(
                    gpui::canvas(
                        move |bounds, _, _| {
                            sizes
                                .borrow_mut()
                                .insert(COPIED_KEY.into(), from_screen(bounds.size.width));
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                );
            return Some(button);
        }
        let (hovered, since) = self.copy_hover.get(key).copied()?;
        let t_ = (since.elapsed().as_secs_f32() / COPY_TIME).min(1.);
        let open = if hovered {
            ease_in_out(t_)
        } else {
            1. - ease_in_out(t_)
        };
        if open <= 0. {
            return None;
        }
        let moving = t_ < 1.;
        let grow = COPY_ROOM * open;
        // It grows from nothing to its space and the icon's width, the icon kept whole.
        let button = div()
            .flex()
            .flex_none()
            .items_center()
            .overflow_hidden()
            .w(dp(grow))
            .opacity(open)
            .child(
                div()
                    .flex_none()
                    .pl(dp(COPY_GAP))
                    .child(icon("copy", 12., t.text3)),
            )
            .when(moving, |d| {
                d.child(
                    gpui::canvas(
                        |_, window, _| window.request_animation_frame(),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_0(),
                )
            });
        Some(button)
    }

    /// A message's full header (From, To, Cc, Reply-To, Date). Each address copies on
    /// click; "Copy all" copies the lot as text.
    fn details_card(
        &self,
        t: &Theme,
        header: &crate::data::Header,
        thread: &str,
        index: usize,
        raw_target: Option<(String, String)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let person = |p: &mail::Person| {
            if p.name.is_empty() {
                p.address.clone()
            } else {
                format!("{} <{}>", p.name, p.address)
            }
        };
        let copied = |key: &str| {
            self.copied
                .as_ref()
                .is_some_and(|(k, at)| k == key && at.elapsed().as_millis() < 1400)
        };
        let base = format!("{thread}/{index}");
        let mut serial = index * 1000;
        // `room` is the width of the chip's line, once known.
        let mut chip = |p: &mail::Person, room: Option<f32>, cx: &mut Context<Self>| {
            serial += 1;
            let key = format!("{base}/{serial}");
            let done = copied(&key);
            let address = p.address.clone();
            // The shown account's own address or one of its aliases.
            let mine = self.shown_owns(&p.address);
            let hover = t.hover;
            let hover_key = key.clone();
            let copy_button = self.copy_button(t, &key, done, &t!("reading-copied"));
            // The name and the address cut with "…" to what the line leaves them: the chip's
            // padding, the copy button while it shows, and "You" with its gaps. The address
            // gives way first; where even a little of it can't fit beside the name, the name
            // shows alone, cut to the line (the click still copies the address).
            let shown = match room {
                Some(room) => {
                    let copy = match (&copy_button, done) {
                        (None, _) => 0.,
                        (Some(_), true) => self
                            .chip_sizes
                            .borrow()
                            .get(COPIED_KEY)
                            .copied()
                            .unwrap_or(COPIED_GUESS),
                        (Some(_), false) => COPY_ROOM,
                    };

                    // `pill`: its padding, dot, gap and border around the word.
                    let you = if mine {
                        6. + 7.
                            + 6.
                            + 6.
                            + 9.
                            + 2.
                            + text_width(&t!("reading-you"), 12., crate::theme::SANS, cx)
                    } else {
                        0.
                    };
                    let left = room - 2. * CHIP_PAD - copy - you - 1.;
                    if p.name.is_empty() {
                        (None, Some(fit_text(&p.address, 12.5, left, cx)))
                    } else {
                        let name_w = text_width_in(
                            &p.name,
                            12.5,
                            crate::theme::SANS,
                            FontWeight::MEDIUM,
                            cx,
                        );
                        let address_w = text_width(&p.address, 12.5, crate::theme::SANS, cx);
                        match chip_split(left, name_w, address_w) {
                            Some(rest) => (None, Some(fit_text(&p.address, 12.5, rest, cx))),
                            // No room for the address: the name alone, cut to the line.
                            None => (
                                Some(fit_text_in(&p.name, 12.5, FontWeight::MEDIUM, left, cx)),
                                None,
                            ),
                        }
                    }
                }
                None => (None, Some(p.address.clone())),
            };
            let (name, shown) = shown;
            // Its width without the copy button (what is in it and its padding), which a
            // click or a hover does not change, for breaking the lines.
            let sizes = self.chip_sizes.clone();
            let size_key = key.clone();
            let measure = gpui::canvas(
                move |bounds, window, _| {
                    let width = from_screen(bounds.size.width) + 2. * CHIP_PAD;
                    let old = sizes.borrow_mut().insert(size_key.clone(), width);
                    if old.is_none_or(|old| (old - width).abs() > 0.5) {
                        window.refresh();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full();
            let chip_key = key.clone();
            // Name, address and "You", then the copy button, which brings its own space.
            // On one line; where the card is too narrow for it, the address ends in "…" (the
            // name and "You" keep their room).
            let who = div()
                .relative()
                .flex()
                .items_center()
                .min_w(dp(0.))
                .gap_x(dp(CHIP_NAME_GAP))
                .whitespace_nowrap()
                .when(!p.name.is_empty(), |d| {
                    d.child(
                        div()
                            .flex_none()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text)
                            .child(name.unwrap_or_else(|| p.name.clone())),
                    )
                })
                .children(shown.map(|shown| {
                    div()
                        .min_w(dp(0.))
                        .truncate()
                        .text_color(if p.name.is_empty() { t.text } else { t.text3 })
                        .child(shown)
                }))
                .when(mine, |d| {
                    d.child(pill(t, &t!("reading-you"), t.violet).flex_none())
                });
            let chip = div()
                .id(("detail-person", serial))
                .reader_stop(
                    self.key_stop(("detail-person", serial), cx),
                    f32::INFINITY,
                    t.violet,
                )
                // Copies the address: named by whom it is.
                .role(gpui::Role::Button)
                .aria_label(person(p))
                .aria_description(t!("reading-copy-address"))
                .relative()
                .flex()
                .flex_none()
                // No wider than its line: what is in it shortens instead.
                .max_w_full()
                .items_center()
                .px(dp(CHIP_PAD))
                .py(dp(3.))
                .rounded(dp(7.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .press(t)
                .child(who.child(measure))
                .children(copy_button)
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    this.hover_copy(&hover_key, *hovered, cx)
                }))
                .tooltip(tip(t.dark, t!("reading-copy-address"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.copy_text(key.clone(), address.clone(), cx)
                }));
            (chip_key, chip)
        };
        // The label as wide as the longest ("Reply-To") needs, and level with the first line
        // of its value: one address is 24pt tall, and several wrap under it.
        let row = |name: &str, value: AnyElement| {
            div()
                .flex()
                .items_start()
                .gap(dp(8.))
                .child(
                    div()
                        .w(dp(58.))
                        .h(dp(24.))
                        .flex()
                        .items_center()
                        .flex_none()
                        .text_size(dp(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text3)
                        .child(name.to_string()),
                )
                .child(div().flex_1().min_w(dp(0.)).child(value))
        };
        let sizes = self.chip_sizes.clone();
        let people =
            |list: &[mail::Person], field: &str, chip: &mut ChipFn, cx: &mut Context<Self>| {
                let room_key = format!("{base}/{field}");
                let room = sizes.borrow().get(&room_key).copied();
                let chips: Vec<_> = list.iter().map(|p| chip(p, room, cx)).collect();
                let lines = {
                    let known = sizes.borrow();
                    known.get(&room_key).copied().and_then(|room| {
                        // A chip showing "Copied" is that much wider, from the frame it shows.
                        let copied_w = known.get(COPIED_KEY).copied().unwrap_or(COPIED_GUESS);
                        let widths = chips
                            .iter()
                            .map(|(key, _)| {
                                let extra = if copied(key) { copied_w } else { 0. };
                                known.get(key).map(|w| w + extra)
                            })
                            .collect::<Option<Vec<_>>>()?;
                        Some(chip_lines(&widths, room))
                    })
                };
                // The room the lines have: the whole width the value has (not what the chips
                // take, which would only ever fit them), and the padding they start into.
                let noted = sizes.clone();
                let measure = gpui::canvas(
                    move |bounds, window, _| {
                        let room = from_screen(bounds.size.width) + CHIP_PAD;
                        let old = noted.borrow_mut().insert(room_key.clone(), room);
                        if old.is_none_or(|old| (old - room).abs() > 0.5) {
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full();
                let base = div().ml(dp(-CHIP_PAD));
                let chips_el = match lines {
                    // Broken by hand, each line with room for a copy button: a chip that opens
                    // pushes the ones after it along, and never off its line or out of the card.
                    Some(lines) => {
                        let mut chips = chips.into_iter().map(|(_, chip)| chip);
                        base.flex()
                            .flex_col()
                            .gap_y(dp(CHIP_GAP))
                            .children(lines.into_iter().map(|count| {
                                div()
                                    .flex()
                                    .gap_x(dp(CHIP_GAP))
                                    .children(chips.by_ref().take(count).collect::<Vec<_>>())
                            }))
                            .into_any_element()
                    }
                    // Not laid out yet: as they wrap.
                    None => base
                        .flex()
                        .flex_wrap()
                        .gap(dp(CHIP_GAP))
                        .children(chips.into_iter().map(|(_, chip)| chip))
                        .into_any_element(),
                };
                div()
                    .relative()
                    .w_full()
                    .child(measure)
                    .child(chips_el)
                    .into_any_element()
            };
        // The whole header as text, for "Copy all".
        let mut all = vec![t!("reading-copied-from", value = person(&header.from)).to_string()];
        let join = |list: &[mail::Person]| list.iter().map(person).collect::<Vec<_>>().join(", ");
        if !header.to.is_empty() {
            all.push(t!("reading-copied-to", value = join(&header.to)).to_string());
        }
        if !header.cc.is_empty() {
            all.push(t!("reading-copied-cc", value = join(&header.cc)).to_string());
        }
        if let Some(p) = &header.reply_to {
            all.push(t!("reading-copied-reply-to", value = person(p)).to_string());
        }
        let date = (header.date_ms > 0).then(|| exact_date(header.date_ms));
        if let Some(date) = &date {
            all.push(t!("reading-copied-date", value = date).to_string());
        }
        let all = all.join("\n");
        let all_key = format!("{base}/all");
        let all_done = copied(&all_key);
        let date_key = format!("{base}/date");
        let date_done = copied(&date_key);
        let hover = t.hover;
        let from = people(std::slice::from_ref(&header.from), "from", &mut chip, cx);
        let to = (!header.to.is_empty()).then(|| people(&header.to, "to", &mut chip, cx));
        let cc = (!header.cc.is_empty()).then(|| people(&header.cc, "cc", &mut chip, cx));
        let reply_to = header
            .reply_to
            .as_ref()
            .map(|p| people(std::slice::from_ref(p), "reply-to", &mut chip, cx));
        // In line with the text under it: the sender's name and the message.
        div()
            .ml(dp(40.))
            .flex()
            .flex_col()
            .gap(dp(6.))
            .pl(dp(14.))
            .pr(dp(10.))
            .pt(dp(10.))
            .pb(dp(8.))
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border)
            .shadow(vec![shadow(c(0x000000, 0.06), 1., 3., 0.)])
            .text_size(dp(12.5))
            .line_height(dp(18.))
            .child(row(&t!("reading-field-from"), from))
            .children(to.map(|v| row(&t!("reading-field-to"), v)))
            .children(cc.map(|v| row(&t!("reading-field-cc"), v)))
            .children(reply_to.map(|v| row(&t!("reading-field-reply-to"), v)))
            .children(date.map(|date| {
                let text = date.clone();
                let hover_key = date_key.clone();
                let copy_button = self.copy_button(t, &date_key, date_done, &t!("reading-copied"));
                row(
                    &t!("reading-field-date"),
                    // As wide as the date, as an address is.
                    div()
                        .flex()
                        .child(
                            div()
                                .id(("detail-date", index))
                                .reader_stop(
                                    self.key_stop(("detail-date", index), cx),
                                    7.,
                                    t.violet,
                                )
                                .role(gpui::Role::Button)
                                .aria_label(text.clone())
                                .aria_description(t!("reading-copy-date"))
                                .flex()
                                .items_center()
                                .whitespace_nowrap()
                                .ml(dp(-7.))
                                .px(dp(7.))
                                .py(dp(3.))
                                .rounded(dp(7.))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover))
                                .press(t)
                                .child(div().text_color(t.text2).child(date))
                                .children(copy_button)
                                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                    this.hover_copy(&hover_key, *hovered, cx)
                                }))
                                .tooltip(tip(t.dark, t!("reading-copy-date"), ""))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_text(date_key.clone(), text.clone(), cx)
                                })),
                        )
                        .into_any_element(),
                )
            }))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(dp(4.))
                    // As much room above Copy all as the card leaves below it.
                    .pt(dp(8.))
                    .mt(dp(2.))
                    .border_t_1()
                    .border_color(t.border)
                    .when_some(raw_target, |d, (account, subject)| {
                        let key = header.key.clone();
                        let message_id = header.message_id.clone();
                        let from = header.from.label().to_string();
                        d.child(
                            div()
                                .id(("detail-view-source", index))
                                .reader_stop(
                                    self.key_stop(("detail-view-source", index), cx),
                                    7.,
                                    t.violet,
                                )
                                .a11y_button(t!("reading-view-eml"))
                                .flex()
                                .items_center()
                                .gap(dp(6.))
                                .px(dp(8.))
                                .py(dp(4.))
                                .rounded(dp(7.))
                                .cursor_pointer()
                                .text_color(t.text2)
                                .font_weight(FontWeight::MEDIUM)
                                .hover(move |s| s.bg(hover))
                                .press(t)
                                .child(icon("file-code", 13., t.text2))
                                .child(t!("reading-view-eml"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    let host = window
                                        .root::<MessageWindow>()
                                        .flatten()
                                        .map(|_| window.window_handle());
                                    this.open_raw_source(
                                        account.clone(),
                                        key.clone(),
                                        message_id.clone(),
                                        subject.clone(),
                                        from.clone(),
                                        host,
                                        cx,
                                    )
                                })),
                        )
                    })
                    .child(
                        div()
                            .id(("detail-copy-all", index))
                            .reader_stop(
                                self.key_stop(("detail-copy-all", index), cx),
                                7.,
                                t.violet,
                            )
                            .a11y_button(if all_done {
                                t!("reading-copied")
                            } else {
                                t!("reading-copy-all")
                            })
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .px(dp(8.))
                            .py(dp(4.))
                            .rounded(dp(7.))
                            .cursor_pointer()
                            .text_color(if all_done { t.mint } else { t.text2 })
                            .font_weight(FontWeight::MEDIUM)
                            .hover(move |s| s.bg(hover))
                            .press(t)
                            .child(icon(
                                if all_done { "done" } else { "copy" },
                                13.,
                                if all_done { t.mint } else { t.text2 },
                            ))
                            .child(if all_done {
                                t!("reading-copied")
                            } else {
                                t!("reading-copy-all")
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(all_key.clone(), all.clone(), cx)
                            })),
                    ),
            )
    }

    /// A message's attachments, each with Quick Look and Save, in a row `width` wide (each
    /// name is cut to fit its card): the first `shown` of them. `pictures`: whether they show
    /// what they look like (`shows_file_pictures`).
    fn attachment_row(
        &self,
        t: &Theme,
        of: &MessageFiles,
        shown: usize,
        pictures: bool,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (attachments, base) = (&of.files[..shown], of.base);
        let account = of.account.as_deref();
        let all_picked = self.picked_attachments(of);
        let count = attachments.len();
        div()
            // The message's files, each with its name, kind and size, and its buttons.
            .id(("attachments", base))
            .role(gpui::Role::List)
            .aria_label(t!("reading-attachments-a11y"))
            .flex()
            .flex_wrap()
            .gap(dp(FILES_GAP))
            .children(attachments.iter().enumerate().map(|(i, att)| {
                let (preview, save) = (att.clone(), att.clone());
                let from = account.map(str::to_string);
                let save_from = from.clone();
                let (open, open_from) = (att.clone(), from.clone());
                // Not in the sample mail, which has no account to fetch the file from (an
                // email from a file has its files with it). A message attached opens in
                // Nimbra, everywhere.
                let opens = (!self.is_demo() || crate::eml_files::is_file(&att.message_id))
                    && (crate::eml_files::is_message(&att.name, &att.mime)
                        || (cfg!(not(target_os = "macos"))
                            && viewable(&att.name, &att.mime).is_some()));
                let picture = pictures
                    .then(|| self.file_picture(att, account, cx))
                    .flatten();
                // The room for a name: the card's widest, or the row's width when that is
                // less, less the card's fixed parts.
                let name_room = width.min(CARD_MAX) - card_fixed(picture.is_some());
                let key = attachment_key(att);
                let opening = opens && self.attachment_busy.get(&key) == Some(&Fetch::Open);
                let (glyph, tint) = file_look(&att.name, &att.mime);
                let (kind, size) = kind_and_size(att);
                // Its kind and size for a screen reader, in its language's words.
                let said = listening().then(|| crate::a11y::spoken_join([&kind, &size]));
                let about = [kind, size]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                // The file chosen in Files: brought into view once, and outlined for a moment
                // among others (for good, it looked picked).
                let target = self.file_target(att);
                let picked = all_picked.contains(&i);
                card(t)
                    .id(("attachment", base + i))
                    .group("attachment")
                    .when(picked, |d| d.bg(t.selected).border_color(t.violet))
                    .when(target, |d| {
                        d.relative()
                            .when(of.many(), |d| d.child(file_flash(t, att)))
                            .when(self.found_scroll.get(), |d| d.child(self.found_mark(0.)))
                    })
                    .role(gpui::Role::ListItem)
                    .aria_label(att.name.clone())
                    .when_some(said, |d, said| d.aria_description(said))
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(count)
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .pl(dp(8.))
                    .pr(dp(6.))
                    .py(dp(6.))
                    .max_w(dp(CARD_MAX))
                    // The file itself: a click on a PDF or an image opens it in the system's
                    // viewer, where there is no Quick Look. A stop for the keys only when it
                    // opens: else it would be one that does nothing, with no name.
                    .child(
                        div()
                            .id(("attachment-open", base + i))
                            .reader_stop(
                                opens
                                    .then(|| self.key_stop(("attachment-open", base + i), cx))
                                    .flatten(),
                                8.,
                                t.violet,
                            )
                            .debug_selector(move || format!("attachment-open-{}", base + i))
                            .map(|d| {
                                let of = of.clone();
                                let local = crate::eml_files::is_file(&att.message_id);
                                let files = move |this: &Self| this.attachments_to_drag(&of, i);
                                self.drags_out(d, local, t.dark, files, cx)
                            })
                            .flex()
                            .flex_1()
                            .min_w(dp(0.))
                            .items_center()
                            .gap(dp(10.))
                            .when(opens, |d| {
                                let accent = t.violet;
                                // Opens the file: named by it.
                                d.role(gpui::Role::Button)
                                    .aria_label(att.name.clone())
                                    .cursor_pointer()
                                    .hover(move |s| s.text_color(accent))
                            })
                            // ⌘ (Ctrl) or Shift picks it, as in Files.
                            .when(opens || of.many(), |d| {
                                let of = of.clone();
                                d.on_click(cx.listener(
                                    move |this, event: &gpui::ClickEvent, window, cx| {
                                        let keys = event.modifiers();
                                        if of.many() && (keys.secondary(cx) || keys.shift) {
                                            this.pick_attachment(&of, i, keys.shift, cx);
                                        } else if opens {
                                            this.fetch_attachment(
                                                open.clone(),
                                                open_from.as_deref(),
                                                Fetch::Open,
                                                message_window_of(window),
                                                cx,
                                            )
                                        }
                                    },
                                ))
                            })
                            .child({
                                let side = match picture {
                                    Some(_) => super::file_pictures::SIDE,
                                    None => TILE,
                                };
                                let tile = match picture.flatten() {
                                    Some(picture) if !opening => div()
                                        .flex_none()
                                        .size(dp(side))
                                        .rounded(dp(7.))
                                        .border_1()
                                        .border_color(t.border_strong)
                                        .child(gpui::img(picture).size_full().rounded(dp(6.))),
                                    _ => file_tile(tint, side).child(if opening {
                                        crate::ui::spinning(
                                            icon("reload", side / 2., gpui::white()),
                                            Duration::from_millis(900),
                                        )
                                        .into_any_element()
                                    } else {
                                        icon(glyph, (side * 8. / 15.).round(), gpui::white())
                                            .into_any_element()
                                    }),
                                };
                                if of.many() {
                                    self.attachment_pick_box(t, of, i, picked, tile, cx)
                                        .into_any_element()
                                } else {
                                    tile.into_any_element()
                                }
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    // One line, however long, cut to fit with "…": GPUI's own
                                    // ellipsis measures the text before the card has its width,
                                    // so a long name ran on over Quick Look and Save.
                                    .child(
                                        div()
                                            .id(("attachment-name", base + i))
                                            // The whole name, for when the line cuts it short.
                                            .tooltip(tip(t.dark, &att.name, ""))
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .child(fit_name(&att.name, name_room, cx)),
                                    )
                                    .child(meta(about, t.text3)),
                            ),
                    )
                    // Preview (or Show in Folder) and Save side by side, closer to each
                    // other than to the name.
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(dp(BUTTONS_GAP))
                            .child({
                                // Quick Look on the Mac; elsewhere the file saved and shown in its
                                // folder, selected.
                                let (look, glyph, label) = if is_calendar(&att.name, &att.mime) {
                                    (Fetch::Open, "calendar", t!("reading-add-to-calendar"))
                                } else if cfg!(target_os = "macos") {
                                    (Fetch::Preview, "eye", t!("reading-quick-look"))
                                } else {
                                    (Fetch::Show, "folder", t!("reading-show-in-folder"))
                                };
                                let busy = self.attachment_busy.get(&key) == Some(&look);
                                attachment_button(t, glyph, busy, false)
                                    .id(("attachment-preview", base + i))
                                    .reader_stop(
                                        self.key_stop(("attachment-preview", base + i), cx),
                                        8.,
                                        t.violet,
                                    )
                                    .press(t)
                                    .role(gpui::Role::Button)
                                    .labelled_tip(t.dark, label, "")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.fetch_attachment(
                                            preview.clone(),
                                            from.as_deref(),
                                            look,
                                            message_window_of(window),
                                            cx,
                                        )
                                    }))
                            })
                            .child({
                                let busy = self.attachment_busy.get(&key) == Some(&Fetch::Save);
                                let saved = self.attachment_saved.contains_key(&key);
                                let label = match (saved, self.save_to.ask) {
                                    (true, true) => t!("reading-saved"),
                                    (false, true) => t!("reading-save-ask"),
                                    (true, false) => {
                                        t!("reading-saved-to", folder = self.save_to.name())
                                    }
                                    (false, false) => {
                                        t!("reading-save-to", folder = self.save_to.name())
                                    }
                                };
                                attachment_button(
                                    t,
                                    if saved { "done" } else { "download" },
                                    busy,
                                    saved,
                                )
                                .id(("attachment-save", base + i))
                                .reader_stop(
                                    self.key_stop(("attachment-save", base + i), cx),
                                    8.,
                                    t.violet,
                                )
                                .press(t)
                                .role(gpui::Role::Button)
                                .labelled_tip(t.dark, label, "")
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.fetch_attachment(
                                            save.clone(),
                                            save_from.as_deref(),
                                            Fetch::Save,
                                            message_window_of(window),
                                            cx,
                                        )
                                    },
                                ))
                            }),
                    )
            }))
    }

    /// A message's attachments (`base` as `attachment_row` takes it), indented as
    /// `attachments_indent` says in a column `width` wide: all of them under its text, or
    /// over it (Settings › Reading) as many as two lines hold, the rest behind "+N more"
    /// until it is pressed. `None` when it has none.
    #[allow(clippy::too_many_arguments)]
    fn message_files(
        &self,
        t: &Theme,
        m: &Mail,
        header: &Header,
        base: usize,
        width: f32,
        under_email: bool,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let attachments = header.attachments.as_slice();
        if attachments.is_empty() {
            return None;
        }
        let above = self.settings.attachments_above;
        let indent = attachments_indent(under_email && !above);
        let width = width - indent;
        let all = (self.thread_key(m), base);
        // The file chosen in Files shows, however many are above it.
        let target = attachments.iter().any(|att| self.file_target(att));
        // Save all, after them all, with two or more.
        let save_all = (attachments.len() > 1).then(|| save_all_width(cx));
        let pictures = self.shows_file_pictures(m, header);
        let shown = if above && !target && !self.all_files.contains(&all) {
            let cards: Vec<f32> = attachments
                .iter()
                .map(|att| card_width(att, Self::has_file_picture(pictures, att), width, cx))
                .collect();
            let with_save: Vec<f32> = cards.iter().copied().chain(save_all).collect();
            if two_lines(&with_save, width, FILES_GAP, |_| 0.) == with_save.len() {
                attachments.len()
            } else {
                two_lines(&cards, width, FILES_GAP, |n| {
                    more_width(&t!("reading-more-files", n = n), cx)
                        + save_all.map_or(0., |w| FILES_GAP + w)
                })
            }
        } else {
            attachments.len()
        };
        let rest = attachments.len() - shown;
        let of = MessageFiles {
            thread: all.0.clone(),
            base,
            account: m.account.clone(),
            files: attachments.into(),
        };
        let picking = !self.picked_attachments(&of).is_empty();
        let row = self.attachment_row(t, &of, shown, pictures, width, cx);
        Some(
            row.pl(dp(indent))
                .when(rest > 0, |d| {
                    let id = ("more-files", base);
                    d.child(
                        card(t)
                            .id(id)
                            .reader_stop(self.key_stop(id, cx), 8., t.violet)
                            .role(gpui::Role::Button)
                            .aria_label(t!("reading-more-files-a11y", n = rest))
                            .aria_expanded(false)
                            .flex()
                            .items_center()
                            .px(dp(MORE_PAD))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text2)
                            .cursor_pointer()
                            .press(t)
                            .child(t!("reading-more-files", n = rest))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.all_files.insert(all.clone());
                                cx.notify();
                            })),
                    )
                })
                .when(save_all.is_some(), |d| {
                    d.child(self.save_all_card(t, &of, cx))
                })
                .when(picking, |d| d.child(self.pick_all_card(t, &of, cx))),
        )
    }

    /// What the conversation carries, under its subject: its labels, each with its remove
    /// button, when it comes back if it is snoozed, and the other accounts holding a copy.
    /// With them, for a lone label, its width: it sits beside the subject.
    fn thread_tags(
        &self,
        t: &Theme,
        mail: &Mail,
        cx: &mut Context<Self>,
    ) -> Option<(AnyElement, Option<f32>)> {
        let account = self.account_of(mail).to_string();
        // Label ids are each account's own: another account's would get the wrong names.
        let labels: Vec<(usize, mail::Label, Hsla)> = if account == self.account_id {
            self.thread_labels(mail)
                .into_iter()
                .map(|(index, label)| (index, label, self.label_tint(t, &account, index)))
                .collect()
        } else {
            Vec::new()
        };
        let snoozed = super::threads::snooze_of(
            self.snoozed.iter().chain(&self.snoozed_elsewhere),
            &self.account_id,
            &account,
            mail.id.as_deref(),
        );
        let also_in = self.also_in(mail);
        let alone = labels.len() == 1 && snoozed.is_none() && also_in.is_none();
        let width = labels.first().filter(|_| alone).map(|(_, label, _)| {
            let name = short(&self.label_shown(&account, &label.name), 30);
            // Its border, padding, dot, gaps and ×.
            text_width(&name, 12., crate::theme::SANS, cx).ceil() + 2. + 8. + 6. + 12. + 16. + 2.
        });
        let thread = (message_window::key_of(mail), account);
        let count = labels.len();
        let labels = (count > 0).then(|| {
            div()
                .id("thread-labels")
                .role(gpui::Role::List)
                .aria_label(t!("reading-labels-a11y"))
                .flex()
                .flex_wrap()
                .gap(dp(6.))
                .children(
                    labels
                        .into_iter()
                        .enumerate()
                        .map(|(n, (index, label, tint))| {
                            let hover = t.hover;
                            let id = label.id.clone();
                            let take_off = if label.is_tag() {
                                t!("reading-remove-tag")
                            } else {
                                t!("reading-remove-label")
                            };
                            let (key, account) = thread.clone();
                            let name = self.label_shown(&account, &label.name);
                            div()
                                .id(("thread-label", index))
                                .debug_selector(move || format!("thread-label-{n}"))
                                .role(gpui::Role::ListItem)
                                .when(listening(), |d| d.aria_label(name.to_string()))
                                .aria_position_in_set(n + 1)
                                .aria_size_of_set(count)
                                .flex()
                                .items_center()
                                .gap(dp(6.))
                                .pl(dp(8.))
                                // Its × has the same room on its right as over and
                                // under it.
                                .pr(dp(2.))
                                .py(dp(2.))
                                .rounded_full()
                                .bg(t.hover)
                                .border_1()
                                .border_color(t.border)
                                .child(div().size(dp(6.)).rounded_full().bg(tint))
                                .child(meta(short(&name, 30), t.text2))
                                .child(
                                    // Drawn 16 across, taking the pointer over 24.
                                    crate::ui::small_target(16.)
                                        .id(("remove-label", index))
                                        .reader_stop(
                                            self.key_stop(("remove-label", index), cx),
                                            f32::INFINITY,
                                            t.violet,
                                        )
                                        .cursor_pointer()
                                        .role(gpui::Role::Button)
                                        .labelled_tip(t.dark, take_off, "")
                                        .when(listening(), |d| d.aria_description(name.to_string()))
                                        .child(
                                            // The kit's `x` icon, centred as the
                                            // recipient chip's (a "×" letter sits low).
                                            crate::ui::small_target_face(16.)
                                                .debug_selector(move || {
                                                    format!("thread-label-x-{n}")
                                                })
                                                .rounded_full()
                                                .group_hover(crate::ui::TARGET_GROUP, move |s| {
                                                    s.bg(hover)
                                                })
                                                .child(crate::ui::icon("x", 10., t.text3)),
                                        )
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if let Some(row) =
                                                this.row_to_act_on(&key, &account, cx)
                                            {
                                                this.remove_label(row, id.clone(), cx)
                                            }
                                        })),
                                )
                        }),
                )
        });
        let snoozed = snoozed.map(|(name, when)| {
            super::threads::snooze_chip(t, name, t!("reading-snoozed-until", when = when))
                .max_w_full()
                .overflow_hidden()
        });
        let also_in = also_in.map(|accounts| {
            let also_in = t!("reading-also-in", accounts = accounts);
            div()
                .id("also-in")
                .role(gpui::Role::Label)
                .aria_label(also_in.clone())
                .max_w_full()
                .text_size(dp(12.))
                .line_height(dp(18.))
                .text_color(t.text3)
                .truncate()
                .child(also_in)
        });
        if labels.is_none() && snoozed.is_none() && also_in.is_none() {
            return None;
        }
        let tags = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(dp(10.))
            .gap_y(dp(6.))
            .min_w(dp(0.))
            .children(labels)
            .children(snoozed)
            .children(also_in);
        Some((tags.into_any_element(), width))
    }

    /// The thread's Trash or Spam notice, under the subject; nothing when it has none, so the
    /// column's gap is not taken twice.
    pub(super) fn thread_banners(
        &self,
        t: &Theme,
        mail: &Mail,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        // Labels are gathered from every message in the thread, so one deleted (or spam)
        // message would mark the whole conversation. Like Gmail, only a conversation that is
        // in that mailbox (or no longer in the inbox) gets the banner.
        let has = |l: &str| mail.labels.iter().any(|x| x == l);
        let inbox = has("INBOX");
        let key = message_window::key_of(mail);
        let account = self.account_of(mail).to_string();
        // The open mailbox says where a thread is only if the thread is in its list: a
        // message window can show one from another mailbox or account.
        let listed = self.row_of(&key, &account).is_some();
        let spam = (listed && self.mailbox.base() == View::Spam) || (has("SPAM") && !inbox);
        let trash = (listed && self.mailbox.base() == View::Trash) || (has("TRASH") && !inbox);
        let aside = aside_line(mail);
        if !trash && !spam && aside.is_none() {
            return None;
        }
        let thread = (key, account);
        let (restore, not_spam, shows) = (thread.clone(), thread.clone(), thread.clone());
        let banners = div()
            .flex()
            .flex_col()
            .gap(dp(10.))
            // What the conversation sets aside here (deleted, in Spam, or elsewhere when it is
            // listed in Trash or Spam), shown in place on asking, as Gmail does.
            .when_some(aside, |d, line| {
                let showing = mail.showing_aside;
                d.child(
                    notice(t, None)
                        .items_center()
                        .child(icon(
                            if mail.listed_in.is_some() {
                                "inbox"
                            } else {
                                "trash"
                            },
                            15.,
                            t.text3,
                        ))
                        .child(
                            div()
                                .id("aside-note")
                                .role(gpui::Role::Label)
                                .aria_value(line.clone())
                                .flex_1()
                                .min_w(dp(0.))
                                .child(line),
                        )
                        .child(
                            button(
                                t,
                                ButtonKind::Secondary,
                                &if showing {
                                    t!("reading-aside-hide")
                                } else {
                                    t!("reading-aside-show")
                                },
                                None,
                            )
                            .id("show-aside")
                            .reader_stop(self.key_stop("show-aside", cx), 9., t.violet)
                            .a11y_button(if showing {
                                t!("reading-aside-hide")
                            } else {
                                t!("reading-aside-show")
                            })
                            .aria_expanded(showing)
                            .flex_none()
                            .press_soft()
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    for m in this.copies_of(&shows) {
                                        m.show_aside(!showing);
                                    }
                                    // And as it is shown while it is read again.
                                    if let Some(held) = &mut this.held {
                                        held.show_aside(!showing);
                                    }
                                    // Out of sight, none of their files stays picked.
                                    if showing {
                                        this.picked_attachments.remove(&shows);
                                    }
                                    cx.notify();
                                },
                            )),
                        ),
                )
            })
            .when(trash, |d| {
                d.child(
                    notice(t, None)
                        .items_center()
                        .child(icon("trash", 15., t.text3))
                        // The sentence wraps; the button keeps its size and stays inside.
                        .child({
                            let note = if self.own_servers() {
                                t!("reading-in-trash-own-server")
                            } else {
                                t!("reading-in-trash-gmail")
                            };
                            div()
                                .id("in-trash-note")
                                .role(gpui::Role::Label)
                                .aria_value(note.clone())
                                .flex_1()
                                .min_w(dp(0.))
                                .child(note)
                        })
                        .child(
                            button(t, ButtonKind::Secondary, &t!("reading-restore"), None)
                                .id("restore")
                                .reader_stop(self.key_stop("restore", cx), 9., t.violet)
                                .a11y_button(t!("reading-restore"))
                                .flex_none()
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let (key, account) = &restore;
                                    if let Some(row) = this.row_to_act_on(key, account, cx) {
                                        this.remove_thread(row, mail::Change::Untrash, cx)
                                    }
                                })),
                        ),
                )
            })
            .when(spam, |d| {
                d.child(
                    notice(t, Some(t.rose))
                        .items_center()
                        .child(icon("bell", 15., t.rose))
                        .child(
                            div()
                                .id("in-spam-note")
                                .role(gpui::Role::Label)
                                .aria_value(t!("reading-in-spam"))
                                .flex_1()
                                .min_w(dp(0.))
                                .child(t!("reading-in-spam")),
                        )
                        .child(
                            button(t, ButtonKind::Secondary, &t!("reading-not-spam"), None)
                                .id("not-spam")
                                .reader_stop(self.key_stop("not-spam", cx), 9., t.violet)
                                .a11y_button(t!("reading-not-spam"))
                                .flex_none()
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let (key, account) = &not_spam;
                                    if let Some(row) = this.row_to_act_on(key, account, cx) {
                                        this.remove_thread(row, mail::Change::NotSpam, cx)
                                    }
                                })),
                        ),
                )
            });
        Some(banners)
    }

    /// The sign-in or verification code the latest message gives (`codes`), large, with
    /// Copy code, under the subject as Gmail shows it. Not for mail in Spam (a label, or
    /// the Spam folder open), mail that failed DMARC, or the account's own. Only a click
    /// copies it.
    pub(super) fn code_card(&self, t: &Theme, m: &Mail, cx: &mut Context<Self>) -> Option<Div> {
        let header = &m.header;
        let doubtful = header.own_copy
            || header.authenticity == mail::Authenticity::Fail
            || m.listed_in == Some(mail::Bin::Spam)
            || m.labels.iter().any(|l| l == "SPAM")
            || self.mailbox.base() == View::Spam;
        if doubtful || self.in_drafts() {
            return None;
        }
        let code = nimbra_core::codes::code(&m.subject, self.latest_blocks(m))?;
        let (thread, account) = self.thread_key(m);
        let key = format!("code/{account}/{thread}/{}", header.message_id);
        let copied = self
            .copied
            .as_ref()
            .is_some_and(|(k, at)| *k == key && at.elapsed().as_millis() < 1400);
        let digit = |d: char| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(dp(26.))
                .h(dp(34.))
                .rounded(dp(6.))
                .bg(t.surface)
                .border_1()
                .border_color(t.border)
                .font_family(crate::theme::MONO)
                .text_size(dp(20.))
                .font_weight(FontWeight::MEDIUM)
                .child(d.to_string())
        };
        let copy = if copied {
            // A secondary button (`ButtonKind::Secondary`'s frame), with the check: 1 less
            // padding for its border, so it is as tall as Copy code was.
            let (selected, strong) = (t.selected, t.border_strong);
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(6.))
                .px(dp(13.))
                .py(dp(5.))
                .rounded(dp(9.))
                .cursor_pointer()
                .bg(t.hover)
                .border_1()
                .border_color(t.border_strong)
                .hover(move |s| s.bg(selected).border_color(strong))
                .text_color(t.text)
                .font_weight(FontWeight::SEMIBOLD)
                .child(icon("done", 14., t.mint))
                .child(t!("reading-copied"))
        } else {
            button(t, ButtonKind::Primary, &t!("reading-copy-code"), None)
        };
        Some(
            notice(t, None)
                .flex_wrap()
                .items_center()
                .child(
                    div()
                        // The code itself, named "Verification code".
                        .id("code-value")
                        .role(gpui::Role::Label)
                        .aria_label(t!("reading-code"))
                        .aria_value(code.clone())
                        .flex()
                        .flex_col()
                        .gap(dp(8.))
                        .flex_1()
                        .child(meta(t!("reading-code"), t.text3))
                        .child(div().flex().gap(dp(5.)).children(code.chars().map(digit))),
                )
                .child(
                    copy.id("copy-code")
                        .reader_stop(self.key_stop("copy-code", cx), 9., t.violet)
                        .a11y_button(if copied {
                            t!("reading-copied")
                        } else {
                            t!("reading-copy-code")
                        })
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_text(key.clone(), code.clone(), cx)
                        })),
                ),
        )
    }

    /// One card for each event in the conversation's calendar invitations (`invite.rs`),
    /// under its subject: what, when, where, a number to call and a link to join, with
    /// Add to Calendar. An update keeps its event's UID, so the newest message's copy
    /// stands for it, wherever in the conversation the invitation is (folded or hidden).
    /// An invitation not read yet is fetched, once.
    pub(super) fn event_cards(&self, t: &Theme, m: &Mail, cx: &mut Context<Self>) -> Option<Div> {
        let mut events: Vec<(&crate::invite::Event, &mail::Attachment)> = Vec::new();
        // `earlier` is newest first, after the latest.
        let files = std::iter::once(&m.header.attachments)
            .chain(m.earlier.iter().map(|e| &e.header.attachments))
            .flatten()
            .filter(|a| is_calendar(&a.name, &a.mime) && a.size <= MOST_INVITE);
        for att in files {
            match self
                .invites
                .get(&(att.message_id.clone(), att.attachment_id.clone()))
            {
                Some(Some(found)) => {
                    for event in found {
                        if event.uid.is_empty() || !events.iter().any(|(e, _)| e.uid == event.uid) {
                            events.push((event, att));
                        }
                    }
                }
                Some(None) => {}
                None => {
                    let (att, account, this) = (att.clone(), m.account.clone(), cx.entity());
                    cx.defer(move |cx| {
                        this.update(cx, |this, cx| this.read_invite(att, account, cx))
                    });
                }
            }
        }
        if events.is_empty() {
            return None;
        }
        Some(
            div().flex().flex_col().gap(dp(10.)).children(
                events
                    .into_iter()
                    .enumerate()
                    .map(|(i, (event, att))| self.event_card(t, m, event, att, i, cx)),
            ),
        )
    }

    fn event_card(
        &self,
        t: &Theme,
        m: &Mail,
        event: &crate::invite::Event,
        att: &mail::Attachment,
        i: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        use crate::invite::When;
        use crate::when::{self, Pattern};
        use chrono::Datelike as _;
        let day = event.start.date();
        let today = chrono::Local::now().date_naive();
        let date = |d: chrono::NaiveDate| {
            let pattern = if d.year() == today.year() {
                when::FULL_DAY
            } else {
                when::DAY_MONTH_YEAR
            };
            when::day(d, pattern)
        };
        let at = |w: When, pattern: Pattern| match w {
            When::Day(d) => date(d),
            When::At(at) => when::local(at, pattern),
        };
        let range = |start: String, end: String| {
            t!("reading-event-range", start = start, end = end).to_string()
        };
        let span = match (event.start, event.end) {
            (When::Day(d), None) => {
                format!("{} · {}", date(d), t!("reading-event-all-day"))
            }
            (When::Day(d), Some(end)) => range(date(d), date(end.date())),
            (When::At(start), None) => {
                format!("{} · {}", date(day), when::local(start, when::TIME))
            }
            (When::At(start), Some(end)) if end.date() == day => format!(
                "{} · {}",
                date(day),
                range(when::local(start, when::TIME), at(end, when::TIME))
            ),
            (start, Some(end)) => range(
                at(start, when::WEEKDAY_DAY_TIME),
                at(end, when::WEEKDAY_DAY_TIME),
            ),
        };
        let line = |glyph: &str, tint: Hsla, text: String| {
            div()
                .flex()
                .items_start()
                .gap(dp(8.))
                .text_color(t.text2)
                .child(div().flex_none().pt(dp(2.)).child(icon(glyph, 14., tint)))
                .child(div().flex_1().min_w(dp(0.)).child(text))
        };
        let account = m.account.clone();
        let invitation = att.clone();
        let phone_key = format!("event-phone-{i}");
        let copied = self.copied.as_ref().is_some_and(|(k, _)| *k == phone_key);
        // For a screen reader: the event by its title, with when, where, and whether it
        // was called off.
        let title = event.title.clone().unwrap_or_else(|| m.subject.to_string());
        let about = listening().then(|| {
            crate::a11y::spoken_join(
                [
                    event
                        .cancelled
                        .then(|| t!("reading-event-cancelled").to_string()),
                    Some(span.clone()),
                    event.location.clone(),
                ]
                .into_iter()
                .flatten(),
            )
        });
        notice(t, None)
            .id(("event", i))
            .role(gpui::Role::Group)
            .aria_label(title.clone())
            .when_some(about, |d, about| d.aria_description(about))
            .items_start()
            // A day on a calendar page: the month over the day.
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .items_center()
                    .w(dp(48.))
                    .rounded(dp(10.))
                    .overflow_hidden()
                    .bg(t.surface)
                    .border_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .w_full()
                            .py(dp(2.))
                            // The page's corners, inside its border.
                            .rounded_t(dp(9.))
                            .flex()
                            .justify_center()
                            .bg(if event.cancelled { t.text3 } else { t.rose })
                            .text_color(gpui::white())
                            .text_size(dp(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(crate::i18n::upper(&when::day(day, when::SHORT_MONTH))),
                    )
                    .child(
                        div()
                            .py(dp(4.))
                            .text_size(dp(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(day.day().to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(dp(0.))
                    .flex_col()
                    .gap(dp(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(8.))
                            .child(
                                div()
                                    .min_w(dp(0.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .when(event.cancelled, |d| d.line_through().text_color(t.text3))
                                    .child(title),
                            )
                            .when(event.cancelled, |d| {
                                d.child(
                                    div()
                                        .flex_none()
                                        .px(dp(6.))
                                        .rounded_full()
                                        .bg(t.rose.opacity(0.12))
                                        .child(meta(t!("reading-event-cancelled"), t.rose)),
                                )
                            }),
                    )
                    .child(line("clock", t.text3, span))
                    .children(
                        event
                            .location
                            .clone()
                            .map(|place| line("map-pin", t.text3, place)),
                    )
                    .children(event.phone.clone().map(|number| {
                        let key = phone_key.clone();
                        let hover = t.hover;
                        // A check mark for a moment once copied.
                        let (glyph, tint) = if copied {
                            ("done", t.mint)
                        } else {
                            ("phone", t.text3)
                        };
                        line(glyph, tint, number.clone())
                            .id(("event-phone", i))
                            .reader_stop(self.key_stop(("event-phone", i), cx), 6., t.violet)
                            .self_start()
                            .px(dp(4.))
                            .mx(dp(-4.))
                            .cursor_pointer()
                            .rounded(dp(6.))
                            .hover(move |s| s.bg(hover))
                            .role(gpui::Role::Button)
                            .labelled_tip(t.dark, t!("reading-event-copy-phone"), "")
                            .aria_description(number.clone())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(key.clone(), number.clone(), cx)
                            }))
                    }))
                    .when(!event.cancelled, |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(dp(8.))
                                .pt(dp(4.))
                                .children(event.link.clone().map(|link| {
                                    button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("reading-event-join"),
                                        None,
                                    )
                                    .id(("event-join", i))
                                    .reader_stop(self.key_stop(("event-join", i), cx), 9., t.violet)
                                    .a11y_button(t!("reading-event-join"))
                                    .aria_description(link.clone())
                                    .press_soft()
                                    // Where it goes, before it is followed.
                                    .tooltip(tip(t.dark, link.clone(), ""))
                                    .on_click(move |_, _, cx| cx.open_url(&link))
                                }))
                                .child(
                                    button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("reading-add-to-calendar"),
                                        None,
                                    )
                                    .id(("event-add", i))
                                    .reader_stop(self.key_stop(("event-add", i), cx), 9., t.violet)
                                    .a11y_button(t!("reading-add-to-calendar"))
                                    .press_soft()
                                    .on_click(cx.listener(
                                        move |this, _, window, cx| {
                                            this.fetch_attachment(
                                                invitation.clone(),
                                                account.as_deref(),
                                                Fetch::Open,
                                                message_window_of(window),
                                                cx,
                                            )
                                        },
                                    )),
                                ),
                        )
                    }),
            )
    }

    /// Reads a calendar invitation's events (`event_cards`), through the account of the
    /// conversation it is in; the sample mail's is made here.
    pub(super) fn read_invite(
        &mut self,
        att: mail::Attachment,
        account: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let key = (att.message_id.clone(), att.attachment_id.clone());
        if self.invites.contains_key(&key) {
            return;
        }
        // An email from a file has its invitation with it (`eml_files`).
        let local = crate::eml_files::is_file(&att.message_id);
        if self.is_demo() && !local {
            let events = crate::invite::events(crate::data::SAMPLE_INVITE);
            self.invites.insert(key, Some(events));
            cx.notify();
            return;
        }
        let client = if local {
            None
        } else {
            let Some(client) = self.client_for(account.as_deref()) else {
                return;
            };
            Some(client)
        };
        self.invites.insert(key.clone(), None);
        cx.spawn(async move |this, cx| {
            // Read off the main thread: the file is anyone's.
            let events = within(cx.background_executor(), move || {
                let bytes = match client {
                    Some(client) => download_attachment(&*client, &att)?,
                    None => crate::eml_files::attachment(&att.message_id, &att.attachment_id)
                        .ok_or_else(|| anyhow::anyhow!("the message is no longer open"))?,
                };
                Ok(crate::invite::events(&String::from_utf8_lossy(&bytes)))
            })
            .await
            .ok();
            this.update(cx, |this, cx| {
                this.invites.insert(key, events);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A thread's subject, with its label at its right when it has only one, else what it
    /// carries on a line under it (`thread_tags`). `width` is what the two have together.
    pub(super) fn subject_row(
        &self,
        t: &Theme,
        mail: &Mail,
        size: f32,
        width: f32,
        selectable: &super::selection::Selectable,
        cx: &mut Context<Self>,
    ) -> Div {
        const GAP: f32 = 16.;
        // The open-all button's box (30pt, its 14pt icon in the middle), pulled past the
        // edge so the icon sits over the messages' arrows.
        const OUT: f32 = (30. - 14.) / 2.;
        // As much space before it as after it in the original view (its side less `OUT`).
        const ICON_GAP: f32 = ORIGINAL_SIDE - OUT;
        let tags = self.thread_tags(t, mail, cx);
        // Two fifths of the row at most, so the subject keeps the rest.
        let tag_w = tags
            .as_ref()
            .and_then(|(_, w)| *w)
            .filter(|w| *w <= width * 0.4);
        let beside = tag_w.is_some();
        // A conversation opens all its messages, or puts them back as it first shows.
        let conversation = !mail.earlier.is_empty();
        let taken = tag_w.map_or(0., |w| w + GAP)
            + if conversation {
                30. - OUT + if beside { ICON_GAP } else { GAP }
            } else {
                0.
            };
        let title = balance_title(&mail.shown_subject(), size, (width - taken).max(0.), cx);
        // Selectable as the messages' text is, ahead of it (`selection::SUBJECT`).
        let id = super::selection::SUBJECT;
        let selected = self
            .selection_in(&selectable.place)
            .and_then(|s| s.in_block(id, title.len()));
        let styled = StyledText::new(title).with_highlights(super::selection::with_selection(
            Vec::new(),
            selected,
            t.violet.opacity(0.3),
        ));
        let layout = styled.layout().clone();
        let tags = tags.map(|(tags, _)| tags);
        let (next_to, under) = if beside { (tags, None) } else { (None, tags) };
        let row = div()
            .flex()
            // The label sits in the middle of the subject, however many lines it takes.
            .items_center()
            .gap(dp(GAP))
            .child(
                self.select_on_press(id, layout, selectable, cx)
                    // The conversation's title for a screen reader: its one heading at
                    // level 1, the messages' own headings under it.
                    .id("subject")
                    .role(gpui::Role::Heading)
                    .aria_level(1)
                    .aria_label(mail.shown_subject())
                    .accessibility_id("reader-subject")
                    .flex_1()
                    .min_w(dp(0.))
                    .child(subject_title(styled, size, t.text)),
            )
            .children(next_to.map(|tags| div().flex_none().child(tags)))
            .when(conversation, |d| {
                let target = self.thread_key(mail);
                let expanded: Vec<bool> = mail.earlier.iter().map(|e| e.expanded).collect();
                // All open once every message is: the latest always is.
                let open = !expanded.iter().all(|e| *e);
                let (name, hint) = if open {
                    ("unfold", t!("reading-expand-all"))
                } else {
                    ("fold", t!("reading-collapse-all"))
                };
                d.child(
                    icon_button(t, name)
                        .id("open-all")
                        .reader_stop(self.key_stop("open-all", cx), 8., t.violet)
                        .press(t)
                        .when(beside, |b| b.ml(dp(ICON_GAP - GAP)))
                        // Its icon over the messages' arrows (`fold_arrow`), at the edge.
                        .mr(dp(-OUT))
                        .role(gpui::Role::Button)
                        .labelled_tip(t.dark, hint, "")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_all(&target, &expanded, open, cx)
                        })),
                )
            });
        match under {
            Some(tags) => div().flex().flex_col().gap(dp(8.)).child(row).child(tags),
            None => row,
        }
    }

    /// A message's body in the conversation: its email in its own formatting (from the
    /// conversation's web views, in the original view) when it has HTML and its web view
    /// is up, else its text drawn natively. `index` is 0 for the latest, `k + 1` for
    /// `earlier[k]`. `gap_under` is the column's space under it (see `email_frame`).
    fn message_text(
        &self,
        t: &Theme,
        conv: &Conversation,
        index: usize,
        gap_under: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let m = conv.mail;
        let (blocks, header) = match index {
            0 => (self.latest_blocks(m), &m.header),
            k => {
                let e = &m.earlier[k - 1];
                (&e.blocks[..], &e.header)
            }
        };
        let slot = conv.emails.and_then(|(views, thread)| {
            views.slot(&crate::mail_views::message_key(thread, m, index))
        });
        let thread = conv
            .emails
            .map_or_else(|| self.original_thread(m), |(_, thread)| thread.to_string());
        let key = crate::mail_views::message_key(&thread, m, index);
        let shown = self.history_shown.contains(&key);
        // Its email's page dark, as the frame under it shows until it has painted.
        let darkened = self.darkens_mail() && !self.light_shown.contains(&key);
        // A reply just sent: its words at once, while its email's new view loads, rather
        // than a blank where the composer was.
        let sent_now = slot
            .as_ref()
            .filter(|slot| slot.waiting() && super::outgoing::on_its_way(header))
            .map(|_| {
                let account = self.account_of(m);
                self.message_body(
                    t,
                    blocks,
                    index * BLOCK_IDS,
                    conv.selectable,
                    account,
                    m,
                    header,
                    &thread,
                    cx,
                )
                .mt(dp(FOLD_LINE_PAD + ORIGINAL_GAP))
                .px(dp(ORIGINAL_SIDE))
            });
        // Not in a column narrower than its pane: the bar is clear of it there.
        let beside = match conv.widest {
            Some(widest) if conv.column >= widest => 0.,
            _ => crate::scrollbars::beside_email(),
        };
        let frame = |slot: std::rc::Rc<crate::mail_views::Slot>, gap_under, line| {
            // Its Try again, when its page never drew: a stop for the keyboard.
            let retry = slot
                .failed()
                .then(|| self.key_stop(("email-retry", slot.id() as usize), cx))
                .flatten();
            let frame = email_frame(
                slot,
                ORIGINAL_SIDE,
                gap_under,
                conv.lead,
                Some(conv.fold_lead.clone()),
                darkened,
                self.folds_moving() || conv.scrolling,
                line,
                t,
                retry,
            )
            .pr(dp(beside));
            match conv.emails {
                Some((views, _)) => views.under_emails(frame),
                None => frame,
            }
        };
        // The message, and when it has quoted history (`quoted.rs`), that history while
        // shown, under the toggle; `indent` is where the toggle lines up with the text.
        // Before its view is made at launch: last time's picture of it, where it will be.
        let first = conv
            .emails
            .filter(|_| slot.is_none())
            .and_then(|(views, _)| views.first_look_for(&key));
        if let Some((picture, seen, height)) = first {
            return div()
                .id(("email-picture", index))
                .ml(dp(-ORIGINAL_SIDE))
                .mr(dp(-ORIGINAL_SIDE))
                .mb(dp(-gap_under))
                .pr(dp(beside))
                .border_t_1()
                .border_color(t.border)
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(height))
                        .overflow_hidden()
                        .bg(if darkened { t.surface } else { gpui::white() })
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left(px(conv.lead))
                                .right_0()
                                .child(gpui::img(picture).w_full().h(px(seen))),
                        ),
                );
        }
        let edits = self.draft_message(m) == Some(index);
        let (body, history, indent) = match slot {
            Some(slot) => {
                // A draft's clicks are the app's, which opens it (`edits_on_click`).
                slot.view.set_click_through(edits);
                let has = slot.has_history();
                // The email's words for a screen reader, its own and its quoted history's
                // apart as its views show them, wherever the page itself is not read in its
                // place: on Windows the web view is a pane beside the window's tree, not here
                // (`webview::windows::name_for_screen_readers`); on a Mac and on Linux the
                // page is in the tree under its element once it is hosted (`hosted`, below),
                // and then none of its words are copied.
                let cut = (has && listening())
                    .then(|| self.text_cuts.history(&key, blocks))
                    .flatten();
                let (own_blocks, old_blocks) = match cut {
                    Some(cut) => (&blocks[..cut], &blocks[cut..]),
                    None => (blocks, &blocks[..0]),
                };
                // Each view's element as the page's host: the `accessibility_id` it takes,
                // and whether the page is read there (no words of it copied then).
                // On a Mac the web view's page itself is in the window's tree, inside its
                // element (`appkit::name_for_a11y`): VoiceOver reads the email there, links,
                // headings and tables as the page has them.
                #[cfg(all(target_os = "macos", not(test)))]
                let hosted =
                    |slot: &std::rc::Rc<crate::mail_views::Slot>| Some((slot.view.a11y_id(), true));
                // On Linux the element takes the page's id once WPE binds it, and Orca reads
                // it there once the page has answered on the accessibility bus
                // (`webview::wpe::a11y`); the copy stays until then.
                #[cfg(target_os = "linux")]
                let hosted = |slot: &std::rc::Rc<crate::mail_views::Slot>| slot.view.a11y_host();
                #[cfg(not(any(all(target_os = "macos", not(test)), target_os = "linux")))]
                let hosted =
                    |_: &std::rc::Rc<crate::mail_views::Slot>| None::<(gpui::SharedString, bool)>;
                let email = |frame: Div,
                             id: &'static str,
                             part: &str,
                             words: &[Block],
                             hosted: Option<(gpui::SharedString, bool)>,
                             links: Vec<AnyElement>| {
                    let in_place = hosted.as_ref().is_some_and(|(_, read)| *read);
                    let said = (listening() && !in_place)
                        .then(|| self.text_cuts.spoken(&format!("{key}#{part}"), words));
                    frame
                        // Its links, stops for the keyboard (`page_link_stops`).
                        .children(links)
                        .id((id, index))
                        .role(gpui::Role::Document)
                        .aria_label(t!("reading-print-message"))
                        .when_some(hosted, |d, (author, _)| d.accessibility_id(author))
                        .when_some(said, |d, said| {
                            d.a11y_synthetic_children(move |builder| speak(builder, &said))
                        })
                };
                // With history, the gap under the message is under its toggle instead.
                let sought = self.sought_in(&slot, &key);
                let found = slot.found();
                let own_host = hosted(&slot);
                let own_read = own_host.as_ref().is_some_and(|(_, read)| *read);
                let own_links =
                    self.page_link_stops(&slot, ("email-link", index), !own_read, m, cx);
                let own = frame(slot, if has { 0. } else { gap_under }, true);
                let own = own.children(sent_now);
                let own = match found {
                    Some(y) => own.relative().child(self.found_mark(y)),
                    None => own,
                };
                let own = own.relative().children(sought);
                let own = email(own, "email", "own", own_blocks, own_host, own_links);
                let old = conv
                    .emails
                    .filter(|_| shown)
                    .and_then(|(views, _)| views.slot(&crate::mail_views::history_key(&key)))
                    .map(|slot| {
                        let sought = self.sought_in(&slot, &crate::mail_views::history_key(&key));
                        let found = slot.found();
                        let old_host = hosted(&slot);
                        let old_read = old_host.as_ref().is_some_and(|(_, read)| *read);
                        let old_links = self.page_link_stops(
                            &slot,
                            ("email-history-link", index),
                            !old_read,
                            m,
                            cx,
                        );
                        let old = frame(slot, gap_under, false);
                        let old = match found {
                            Some(y) => old.relative().child(self.found_mark(y)),
                            None => old,
                        };
                        let old = old.relative().children(sought);
                        email(
                            old,
                            "email-history",
                            "history",
                            old_blocks,
                            old_host,
                            old_links,
                        )
                    });
                (own, has.then_some(old), 0.)
            }
            None => {
                // A long message (a log sent as text) shows its start, and the rest on asking.
                let start = (!self.whole_shown.contains(&key))
                    .then(|| self.text_cuts.start(&key, blocks))
                    .flatten();
                let show_whole = start.is_some().then(|| {
                    let key = key.clone();
                    cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                        // Not a click on a draft's text, which would open it.
                        cx.stop_propagation();
                        this.whole_shown.insert(key.clone());
                        cx.notify();
                    })
                });
                let thread = self.original_thread(m);
                let mut body = |blocks, base| {
                    let account = self.account_of(m);
                    self.message_body(
                        t,
                        blocks,
                        base,
                        conv.selectable,
                        account,
                        m,
                        header,
                        &thread,
                        cx,
                    )
                    .pl(dp(40.))
                };
                if let (Some(start), Some(show_whole)) = (start, show_whole) {
                    let body = body(&start, index * BLOCK_IDS).child(clipped_note(
                        t,
                        ("show-whole", index),
                        self.key_stop(("show-whole", index), cx),
                        show_whole,
                    ));
                    return edits_on_click(body, edits, index, &conv.selectable.place, cx);
                }
                match self.text_cuts.history(&key, blocks) {
                    Some(cut) => (
                        body(&blocks[..cut], index * BLOCK_IDS),
                        Some(shown.then(|| body(&blocks[cut..], index * BLOCK_IDS + cut))),
                        40.,
                    ),
                    None => (body(blocks, index * BLOCK_IDS), None, 40.),
                }
            }
        };
        let body = edits_on_click(body, edits, index, &conv.selectable.place, cx);
        let Some(history) = history else {
            return body;
        };
        // A reply's quoted history, left out behind "•••" (`quoted.rs`), as Gmail has it.
        let hint = if shown {
            t!("reading-quoted-hide")
        } else {
            t!("reading-quoted-show")
        };
        let toggle = div()
            // Another id once clicked, so its tooltip goes and comes back with the new hint.
            .id(("quoted-history", 2 * index + usize::from(shown)))
            // One stop whichever way it is, so the keys stay on it as it opens.
            .reader_stop(self.key_stop(("quoted-history", index), cx), 7., t.violet)
            .flex()
            .items_center()
            .px(dp(5.))
            .h(dp(14.))
            .rounded(dp(7.))
            .cursor_pointer()
            .bg(t.border)
            .hover(|s| s.bg(t.border_strong))
            .child(icon("more", 16., t.text2))
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, hint, "")
            .aria_expanded(shown)
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.history_shown.remove(&key) {
                    this.history_shown.insert(key.clone());
                }
                cx.notify();
            }));
        div()
            .id(("message-body", index))
            .flex()
            .flex_col()
            .gap(dp(12.))
            .child(body)
            .child(div().flex().pl(dp(indent)).child(toggle))
            .children(history)
    }

    /// Keeps the width of the header row it is in, as it was last drawn, as `address_room`'s
    /// `key`, and as `any_row`, for a message not drawn yet: what `header_fit` fits it to.
    fn measure_row(&self, key: String, any_row: String) -> impl IntoElement + use<> {
        let rooms = self.address_room.clone();
        gpui::canvas(
            move |bounds, window, _| {
                let width = from_screen(bounds.size.width);
                let mut rooms = rooms.borrow_mut();
                rooms.insert(any_row, width);
                let old = rooms.insert(key, width);
                if old.is_none_or(|old| (old - width).abs() > 0.5) {
                    // Asked while drawing, `refresh` alone would be for nothing.
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// The message of `mail` that Edit draft opens, by its place (0 the latest, k + 1 is
    /// `earlier[k]`): its newest draft, in whichever mailbox. In Drafts the latest message
    /// when none says it is one (kept before `Header::draft` was). None in Scheduled, whose
    /// rows have their own actions.
    pub(super) fn draft_message(&self, mail: &Mail) -> Option<usize> {
        if self.is_demo() || self.in_scheduled() || crate::eml_files::is_file_mail(mail) {
            return None;
        }
        std::iter::once(&mail.header)
            .chain(mail.earlier.iter().map(|e| &e.header))
            .position(|header| header.draft && header.bin.is_none())
            .or_else(|| (self.in_drafts() && mail.loaded).then_some(0))
    }

    /// Edit draft pressed on message `index`, in the reading pane or a message window.
    fn edit_from_reader(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(host) = window.root::<MessageWindow>().flatten() else {
            return self.edit_message(index, false, cx);
        };
        // In a message window: its thread is made the open one first, once this click
        // is over, as for its menus (`menu_from_reader`).
        let here = window.window_handle();
        cx.defer(move |cx| {
            here.update(cx, |_, window, cx| {
                host.update(cx, |host, cx| {
                    host.on_thread(window, cx, |n, _, cx| n.edit_message(index, true, cx))
                })
            })
            .ok();
        });
    }

    /// Opens message `at` of the open conversation in the editor, when it is its draft
    /// (`draft_message`); `in_window`: in a window of its own.
    pub(super) fn edit_message(&mut self, at: usize, in_window: bool, cx: &mut Context<Self>) {
        let draft = self.open_mail().and_then(|mail| self.draft_message(&mail));
        if draft == Some(at) {
            self.on_desk(None, cx, |n, cx| n.open_draft(n.selected, in_window, cx));
        }
    }

    /// The latest message's blocks as the reader draws them. In Drafts, the thread's draft
    /// (the latest message, the account's own copy) shows only what was written, without
    /// the message it quotes (`own_part`); what is kept, edited and sent is unchanged.
    /// A message kept before `own_copy` was (false until read again) counts when it is from
    /// the account's own address.
    /// What a screen reader calls message `index` of `m` (0 the latest, `k + 1` for
    /// `earlier[k]`): its sender and when it came, and that it is a draft when it was never
    /// sent (`state_chip`). Empty while no screen reader is on.
    pub(super) fn message_said(&self, m: &Mail, index: usize) -> SharedString {
        if !listening() {
            return SharedString::default();
        }
        let waits = |header| super::outgoing::waits_to_go(header);
        let (sender, when, draft, waits) = match index {
            0 => (
                self.latest_from(m),
                m.latest_time(),
                m.header.draft,
                waits(&m.header),
            ),
            k => {
                let (_, _, when) = m.earlier_look(k - 1);
                let earlier = m.earlier.get(k - 1);
                let sender = earlier.map(|e| e.sender.clone());
                let draft = earlier.is_some_and(|e| e.header.draft);
                let waits = earlier.is_some_and(|e| waits(&e.header));
                (sender.unwrap_or_default().into(), when, draft, waits)
            }
        };
        if waits {
            let said = t!("reading-message-a11y", sender = sender, when = when);
            format!("{said}, {}", t!("queue-item-waiting-a11y")).into()
        } else if draft {
            t!("reading-message-draft-a11y", sender = sender, when = when)
        } else {
            t!("reading-message-a11y", sender = sender, when = when)
        }
    }

    pub(super) fn latest_blocks<'a>(&self, m: &'a Mail) -> &'a [Block] {
        let account = self.account_of(m);
        let from = m.header.from.address.trim();
        let own = m.header.own_copy
            || self.account_ref(account).is_some_and(|a| a.owns(from))
            || self
                .email_of(account)
                .is_some_and(|me| from.eq_ignore_ascii_case(&me));
        if self.in_drafts() && own {
            own_part(&m.body)
        } else {
            &m.body
        }
    }

    /// Opens (`folded` false) or folds message `k` of a conversation, `earlier[k]`. Unless motion is reduced, the message grows from its line or
    /// shrinks back to it (`fold_block`); a folding message is folded once it is back to
    /// its line (`settle_folds`).
    pub(super) fn fold(
        &mut self,
        target: &ThreadKey,
        k: usize,
        folded: bool,
        cx: &mut Context<Self>,
    ) {
        let key = (target.clone(), k);
        let animate = !crate::integration::display_options().reduce_motion;
        let line = self.fold_line.get();
        let now = std::time::Instant::now();
        if folded && animate {
            // From where it is: as laid out, or part-way through opening.
            let shown = self
                .folds
                .borrow()
                .get(&key)
                .map(|f| f.shown)
                .unwrap_or_else(|| {
                    self.fold_heights
                        .borrow()
                        .get(&key)
                        .map_or(line, |h| h.get().max(line))
                });
            self.folds.borrow_mut().insert(
                key,
                Fold {
                    from: shown,
                    shown,
                    start: now,
                    closing: true,
                    done: false,
                },
            );
            cx.notify();
            return;
        }
        self.set_open(target, k, !folded);
        if folded || !animate {
            self.folds.borrow_mut().remove(&key);
        } else {
            let shown = self.folds.borrow().get(&key).map_or(line, |f| f.shown);
            self.folds.borrow_mut().insert(
                key,
                Fold {
                    from: shown,
                    shown,
                    start: now,
                    closing: false,
                    done: false,
                },
            );
        }
        cx.notify();
    }

    /// Opens or folds message `k` of a conversation: `earlier[k]` of the thread's copy a
    /// message window reads first (the open mailbox's, else a cached list's), or when the
    /// app has none, its window's own (`opened_elsewhere`). Folded, its files are picked no
    /// longer.
    pub(super) fn set_open(&mut self, target: &ThreadKey, k: usize, open: bool) {
        let Some(m) = self.copies_of(target).next() else {
            if !open {
                self.picked_attachments.remove(target);
            }
            self.opened_elsewhere.insert((target.clone(), k), open);
            return;
        };
        let mut folding = None;
        if let Some(e) = m.earlier.get_mut(k) {
            e.expanded = open;
            if !open {
                folding = (e.header.attachments.first()).map(|att| att.message_id.clone());
            }
        }
        if let Some(message) = folding {
            self.unpick_folded(target, &message);
        }
        // And as it is shown while it is read again.
        if let Some(mut held) = self.held.take() {
            if self.thread_key(&held) == *target
                && let Some(e) = held.earlier.get_mut(k)
            {
                e.expanded = open;
            }
            self.held = Some(held);
        }
    }

    /// The app's copies of a thread: the open mailbox's, then cached lists'.
    fn copies_of<'a>(&'a mut self, thread: &'a ThreadKey) -> impl Iterator<Item = &'a mut Mail> {
        let (key, account) = thread;
        let shown = &self.account_id;
        self.mails
            .iter_mut()
            .chain(self.cache.values_mut().flatten())
            .filter(move |m| {
                message_window::has_key(m, key) && m.account.as_deref().unwrap_or(shown) == account
            })
    }

    /// Puts a conversation back as it first shows, for when it is opened again: its earlier
    /// messages folded (the unread ones came open), its middle hidden and no file picked.
    pub(super) fn first_look(&mut self, thread: &ThreadKey) {
        self.revealed.remove(thread);
        self.picked_attachments.remove(thread);
        for m in self.copies_of(thread) {
            m.show_aside(false);
            if m.earlier.iter().any(|e| e.expanded) {
                m.earlier.iter_mut().for_each(|e| e.expanded = false);
            }
        }
    }

    /// The messages open in the conversation at `row`, by key, before it is read again: the
    /// latest, always open, and the earlier ones opened. Only of the conversation open in the
    /// reader, as it was listed or as the reader still shows it (`held`).
    pub(super) fn open_messages(&self, row: usize) -> HashSet<String> {
        let now = &self.mails[row];
        let key = self.thread_key(now);
        if self.opened.as_ref() != Some(&key) {
            return HashSet::new();
        }
        let was = if now.loaded {
            Some(now)
        } else {
            self.held.as_ref().filter(|m| self.thread_key(m) == key)
        };
        was.into_iter()
            .flat_map(|m| {
                let earlier = m.earlier.iter().filter(|e| e.expanded);
                std::iter::once(&m.header).chain(earlier.map(|e| &e.header))
            })
            .map(|header| header.key.clone())
            .filter(|key| !key.is_empty())
            .collect()
    }

    /// Opens again the messages that were open (`open_messages`) in the conversation at
    /// `row`, read again: a new message, or the server's copy of one just sent, folds none
    /// being read.
    pub(super) fn open_again(&mut self, row: usize, open: &HashSet<String>) {
        if open.is_empty() {
            return;
        }
        for e in self.mails[row].earlier.iter_mut() {
            e.expanded |= open.contains(&e.header.key);
        }
    }

    /// Who the latest message is from, as its header says: the row names the recipient in
    /// Drafts and Sent. "Me" for one of the user's own addresses (an account's, or one of
    /// its aliases) sent without a name.
    pub(super) fn latest_from(&self, mail: &Mail) -> SharedString {
        let from = &mail.header.from;
        if !from.name.trim().is_empty() {
            return from.name.trim().to_string().into();
        }
        let own = self
            .settings
            .accounts
            .iter()
            .any(|account| account.owns(&from.address));
        if own {
            t!("reading-me")
        } else if !from.address.trim().is_empty() {
            from.address.trim().to_string().into()
        } else {
            mail.shown_sender(self.mailbox.base() == View::Drafts)
        }
    }

    /// The latest message's avatar colour and initials, as its header names its sender
    /// (`latest_from`). The row's are of whom the list names: after a reply of the user's own,
    /// the person answered.
    pub(super) fn latest_look(&self, mail: &Mail) -> (Tone, SharedString) {
        if self.is_demo() || mail.header.from.address.is_empty() {
            return (mail.tone, mail.initials.clone());
        }
        let sender = self.latest_from(mail);
        (
            crate::data::tone_for(&sender),
            crate::data::initials(&sender).into(),
        )
    }

    /// Whether a message is opening or folding anywhere now.
    pub(super) fn folds_moving(&self) -> bool {
        self.folds.borrow().values().any(|fold| !fold.done)
    }

    /// Folds the messages whose folding has ended (`fold_block` cannot: it only reads).
    pub(super) fn settle_folds(&mut self) {
        let done: Vec<_> = self
            .folds
            .borrow()
            .iter()
            .filter(|(_, f)| f.done)
            .map(|(key, f)| (key.clone(), f.closing))
            .collect();
        for (key, closing) in done {
            self.folds.borrow_mut().remove(&key);
            if !closing {
                continue;
            }
            let (thread, k) = key;
            self.set_open(&thread, k, false);
        }
    }

    /// The messages of a thread the app has no copy of, opened or folded in its message
    /// window since (`set_open`), put on that window's own copy.
    pub(super) fn opened_elsewhere(&self, mail: &mut Mail) {
        let thread = self.thread_key(mail);
        reopen(mail, &thread, &self.opened_elsewhere);
    }

    /// The line standing in for a long conversation's middle messages (`hidden`): their
    /// senders' faces, overlapping, how many there are and who from. A click shows them,
    /// folded.
    fn hidden_line(
        &self,
        t: &Theme,
        m: &Mail,
        hidden: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // Each face in a ring of the pane's colour, overlapping the one before it.
        const FACE: f32 = 22.;
        const RING: f32 = 2.;
        const OVERLAP: f32 = 8.;
        let row_text = super::list::RowText::of(crate::settings::TextSize::Default);
        // Each sender once, oldest first (`earlier` is newest first).
        let mut senders: Vec<usize> = Vec::new();
        for k in hidden.clone().rev() {
            let from = &m.earlier[k].header.from.address;
            if !senders
                .iter()
                .any(|&s| m.earlier[s].header.from.address == *from)
            {
                senders.push(k);
            }
        }
        let first_name = |k: usize| {
            let sender = m.earlier[k].sender.trim();
            let name = sender.split_whitespace().next().unwrap_or(sender);
            name.split('@').next().unwrap_or(name).to_string()
        };
        let names: Vec<String> = senders.iter().take(3).map(|&k| first_name(k)).collect();
        let from = match (names.as_slice(), senders.len()) {
            ([one], _) => one.clone(),
            ([a, b], _) => t!("reading-senders-two", a = a, b = b).to_string(),
            ([a, b, c], 3) => t!("reading-senders-three", a = a, b = b, c = c).to_string(),
            ([a, b, _], more) => t!("reading-senders-more", a = a, b = b, n = more - 2).to_string(),
            _ => String::new(),
        };
        let shown = senders.len().min(3) as f32;
        let faces = senders.iter().take(3).enumerate().map(|(i, &k)| {
            let e = &m.earlier[k];
            let (tone, initials, _) = m.earlier_look(k);
            let held = super::pictures::held(e.header.own_copy, e.header.authenticity);
            div()
                .absolute()
                .top_0()
                .left(dp(i as f32 * (FACE + 2. * RING - OVERLAP)))
                .rounded_full()
                .border(dp(RING))
                .border_color(t.surface)
                .child(self.face_held(&e.header.from.address, held, tone, &initials, FACE))
        });
        let thread = self.thread_key(m);
        let (count, bright) = (hidden.len(), t.text);
        div()
            .id("hidden-messages")
            .debug_selector(|| "hidden-messages".into())
            .reader_stop(self.key_stop("hidden-messages", cx), 8., t.violet)
            // Opens them: how many, and from whom.
            .role(gpui::Role::Button)
            .aria_label(t!("reading-hidden-messages", n = count))
            .aria_description(t!("reading-hidden-from", names = from.clone()))
            .aria_expanded(false)
            .group("hidden-messages")
            .flex()
            .items_center()
            .gap(dp(12.))
            .py(dp(self.look.density.space(10.)))
            .text_size(dp(row_text.size))
            .line_height(dp(row_text.line))
            .border_t_1()
            .border_color(t.border)
            .cursor_pointer()
            // From where the avatars' column starts.
            .child(
                div()
                    .relative()
                    .flex_none()
                    .ml(dp(-RING))
                    .w(dp(FACE
                        + 2. * RING
                        + (shown - 1.) * (FACE + 2. * RING - OVERLAP)))
                    .h(dp(FACE + 2. * RING))
                    .children(faces),
            )
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text2)
                    .child(t!("reading-hidden-messages", n = count)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_color(t.text3)
                    .child(t!("reading-hidden-from", names = from)),
            )
            .child(
                icon("unfold", 14., t.faint)
                    .group_hover("hidden-messages", move |s| s.text_color(bright)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.revealed.insert(thread.clone());
                cx.notify();
            }))
    }

    /// Opens every message of a conversation, its hidden ones shown (`open`), or puts it
    /// back as it first shows: the earlier messages folded and the middle hidden again.
    /// `expanded` is whether each earlier message is open now. The middle ones fold at once,
    /// being hidden.
    fn open_all(
        &mut self,
        target: &ThreadKey,
        expanded: &[bool],
        open: bool,
        cx: &mut Context<Self>,
    ) {
        if open {
            self.revealed.insert(target.clone());
        } else {
            self.revealed.remove(target);
        }
        let middle = 1..expanded.len().saturating_sub(1);
        for (k, _) in expanded.iter().enumerate().filter(|(_, e)| **e != open) {
            if open || !middle.contains(&k) {
                self.fold(target, k, !open, cx);
            } else {
                self.set_open(target, k, false);
            }
        }
        cx.notify();
    }

    /// The name on earlier message `k`'s line, folded: a click on it opens the card of who
    /// that is (`person_card.rs`), the rest of the line its message.
    fn folded_name(&self, t: &Theme, m: &Mail, k: usize, cx: &Context<Self>) -> AnyElement {
        let e = &m.earlier[k];
        let name = e.sender.clone();
        if !self.opens_person(m, &e.header) {
            return name.into_any_element();
        }
        self.person_name(
            t,
            ("person-line", k + 1),
            name.clone(),
            k + 1,
            div().child(name),
            |_| true,
            cx,
        )
        .into_any_element()
    }

    /// A sender's name (`words`) as what opens their card, under it: underlined under the
    /// pointer. `clicked` is whether a press on it was a click, and not a drag that picked
    /// some of it.
    #[allow(clippy::too_many_arguments)]
    fn person_name(
        &self,
        t: &Theme,
        id: (&'static str, usize),
        name: String,
        index: usize,
        words: Div,
        clicked: impl Fn(&Self) -> bool + 'static,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let group = SharedString::from(format!("{}-{index}", id.0));
        div()
            .id(id)
            .group(group.clone())
            .reader_stop(self.key_stop(id, cx), 4., t.violet)
            .role(gpui::Role::Button)
            .aria_label(t!("reading-person-menu", name = name))
            .relative()
            .min_w(dp(0.))
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .min_w(dp(0.))
                    .child(words)
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(dp(1.))
                            .bg(t.text2)
                            .invisible()
                            .group_hover(group, |s| s.visible()),
                    )
                    .child(menus::anchor_for(&self.menu_anchors, Menu::Person(index))),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                // Not a click on the row, which opens or folds the message.
                cx.stop_propagation();
                if clicked(this) {
                    this.person_from_reader(index, window, cx)
                }
            }))
    }

    /// Expected screen height of a folded message line at `density` before one has painted.
    pub(super) fn folded_line_height(density: crate::list_look::Density) -> f32 {
        f32::from(to_screen(1. + 28. + 2. * density.space(FOLD_LINE_PAD)))
    }

    /// A folded message: its line, which opens it on a click, and whose height is noted
    /// for opening from and folding to.
    fn folded_message(
        &self,
        line: Div,
        target: &ThreadKey,
        k: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let height = self.fold_line.clone();
        let target = target.clone();
        line.relative()
            .id(("earlier", k))
            .reader_stop(self.key_stop(("earlier", k), cx), 8., self.theme().violet)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.fold(&target, k, false, cx)))
            .child(
                gpui::canvas(
                    move |bounds, _, _| height.set(f32::from(bounds.size.height)),
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }

    /// An open earlier message (`body`), noting its height; while it opens or folds, only
    /// as much of it shows as it has grown to, with its `line` fading out over it, and what
    /// is under it moves along. The height follows where it is going smoothly, also when
    /// that changes on the way (its email's height arriving).
    /// `lead` is where the conversation notes it for the emails under it (`FoldLead`).
    fn fold_block(
        &self,
        key: (ThreadKey, usize),
        body: impl IntoElement,
        line: Div,
        lead: &FoldLead,
    ) -> AnyElement {
        let height = self
            .fold_heights
            .borrow_mut()
            .entry(key.clone())
            .or_insert_with(|| std::rc::Rc::new(std::cell::Cell::new(0.)))
            .clone();
        let noted = height.clone();
        let body = div().relative().flex_none().child(body).child(
            gpui::canvas(
                move |bounds, _, _| noted.set(f32::from(bounds.size.height)),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
        let mut folds = self.folds.borrow_mut();
        let Some(fold) = folds.get_mut(&key).filter(|f| !f.done) else {
            return body.into_any_element();
        };
        let line_h = self.fold_line.get();
        let open = height.get().max(line_h);
        let target = if fold.closing { line_h } else { open };
        // Where the curve has it now, by the clock (not by frames, which can come late).
        let at = |t: f32| fold.from + (target - fold.from) * ease_in_out(t.clamp(0., 1.));
        let t = fold.start.elapsed().as_secs_f32() / FOLD_TIME;
        let shown = at(t);
        fold.shown = shown;
        fold.done = t >= 1.;
        // How much it grows (or shrinks) by the next frame, for what is under it.
        let next = if fold.done || !crate::webview::placed_a_frame_ahead() {
            0.
        } else {
            at(t + self.frame_interval.get() / FOLD_TIME) - shown
        };
        let lead = lead.clone();
        let progress = if open <= line_h + 0.5 {
            0.
        } else {
            ((shown - line_h) / (open - line_h)).clamp(0., 1.)
        };
        let line_height = self.fold_line.clone();
        // The pointer stays the hand it was over the line, all the way.
        div()
            .relative()
            .flex()
            .flex_col()
            .h(px(shown))
            .overflow_hidden()
            .cursor_pointer()
            .child(body.opacity(progress))
            .child(
                line.absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .cursor_pointer()
                    .opacity(1. - progress)
                    .child(
                        gpui::canvas(
                            move |bounds, _, _| line_height.set(f32::from(bounds.size.height)),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    ),
            )
            .child(
                gpui::canvas(
                    move |bounds, window, _| {
                        window.request_animation_frame();
                        lead.set(Some((f32::from(bounds.bottom()), next)));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }
}

/// The reader's column padding on either side (the conversation's `px`).
pub(super) const READER_SIDE: f32 = 64.;

/// The original view's: in line with the toolbar's first icon, whose glyph starts this far
/// in, and with the text of an email's page, whose padding is as wide.
pub(super) const ORIGINAL_SIDE: f32 = 20.;

/// Where a message opening or folding ends (window px), and how much it will have grown by
/// the next frame: what under it moves by then. Set while it is drawn, cleared each frame.
pub(super) type FoldLead = std::rc::Rc<std::cell::Cell<Option<(f32, f32)>>>;

/// Open earlier messages' heights as last laid out, by thread and place.
pub(super) type FoldHeights =
    std::cell::RefCell<HashMap<(ThreadKey, usize), std::rc::Rc<std::cell::Cell<f32>>>>;

/// What the reader works out of a message's text once, not on every redraw (each frame of
/// a scroll redraws the conversation): where its quoted history starts
/// (`quoted::history_block`, which reads it line by line) and, for a long message, the
/// start it shows (`shown_start`, a copy of up to `SHOWN_CHARS`). By message key
/// (`mail_views::message_key`), with the text it was worked out from, so a message whose
/// text changed is worked out again.
#[derive(Default)]
pub(super) struct TextCuts(std::cell::RefCell<Cuts>);

#[derive(Default)]
struct Cuts {
    by_key: HashMap<String, TextCut>,
    /// The keys in the order they came: past `TEXT_CUTS`, the first goes.
    order: std::collections::VecDeque<String>,
}

/// The most messages `TextCuts` keeps.
const TEXT_CUTS: usize = 256;

struct TextCut {
    of: TextOf,
    history: Option<Option<usize>>,
    start: Option<Option<std::rc::Rc<[Block]>>>,
    /// Its text for a screen reader (`spoken`), worked out once a screen reader is on.
    spoken: Option<std::rc::Rc<[Spoken]>>,
    /// What the find bar looks for in it, and where it is.
    finds: Option<(String, Finds)>,
}

/// Where a message has the words looked for: the block, and where in its text.
type Finds = std::rc::Rc<[(usize, std::ops::Range<usize>)]>;

/// Which text a cut was worked out from: a hash of what the cuts read of each block, its
/// kind, its depth in quoted text and its text. Of the text itself, not where it is in
/// memory: other blocks could later be where these were. Hashing it is far less than
/// working the cuts out again (about 90 µs for 200 KB of text).
#[derive(Clone, Copy, PartialEq)]
struct TextOf(u64);

impl TextOf {
    fn of(blocks: &[Block]) -> Self {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for block in blocks {
            (
                std::mem::discriminant(&block.kind),
                block.quote,
                &block.text,
            )
                .hash(&mut hasher);
        }
        blocks.len().hash(&mut hasher);
        TextOf(hasher.finish())
    }
}

impl TextCuts {
    fn with<R>(&self, key: &str, blocks: &[Block], f: impl FnOnce(&mut TextCut) -> R) -> R {
        let of = TextOf::of(blocks);
        let mut cuts = self.0.borrow_mut();
        let cuts = &mut *cuts;
        if !cuts.by_key.contains_key(key) {
            if cuts.order.len() >= TEXT_CUTS
                && let Some(first) = cuts.order.pop_front()
            {
                cuts.by_key.remove(&first);
            }
            cuts.order.push_back(key.to_string());
        }
        let cut = cuts.by_key.entry(key.to_string()).or_insert(TextCut {
            of,
            history: None,
            start: None,
            spoken: None,
            finds: None,
        });
        if cut.of != of {
            *cut = TextCut {
                of,
                history: None,
                start: None,
                spoken: None,
                finds: None,
            };
        }
        f(cut)
    }

    /// `quoted::history_block` of a message's blocks, worked out once.
    pub(super) fn history(&self, key: &str, blocks: &[Block]) -> Option<usize> {
        self.with(key, blocks, |cut| {
            *cut.history
                .get_or_insert_with(|| crate::quoted::history_block(blocks))
        })
    }

    /// Where a message's blocks have `words` (`find_bar::finds`), by block, worked out once
    /// for what is looked for now.
    pub(super) fn finds(&self, key: &str, blocks: &[Block], words: &str) -> Finds {
        self.with(key, blocks, |cut| match &cut.finds {
            Some((of, finds)) if of == words => finds.clone(),
            _ => {
                let finds: Finds = blocks
                    .iter()
                    .enumerate()
                    .flat_map(|(i, block)| {
                        super::find_bar::finds(&block.text, words)
                            .into_iter()
                            .map(move |range| (i, range))
                    })
                    .collect();
                cut.finds = Some((words.to_string(), finds.clone()));
                finds
            }
        })
    }

    /// `spoken` of a message's blocks, worked out once. `key` names the part (its own
    /// text, its quoted history) as well as the message.
    pub(super) fn spoken(&self, key: &str, blocks: &[Block]) -> std::rc::Rc<[Spoken]> {
        self.with(key, blocks, |cut| {
            cut.spoken
                .get_or_insert_with(|| spoken(blocks).into())
                .clone()
        })
    }

    /// `shown_start` of a message's blocks, worked out once.
    pub(super) fn start(&self, key: &str, blocks: &[Block]) -> Option<std::rc::Rc<[Block]>> {
        self.with(key, blocks, |cut| {
            cut.start
                .get_or_insert_with(|| shown_start(blocks).map(std::rc::Rc::from))
                .clone()
        })
    }
}

/// What has to be seen before a message is read, over it: a scam, a new sender, a code, an
/// invitation, Spam or Trash. One frame for them all, in `tint` for the ones that warn.
pub(super) fn notice(t: &Theme, tint: Option<Hsla>) -> Div {
    div()
        .flex()
        .gap(dp(12.))
        .px(dp(16.))
        .py(dp(12.))
        .rounded(dp(12.))
        .bg(tint.map_or(t.hover, |tint| tint.opacity(0.12)))
}

/// The frame of the writing help's card (`ai_ui`), over the text it is about, and of the
/// sample's Brief.
pub(super) fn help_frame(t: &Theme, inner: Div) -> Div {
    div()
        .px(dp(16.))
        .py(dp(14.))
        .rounded(dp(12.))
        .bg(t.hover)
        .child(inner)
}

/// A conversation where it is drawn (`Nimbra::conversation`): the main window's reading
/// pane, or a window of its own.
pub(super) struct Conversation<'a> {
    /// The thread, as that place has it.
    pub(super) mail: &'a Mail,
    /// In the original view, the place's web views and the thread's key among them
    /// (`message_key`); `None` in the reader.
    pub(super) emails: Option<(&'a crate::mail_views::MailViews, &'a str)>,
    /// Where its text is selected.
    pub(super) selectable: &'a super::selection::Selectable,
    /// The width the place gives it, for the subject's lines and the folded lines' text.
    pub(super) column: f32,
    /// The widest its column gets, centred by the place (full view, a window).
    pub(super) widest: Option<f32>,
    /// How far the place moves during the next frame, for its emails (`pane_lead`).
    pub(super) lead: f32,
    /// A message opening or folding there, for the emails under it.
    pub(super) fold_lead: &'a FoldLead,
    /// It is scrolling, and its emails' pictures stand in for them meanwhile
    /// (`mail_views::Scrolled`).
    pub(super) scrolling: bool,
    /// Where it scrolls, and whether a reply was just docked under it: then it brings its
    /// latest message's start into view (`latest_mark`).
    pub(super) to_latest: (&'a gpui::ScrollHandle, &'a ToLatest),
    /// The draft open in the composer there (`Nimbra::draft_written`).
    pub(super) written: Option<usize>,
    /// What the place's find bar looks for in it (`Nimbra::find_in`).
    pub(super) finding: Option<std::rc::Rc<super::find_bar::Finding>>,
    /// The place's stops for the keyboard (`reader_keys`).
    pub(super) stops: &'a super::reader_keys::Scope,
}

/// A reply was just docked under a conversation, which is to show the start of the message
/// it answers: set where the reply docks, taken by the conversation's next drawing.
pub(super) type ToLatest = std::rc::Rc<std::cell::Cell<bool>>;

/// Over a conversation's latest message, when a reply was just docked under it: scrolls the
/// place down until that message starts at its top (never past its end, and never up, so
/// a message already read part-way stays where it was). Only the end of the thread used to
/// be brought up, which for a long email, or one with blank space at its end, showed
/// nothing of it at all.
fn latest_mark(handle: &gpui::ScrollHandle, pending: &ToLatest) -> Div {
    let handle = handle.clone();
    let pending = pending.clone();
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_0()
        .child(gpui::canvas(
            move |bounds, window, _| {
                let view = handle.bounds();
                if !pending.get() || view.size.height <= px(0.) {
                    return;
                }
                pending.set(false);
                let below = bounds.origin.y - view.origin.y;
                if below <= px(0.) {
                    return;
                }
                let offset = handle.offset();
                let max = handle.max_offset().y;
                handle.set_offset(gpui::point(
                    offset.x,
                    (offset.y - below).clamp(-max, px(0.)),
                ));
                window.refresh();
            },
            |_, _, _, _| {},
        ))
}

/// What a conversation sets aside where it is listed, said in a line: "1 deleted message",
/// "2 messages in Spam", or in Trash "1 message not in Trash". `None` when it sets none aside.
fn aside_line(mail: &Mail) -> Option<String> {
    use mail::Bin;
    let n = mail.aside.len();
    if n == 0 {
        return None;
    }
    let all = |bin: Bin| mail.aside.iter().all(|m| m.header.bin == Some(bin));
    Some(
        match mail.listed_in {
            Some(Bin::Trash) => t!("reading-aside-not-in-trash", n = n),
            Some(Bin::Spam) => t!("reading-aside-not-in-spam", n = n),
            None if all(Bin::Trash) => t!("reading-aside-deleted", n = n),
            None if all(Bin::Spam) => t!("reading-aside-in-spam", n = n),
            None => t!("reading-aside-in-trash-or-spam", n = n),
        }
        .to_string(),
    )
}

/// The messages of a conversation as the stack shows them, top to bottom, by their place
/// (0 the latest, `k + 1` for `earlier[k]`, which is newest first): oldest first and the
/// latest last, or the latest first (Settings › Appearance).
pub(super) fn stack_order(earlier: usize, newest_first: bool) -> Vec<usize> {
    if newest_first {
        (0..=earlier).collect()
    } else {
        (1..=earlier).rev().chain([0]).collect()
    }
}

/// The earlier messages (by place in `earlier`, newest first) a conversation of five or
/// more hides behind one line: all but the oldest and the one before the latest, until
/// they are shown (`revealed`). Those from the oldest open one on (unread, which come
/// open) show.
pub(super) fn hidden(m: &Mail, revealed: bool) -> std::ops::Range<usize> {
    let end = m.earlier.len().saturating_sub(1);
    let start = (1..end)
        .rev()
        .find(|&k| m.earlier[k].expanded)
        .map_or(1, |k| k + 1);
    if revealed || end.saturating_sub(start) < 2 {
        return 0..0;
    }
    start..end
}

/// The message a reply answers (`Composer::answers_at`), to write the reply under it
/// (`Nimbra::reply_place`): its place in the conversation counted from the oldest, which
/// stays as newer messages come, and its provider id and Message-ID, which find it again
/// when one before it goes. Sample mail has neither: its place alone says.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Answered {
    pub(super) nth: usize,
    pub(super) key: String,
    pub(super) message_id: String,
}

impl Answered {
    /// The message at `place` of `mail`.
    pub(super) fn at(mail: &Mail, place: usize) -> Self {
        let header = match place {
            0 => &mail.header,
            k => &mail.earlier[k - 1].header,
        };
        Answered {
            nth: mail.earlier.len() - place,
            key: header.key.clone(),
            message_id: header.message_id.clone(),
        }
    }

    /// What finds it again, as a header.
    pub(super) fn header(&self) -> Header {
        Header {
            key: self.key.clone(),
            message_id: self.message_id.clone(),
            ..Default::default()
        }
    }

    /// Its place in `mail`'s stack (`stack_order`), while it is still in the conversation.
    fn place(&self, mail: &Mail) -> Option<usize> {
        let len = mail.earlier.len();
        if self.key.is_empty() && self.message_id.is_empty() {
            return len.checked_sub(self.nth);
        }
        let is = |header: &Header| {
            (!self.key.is_empty() && header.key == self.key)
                || (!self.message_id.is_empty() && header.message_id == self.message_id)
        };
        (0..=len).find(|&place| match place {
            0 => is(&mail.header),
            k => is(&mail.earlier[k - 1].header),
        })
    }
}

/// Where in a conversation a message being written shows, when not docked under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReplyPlace {
    /// Over the others: a draft opened again, with the latest message first.
    Top,
    /// Under the message at this place.
    Under(usize),
}

/// Where in `mail`'s stack (`stack_order`) a reply to `answered` is written: under that
/// message when it is an earlier one, open and shown (not folded, nor behind the hidden
/// messages' line), and not the one the stack ends with. `None` docks it under the
/// conversation, as a reply to the latest message always is, and one to a message that
/// has gone from it.
fn reply_place_in(
    mail: &Mail,
    answered: &Answered,
    newest_first: bool,
    revealed: bool,
) -> Option<usize> {
    let place = answered.place(mail)?;
    let earlier = mail.earlier.get(place.checked_sub(1)?)?;
    let last = if newest_first { mail.earlier.len() } else { 0 };
    let shown = earlier.expanded && !hidden(mail, revealed).contains(&(place - 1));
    (place != last && shown).then_some(place)
}

impl Nimbra {
    /// Where in `mail`'s stack (`stack_order`) the reply docked in the main window's reading
    /// pane is written (`reply_place_in`); `None` docks it under the conversation. A draft
    /// opened again goes where the latest message does, as each save makes it that one.
    pub(super) fn reply_place(&self, mail: &Mail) -> Option<ReplyPlace> {
        if self.compose_host.is_some() {
            return None;
        }
        let composer = self.compose.as_ref().filter(|_| self.compose_docked())?;
        if composer.writes.is_some() {
            return self.settings.newest_first.then_some(ReplyPlace::Top);
        }
        reply_place_in(
            mail,
            composer.answers_at.as_ref()?,
            self.settings.newest_first,
            self.revealed.contains(&self.thread_key(mail)),
        )
        .map(ReplyPlace::Under)
    }

    /// The message of `mail` (by its place, 0 the latest) open in the composer docked in the
    /// main window's reading pane: a draft, written there instead of shown.
    /// One just discarded there is not shown again while Undo waits.
    pub(super) fn draft_written(&self, mail: &Mail) -> Option<usize> {
        if mail.earlier.is_empty() {
            return None;
        }
        let here = self.compose_host.is_none() && self.compose_docked();
        let open = self.compose.as_ref().filter(|_| here);
        let key = self.thread_key(mail);
        let discarded = self
            .parked
            .iter()
            .filter(|(kind, c)| {
                *kind == super::composer::Parked::Discarded && c.dock_on.as_ref() == Some(&key)
            })
            .map(|(_, c)| c);
        open.into_iter()
            .chain(discarded)
            .find_map(|c| c.writes.as_ref()?.place(mail))
    }
}

/// Opens and folds `mail`'s earlier messages as noted for its `thread`, by their place.
fn reopen(mail: &mut Mail, thread: &ThreadKey, opened: &HashMap<(ThreadKey, usize), bool>) {
    for (k, e) in mail.earlier.iter_mut().enumerate() {
        if let Some(open) = opened.get(&(thread.clone(), k)) {
            e.expanded = *open;
        }
    }
}

/// An earlier message opening or folding: how tall it shows (px), as `fold_block` moves it.
pub(super) struct Fold {
    /// The height it started from, and since when (`FOLD_TIME`).
    from: f32,
    start: std::time::Instant,
    /// How tall it showed when last drawn: where it starts from if turned back.
    shown: f32,
    closing: bool,
    /// There: `settle_folds` takes it away, and folds the message if it was folding.
    done: bool,
}

/// The space before a details chip's copy button.
const COPY_GAP: f32 = 6.;

/// A details chip's padding at its sides.
const CHIP_PAD: f32 = 7.;

/// Makes a details chip for a person: its key and the chip.
type ChipFn<'a> =
    dyn FnMut(&mail::Person, Option<f32>, &mut Context<Nimbra>) -> (String, Stateful<Div>) + 'a;

/// Where the width of a details chip's "Copied" is noted among `chip_sizes`, and what it
/// is taken to be before it was ever shown (design points).
const COPIED_KEY: &str = "copied";
const COPIED_GUESS: f32 = 66.;

/// The widest the reader's column gets (in the pane and in a message window), so its lines
/// stay a comfortable length.
pub(super) const READER_WIDEST: f32 = 860.;

/// The widest every column gets in full view.
const FULL_VIEW_WIDEST: f32 = 980.;

/// The space between details chips.
const CHIP_GAP: f32 = 2.;

/// `state_chip`'s icon and word, and whether it says the message is a draft.
fn state_word(
    header: &crate::data::Header,
    listed_in: Option<mail::Bin>,
) -> Option<(&'static str, SharedString, bool)> {
    match header.bin.filter(|_| header.bin != listed_in) {
        Some(mail::Bin::Trash) => Some(("trash", t!("reading-message-deleted"), false)),
        Some(mail::Bin::Spam) => Some(("ban", t!("reading-message-in-spam"), false)),
        None if super::outgoing::waits_to_go(header) => {
            Some(("clock", t!("queue-item-waiting-a11y"), false))
        }
        None => header
            .draft
            .then(|| ("draft", t!("reading-message-draft"), true)),
    }
}

/// A chip on a message that is not simply one of the conversation: it is elsewhere (in Trash
/// or Spam, where the conversation is listed outside them), as its banner says, it waits for
/// the connection to be sent, or it was never sent. That one has the composer's accent: a
/// draft looks just like the user's sent messages otherwise. Without its word (`worded`) in
/// a pane too narrow for it.
fn state_chip(
    t: &Theme,
    header: &crate::data::Header,
    listed_in: Option<mail::Bin>,
    worded: bool,
) -> Option<Div> {
    let (name, word, draft) = state_word(header, listed_in)?;
    let (ink, words) = if draft {
        (t.violet, t.text2)
    } else {
        (t.text3, t.text3)
    };
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(4.))
            .pl(dp(6.))
            // The icon has a blank edge of its own; the word has none.
            .pr(dp(if worded { 7. } else { 6. }))
            .h(dp(18.))
            .rounded(dp(5.))
            .bg(ink.opacity(0.14))
            .child(icon(name, 11., ink))
            .when(worded, |d| d.child(mono(word, words))),
    )
}

/// The padding at each side of the Edit beside a draft's chip.
const EDIT_PAD: f32 = 7.;

impl Nimbra {
    /// Edit, beside the chip of the draft at `index`: opens it in the editor, as a click on
    /// its text does.
    fn edit_chip(
        &self,
        t: &Theme,
        label: SharedString,
        index: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let hover = t.violet.opacity(0.14);
        div()
            .id(("edit-message-draft", index))
            .debug_selector(|| format!("edit-message-draft-{index}"))
            .reader_stop(
                self.key_stop(("edit-message-draft", index), cx),
                5.,
                t.violet,
            )
            .flex()
            .flex_none()
            .items_center()
            .h(dp(18.))
            .px(dp(EDIT_PAD))
            .rounded(dp(5.))
            .text_size(dp(12.))
            .text_color(t.violet)
            .cursor_pointer()
            .hover(move |d| d.bg(hover))
            .role(gpui::Role::Button)
            .aria_label(t!("reading-edit-draft"))
            .tooltip(tip(t.dark, t!("reading-edit-draft-tip"), ""))
            .on_click(cx.listener(move |this, _, window, cx| {
                // Not a click on the header row (which folds it).
                cx.stop_propagation();
                this.edit_from_reader(index, window, cx)
            }))
            .child(label)
    }
}

/// The gap between the parts of a message's header, and between those of its name's line.
const HEADER_GAP: f32 = 12.;
const NAME_GAP: f32 = 8.;

/// The avatar of a message's header, with its gap.
const HEADER_FACE: f32 = 28. + HEADER_GAP;

/// An `icon_button`'s side.
const ICON_BUTTON: f32 = 30.;

/// How much of a long name is kept before the rest of the header gives way to it.
const NAME_ENOUGH: f32 = 160.;

/// How wide each part of a message's header is when whole; 0 for what it has not.
#[derive(Clone, Copy, Debug, Default)]
struct HeaderParts {
    name: f32,
    address: f32,
    /// What is beside the name is an address to check: its end counts more than the date's.
    checked: bool,
    /// The seal of a signed or encrypted message.
    seal: f32,
    /// The chip of a draft or a deleted message, with its word and as its icon alone.
    state: Option<(f32, f32)>,
    /// Reply, Reply all and Forward, with their gaps.
    answers: f32,
    /// The message's ⋯, where it has one for the answers to fold into.
    menu: Option<f32>,
    /// The paperclip.
    clip: f32,
    /// When it came, in full and as the list says it.
    time: (f32, f32),
    arrow: f32,
}

/// What a message's header shows in the room it has.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeaderFit {
    /// The most the name takes.
    name: f32,
    /// The room what is beside it has; none where there is too little for any of it.
    address: Option<f32>,
    short_time: bool,
    folded: bool,
    time_under: bool,
    clip: bool,
    state_word: bool,
}

/// The order a message's header gives way in, `row` wide, so that who wrote it can always be
/// read: what is beside the name (whom it went to, or an address to check), then the time
/// gets shorter, the answers fold into the ⋯, the time goes to the end of the line under the
/// name, the paperclip goes (its files show with the message) and a draft's chip keeps its
/// icon alone. Only then is the name cut. An address to check has the time shorter first.
/// All of it before the row was ever drawn (`row` is none).
fn header_fit(row: Option<f32>, parts: &HeaderParts) -> HeaderFit {
    let Some(row) = row else {
        return HeaderFit {
            name: parts.name,
            address: None,
            short_time: false,
            folded: false,
            time_under: false,
            clip: true,
            state_word: true,
        };
    };
    let beside = |width: f32, gap: f32| if width > 0. { width + gap } else { 0. };
    // How many of the steps are taken, in their order.
    let after = |steps: usize, brief: bool| {
        let short_time = brief || steps >= 1;
        let folded = steps >= 2 && parts.menu.is_some();
        let time_under = steps >= 3;
        let clip = steps < 4;
        let state_word = steps < 5;
        // Its gap is there even when the time is not known.
        let time = match (time_under, short_time) {
            (true, _) => 0.,
            (_, true) => parts.time.1 + HEADER_GAP,
            _ => parts.time.0 + HEADER_GAP,
        };
        let buttons = parts.menu.unwrap_or(0.) + if folded { 0. } else { parts.answers };
        let state = parts
            .state
            .map_or(0., |(word, icon)| if state_word { word } else { icon });
        let taken = HEADER_FACE
            + beside(parts.seal, NAME_GAP)
            + beside(state, NAME_GAP)
            + beside(buttons, HEADER_GAP)
            + if clip {
                beside(parts.clip, HEADER_GAP)
            } else {
                0.
            }
            + time
            + beside(parts.arrow, HEADER_GAP);
        let room = (row - taken).max(0.);
        // As a details chip has them (`chip_split`).
        let rest = room - parts.name - NAME_GAP;
        HeaderFit {
            name: parts.name.min(room),
            // Gone before anything else gives way, so not back in the room that leaves.
            address: (steps == 0 && rest >= parts.address.min(CHIP_MIN_ADDRESS)).then_some(rest),
            short_time,
            folded,
            time_under,
            clip,
            state_word,
        }
    };
    let enough = parts.name.min(NAME_ENOUGH);
    let brief = after(0, true);
    if parts.checked
        && brief.name >= enough
        && (after(0, false).address).is_none_or(|room| room < parts.address)
    {
        return brief;
    }
    (0..5)
        .map(|steps| after(steps, false))
        .find(|fit| fit.name >= enough)
        .unwrap_or_else(|| after(5, false))
}

/// How many details chips go on each line, given their widths (without a copy button) and
/// the line's room: each line keeps room for one copy button to open (`COPY_ROOM`), and
/// has at least one chip.
fn chip_lines(widths: &[f32], room: f32) -> Vec<usize> {
    let mut lines = Vec::new();
    let (mut count, mut used) = (0, 0.);
    for &width in widths {
        let next = if count == 0 {
            width
        } else {
            used + CHIP_GAP + width
        };
        if count > 0 && next + COPY_ROOM > room {
            lines.push(count);
            (count, used) = (1, width);
        } else {
            (count, used) = (count + 1, next);
        }
    }
    if count > 0 {
        lines.push(count);
    }
    lines
}

/// The least of an address that shows beside a name (a few characters and "…"),
/// and the gap between the two (design points).
const CHIP_MIN_ADDRESS: f32 = 40.;
const CHIP_NAME_GAP: f32 = 6.;

/// The room a details chip's address gets beside a name `name` wide on a line `room` wide,
/// for an address `address` wide; `None` where the name must show alone.
fn chip_split(room: f32, name: f32, address: f32) -> Option<f32> {
    let rest = room - name - CHIP_NAME_GAP;
    (rest >= address.min(CHIP_MIN_ADDRESS)).then_some(rest)
}

/// How much a details chip grows for its copy button: its space and the icon.
const COPY_ROOM: f32 = COPY_GAP + 12.;

/// How long a details chip takes to make room for its copy button (seconds).
const COPY_TIME: f32 = 0.15;

/// How long a message takes to open or fold (seconds).
pub(super) const FOLD_TIME: f32 = 0.28;

/// A foldable message's arrow, after its time: down when folded, turned up (by `turn`, 0
/// to 1) as it opens.
pub(super) fn fold_arrow(turn: f32, color: Hsla) -> gpui::Svg {
    icon("down", 14., color).with_transformation(Transformation::rotate(gpui::radians(
        turn * std::f32::consts::PI,
    )))
}

/// Slow out, slow in (cubic): no jump at the start, none at the end.
pub(super) fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}

/// A message header's first line (avatar, name, buttons, time), as tall as the avatar: as
/// a folded message's line is.
pub(super) const HEADER_LINE: f32 = 28.;

/// The space over and under a folded message's line.
const FOLD_LINE_PAD: f32 = 12.;

/// The original view's gap between the parts of a conversation.
const ORIGINAL_GAP: f32 = 12.;

/// Under a thread's latest message, open in the stack of folded ones.
const LATEST_PAD: f32 = 14.;

/// The paperclip (and calendar) beside a message's time.
const MESSAGE_CLIP: f32 = 12.;

/// What is attached to a message: the files its attachment cards show, the list's rule (an
/// image in the body is not one), an invitation's calendar apart from the others.
fn attached(header: &crate::data::Header) -> Attached {
    let calendars = header
        .attachments
        .iter()
        .map(|a| is_calendar(&a.name, &a.mime));
    let (mut invite, mut files) = (false, false);
    for calendar in calendars {
        invite |= calendar;
        files |= !calendar;
    }
    Attached { invite, files }
}

/// The calendar and paperclip beside the time of a message with an invitation or files,
/// folded or open: the list's glyphs, at the size of the line's other small marks.
fn message_clip(color: Hsla, what: Attached) -> impl IntoElement {
    div()
        .id("message-files")
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(ATTACHED_GAP))
        .when(what.invite, |d| {
            d.child(icon("calendar", MESSAGE_CLIP, color))
        })
        .when(what.files, |d| d.child(icon("clip", MESSAGE_CLIP, color)))
}

/// Where a message's attachments start: under its email, in line with the email's text
/// (the column's edge, where the email's page padding ends), else in line with the
/// reader's text, past the sender's avatar. Under an email they are as far below it as its
/// text is from its sides: `email_frame` is given `gap - ORIGINAL_SIDE` under it for that.
pub(super) fn attachments_indent(under_email: bool) -> f32 {
    if under_email { 0. } else { 40. }
}

/// The blank edge inside a 16pt icon (Lucide draws in 2 of its 24 units from each side).
const GLYPH_INSET: f32 = 16. * 2. / 24.;

/// A draft's text (`edits`), as message `index` of the conversation in `place`: a click on
/// it opens it in the editor. Not one on a link in it, nor the end of a drag that picked
/// some of its text.
fn edits_on_click(
    body: Stateful<Div>,
    edits: bool,
    index: usize,
    place: &super::selection::Place,
    cx: &mut Context<Nimbra>,
) -> Stateful<Div> {
    let body = body.debug_selector(|| format!("message-body-{index}"));
    if !edits {
        return body;
    }
    let place = place.clone();
    body.cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            let picked = this.selection_in(&place).is_some_and(|s| !s.is_empty());
            if picked || this.peeked_link(&place).is_some() {
                return;
            }
            cx.stop_propagation();
            this.edit_from_reader(index, window, cx);
        }))
}

/// A divider in a toolbar, with as much room on each side as Compose has from the list's
/// line (LIST_RIGHT), counted to the glyphs: `before` and `after` are the inner padding of
/// the buttons beside it, and the toolbar's 2pt gap is on both sides too.
/// Where a message's email shows in the conversation: room as tall as the email, which
/// places its web view each frame inside what of the pane is on screen. The email takes
/// the pane's whole width, as in its own formatting it was made to, past the column's
/// `side` padding (its page has padding of its own). `lead` moves it a frame ahead while a
/// panel slides (`pane_lead`); under it is the page's own background, while it loads.
///
/// `gap_under` is the space the column leaves under it: the email takes it, so the room
/// around its text is its page's padding, as at its sides. Over it is a line across the
/// pane, as far under the header as the header is under the line over it.
///
/// `below` is where a message over it is opening or folding (`FoldLead`): an email under
/// it moves with it a frame ahead, as for `lead`, so it does not shake.
///
/// `line`: the line over it (not over a message's quoted history, under its toggle).
#[allow(clippy::too_many_arguments)]
pub(super) fn email_frame(
    slot: std::rc::Rc<crate::mail_views::Slot>,
    side: f32,
    gap_under: f32,
    lead: f32,
    below: Option<FoldLead>,
    darkened: bool,
    moving: bool,
    line: bool,
    t: &Theme,
    retry: Option<super::reader_keys::Stop>,
) -> Div {
    // How far the pane is still to slide by the next frame, measured in design points: in
    // window points, as the view and `px` take it.
    let lead = f32::from(crate::ui::to_screen(lead));
    // While it opens, the web view keeps its full height and only that much shows.
    let (height, opening) = slot.shown_height();
    let full = slot.height();
    // Last time's picture of it, at launch, until it has loaded (`FirstLook`).
    let first = slot.first_look();
    let has_first = first.is_some();
    // Just shown: last time's picture under it until its first paint.
    let under = slot.first_under();
    let has_under = under.is_some();
    // Clear over last time's picture until it has painted its page.
    let hold = slot.hold_view();
    // A picture let go is given back at the next frame: one comes, idle or not.
    let letting_go = slot.letting_go();
    let under = under.filter(|_| hold);
    // Windows paints the part covered by its picture in the canvas below.
    let picture = if !cfg!(target_os = "windows") && !has_first && moving {
        slot.snapshot()
    } else {
        None
    };
    #[cfg(not(target_os = "windows"))]
    let drawing = picture.is_some();
    let frame = div()
        .ml(dp(-side))
        .mr(dp(-side))
        .mb(dp(-gap_under))
        .when(line, |d| d.border_t_1().border_color(t.border));
    // Its page never drew, or its process kept going: said so, with a way to try again,
    // rather than a blank. Only then; while it loads, the reader's line says so.
    if slot.failed() {
        let id = slot.id() as usize;
        return frame.child(
            div()
                .flex()
                .items_center()
                .gap(dp(12.))
                .px(dp(side))
                .py(dp(ORIGINAL_GAP + gap_under.max(0.)))
                .text_color(t.text3)
                .child(t!("reading-show-failed"))
                .child(
                    button(t, ButtonKind::Secondary, &t!("reading-try-again"), None)
                        .id(("email-retry", id))
                        .reader_stop(retry, 9., t.violet)
                        .a11y_button(t!("reading-try-again"))
                        .press_soft()
                        .on_click(move |_, _, _| slot.retry()),
                ),
        );
    }
    div()
        .ml(dp(-side))
        .mr(dp(-side))
        // Under its header, as much room as over it (a folded line's), then a line across
        // the pane; the email's page puts its own padding between the line and its text.
        .mb(dp(-gap_under))
        .when(line, |d| d.border_t_1().border_color(t.border))
        .child(
            div()
                .relative()
                .w_full()
                .h(px(height))
                .overflow_hidden()
                .bg(if darkened || height <= 0. {
                    t.surface
                } else {
                    gpui::white()
                })
                .children(under.map(|(picture, shown)| {
                    div()
                        .absolute()
                        .top_0()
                        .left(px(lead))
                        .right(px(-lead))
                        .child(gpui::img(picture).w_full().h(px(shown)))
                }))
                .children(first.map(|(picture, shown)| {
                    div()
                        .absolute()
                        .top_0()
                        .left(px(lead))
                        .right(px(-lead))
                        .child(gpui::img(picture).w_full().h(px(shown)))
                }))
                .children(picture.map(|picture| {
                    gpui::img(picture)
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(full))
                }))
                .child({
                    // A view the app draws (Linux's WPE): drawn at the end of the frame, its
                    // input through the place it is given here.
                    #[cfg(target_os = "linux")]
                    let (view, drawn) = (slot.view.clone(), slot.view.clone());
                    let place = move |bounds: gpui::Bounds<gpui::Pixels>,
                                      window: &mut Window,
                                      _cx: &mut gpui::App| {
                        // Its window's scale, which follows the monitor it is on.
                        slot.view.set_scale(window.scale_factor());
                        if slot.measure_again() {
                            window.request_animation_frame();
                        }
                        // While it has no height too: each frame asks for it
                        // (`MailViews::measure_waiting`), or finds it has failed.
                        if opening || has_under || letting_go || slot.waiting() {
                            window.request_animation_frame();
                        }
                        #[cfg(target_os = "windows")]
                        let drawing = !has_first && slot.paint_snapshot(bounds, window);
                        let ready = slot.picture_ready(drawing);
                        if drawing && !ready {
                            window.request_animation_frame();
                        }
                        #[cfg(target_os = "windows")]
                        // One coming on screen has nothing there yet to blink: its picture
                        // stands in from the first frame.
                        let ready = ready || (drawing && !slot.view.showing());
                        let aside = moving && ready;
                        // Under a message opening or folding: where the next frame has it.
                        let ahead = below
                            .as_ref()
                            .and_then(|b| b.get())
                            .filter(|(bottom, _)| {
                                !aside && f32::from(bounds.origin.y) >= bottom - 1.
                            })
                            .map_or(0., |(_, dy)| dy);
                        let bounds = gpui::Bounds {
                            origin: gpui::point(bounds.origin.x, bounds.origin.y + px(ahead)),
                            size: bounds.size,
                        };
                        // What of the pane is on screen, and of the email has opened.
                        let clip = window.content_mask().bounds.intersect(&bounds);
                        let frame = (
                            f32::from(bounds.origin.x) + lead,
                            f32::from(bounds.origin.y),
                            f32::from(bounds.size.width),
                            full,
                        );
                        let clip = (
                            f32::from(clip.origin.x) + lead,
                            f32::from(clip.origin.y),
                            f32::from(clip.size.width) - lead,
                            f32::from(clip.size.height),
                        );
                        // A fast drag can jump past the picture. Move the live child as
                        // soon as GPUI submits this frame, not ahead of its header.
                        #[cfg(target_os = "windows")]
                        if moving && !aside && ahead == 0. && slot.view.showing() {
                            window.defer(_cx, move |window, _| {
                                slot.place(frame, clip, false, window)
                            });
                            return;
                        }
                        slot.place(frame, clip, aside, window);
                    };
                    gpui::canvas(
                        move |_bounds, _window, _cx| {
                            #[cfg(not(target_os = "windows"))]
                            place(_bounds, _window, _cx);
                            #[cfg(target_os = "linux")]
                            return view.prepaint(_bounds, _window, _cx);
                        },
                        move |_bounds, _hitbox, _window, _cx| {
                            #[cfg(target_os = "windows")]
                            place(_bounds, _window, _cx);
                            #[cfg(target_os = "linux")]
                            drawn.paint(_hitbox, _window, _cx);
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                }),
        )
}

/// The bar along the top of the reading pane: as tall as the list's header, with a line
/// along its bottom, and like the window's title bar to drag or double-click.
pub(super) fn toolbar(t: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(2.))
        // Nothing to clear: the window controls leave with the sidebar. The first and last
        // icons' glyphs sit as far from the edges as Compose does from the list's line
        // (LIST_RIGHT), past their buttons' own 7pt.
        .pl(dp(LIST_RIGHT - 7.))
        // Clear of the close button where the app draws the window's frame (`csd`).
        .pr(dp(LIST_RIGHT - 7. + crate::csd::reserve()))
        .h(dp(crate::ui::top_bar()))
        .border_b_1()
        .border_color(t.border)
        .on_mouse_down(MouseButton::Left, drag_or_zoom)
        .on_mouse_down(MouseButton::Right, |event, window, _| {
            crate::csd::title_menu(event, window)
        })
}

pub(super) fn toolbar_rule(t: &Theme, before: f32, after: f32) -> Div {
    div()
        .flex_none()
        .w(dp(1.))
        .h(dp(16.))
        .ml(dp(LIST_RIGHT - before - 2. - GLYPH_INSET))
        .mr(dp(LIST_RIGHT - after - 2. - GLYPH_INSET))
        .bg(t.border_strong)
}

/// Where leaving a mailing list in one click has got to (`Nimbra::leave_list`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Leaving {
    /// Asked, no answer yet.
    Asked,
    /// The list took the request.
    Left,
    /// The list did not: its page is left to try.
    Refused,
}

/// The website of a link, as a hint or a notice names it.
pub(super) fn site_of(link: &str) -> SharedString {
    let url = url::Url::parse(link).ok();
    short(url.as_ref().and_then(|u| u.host_str()).unwrap_or(link), 48)
}

/// The text, cut with "…" so that it fits `room` (12 pt, `meta`'s size).
fn fit_meta(text: &str, room: f32, cx: &App) -> String {
    fit_text(text, 12., room, cx)
}

/// The text at `size`, cut with "…" so that it fits `room`. GPUI's own truncation lays
/// the text out before its box has a width and crops it, without the "…".
fn fit_text(text: &str, size: f32, room: f32, cx: &App) -> String {
    fit_text_in(text, size, FontWeight::NORMAL, room, cx)
}

/// As `fit_text`, in `weight`.
fn fit_text_in(text: &str, size: f32, weight: FontWeight, room: f32, cx: &App) -> String {
    let width = |s: &str| text_width_in(s, size, crate::theme::SANS, weight, cx);
    if width(text) <= room {
        return text.to_string();
    }
    let mut cut: Vec<char> = text.chars().collect();
    while !cut.is_empty() {
        cut.pop();
        let shown = format!("{}…", cut.iter().collect::<String>().trim_end());
        if width(&shown) <= room {
            return shown;
        }
    }
    "…".to_string()
}

/// How wide the reading toolbar is with its actions' words (Done, Snooze, Reply) and the
/// previous and next arrows: a pane narrower than this drops them, so the last icon keeps
/// its distance from the edge. The words are measured (in the regular face, a little more
/// for their medium weight); the rest is the toolbar's fixed parts, as `reading` lays them
/// out: its padding, the icons, the two lines and the 2pt gaps between them.
pub(super) fn worded_toolbar(draft: bool, done: &str, cx: &App) -> f32 {
    let word = |label: &str| worded_action(label, cx);
    // The list button, Done, Delete and Snooze as words, the five icons on the right, the
    // arrows, the two lines and the space that pushes the right icons over (13 in all).
    let mut width = 2. * (LIST_RIGHT - 7.)
        + 30.
        + rule(7., 9.)
        + word(&trash_word(draft))
        + 4. * 30.
        + rule(7., 7.)
        + 2. * 30.
        + 10. * 2.;
    if !draft {
        // Done, Snooze and Mark as unread, which a draft has not.
        width += word(done) + word(&t!("reading-snooze")) + 30. + 3. * 2.;
    }
    if draft {
        // Edit draft between its two spaces (`reading`), in its semibold 13pt.
        let button = button_width(&t!("reading-edit-draft"), cx);
        let after = 7. + GLYPH_INSET + 6. - (LIST_RIGHT - 7. - 2. - GLYPH_INSET);
        width += 6. + button + after + 3. * 2.;
    }
    width
}

/// Which of the reading toolbar's buttons have their words, as the pane leaves room for
/// them (`Nimbra::toolbar_words`): Done, Delete and Snooze; then Reply, Reply all and
/// Forward, only there with them; then the ones on its right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ToolbarWords {
    pub(super) first: bool,
    pub(super) answers: bool,
    pub(super) last: bool,
}

/// The toolbar's answers: their icon, their shortcut, and what they write.
pub(super) const ANSWERS: [(&str, &str, ComposeKind); 3] = [
    ("reply", "reply", ComposeKind::Reply),
    ("reply-all", "reply-all", ComposeKind::ReplyAll),
    ("forward", "forward-message", ComposeKind::Forward),
];

pub(super) fn answer_word(kind: ComposeKind) -> SharedString {
    match kind {
        ComposeKind::ReplyAll => t!("compose-answer-reply-all"),
        ComposeKind::Forward => t!("compose-answer-forward"),
        _ => t!("compose-answer-reply"),
    }
}

/// How wide the toolbar's answers are, with the line before them.
fn worded_answers(cx: &App) -> f32 {
    ANSWERS
        .iter()
        .map(|(_, _, kind)| worded_action(&answer_word(*kind), cx) + 2.)
        .sum::<f32>()
        + rule(9., 9.)
        + 2.
}

/// How much wider the actions on the toolbar's right are with their words, `labels`
/// (`Nimbra::label_word`) among them.
pub(super) fn worded_last(labels: Option<SharedString>, cx: &App) -> f32 {
    [
        Some(t!("reading-word-unread")),
        Some(t!("reading-star")),
        labels,
        Some(t!("reading-word-move")),
    ]
    .iter()
    .flatten()
    .map(|word| worded_action(word, cx) - 30.)
    .sum()
}

/// The toolbar's Delete as a word: Discard in Drafts, where it deletes the drafts for good.
pub(super) fn trash_word(drafts: bool) -> SharedString {
    if drafts {
        t!("compose-discard")
    } else {
        t!("reading-delete")
    }
}

/// How wide a `toolbar_rule` is, with its room on either side.
pub(super) fn rule(before: f32, after: f32) -> f32 {
    1. + (LIST_RIGHT - before - 2. - GLYPH_INSET) + (LIST_RIGHT - after - 2. - GLYPH_INSET)
}

/// How wide the toolbar for several picked threads is with Done, Delete and Snooze as words, and
/// `extra` (how many are picked, Select all) before the space that pushes the icons over:
/// a pane narrower than this drops the words.
pub(super) fn worded_bulk(extra: f32, drafts: bool, done: &str, cx: &App) -> f32 {
    let width = 2. * (LIST_RIGHT - 7.)
        + 30.
        + rule(7., 9.)
        + worded_action(&trash_word(drafts), cx)
        + extra
        + 3. * 30.
        + 8. * 2.;
    if drafts {
        return width;
    }
    // Done, Snooze, Mark as unread and More, which picked drafts have not.
    width + worded_action(done, cx) + worded_action(&t!("reading-snooze"), cx) + 2. * 30. + 4. * 2.
}

/// How wide an `action_button` is with its word: its padding, icon and gap, and the word
/// (measured in the regular face, a little more for its medium weight).
pub(super) fn worded_action(label: &str, cx: &App) -> f32 {
    9. + 16. + 6. + text_width(label, 13.5, crate::theme::SANS, cx) * 1.05 + 9.
}

/// How wide a `button` is with `label`: its padding and border, and the label in its
/// semibold 13pt (measured in the regular face, a little more for the weight).
pub(super) fn button_width(label: &str, cx: &App) -> f32 {
    14. + text_width(label, 13., crate::theme::SANS, cx) * 1.07 + 14. + 2.
}

/// How much wider a `button` is with a key hint (`ui::kbd`): its padding and border, the keys
/// in Geist Mono 11, a little more for the symbols drawn as icons; with the button's gap, and
/// 4 less of its padding.
pub(super) fn key_width(key: &str, cx: &App) -> f32 {
    let shown = crate::shortcuts::shown(key);
    10. + 2. + text_width(&shown, 11., crate::theme::MONO, cx) * 1.15 + 8. - 4.
}

/// A toolbar action as an icon and a word (Done, Snooze, Reply, Forward); just the icon
/// where the pane is narrow. Also drawn, dimmed, on the loading screen.
pub(super) fn action_button(t: &Theme, name: &str, label: &str, worded: bool) -> Div {
    action_button_moving(t, name, label, worded, None)
}

/// `action_button`, its icon making `motion`.
pub(super) fn action_button_moving(
    t: &Theme,
    name: &str,
    label: &str,
    worded: bool,
    motion: Option<Motion>,
) -> Div {
    let hover = t.hover;
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(6.))
        .h(dp(30.))
        .px(dp(if worded { 9. } else { 7. }))
        .rounded(dp(8.))
        .cursor_pointer()
        .own_press()
        .text_color(t.text2)
        .hover(move |s| s.bg(hover))
        .child(with_motion(icon(name, 16., t.text2), motion))
        .when(worded, |d| {
            d.child(
                div()
                    .text_size(dp(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .child(label.to_string()),
            )
        })
}

/// A message fetched with nothing in it (an empty draft): said so, rather than a blank.
fn no_content(m: &Mail) -> bool {
    m.loaded
        && m.body.is_empty()
        && m.html
            .as_deref()
            .is_none_or(|html| nimbra_core::rich::from_html(html).is_empty())
}

/// A draft's own blocks: those before the quote of the message it answers or forwards,
/// found as core's `mail::split_quote` finds it in a draft's text (crate-private there, so
/// its rule is repeated here, by block): a line starting with ">", an "On …, … wrote:"
/// line, a forwarded message's or an "Original Message" line. An attribution without the
/// "On " ("Ana wrote:", as the composer writes it when the date is unknown) counts when
/// quoted text follows it. Gmail's own quote block never reaches the blocks (`rich`). With
/// no quote recognised, every block is kept.
pub(super) fn own_part(blocks: &[Block]) -> &[Block] {
    let cut = blocks.iter().enumerate().position(|(i, block)| {
        let line = block.text.lines().next().unwrap_or("").trim();
        block.quote == 0
            && (line.starts_with('>')
                || (line.ends_with("wrote:")
                    && (line.starts_with("On ")
                        || blocks.get(i + 1).is_some_and(|next| next.quote > 0)))
                || line.contains("Forwarded message")
                || line.starts_with("-----Original Message"))
    });
    &blocks[..cut.unwrap_or(blocks.len())]
}

fn no_content_line(t: &Theme) -> Div {
    div().text_color(t.text3).child(t!("reading-no-content"))
}

/// A message's file (`attachment_id`, or `mail::ORIGINAL` for the whole message) at `key`,
/// or, when the message is not there any more (moved, or renumbered by the server since it
/// was read and kept), where its Message-ID (`message_id`) finds it now.
pub(super) fn download_found(
    client: &mail::Client,
    key: &str,
    message_id: &str,
    attachment_id: &str,
) -> anyhow::Result<Vec<u8>> {
    match client.download(key, attachment_id) {
        Err(error) if mail::is_gone(&error) && !message_id.is_empty() => {
            let now = client
                .find_message(message_id)?
                .map(|thread| client.thread(&thread))
                .transpose()?
                .and_then(|messages| {
                    messages
                        .into_iter()
                        .find(|m| m.message_id == message_id && m.key != key)
                });
            match now {
                Some(message) => client.download(&message.key, attachment_id),
                None => Err(error),
            }
        }
        read => read,
    }
}

/// The message window `window` is, if it is one (`None`: the main window).
pub(super) fn message_window_of(window: &Window) -> Option<gpui::AnyWindowHandle> {
    window
        .root::<MessageWindow>()
        .flatten()
        .map(|_| window.window_handle())
}

/// What an attachment is known by while it is downloaded, saved or opened: its message's id
/// with its own. An attachment id alone is its part's number, the same in many messages (the
/// PEC message and its receipts, say).
pub(super) fn attachment_key(att: &mail::Attachment) -> (String, String) {
    (att.message_id.clone(), att.attachment_id.clone())
}

/// A file of a message: through its account (`download_attachment`), or, with none, from
/// the email opened from a file it is in (`eml_files`).
pub(super) fn attachment_bytes(
    client: Option<&mail::Client>,
    att: &mail::Attachment,
) -> anyhow::Result<Vec<u8>> {
    match client {
        Some(client) => download_attachment(client, att),
        None => crate::eml_files::attachment(&att.message_id, &att.attachment_id)
            .ok_or_else(|| anyhow::anyhow!("the message is no longer open")),
    }
}

/// A file of a message, found where the message is now (`download_found`).
pub(super) fn download_attachment(
    client: &mail::Client,
    att: &mail::Attachment,
) -> anyhow::Result<Vec<u8>> {
    let message_id = att.rfc_message_id.as_deref().unwrap_or_default();
    download_found(client, &att.message_id, message_id, &att.attachment_id)
}

/// One piece of a message's text as a screen reader is told it: a paragraph (a `Label`
/// with the text as its value), a heading, a picture's description or a link.
#[derive(Clone, Debug)]
pub(super) struct Spoken {
    role: gpui::Role,
    text: SharedString,
    level: Option<usize>,
    url: Option<SharedString>,
}

/// A message's text for a screen reader, block by block: the words the reader draws, or,
/// in the original view, the words of the email its web view shows (a system web view is
/// not reachable from the window's accessibility tree on every system: `speak`). Each
/// paragraph's links follow it.
pub(super) fn spoken(blocks: &[Block]) -> Vec<Spoken> {
    let mut out = Vec::new();
    for block in blocks {
        let words = block.text.trim();
        match &block.kind {
            Kind::Rule => {}
            Kind::Image { alt, .. } => {
                let alt = alt.trim();
                if !alt.is_empty() {
                    out.push(Spoken {
                        role: gpui::Role::Image,
                        text: alt.to_string().into(),
                        level: None,
                        url: None,
                    });
                }
            }
            _ if words.is_empty() => {}
            Kind::Heading(level) => out.push(Spoken {
                role: gpui::Role::Heading,
                text: words.to_string().into(),
                // Under the subject's level 1.
                level: Some(usize::from(*level).clamp(1, 5) + 1),
                url: None,
            }),
            kind => {
                let text = match kind {
                    Kind::Item { marker, .. } => format!("{marker} {words}"),
                    _ => words.to_string(),
                };
                out.push(Spoken {
                    role: gpui::Role::Label,
                    text: text.into(),
                    level: None,
                    url: None,
                });
                for span in &block.spans {
                    let Some(link) = &span.link else { continue };
                    let named = block.text.get(span.range.clone()).map(str::trim);
                    out.push(Spoken {
                        role: gpui::Role::Link,
                        text: named
                            .filter(|n| !n.is_empty())
                            .unwrap_or(link)
                            .to_string()
                            .into(),
                        level: None,
                        url: Some(link.clone().into()),
                    });
                }
            }
        }
    }
    out
}

/// Hands `spoken` to a screen reader as the children of the element building `builder`.
/// The links say where they go; a screen reader opens them as the pointer would only from
/// the reader's own text (`InteractiveText`), not from these.
pub(super) fn speak(builder: &mut gpui::A11ySubtreeBuilder, spoken: &[Spoken]) {
    for (i, piece) in spoken.iter().enumerate() {
        let mut node = gpui::accesskit::Node::new(piece.role);
        if piece.role == gpui::Role::Label {
            node.set_value(piece.text.to_string());
        } else {
            node.set_label(piece.text.to_string());
        }
        if let Some(level) = piece.level {
            node.set_level(level);
        }
        if let Some(url) = &piece.url {
            node.set_url(url.to_string());
        }
        let id = builder.synthetic_node_id(i);
        builder.push_child(id, node);
    }
}

#[cfg(test)]
#[path = "reading_a11y_tests.rs"]
mod a11y_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn a_files_name_is_one_the_disk_takes() {
        use super::storable;
        let whole = |name: &str, windows| {
            let (stem, ext) = storable(name, windows);
            stem + &ext
        };
        assert_eq!(whole("Plan.v2.pdf", true), "Plan.v2.pdf");
        assert_eq!(whole("Offer?.pdf", false), "Offer?.pdf");
        assert_eq!(whole("Offer? <2>.pdf. ", true), "Offer_ _2_.pdf");
        for device in ["NUL", "nul.pdf", "Com1.txt", "LPT³", "con .txt"] {
            assert!(whole(device, true).starts_with('_'), "{device}");
            assert_eq!(whole(device, false), device);
        }
        assert_eq!(whole("COM10.txt", true), "COM10.txt");
        assert_eq!(whole("Console.txt", true), "Console.txt");
        let long = whole(&("計".repeat(116) + ".pdf"), false);
        assert!(long.len() <= 250 && long.ends_with("計.pdf"), "{long}");
        assert!(whole(&"計".repeat(120), false).len() <= 250);
    }

    use super::*;

    #[test]
    fn unsubscribe_says_what_the_list_answered() {
        use crate::app::a11y_tests::{A11yTree, launched_accessible, redraw};
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        let link = "https://list.example/u?id=1".to_string();
        let answer = |nimbra: &mut Nimbra, result, cx: &mut Context<Nimbra>| {
            nimbra.list_answered(link.clone(), result, None, cx);
            let notice = nimbra.notice.clone().unwrap_or_default().to_string();
            (nimbra.unsubscribing.get(&link).copied(), notice)
        };
        // Not reached: the button asks again.
        nimbra.update(cx, |nimbra, cx| {
            nimbra.unsubscribing.insert(link.clone(), Leaving::Asked);
            let (state, notice) = answer(nimbra, Err(mail::Offline.into()), cx);
            assert_eq!(state, None);
            assert!(nimbra.is_failure(&notice.into()));
        });
        // A no: the page is next.
        nimbra.update(cx, |nimbra, cx| {
            let refused = nimbra_core::unsubscribe::Refused;
            let (state, notice) = answer(nimbra, Err(refused.into()), cx);
            assert_eq!(state, Some(Leaving::Refused));
            assert!(notice.contains("list.example"), "{notice}");
        });
        nimbra.update(cx, |nimbra, cx| {
            let (state, notice) = answer(nimbra, Ok(()), cx);
            assert_eq!(state, Some(Leaving::Left));
            assert!(notice.contains("list.example"), "{notice}");
            // Left once is enough: nothing is asked again.
            nimbra.leave_list(&link, None, cx);
            assert_eq!(nimbra.unsubscribing.get(&link), Some(&Leaving::Left));
        });
        // The button says each: left, then what a press would do.
        crate::app::app_tests::open_the_top(cx);
        let shown = |state: Option<Leaving>, cx: &mut gpui::VisualTestContext| {
            nimbra.update(cx, |nimbra, _| {
                nimbra.mails[0].header.unsubscribe = Some(link.clone());
                nimbra.mails[0].header.one_click = true;
                nimbra.unsubscribing.clear();
                nimbra
                    .unsubscribing
                    .extend(state.map(|state| (link.clone(), state)));
            });
            redraw(cx);
            A11yTree::of(cx)
        };
        let tree = shown(Some(Leaving::Left), cx);
        assert!(tree.expect("Button", "Unsubscribed").disabled());
        for (state, hint) in [
            (None, "Asks list.example to unsubscribe you"),
            (Some(Leaving::Refused), "Opens list.example in your browser"),
        ] {
            let tree = shown(state, cx);
            let button = tree.expect("Button", "Unsubscribe");
            assert!(button.description().unwrap().starts_with(hint));
        }
    }

    #[test]
    fn an_unsubscribe_message_keeps_the_lists_text_when_webkits_editor_cannot_start() {
        use crate::app::app_tests::signed_in;
        let mut app = gpui::TestAppContext::single();
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        // The first message of the run, where WebKit's editor can't start (as in the tests):
        // it is written in the app's own, or in the plain fields.
        let link = "mailto:leave@list.example?subject=unsubscribe&body=Remove%20me";
        nimbra.update(cx, |nimbra, cx| nimbra.unsubscribe(link, None, None, cx));
        cx.run_until_parked();
        let typed = nimbra.update(cx, |nimbra, cx| {
            let composer = nimbra.compose.as_ref().expect("a message to the list");
            composer.typed(cx)
        });
        assert_eq!(typed, "Remove me");
    }

    #[test]
    fn an_unsubscribe_message_is_from_the_account_the_list_writes_to() {
        use crate::app::app_tests::{launched_with, undo_time, wait};
        use nimbra_core::testing::Fake;
        let mut app = gpui::TestAppContext::single();
        let work = Fake::new("me@work.example");
        let home = Fake::new("me@home.example");
        let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work.clone(), home.clone()]);
        wait(cx, std::time::Duration::from_secs(20));
        nimbra.update(cx, |nimbra, cx| {
            let account = nimbra.settings.accounts.iter_mut().find(|a| a.id == ids[0]);
            account.unwrap().aliases.push(crate::settings::Alias {
                address: "private@work.example".into(),
                name: "Work Me".into(),
                source: nimbra_core::settings::AliasSource::Gmail,
                relay: String::new(),
                reply_to: String::new(),
                gmail_default: true,
                gmail_signature: String::new(),
            });
            let link = "mailto:leave@list.example?subject=unsubscribe";
            nimbra.unsubscribe(link, Some(ids[1].clone()), None, cx)
        });
        cx.run_until_parked();
        nimbra.update(cx, |nimbra, cx| nimbra.send_mail(cx));
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo + std::time::Duration::from_secs(2));
        assert!(work.sent.lock().unwrap().is_empty());
        let sent = home.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        let from = sent[0].from.as_ref().map(|from| from.address.as_str());
        assert!(
            from.is_none_or(|from| from == "me@home.example"),
            "{from:?}"
        );
    }

    fn from(address: &str, authenticity: mail::Authenticity) -> Header {
        Header {
            from: mail::Person {
                address: address.into(),
                ..Default::default()
            },
            authenticity,
            ..Default::default()
        }
    }

    #[test]
    fn images_in_spam_and_trash_never_load_unasked() {
        use mail::Authenticity::Pass;
        let mut settings = nimbra_core::settings::Settings {
            load_images: true,
            ..Default::default()
        };
        let mut mail = crate::data::inbox().remove(0);
        mail.header = from("news@shop.com", Pass);
        let loads = |settings: &nimbra_core::settings::Settings, mail: &Mail| {
            loads_unasked(settings, mail, &mail.header, false)
        };
        mail.row.labels = vec!["INBOX".into()];
        assert!(loads(&settings, &mail));
        // Wherever it is shown, and with another label on it.
        mail.row.labels = vec!["Label_1".into(), "SPAM".into()];
        assert!(!loads(&settings, &mail));
        // Deleted from Spam; not a conversation with only some message deleted.
        mail.row.labels = vec!["TRASH".into()];
        mail.row.message_labels = vec![vec!["TRASH".into()]];
        assert!(!loads(&settings, &mail));
        mail.row.labels = vec!["INBOX".into(), "TRASH".into()];
        mail.row.message_labels = vec![vec!["INBOX".into()], vec!["TRASH".into()]];
        assert!(loads(&settings, &mail));
        // Where Trash lists that message alone.
        mail.earlier.clear();
        mail.header.bin = Some(mail::Bin::Trash);
        assert!(!loads(&settings, &mail));
        mail.header.bin = None;
        mail.row.message_labels.clear();
        mail.row.labels = vec!["SPAM".into()];
        // Nor when its sender's always load: a spammer writes as anyone.
        settings.load_images = false;
        settings.images_from = vec!["news@shop.com".into()];
        assert!(!loads(&settings, &mail));
        assert!(always_offer(&mail.header, in_bin(&mail)).is_none());
        mail.row.labels = vec!["INBOX".into()];
        assert!(loads(&settings, &mail));
    }

    #[test]
    fn a_listed_sender_loads_images_only_when_dmarc_passed() {
        use mail::Authenticity::{Fail, Pass, Unknown};
        let list = vec!["news@shop.com".to_string(), "work.org".to_string()];
        assert!(sender_trusted(&list, &from("News@Shop.com", Pass), false));
        assert!(sender_trusted(&list, &from("a@mail.work.org", Pass), false));
        // A forged or unchecked From never loads them because of the list.
        assert!(!sender_trusted(&list, &from("news@shop.com", Fail), false));
        // Mail nothing could be told of counts by its address.
        assert!(sender_trusted(
            &list,
            &from("news@shop.com", Unknown),
            false
        ));
        assert!(!sender_trusted(&list, &from("deals@shop.com", Pass), false));
        assert!(!sender_trusted(&[], &from("news@shop.com", Pass), false));
        // The account's own copy follows Load remote images alone.
        let mut own = from("news@shop.com", Pass);
        own.own_copy = true;
        assert!(!sender_trusted(&list, &own, false));
        assert!(!sender_trusted(&list, &from("news@shop.com", Pass), true));
    }

    #[test]
    fn a_calendar_invitation_is_known_by_its_name_or_its_type() {
        assert!(is_calendar("invite.ics", "application/octet-stream"));
        assert!(is_calendar("Meeting.ICS", ""));
        assert!(is_calendar("invite", "text/calendar"));
        assert!(is_calendar("invite", "TEXT/CALENDAR"));
        assert!(!is_calendar("notes.txt", "text/plain"));
        assert!(!is_calendar("report.pdf", "application/pdf"));
    }

    #[test]
    fn only_a_pdf_or_an_image_is_viewable_and_always_by_its_extension() {
        let shown = |name, mime| viewable(name, mime);
        assert_eq!(shown("report.pdf", "").as_deref(), Some("report.pdf"));
        assert_eq!(
            shown("Scan.JPG", "application/octet-stream").as_deref(),
            Some("Scan.JPG")
        );
        assert_eq!(shown("scan", "image/PNG").as_deref(), Some("scan.png"));
        // What the sender calls it never opens it as what it is.
        assert_eq!(
            shown("invoice.pdf.exe", "application/pdf").as_deref(),
            Some("invoice.pdf.exe.pdf")
        );
        assert_eq!(shown("invoice.pdf.exe", "application/octet-stream"), None);
        assert_eq!(shown("logo.svg", "image/svg+xml"), None);
        assert_eq!(shown("page.html", "text/html"), None);
        assert_eq!(shown("invite.ics", "text/calendar"), None);
        assert_eq!(shown("invite.ics", "application/pdf"), None);
        // Decided on the name it is saved under: one cut to fit, or bare, is no PDF by its
        // name any more, and is one again only when it is sent as one.
        let long = format!("{}.pdf", "x".repeat(130));
        assert_eq!(viewable(&long, "application/octet-stream"), None);
        assert!(viewable(&long, "application/pdf").is_some_and(|n| n.ends_with(".pdf")));
        assert_eq!(shown(".pdf", "application/octet-stream"), None);
    }

    #[test]
    fn a_file_is_opened_only_when_its_bytes_are_what_its_name_says() {
        let heic = b"\0\0\0\x18ftypheic\0\0\0\0";
        for (name, bytes) in [
            ("a.pdf", &b"%PDF-1.7\n"[..]),
            ("a.PNG", &b"\x89PNG\r\n\x1a\n\0"[..]),
            ("a.jpg", &[0xFF, 0xD8, 0xFF, 0xE0][..]),
            ("a.jpeg", &[0xFF, 0xD8, 0xFF, 0xE1][..]),
            ("a.gif", &b"GIF89a"[..]),
            ("a.webp", &b"RIFF\0\0\0\0WEBPVP8 "[..]),
            ("a.bmp", &b"BM\0\0"[..]),
            ("a.tiff", &b"MM\0*"[..]),
            ("a.tif", &b"II*\0"[..]),
            ("a.heic", &heic[..]),
            ("a.heif", &b"\0\0\0\x18ftypmif1\0\0\0\0"[..]),
        ] {
            assert!(is_what_it_says(name, bytes), "{name}");
        }
        for (name, bytes) in [
            // Something else sent as a PDF or an image: a document, a script, a program.
            ("a.pdf", &b"PK\x03\x04"[..]),
            ("a.pdf", &b"#!/bin/sh\n"[..]),
            ("a.png", &b"MZ\x90\0"[..]),
            ("a.pdf", &b" %PDF-1.7"[..]),
            ("a.webp", &b"RIFF\0\0\0\0WAVE"[..]),
            ("a.heic", &b"\0\0\0\x18ftypisom\0\0\0\0"[..]),
            ("a.pdf", &b""[..]),
            ("a.ics", &b"BEGIN:VCALENDAR"[..]),
        ] {
            assert!(!is_what_it_says(name, bytes), "{name}");
        }
    }

    #[test]
    fn always_is_offered_unless_the_mail_failed_dmarc() {
        use mail::Authenticity::{Fail, Pass, Unknown};
        let offer = |address: &str, authenticity, own| match always_offer(
            &from(address, authenticity),
            own,
        ) {
            Some(Offer::Always {
                address,
                domain,
                verified,
            }) => Some((address, domain, verified)),
            Some(Offer::Failed) => Some(("failed".into(), None, false)),
            None => None,
        };
        assert_eq!(
            offer("News@Mail.Shop.com", Pass, false),
            Some((
                "news@mail.shop.com".into(),
                Some("mail.shop.com".into()),
                true
            ))
        );
        // A personal mail provider's domain is never offered: only the address.
        assert_eq!(
            offer("Someone@Gmail.com", Pass, false),
            Some(("someone@gmail.com".into(), None, true))
        );
        // Nothing could be told: the address alone, said to be unverified.
        assert_eq!(
            offer("news@shop.com", Unknown, false),
            Some(("news@shop.com".into(), None, false))
        );
        // Failed: no buttons, and the strip says why.
        assert_eq!(
            offer("news@shop.com", Fail, false),
            Some(("failed".into(), None, false))
        );
        assert_eq!(offer("news@shop.com", Pass, true), None);
        assert_eq!(offer("not an address", Pass, false), None);
        let mut own = from("me@shop.com", Pass);
        own.own_copy = true;
        assert!(always_offer(&own, false).is_none());
    }

    #[test]
    fn the_strip_speaks_for_the_newest_message_whose_images_wait() {
        let mut m = crate::data::inbox().remove(0);
        let image = || Block {
            kind: Kind::Image {
                src: "https://shop.com/logo.png".into(),
                alt: String::new(),
                width: None,
                height: None,
            },
            quote: 0,
            text: String::new(),
            spans: Vec::new(),
        };
        m.body.clear();
        for e in m.earlier.iter_mut() {
            e.blocks.clear();
        }
        assert!(first_held(&m, |_| false).is_none());
        m.earlier[0].header = from("news@shop.com", mail::Authenticity::Pass);
        m.earlier[0].blocks.push(image());
        m.earlier[1].header = from("deals@other.com", mail::Authenticity::Pass);
        m.earlier[1].blocks.push(image());
        let held = |trusted: &'static str| {
            first_held(&m, |h| h.from.address == trusted).map(|h| h.from.address.clone())
        };
        assert_eq!(held("nobody").as_deref(), Some("news@shop.com"));
        // Its sender's load by themselves: the next one waiting is the one asked about.
        assert_eq!(held("news@shop.com").as_deref(), Some("deals@other.com"));
    }

    #[test]
    fn a_link_shows_its_real_host() {
        let parts = link_parts;
        let s = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(
            parts("https://example.com/a?b=1#c"),
            s("https://", "example.com", "/a?b=1#c")
        );
        assert_eq!(
            parts("https://example.com/"),
            s("https://", "example.com", "")
        );
        assert_eq!(
            parts("http://example.com:8080/x"),
            s("http://", "example.com:8080", "/x")
        );
        // A name before an @ is not the host.
        assert_eq!(
            parts("https://bank.example@evil.test/login"),
            s("https://bank.example@", "evil.test", "/login")
        );
        // A look-alike host shows as the letters it really is.
        assert_eq!(parts("https://аpple.com/").1, "xn--pple-43d.com");
        assert_eq!(
            parts("mailto:a@b.co?subject=hi"),
            s("mailto:", "a@b.co", "?subject=hi")
        );
        assert_eq!(parts("not a link"), s("", "", "not a link"));
    }

    #[test]
    fn a_short_message_is_shown_whole() {
        let blocks = rich::from_text(vec!["Hi.".into(), "See you then.".into()]);
        assert!(shown_start(&blocks).is_none());
        let exactly = rich::from_text(vec!["a".repeat(SHOWN_CHARS)]);
        assert!(shown_start(&exactly).is_none());
    }

    #[test]
    fn a_messages_cuts_are_worked_out_once_and_again_when_its_text_changes() {
        let cuts = TextCuts::default();
        let long = rich::from_text(vec!["l".repeat(SHOWN_CHARS + 10)]);
        let first = cuts.start("m1", &long).unwrap();
        let again = cuts.start("m1", &long).unwrap();
        assert!(
            std::rc::Rc::ptr_eq(&first, &again),
            "kept, not copied again"
        );
        let reply = rich::from_text(vec![
            "Sounds good.".into(),
            "On Mon, 1 Dec 2026 at 10:00, Ana <ana@example.com> wrote:".into(),
            "> Lunch?".into(),
        ]);
        let history = crate::quoted::history_block(&reply);
        assert!(history.is_some());
        assert_eq!(cuts.history("m2", &reply), history);
        assert_eq!(cuts.history("m2", &reply), history);
        // The same message with other text (read again): worked out from that text.
        let plain = rich::from_text(vec!["Sounds good.".into()]);
        assert_eq!(cuts.history("m2", &plain), None);
        assert!(cuts.start("m1", &plain).is_none());
        // Changed in place, as other blocks could later lie where these were: the same
        // place, count and length, other text.
        let mut edited = reply.clone();
        let was = cuts.history("m3", &edited);
        edited[1].text = "x".repeat(edited[1].text.len());
        let now = crate::quoted::history_block(&edited);
        assert_ne!(now, was);
        assert_eq!(cuts.history("m3", &edited), now);
    }

    #[test]
    fn past_its_most_text_cuts_lets_the_first_message_go_not_all() {
        let cuts = TextCuts::default();
        let long = rich::from_text(vec!["l".repeat(SHOWN_CHARS + 10)]);
        let first = cuts.start("m0", &long).unwrap();
        let kept = cuts.start("m1", &long).unwrap();
        for i in 2..=TEXT_CUTS {
            cuts.start(&format!("m{i}"), &long);
        }
        let again = |key: &str, was: &std::rc::Rc<[Block]>| {
            std::rc::Rc::ptr_eq(&cuts.start(key, &long).unwrap(), was)
        };
        assert!(again("m1", &kept), "the others stay");
        assert!(!again("m0", &first), "the first went");
    }

    #[test]
    fn a_long_log_shows_its_start_up_to_a_whole_line() {
        // One paragraph of many lines, as a server's log is: cut at a line's end.
        let line = format!("{}\n", "x".repeat(99));
        let log = line.repeat(SHOWN_CHARS / 100 + 50);
        let blocks = rich::from_text(vec!["Report:".into(), log.trim_end().to_string()]);
        let start = shown_start(&blocks).unwrap();
        assert_eq!(start.len(), 2);
        assert_eq!(start[0], blocks[0]);
        let kept = &start[1].text;
        assert!(blocks[1].text.starts_with(kept.as_str()));
        assert!(kept.ends_with('x'));
        assert!("Report:".len() + kept.len() <= SHOWN_CHARS);
        assert!(kept.len() > SHOWN_CHARS - 200);
    }

    #[test]
    fn a_long_message_of_many_paragraphs_stops_before_the_one_past_the_room() {
        let paragraph = "y".repeat(999);
        let blocks = rich::from_text(vec![paragraph; SHOWN_CHARS / 999 + 10]);
        let start = shown_start(&blocks).unwrap();
        assert!(start.len() < blocks.len());
        assert!(start.iter().map(|b| b.text.len()).sum::<usize>() <= SHOWN_CHARS);
        // A link cut by the end of what is shown is left out, not cut short.
        let text = format!("{} https://example.com/a", "z".repeat(SHOWN_CHARS - 10));
        let start = shown_start(&rich::from_text(vec![text])).unwrap();
        assert!(start[0].spans.is_empty());
    }

    #[test]
    // `listed_in` is the inner mail's, through `DerefMut`: no initializer reaches it.
    #[allow(clippy::field_reassign_with_default)]
    fn a_conversation_says_what_it_sets_aside() {
        use crate::data::{Earlier, Header};
        use mail::Bin;
        let with = |listed_in: Option<Bin>, bins: &[Option<Bin>]| {
            let mut mail = Mail::default();
            mail.listed_in = listed_in;
            mail.aside = bins
                .iter()
                .map(|bin| Earlier {
                    header: Header {
                        bin: *bin,
                        ..Header::default()
                    },
                    ..Earlier::default()
                })
                .collect::<Vec<_>>()
                .into();
            aside_line(&mail)
        };
        assert_eq!(with(None, &[]), None);
        assert_eq!(
            with(None, &[Some(Bin::Trash)]).unwrap(),
            "1 deleted message"
        );
        assert_eq!(
            with(None, &[Some(Bin::Spam), Some(Bin::Spam)]).unwrap(),
            "2 messages in Spam"
        );
        assert_eq!(
            with(None, &[Some(Bin::Spam), Some(Bin::Trash)]).unwrap(),
            "2 messages in Trash or Spam"
        );
        assert_eq!(
            with(Some(Bin::Trash), &[None]).unwrap(),
            "1 message not in Trash"
        );
        assert_eq!(
            with(Some(Bin::Spam), &[None, None]).unwrap(),
            "2 messages not in Spam"
        );
    }

    #[test]
    fn a_message_says_it_was_never_sent_or_is_set_aside() {
        use mail::Bin;
        let said = |draft: bool, bin: Option<Bin>, listed_in: Option<Bin>| {
            let header = crate::data::Header {
                own_copy: true,
                draft,
                bin,
                ..Default::default()
            };
            state_word(&header, listed_in).map(|(_, word, draft)| (word.to_string(), draft))
        };
        assert_eq!(said(false, None, None), None, "sent");
        assert_eq!(said(true, None, None), Some(("Draft".into(), true)));
        let deleted = Some(("Deleted".into(), false));
        assert_eq!(said(false, Some(Bin::Trash), None), deleted);
        assert_eq!(said(true, Some(Bin::Trash), None), deleted);
        // In Trash, being there goes without saying; never having gone out does not.
        assert_eq!(said(false, Some(Bin::Trash), Some(Bin::Trash)), None);
        assert_eq!(
            said(true, Some(Bin::Trash), Some(Bin::Trash)),
            Some(("Draft".into(), true))
        );
    }

    fn own_texts(blocks: &[Block]) -> Vec<&str> {
        own_part(blocks).iter().map(|b| b.text.as_str()).collect()
    }

    #[test]
    fn a_header_gives_way_in_order_and_keeps_the_name() {
        let parts = HeaderParts {
            name: 80.,
            address: 120.,
            state: Some((70., 23.)),
            answers: 94.,
            menu: Some(30.),
            clip: 12.,
            time: (170., 70.),
            arrow: 14.,
            ..HeaderParts::default()
        };
        // The date gives way to an address to check, and to nothing else beside the name.
        let whole = |checked, row| {
            let parts = HeaderParts { checked, ..parts };
            let fit = header_fit(Some(row), &parts);
            (
                fit.address.is_some_and(|room| room >= parts.address),
                fit.short_time,
            )
        };
        assert_eq!(whole(true, 1000.), (true, false));
        let tight = (300..1000)
            .map(|row| row as f32)
            .find(|row| whole(false, *row).0)
            .expect("wide enough")
            - 1.;
        assert_eq!(whole(false, tight), (false, false));
        assert_eq!(whole(true, tight), (true, true));
        // Also where the whole date would cut the name.
        for row in 250..1000 {
            let brief = HeaderParts {
                checked: true,
                time: (parts.time.1, parts.time.1),
                ..parts
            };
            let checked = HeaderParts {
                checked: true,
                ..parts
            };
            let shows = |parts: &HeaderParts| header_fit(Some(row as f32), parts).address.is_some();
            assert!(shows(&checked) || !shows(&brief), "at {row}");
        }
        // How many of the steps each width takes.
        let taken = |row: f32| {
            let fit = header_fit(Some(row), &parts);
            [
                fit.address.is_none(),
                fit.short_time,
                fit.folded,
                fit.time_under,
                !fit.clip,
                !fit.state_word,
                fit.name < parts.name,
            ]
        };
        let mut last = 0;
        for row in (100..1000).rev() {
            let taken = taken(row as f32);
            let steps = taken[1..].iter().filter(|step| **step).count();
            assert!(steps == 0 || taken[0], "the address goes first, at {row}");
            assert!(steps >= last, "gives nothing back as it narrows, at {row}");
            assert!(
                taken[1..].iter().take(steps).all(|step| *step),
                "in their order, at {row}: {taken:?}"
            );
            last = steps;
        }
        assert_eq!(taken(1000.), [false; 7], "all of it with room");
        assert_eq!(last, 6, "the name is cut last");
    }

    #[test]
    fn a_long_name_is_cut_before_the_answers_fold() {
        let parts = HeaderParts {
            name: 900.,
            answers: 94.,
            menu: Some(30.),
            time: (170., 70.),
            ..HeaderParts::default()
        };
        let fit = header_fit(Some(560.), &parts);
        assert!(!fit.folded && !fit.short_time);
        assert!(fit.name >= NAME_ENOUGH && fit.name < parts.name);
    }

    #[test]
    fn an_email_with_no_menu_keeps_its_answers() {
        let parts = HeaderParts {
            name: 80.,
            answers: 94.,
            time: (170., 70.),
            ..HeaderParts::default()
        };
        assert!(!header_fit(Some(150.), &parts).folded);
    }

    #[test]
    fn a_draft_saved_here_shows_what_was_written_not_its_quote() {
        let html = nimbra_core::composing::message_html(
            "Sounds good, see you then.",
            Some("Luan"),
            Some(
                "On Fri, 27 Nov 2026 at 11:54, Kristina Gjokaj <kristina@example.com> wrote:\n\
                 > Lunch on Friday?\n> --\n> Kristina",
            ),
        );
        let blocks = rich::from_html(&html);
        // The signature on the line under the text, as the HTML shows it (a `<br>`, then
        // its `<div>`), not a paragraph of its own.
        assert_eq!(own_texts(&blocks), ["Sounds good, see you then.\nLuan"]);
        // Without a date the attribution has no "On ": the quote under it gives it away.
        let html =
            nimbra_core::composing::message_html("Yes.", None, Some("Kristina wrote:\n> Lunch?"));
        assert_eq!(own_texts(&rich::from_html(&html)), ["Yes."]);
    }

    #[test]
    fn gmail_s_quote_block_and_its_attribution_are_left_out() {
        let html = "<div dir=\"ltr\">Thanks!</div><br><div class=\"gmail_quote gmail_quote_container\">\
                    <div dir=\"ltr\" class=\"gmail_attr\">On Fri, 27 Nov 2026 at 11:54, Kristina \
                    &lt;kristina@example.com&gt; wrote:<br></div><blockquote class=\"gmail_quote\">\
                    Lunch?<br>-- <br>Kristina</blockquote></div>";
        assert_eq!(own_texts(&rich::from_html(html)), ["Thanks!"]);
    }

    #[test]
    fn a_plain_text_draft_stops_at_its_quote() {
        let blocks = rich::from_text(vec![
            "Hi Ana,".into(),
            "See below.".into(),
            "On Tue, Ana wrote:".into(),
            "> old\n> text".into(),
        ]);
        assert_eq!(own_texts(&blocks), ["Hi Ana,", "See below."]);
        let blocks = rich::from_text(vec!["Have a look.".into(), "> quoted".into()]);
        assert_eq!(own_texts(&blocks), ["Have a look."]);
        let blocks = rich::from_text(vec![
            "FYI".into(),
            "---------- Forwarded message ---------\nFrom: Stripe".into(),
            "Your payment failed.".into(),
        ]);
        assert_eq!(own_texts(&blocks), ["FYI"]);
        let blocks = rich::from_text(vec![
            "Noted.".into(),
            "-----Original Message-----\nFrom: Ben".into(),
        ]);
        assert_eq!(own_texts(&blocks), ["Noted."]);
    }

    #[test]
    fn a_draft_without_a_quote_is_shown_whole() {
        let blocks = rich::from_html(
            "<p>Notes</p><blockquote>A quote I wrote myself</blockquote><p>Ana wrote: nothing yet</p>",
        );
        assert_eq!(own_part(&blocks).len(), blocks.len());
        let blocks = rich::from_text(vec!["Just this.".into()]);
        assert_eq!(own_texts(&blocks), ["Just this."]);
        assert!(own_part(&[]).is_empty());
    }

    #[test]
    fn the_sample_draft_shows_only_what_was_written() {
        let draft = crate::data::inbox()
            .into_iter()
            .find(Mail::is_sample_draft)
            .expect("a sample draft");
        assert!(draft.header.own_copy);
        assert!(draft.body.iter().any(|b| b.text.ends_with("wrote:")));
        assert_eq!(
            own_texts(&draft.body),
            ["Thanks Daniel, I will countersign this afternoon.\n\nLuan"]
        );
    }

    #[test]
    fn a_details_chip_drops_the_address_before_it_cuts_the_name() {
        // Both fit: the address gets the rest of the line.
        assert_eq!(chip_split(200., 100., 80.), Some(94.));
        // A long address is cut, down to a few characters.
        assert_eq!(chip_split(150., 100., 200.), Some(44.));
        // A short address that fits whole is kept, even under that.
        assert_eq!(chip_split(140., 100., 30.), Some(34.));
        // No room for even that: the name alone, which the caller cuts to the line.
        assert_eq!(chip_split(140., 100., 200.), None);
        assert_eq!(chip_split(160., 165., 200.), None);
    }

    #[test]
    fn chip_lines_keep_room_for_a_copy_button() {
        // 100 + 2 + 100 + the button's 18 fits 220, not 219.
        assert_eq!(chip_lines(&[100., 100.], 220.), [2]);
        assert_eq!(chip_lines(&[100., 100.], 219.), [1, 1]);
        assert_eq!(chip_lines(&[50., 50., 50., 50.], 160.), [2, 2]);
        // One wider than the room still gets a line of its own.
        assert_eq!(chip_lines(&[500., 10.], 100.), [1, 1]);
        assert!(chip_lines(&[], 100.).is_empty());
    }

    #[test]
    fn attachments_over_the_text_take_two_lines_and_the_button_the_rest() {
        let more = |_| 60.;
        // Three 100-wide cards a line in 330: six fit, all of them.
        assert_eq!(two_lines(&[100.; 6], 330., 10., more), 6);
        assert_eq!(two_lines(&[100.; 2], 330., 10., more), 2);
        // Seven: the button takes the last card's place on the second line.
        assert_eq!(two_lines(&[100.; 7], 330., 10., more), 5);
        // A narrow pane, one card a line: one card, then the button under it.
        assert_eq!(two_lines(&[100.; 4], 150., 10., more), 1);
        // A wider button than the room left pushes one more card out.
        assert_eq!(two_lines(&[100.; 7], 330., 10., |_| 150.), 4);
        assert_eq!(two_lines(&[], 330., 10., more), 0);
    }

    #[test]
    fn a_conversation_stacks_oldest_first_unless_newest_first() {
        // `earlier` is newest first: place 1 is the message before the latest.
        assert_eq!(stack_order(2, false), [2, 1, 0]);
        assert_eq!(stack_order(2, true), [0, 1, 2]);
        assert_eq!(stack_order(0, false), [0]);
        assert_eq!(stack_order(0, true), [0]);
    }

    #[test]
    fn a_long_conversation_hides_its_read_middle_until_shown() {
        let mut m = crate::data::inbox().remove(0);
        // Up to four messages, none is hidden.
        assert_eq!(hidden(&m, false), 0..0);
        m.earlier = m
            .earlier
            .iter()
            .cycle()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .into();
        assert_eq!(hidden(&m, false), 0..0);
        // Five or more: all but the oldest and the one before the latest.
        m.earlier = m
            .earlier
            .iter()
            .cycle()
            .take(6)
            .cloned()
            .collect::<Vec<_>>()
            .into();
        assert_eq!(hidden(&m, false), 1..5);
        assert_eq!(hidden(&m, true), 0..0);
        // Unread ones come open: those from the oldest of them on show.
        m.earlier[2].expanded = true;
        assert_eq!(hidden(&m, false), 3..5);
        m.earlier[3].expanded = true;
        assert_eq!(hidden(&m, false), 0..0);
    }

    #[test]
    fn a_reply_is_written_under_the_earlier_message_it_answers() {
        // The sample's first conversation: the latest and two earlier messages (`earlier` is
        // newest first), none of which has a provider id or a Message-ID.
        let mut m = crate::data::inbox().remove(0);
        assert_eq!(m.earlier.len(), 2);
        let at = |nth: usize| Answered {
            nth,
            ..Default::default()
        };
        let latest = at(2);
        let middle = at(1);
        let oldest = at(0);
        // A reply to the latest docks under the conversation, as it always has, in either
        // order.
        assert_eq!(reply_place_in(&m, &latest, false, false), None);
        assert_eq!(reply_place_in(&m, &latest, true, false), None);
        // A folded one keeps it there too.
        assert_eq!(reply_place_in(&m, &middle, false, false), None);
        // Opened, it is written under it.
        for e in m.earlier.iter_mut() {
            e.expanded = true;
        }
        assert_eq!(reply_place_in(&m, &middle, false, false), Some(1));
        assert_eq!(reply_place_in(&m, &middle, true, false), Some(1));
        assert_eq!(reply_place_in(&m, &oldest, false, false), Some(2));
        // The latest first, the stack ends with the oldest: under it is under the
        // conversation.
        assert_eq!(reply_place_in(&m, &oldest, true, false), None);
        // Its place counts from the oldest: a newer message coming leaves it under the same.
        let newer = m.earlier[0].clone();
        m.earlier.insert(0, newer);
        assert_eq!(reply_place_in(&m, &middle, false, false), Some(2));
        assert_eq!(reply_place_in(&m, &latest, false, false), Some(1));

        // Real mail is found by its provider id or its Message-ID, wherever it is now.
        let mut m = crate::data::inbox().remove(0);
        m.header.key = "c".into();
        m.earlier[0].header.key = "b".into();
        m.earlier[1].header.message_id = "<a@example.com>".into();
        for e in m.earlier.iter_mut() {
            e.expanded = true;
        }
        let b = Answered {
            nth: 1,
            key: "b".into(),
            ..Default::default()
        };
        let a = Answered {
            nth: 0,
            message_id: "<a@example.com>".into(),
            ..Default::default()
        };
        let c = Answered {
            nth: 2,
            key: "c".into(),
            ..Default::default()
        };
        assert_eq!(reply_place_in(&m, &b, false, false), Some(1));
        assert_eq!(reply_place_in(&m, &a, false, false), Some(2));
        assert_eq!(reply_place_in(&m, &c, false, false), None);
        // The oldest deleted, the one answered is still found, now the oldest.
        m.earlier.remove(1);
        assert_eq!(reply_place_in(&m, &b, false, false), Some(1));
        // The one answered deleted, or never in this conversation: under the conversation.
        assert_eq!(reply_place_in(&m, &a, false, false), None);
        m.earlier.remove(0);
        assert_eq!(reply_place_in(&m, &b, false, false), None);

        // Behind the line of hidden messages, under the conversation until they are shown.
        let mut m = crate::data::inbox().remove(0);
        m.earlier = m
            .earlier
            .iter()
            .cycle()
            .take(6)
            .cloned()
            .collect::<Vec<_>>()
            .into();
        assert_eq!(hidden(&m, false), 1..5);
        let third = at(2);
        assert_eq!(reply_place_in(&m, &third, false, false), None);
        // Shown, it is still folded until opened.
        assert_eq!(reply_place_in(&m, &third, false, true), None);
        m.earlier[3].expanded = true;
        assert_eq!(reply_place_in(&m, &third, false, true), Some(4));
        m.earlier[0].expanded = true;
        // The one before the latest is never hidden.
        let before_latest = at(5);
        assert_eq!(reply_place_in(&m, &before_latest, false, false), Some(1));
    }

    #[test]
    fn a_window_s_own_copy_takes_the_messages_opened_there() {
        let mut m = crate::data::inbox().remove(0);
        let thread: ThreadKey = ("t1".into(), "a1".into());
        let other: ThreadKey = ("t2".into(), "a1".into());
        let opened = HashMap::from([
            ((thread.clone(), 1), true),
            ((other.clone(), 0), true),
            ((thread.clone(), 7), true),
        ]);
        reopen(&mut m, &thread, &opened);
        assert_eq!(
            m.earlier.iter().map(|e| e.expanded).collect::<Vec<_>>(),
            [false, true]
        );
        // Folded there again.
        let folded = HashMap::from([((thread.clone(), 1), false)]);
        reopen(&mut m, &thread, &folded);
        assert!(m.earlier.iter().all(|e| !e.expanded));
    }

    #[test]
    fn opening_starts_and_ends_gently() {
        assert_eq!(ease_in_out(0.), 0.);
        assert_eq!(ease_in_out(1.), 1.);
        assert!((ease_in_out(0.5) - 0.5).abs() < 1e-6);
        // Barely moving at either end, and always forward.
        assert!(ease_in_out(0.05) < 0.001 && ease_in_out(0.95) > 0.999);
        let steps: Vec<f32> = (0..=20).map(|i| ease_in_out(i as f32 / 20.)).collect();
        assert!(steps.windows(2).all(|w| w[1] >= w[0]));
    }
    #[cfg(unix)]
    use std::path::Path;
    use std::path::PathBuf;

    /// An empty folder of the test's own, removed when it ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let mut id = [0u8; 8];
            getrandom::fill(&mut id).unwrap();
            let dir = std::env::temp_dir().join(format!("nimbra-test-{}", u64::from_le_bytes(id)));
            std::fs::create_dir(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::symlink_metadata(path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777
    }

    #[test]
    fn an_attachment_looks_like_what_it_is() {
        let icon = |name: &str, mime: &str| file_look(name, mime).0;
        assert_eq!(file_look("Q4.PDF", ""), file_look("x", "application/pdf"));
        assert_eq!(
            file_look("Q4.pdf", "").1,
            (0xff7a7a, 0xd9363e),
            "PDFs are red"
        );
        assert_eq!(icon("photo.HEIC", ""), "image");
        assert_eq!(icon("Screen Recording.mov", ""), "film");
        assert_eq!(icon("budget.xlsx", ""), "sheet");
        assert_eq!(icon("deck.key", ""), "presentation");
        assert_eq!(icon("invite.ics", ""), "calendar");
        assert_eq!(icon("photos.zip", ""), "archive");
        // No extension: by its type, and otherwise the generic file.
        assert_eq!(icon("voice", "audio/mpeg"), "music");
        assert_eq!(icon("README", ""), "file");
    }

    #[test]
    fn save_new_writes_the_bytes_under_the_name() {
        let scratch = Scratch::new();
        let path = save_new(&scratch.0, "Plan.pdf", b"pdf").unwrap();
        assert_eq!(
            (path.file_name().unwrap(), std::fs::read(&path).unwrap()),
            ("Plan.pdf".as_ref(), b"pdf".to_vec())
        );
    }

    /// What Windows reads to tell where a file came from.
    #[cfg(target_os = "windows")]
    fn zone(path: &std::path::Path) -> String {
        let mut stream = path.as_os_str().to_owned();
        stream.push(":Zone.Identifier");
        std::fs::read_to_string(stream).expect("marked as downloaded")
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn a_saved_file_is_marked_as_from_the_internet() {
        let scratch = Scratch::new();
        let path = save_new(&scratch.0, "Größe 表.docm", b"macros").unwrap();
        assert_eq!(zone(&path), "[ZoneTransfer]\r\nZoneId=3\r\n");
        assert_eq!(std::fs::read(&path).unwrap(), b"macros");
        let again = save_new(&scratch.0, "Größe 表.docm", b"macros").unwrap();
        assert_ne!(again, path);
        assert_eq!(zone(&again), "[ZoneTransfer]\r\nZoneId=3\r\n");
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn a_file_saved_over_another_is_marked_as_from_the_internet() {
        let scratch = Scratch::new();
        let path = scratch.0.join("plan.docm");
        // One of the user's own, then one that said it came from this computer.
        std::fs::write(&path, b"mine").unwrap();
        save_at(&path, b"theirs").unwrap();
        assert_eq!(zone(&path), "[ZoneTransfer]\r\nZoneId=3\r\n");
        let mut stream = path.as_os_str().to_owned();
        stream.push(":Zone.Identifier");
        std::fs::write(
            stream,
            "[ZoneTransfer]\r\nZoneId=0\r\nHostUrl=about:blank\r\n",
        )
        .unwrap();
        save_at(&path, b"theirs").unwrap();
        assert_eq!(zone(&path), "[ZoneTransfer]\r\nZoneId=3\r\n");
        assert_eq!(std::fs::read(&path).unwrap(), b"theirs");
    }

    #[test]
    fn save_new_numbers_the_name_when_it_is_taken() {
        let scratch = Scratch::new();
        std::fs::write(scratch.0.join("Plan.pdf"), b"old").unwrap();
        let path = save_new(&scratch.0, "Plan.pdf", b"new").unwrap();
        assert_eq!(path, scratch.0.join("Plan 2.pdf"));
    }

    #[test]
    #[cfg(unix)]
    fn save_new_never_writes_through_a_dangling_link() {
        let scratch = Scratch::new();
        let target = scratch.0.join("elsewhere.plist");
        std::os::unix::fs::symlink(&target, scratch.0.join("report.pdf")).unwrap();
        save_new(&scratch.0, "report.pdf", b"payload").unwrap();
        assert!(!target.exists());
    }

    #[test]
    #[cfg(unix)]
    fn save_new_skips_a_dangling_link_for_the_next_name() {
        let scratch = Scratch::new();
        std::os::unix::fs::symlink(scratch.0.join("gone"), scratch.0.join("report.pdf")).unwrap();
        let path = save_new(&scratch.0, "report.pdf", b"payload").unwrap();
        assert_eq!(path, scratch.0.join("report 2.pdf"));
    }

    #[test]
    #[cfg(unix)]
    fn save_new_makes_the_file_private() {
        let scratch = Scratch::new();
        let path = save_new(&scratch.0, "a.txt", b"x").unwrap();
        assert_eq!(mode(&path), 0o600);
    }

    #[test]
    #[cfg(unix)]
    fn preview_folders_are_private() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let dir = private_folder_in(&root).unwrap();
        assert_eq!((mode(&root), mode(&dir)), (0o700, 0o700));
    }

    #[test]
    #[cfg(unix)]
    fn an_existing_preview_root_is_made_private() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();
        private_folder_in(&root).unwrap();
        assert_eq!(mode(&root), 0o700);
    }

    #[test]
    fn signing_out_forgets_that_accounts_previews_only() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let gone = previews_in(&root, "").unwrap();
        let kept = previews_in(&root, "a1").unwrap();
        std::fs::write(gone.join("mail.pdf"), b"secret").unwrap();
        forget_previews_in(&root, "");
        assert!(!gone.exists());
        assert!(kept.exists());
    }

    #[test]
    fn previews_are_kept_per_account_and_private() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let dir = previews_in(&root, "a1").unwrap();
        let folder = dir.parent().unwrap();
        assert_eq!(folder, root.join("account-a1"));
        // Unix permissions; Windows keeps them in the user's own profile.
        #[cfg(unix)]
        assert_eq!(
            (mode(&root), mode(folder), mode(&dir)),
            (0o700, 0o700, 0o700)
        );
        assert!(previews_in(&root, "../x").is_err());
    }

    #[test]
    fn a_launch_forgets_the_previews_there_were_and_not_one_made_since() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let older = previews_in(&root, "").unwrap();
        let earlier_version = private_folder_in(&root).unwrap();
        let there = previews_now_in(&root);
        let since = previews_in(&root, "").unwrap();
        remove_previews(there);
        assert!(!older.exists() && !earlier_version.exists());
        assert!(since.exists());
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;
    use crate::app::app_tests::signed_in;
    use nimbra_core::testing::Fake;

    /// The attachment `menu.txt` of message `t1` (the fake server gives `file` for any).
    fn menu() -> mail::Attachment {
        mail::Attachment {
            message_id: "t1".into(),
            attachment_id: "a1".into(),
            name: "menu.txt".into(),
            mime: "text/plain".into(),
            size: 4,
            rfc_message_id: None,
        }
    }

    /// Settings › General's folder for attachments, an empty one in the tests' own folder:
    /// never the user's Downloads.
    fn saving_in(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        ask: bool,
    ) -> std::path::PathBuf {
        let dir = crate::folders::sandbox().join("saved");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the folder to save in");
        nimbra.update(cx, |n, _| {
            n.save_to = crate::saving::SaveTo {
                folder: Some(dir.clone()),
                ask,
            }
        });
        dir
    }

    /// Each file in `dir`, by name, with what is in it.
    fn files_in(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .expect("the folder")
            .map(|entry| {
                let path = entry.expect("an entry").path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                (name, std::fs::read(&path).expect("the file"))
            })
            .collect();
        files.sort();
        files
    }

    /// What a click on the attachment's Save button does.
    fn save(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
        nimbra.update(cx, |n, cx| {
            n.fetch_attachment(menu(), None, Fetch::Save, None, cx)
        });
        cx.run_until_parked();
    }

    fn one_thread() -> std::sync::Arc<Fake> {
        let fake = Fake::new("me@example.com");
        fake.add(Fake::thread("t1", &["INBOX"], 1_000));
        fake
    }

    fn named(name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
        (name.to_string(), bytes.to_vec())
    }

    #[test]
    fn a_denser_list_has_a_denser_conversation() {
        use crate::list_look::Density;

        // Two-message thread in the native reader (folded earlier + latest, then expanded earlier).
        let fake = Fake::new("me@example.com");
        fake.add_message("t1", "m1", &["INBOX"], 1_000);
        fake.add_message("t1", "m2", &["INBOX"], 2_000);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        nimbra.update(cx, |n, cx| {
            n.open(0);
            n.open_selected(cx);
        });
        cx.run_until_parked();
        let [default, comfortable, compact] = Density::ALL.map(|density| {
            nimbra.update(cx, |n, cx| {
                n.set_look(crate::list_look::ListLook { density, ..n.look }, cx);
            });
            cx.run_until_parked();
            let face = cx.debug_bounds("message-face-0").expect("its picture");
            let body = cx.debug_bounds("message-body-0").expect("its text");
            let line = nimbra.read_with(cx, |n, _| n.fold_line.get());
            [
                f32::from(face.top()),
                f32::from(body.top() - face.top()),
                line,
            ]
        });
        for i in 0..3 {
            assert!(comfortable[i] < default[i], "reader {i}");
            assert!(compact[i] < comfortable[i], "reader {i}");
        }

        // Expanded earlier message also tightens with density.
        nimbra.update(cx, |n, cx| {
            n.mails[0].earlier[0].expanded = true;
            cx.notify();
        });
        cx.run_until_parked();
        let [exp_default, exp_comfortable, exp_compact] = Density::ALL.map(|density| {
            nimbra.update(cx, |n, cx| {
                n.set_look(crate::list_look::ListLook { density, ..n.look }, cx);
            });
            cx.run_until_parked();
            let face = cx.debug_bounds("message-face-1").expect("earlier picture");
            let body = cx.debug_bounds("message-body-1").expect("earlier text");
            f32::from(body.top() - face.top())
        });
        assert!(exp_comfortable < exp_default);
        assert!(exp_compact < exp_comfortable);

        // Original-view layout (conv.emails = Some(..)) genuinely takes the original branch
        // and tightens with density (distinct from the native reader's top padding).
        struct OriginalHarness {
            nimbra: Entity<Nimbra>,
        }
        impl gpui::Render for OriginalHarness {
            fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let drawn = self.nimbra.update(cx, |n, cx| {
                    let t = n.theme();
                    let m = &n.mails[0];
                    let selectable = super::selection::Selectable {
                        place: super::selection::Place::Main(n.thread_key(m)),
                        layouts: n.reader_layouts.clone(),
                    };
                    let conv = Conversation {
                        finding: None,
                        stops: &n.reader_stops,
                        mail: m,
                        emails: Some((&n.mail_views, "t1")),
                        selectable: &selectable,
                        column: 640.,
                        widest: None,
                        lead: 0.,
                        fold_lead: &n.fold_lead,
                        scrolling: false,
                        to_latest: (&n.reader_scroll, &n.reader_to_latest),
                        written: None,
                    };
                    n.conversation(&t, &conv, Vec::new(), Vec::new(), None, cx)
                });
                div().w(px(640.)).h(px(900.)).child(drawn)
            }
        }
        let harness = app.add_window(|_, _| OriginalHarness {
            nimbra: nimbra.clone(),
        });
        let mut orig_cx = gpui::VisualTestContext::from_window(harness.into(), &mut app);
        let [orig_default, orig_comfortable, orig_compact] = Density::ALL.map(|density| {
            nimbra.update(&mut orig_cx, |n, cx| {
                n.set_look(crate::list_look::ListLook { density, ..n.look }, cx);
            });
            harness
                .update(&mut orig_cx, |_, _, cx| cx.notify())
                .unwrap();
            orig_cx.run_until_parked();
            let face = orig_cx
                .debug_bounds("message-face-0")
                .expect("original picture");
            let body = orig_cx
                .debug_bounds("message-body-0")
                .expect("original text");
            [f32::from(face.top()), f32::from(body.top() - face.top())]
        });
        assert!(
            orig_default[0] < default[0],
            "original view has tighter top than reader"
        );
        for i in 0..2 {
            assert!(orig_comfortable[i] < orig_default[i], "original {i}");
            assert!(orig_compact[i] < orig_comfortable[i], "original {i}");
        }
    }

    #[test]
    fn single_and_hidden_message_conversations_follow_density() {
        use crate::list_look::Density;

        // Single-message conversation (`m.earlier.is_empty()`).
        {
            let fake = Fake::new("me@example.com");
            fake.add_message("t1", "m1", &["INBOX"], 1_000);
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = signed_in(&mut app, fake);
            nimbra.update(cx, |n, cx| {
                n.open(0);
                n.open_selected(cx);
            });
            cx.run_until_parked();
            let [d1, c1, k1] = Density::ALL.map(|density| {
                nimbra.update(cx, |n, cx| {
                    n.set_look(crate::list_look::ListLook { density, ..n.look }, cx);
                });
                cx.run_until_parked();
                let face = cx.debug_bounds("message-face-0").expect("single face");
                let body = cx.debug_bounds("message-body-0").expect("single body");
                f32::from(body.top() - face.top())
            });
            assert!(c1 < d1 && k1 < c1);
        }

        // 5-message conversation (`hidden_line` row height tightens with density).
        {
            let fake5 = Fake::new("me@example.com");
            for i in 1..=5 {
                fake5.add_message("t5", &format!("m{i}"), &["INBOX"], i * 1_000);
            }
            let mut app5 = gpui::TestAppContext::single();
            let (_one5, nimbra5, cx5) = signed_in(&mut app5, fake5);
            nimbra5.update(cx5, |n, cx| {
                n.open(0);
                n.open_selected(cx);
            });
            cx5.run_until_parked();
            let [dh, ch, kh] = Density::ALL.map(|density| {
                nimbra5.update(cx5, |n, cx| {
                    n.set_look(crate::list_look::ListLook { density, ..n.look }, cx);
                });
                cx5.run_until_parked();
                let hidden = cx5
                    .debug_bounds("hidden-messages")
                    .expect("hidden messages row");
                f32::from(hidden.size.height)
            });
            assert!(ch < dh && kh < ch);
        }
    }

    #[test]
    fn a_saved_attachment_never_writes_over_a_file_already_there() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        let dir = saving_in(&nimbra, cx, false);
        std::fs::write(dir.join("menu.txt"), b"mine").expect("the user's own file");
        save(&nimbra, cx);
        save(&nimbra, cx);
        assert_eq!(
            files_in(&dir),
            [
                named("menu 2.txt", b"file"),
                named("menu 3.txt", b"file"),
                named("menu.txt", b"mine"),
            ]
        );
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        assert_eq!(notice, None);
    }

    #[test]
    fn saved_where_the_save_dialog_says_it_replaces_what_the_user_agreed_to() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        let dir = saving_in(&nimbra, cx, true);
        // The dialog asked about replacing it, and the user said yes.
        std::fs::write(dir.join("lunch.txt"), b"an older menu").expect("a file");
        nimbra.update(cx, |n, cx| {
            n.fetch_attachment(menu(), None, Fetch::Save, None, cx)
        });
        cx.run_until_parked();
        assert!(cx.did_prompt_for_new_path(), "the Save dialog first");
        cx.simulate_new_path_selection(|_| Some(dir.join("lunch.txt")));
        cx.run_until_parked();
        assert_eq!(files_in(&dir), [named("lunch.txt", b"file")]);
    }

    /// Opens `t1` with one attachment, clicks its card and says what the system was asked to
    /// open, and the notice it left.
    #[cfg(not(target_os = "macos"))]
    fn opened_by_a_click(
        name: &str,
        mime: &str,
    ) -> (Option<std::path::PathBuf>, Option<SharedString>) {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, one_thread());
        nimbra.update(cx, |n, cx| {
            n.open(0);
            n.open_selected(cx);
        });
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            n.mails[0].header.attachments = vec![mail::Attachment {
                name: name.into(),
                mime: mime.into(),
                ..menu()
            }];
            cx.notify();
        });
        cx.run_until_parked();
        let card = cx
            .debug_bounds("attachment-open-0")
            .expect("the attachment's card");
        cx.simulate_click(card.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        (cx.opened_path(), notice)
    }

    /// The fake server's `file` is no PDF and no image: a card that says it is one is
    /// downloaded, found out and not opened, with a word saying why.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_pdf_or_an_image_that_is_something_else_is_not_opened() {
        for (name, mime) in [
            ("report.pdf", "application/pdf"),
            ("photo.JPG", "application/octet-stream"),
            ("invoice.pdf.exe", "application/pdf"),
        ] {
            assert_eq!(
                opened_by_a_click(name, mime),
                (None, Some(t!("reading-open-not-what-it-says"))),
                "{name}"
            );
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_click_on_any_other_file_opens_nothing() {
        let long = format!("{}.pdf", "x".repeat(130));
        for (name, mime) in [
            ("menu.txt", "text/plain"),
            ("setup.exe", "application/x-msdownload"),
            // Its name cut to fit, no longer a PDF's: never opened as an invitation either.
            (long.as_str(), "application/octet-stream"),
        ] {
            assert_eq!(opened_by_a_click(name, mime), (None, None), "{name}");
        }
    }

    /// A PEC message and its receipts have attachments of the same part numbers: one still
    /// downloading in another message holds up none of this one's.
    #[test]
    fn an_attachment_busy_in_another_message_holds_up_none_of_the_same_id_here() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, one_thread());
        nimbra.update(cx, |n, _| {
            n.attachment_busy
                .insert(("t2".into(), "a1".into()), Fetch::Open);
        });
        let postacert = mail::Attachment {
            name: "postacert.eml".into(),
            mime: "message/rfc822".into(),
            ..menu()
        };
        nimbra.update(cx, |n, cx| {
            n.fetch_attachment(postacert, None, Fetch::Open, None, cx)
        });
        cx.run_until_parked();
        // Fetched: the fake server's `file` is no email, and it says so.
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        assert_eq!(
            notice,
            Some(t!("system-eml-unreadable", name = "postacert.eml"))
        );
        // The other message's download goes on, and this one's is over.
        let busy = nimbra.read_with(cx, |n, _| {
            n.attachment_busy.keys().cloned().collect::<Vec<_>>()
        });
        assert_eq!(busy, [("t2".to_string(), "a1".to_string())]);
    }

    #[test]
    fn a_save_dialog_closed_saves_nothing() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let dir = saving_in(&nimbra, cx, true);
        nimbra.update(cx, |n, cx| {
            n.fetch_attachment(menu(), None, Fetch::Save, None, cx)
        });
        cx.run_until_parked();
        cx.simulate_new_path_selection(|_| None);
        cx.run_until_parked();
        assert!(files_in(&dir).is_empty());
    }

    #[test]
    fn offline_nothing_is_saved_and_it_says_why() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let dir = saving_in(&nimbra, cx, false);
        fake.offline
            .store(true, std::sync::atomic::Ordering::SeqCst);
        save(&nimbra, cx);
        assert!(files_in(&dir).is_empty());
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        assert!(notice.is_some(), "it says the download failed");
    }
}

/// Whether the reader, scrolled to `offset` (zero at the top, down to `-max`), shows the
/// end of the conversation. A conversation that fits the pane (`max` zero) is at its end.
fn at_the_bottom(offset: f32, max: f32) -> bool {
    offset <= -max + 1.
}

#[cfg(test)]
mod space_tests {
    use super::at_the_bottom;

    #[test]
    fn the_press_that_reaches_the_bottom_is_not_at_it_before() {
        let (max, page): (f32, f32) = (1000., 900.);
        // Space from the top: not at the bottom, so it pages, and lands at the bottom.
        assert!(!at_the_bottom(0., max));
        let landed = (0_f32 - page).clamp(-max, 0.);
        assert!(!at_the_bottom(landed, max));
        let landed = (landed - page).clamp(-max, 0.);
        assert!(at_the_bottom(landed, max), "the press after that moves on");
    }

    #[test]
    fn a_short_conversation_is_at_its_bottom() {
        assert!(at_the_bottom(0., 0.));
    }
}

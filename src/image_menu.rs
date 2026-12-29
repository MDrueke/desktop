//! A picture in an email, from its right-click menu: Save image as…, Copy image and Open
//! image. Each way in ends in `Nimbra::image_picked`: the reader's own menu (`Menu::Image`),
//! an email Nimbra draws on Linux (`Menu::Email`), and the web views' menus on the Mac and
//! on Windows (`webview`), which post `integration::Event::MailImage`.
//!
//! - The menu itself asks nothing of the network. It has these only for a picture that shows
//!   (`offered`): one in the mail itself, or a remote one while the mail's images are loaded.
//!   Picking one uses the copy Nimbra has, else fetches that picture, as loading it did.
//! - The bytes are the ones sent, in their own format, told from the bytes themselves
//!   (`rich::sniff`), never from what the mail says they are.
//! - Another app is only handed a PNG, JPEG, GIF or WebP, under a name of Nimbra's own:
//!   never an SVG, which can hold scripts, nor a name the sender picked.

use super::*;
use nimbra_core::rich::ImageKind;

/// What the menu does with a picture, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImageAct {
    Save,
    Copy,
    Open,
}

impl ImageAct {
    pub(crate) const ALL: [ImageAct; 3] = [ImageAct::Save, ImageAct::Copy, ImageAct::Open];

    pub(crate) fn label(self) -> SharedString {
        match self {
            ImageAct::Save => t!("actions-menu-save-image"),
            ImageAct::Copy => t!("actions-menu-copy-image"),
            ImageAct::Open => t!("actions-menu-open-image"),
        }
    }

    pub(super) fn icon(self) -> &'static str {
        match self {
            ImageAct::Save => "download",
            ImageAct::Copy => "copy",
            ImageAct::Open => "external",
        }
    }
}

/// A picture someone right-clicked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MailImage {
    /// Its address, one `offered` let through.
    pub(crate) src: String,
    /// Its description in the mail, where that is known.
    pub(crate) alt: String,
    /// The account of the mail it is in, where that is known.
    pub(crate) account: Option<String>,
    /// The window it is in.
    pub(crate) window: gpui::AnyWindowHandle,
}

/// The address of a picture the menu has items for: one in the mail itself (`data:`), or one
/// on the web (`https:`) when the mail's remote images are shown (`images`). `None` for any
/// other, so a picture held back is never fetched from here.
pub(crate) fn offered(src: Option<&str>, images: bool) -> Option<String> {
    let starts = |src: &str, with: &str| {
        src.get(..with.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(with))
    };
    src.filter(|src| starts(src, "data:image/") || (images && starts(src, "https://")))
        .map(str::to_string)
}

/// The bytes of a `data:` picture, whatever type it says it is.
fn embedded(src: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    let (head, data) = src.split_once(',')?;
    if !head.to_ascii_lowercase().ends_with(";base64") {
        return None;
    }
    let data: String = data.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    base64::engine::general_purpose::STANDARD.decode(data).ok()
}

/// The picture at `src`, as it was sent. Blocking: a remote one Nimbra has no copy of is
/// fetched, with the checks loading it had.
fn load(src: &str, kept: Option<Vec<u8>>) -> anyhow::Result<(ImageKind, Vec<u8>)> {
    let bytes = match kept {
        Some(bytes) => bytes,
        None if src.starts_with("https:") || src.starts_with("HTTPS:") => {
            return rich::fetch_image(src);
        }
        None => embedded(src).ok_or_else(|| anyhow::anyhow!("it can't be read"))?,
    };
    let kind = rich::sniff(&bytes)
        .ok_or_else(|| anyhow::anyhow!("only PNG, JPEG, GIF and WebP are supported"))?;
    Ok((kind, bytes))
}

/// The name Save image as… offers: the file's own in its address, else the picture's
/// description, else "image"; always with the extension its bytes call for.
fn file_name(src: &str, alt: &str, kind: ImageKind) -> String {
    const LONGEST: usize = 80;
    let endings: &[&str] = match kind {
        ImageKind::Png => &["png"],
        ImageKind::Jpeg => &["jpg", "jpeg"],
        ImageKind::Gif => &["gif"],
        ImageKind::Webp => &["webp"],
    };
    let address = url::Url::parse(src)
        .ok()
        .filter(|url| url.scheme() == "https");
    let named = address.as_ref().and_then(|url| {
        let (stem, ending) = url.path_segments()?.next_back()?.rsplit_once('.')?;
        let ending = ending.to_ascii_lowercase();
        let known = ["png", "jpg", "jpeg", "gif", "webp"].contains(&ending.as_str());
        (known && !stem.is_empty()).then(|| {
            let ending = if endings.contains(&ending.as_str()) {
                ending
            } else {
                endings[0].to_string()
            };
            (stem.replace("%20", " "), ending)
        })
    });
    let (stem, ending) = named.unwrap_or_else(|| {
        let alt = alt.split_whitespace().collect::<Vec<_>>().join(" ");
        let stem = if alt.is_empty() { "image".into() } else { alt };
        (stem, endings[0].to_string())
    });
    let stem: String = stem.chars().take(LONGEST).collect();
    mail::safe_file_name(&format!("{}.{ending}", stem.trim_end_matches(['.', ' '])))
}

/// The picture for the clipboard: a PNG, the one format every app pastes, turned the way its
/// camera says. A PNG goes as it is. `None` for one too large to take apart.
fn for_clipboard(kind: ImageKind, bytes: Vec<u8>) -> Option<gpui::Image> {
    use image::ImageDecoder as _;
    if kind == ImageKind::Png {
        return Some(gpui::Image::from_bytes(gpui::ImageFormat::Png, bytes));
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes));
    reader.set_format(match kind {
        ImageKind::Jpeg => image::ImageFormat::Jpeg,
        ImageKind::Gif => image::ImageFormat::Gif,
        ImageKind::Png | ImageKind::Webp => image::ImageFormat::WebP,
    });
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let turned = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = image::DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(turned);
    let mut png = Vec::new();
    picture
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .ok()?;
    Some(gpui::Image::from_bytes(gpui::ImageFormat::Png, png))
}

impl Nimbra {
    /// Opens a picture's menu in the reader, `at` (window points).
    pub(super) fn open_image_menu(
        &mut self,
        image: MailImage,
        at: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_at = (from_screen(at.x), from_screen(at.y));
        // A second right-click opens it again, never just closes it.
        self.menu_dismissed = None;
        self.image_menu = Some(image);
        self.toggle_menu(Menu::Image, window, cx);
    }

    /// The copy of a remote picture the reader holds, if it is as it was sent: a long moving
    /// one is kept as its first frame alone, a PNG (`pictures::within_memory`).
    fn image_kept(&self, src: &str) -> Option<Vec<u8>> {
        let image = self.images.get(src)?;
        let path = src.split(['?', '#']).next()?.to_ascii_lowercase();
        let stilled = image.format == gpui::ImageFormat::Png && !path.ends_with(".png");
        (!stilled).then(|| image.bytes.clone())
    }

    /// Does what was picked in a picture's menu. What goes wrong is said in its window.
    pub(crate) fn image_picked(&mut self, image: MailImage, act: ImageAct, cx: &mut Context<Self>) {
        let MailImage {
            src,
            alt,
            account,
            window,
        } = image;
        // Said in a message's own window when it is in one, else in the main one.
        let shown_in = self
            .message_windows
            .iter()
            .any(|handle| gpui::AnyWindowHandle::from(*handle) == window)
            .then_some(window);
        let account = account.unwrap_or_else(|| self.account_id.clone());
        let demo = self.is_demo();
        let kept = self.image_kept(&src);
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let address = src.clone();
            let loaded = within(&executor, move || load(&address, kept)).await;
            let done = match (loaded, act) {
                (Err(error), _) => Err(error),
                (Ok((kind, bytes)), ImageAct::Save) => {
                    let name = file_name(&src, &alt, kind);
                    let asked = this.update(cx, |this, cx| {
                        let downloads = reading::downloads_dir()?;
                        let dir = match this.save_to.place(&downloads) {
                            crate::saving::Place::Folder { dir, .. }
                            | crate::saving::Place::Ask(dir) => dir,
                        };
                        anyhow::Ok(cx.prompt_for_new_path(&dir, Some(&name)))
                    });
                    let path = match asked {
                        Err(_) => return,
                        Ok(Err(error)) => Err(error),
                        Ok(Ok(asked)) => match asked.await {
                            Ok(Ok(Some(path))) => Ok(path),
                            // Cancelled.
                            Ok(Ok(None)) | Err(_) => return,
                            Ok(Err(error)) => {
                                crate::picker::log(&error);
                                Err(error)
                            }
                        },
                    };
                    match path {
                        Ok(path) => {
                            executor
                                .spawn(async move { reading::save_at(&path, &bytes) })
                                .await
                        }
                        Err(error) => {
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
                (Ok((kind, bytes)), ImageAct::Copy) => {
                    let copied = executor
                        .spawn(async move { for_clipboard(kind, bytes) })
                        .await;
                    match copied {
                        Some(copied) => {
                            let item = gpui::ClipboardItem::new_image(&copied);
                            this.update(cx, |_, cx| cx.write_to_clipboard(item)).ok();
                            Ok(())
                        }
                        None => Err(anyhow::anyhow!("it is too large to copy")),
                    }
                }
                (Ok((kind, bytes)), ImageAct::Open) => {
                    let made = executor
                        .spawn(async move {
                            let dir = reading::opened_dir(&account, demo)?;
                            // Never a name of the sender's.
                            reading::save_new(&dir, &file_name("", "", kind), &bytes)
                        })
                        .await;
                    made.map(|path| {
                        this.update(cx, |_, cx| cx.open_with_system(&path)).ok();
                    })
                }
            };
            if let Err(error) = done {
                this.update(cx, |this, cx| {
                    this.say_failure_in(
                        shown_in,
                        t!("reading-image-failed", error = error.to_string()),
                    );
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}

#[cfg(test)]
#[path = "image_menu_tests.rs"]
mod tests;

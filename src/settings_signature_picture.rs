//! Settings › Composing: pictures in a signature's text (a logo), from the computer.
//!
//! A picture is prepared and kept by the engine (`signature_pictures`: made small, written
//! again without the file's metadata, at most 100 KB) and goes inside every message as an
//! inline part, never as an attachment and never from a server. In the text editor it is a
//! picture like one in a message (`editor.html`, the composer's): put in at the cursor or
//! where it is dropped, moved by dragging, sized from the bar under it or by its corners.
//! The editor holds it as a `nimbra-img:` placeholder over a `data:` copy of the kept
//! bytes (`paste_media`), which `signature::from_message` makes the kept picture again.

use super::*;
use crate::paste_media::{self, ClipboardMedia, InlineImage};
use gpui::Role;
use nimbra_core::signature_pictures::{self, PictureError};
use std::path::PathBuf;

/// Where a picture for the signature comes from.
pub(super) enum Source {
    File(PathBuf),
    Clipboard(Vec<u8>),
}

/// Why a picture could not go in: `None` when its file could not be read.
type Refused = Option<PictureError>;

impl SettingsWindow {
    /// The row under the signature's editor: Add picture, and why the last one chosen
    /// didn't work, in place of the explanation.
    pub(super) fn signature_picture_rows(
        &mut self,
        t: &Theme,
        signature: &crate::settings::Signature,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let busy = self.sig_picture_busy.as_deref() == Some(signature.id.as_str());
        let note = self
            .sig_picture_note
            .as_ref()
            .filter(|(id, _)| *id == signature.id)
            .map(|(_, note)| note.clone());
        let id = signature.id.clone();
        let label = if busy {
            t!("settings-signature-picture-adding")
        } else {
            t!("settings-signature-picture-add")
        };
        let picture = setting!(
            Composing,
            "signature-picture",
            "settings-signature-picture",
            "settings-signature-picture-detail",
            keywords = ["signature"],
            target_id = |_| "signatures".into(),
            available = |n| !n.signature_accounts().is_empty()
        );
        let pick = button(t, ButtonKind::Secondary, &label, None)
            .id("sig-picture-pick")
            // Add picture (Adding… while it works), the row's explanation after it.
            .role(Role::Button)
            .aria_label(label.clone())
            .aria_description(picture.detail())
            .stop(self.stops.get("sig-picture-pick", cx), t)
            .press_soft()
            .aria_disabled(busy)
            .when(busy, |d| d.opacity(0.6))
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.sig_picture_busy.is_none() {
                    this.pick_signature_picture(id.clone(), cx);
                }
            }));
        let row = match note {
            Some(note) => row_with(
                t,
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(2.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(picture.label()))
                    // Why the picture chosen didn't work, said when it shows.
                    .child(
                        meta(note.clone(), t.error)
                            .id("sig-picture-note")
                            .role(Role::Alert)
                            .aria_live(gpui::Live::Assertive)
                            .aria_label(note),
                    )
                    .into_any_element(),
                "",
                pick,
            ),
            None => row(t, &picture.label(), &picture.detail(), pick),
        };
        vec![row]
    }

    /// The system's Open dialog; the picture chosen goes into signature `id`'s text.
    fn pick_signature_picture(&mut self, id: String, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("settings-signature-picture-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let paths = match crate::picker::answer(picked.await) {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| {
                        this.sig_picture_note = Some((id, said));
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            this.update(cx, |this, cx| {
                let sources = paths.into_iter().take(1).map(Source::File).collect();
                this.add_signature_pictures(id, sources, None, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Files dropped on the signature's text (`at`, in the editor's page): its pictures go
    /// in there. Other files have no place in a signature.
    pub(super) fn drop_on_signature(
        &mut self,
        paths: Vec<PathBuf>,
        at: (f32, f32),
        cx: &mut Context<Self>,
    ) {
        let Some(Edited::Signature(id, SigMode::Text)) = self.sig_loaded.clone() else {
            return;
        };
        let (pictures, _) = paste_media::split_pasted_paths(paths);
        let at = self.sig_editor.as_ref().map(|editor| editor.page_point(at));
        let sources = pictures.into_iter().map(Source::File).collect();
        self.add_signature_pictures(id, sources, at, cx);
    }

    /// A paste the editor handed over because the clipboard holds a picture or files: the
    /// picture goes in at the cursor. Anything else is pasted as text.
    pub(super) fn paste_into_signature(&mut self, cx: &mut Context<Self>) {
        let Some(Edited::Signature(id, SigMode::Text)) = self.sig_loaded.clone() else {
            return;
        };
        let sources: Vec<Source> = match paste_media::read_clipboard(cx) {
            Some(ClipboardMedia::Image(bytes)) => vec![Source::Clipboard(bytes)],
            Some(ClipboardMedia::Files(paths)) => paste_media::split_pasted_paths(paths)
                .0
                .into_iter()
                .map(Source::File)
                .collect(),
            None => Vec::new(),
        };
        if sources.is_empty() {
            if let Some(editor) = &self.sig_editor {
                editor.paste_fallback();
            }
            return;
        }
        self.add_signature_pictures(id, sources, None, cx);
    }

    /// Keeps the pictures (read and prepared in the background), then puts them into
    /// signature `id`'s text: at `at` or the cursor when its text editor is open, or else
    /// at the start (once it is, or of the HTML when the text editor can't hold it).
    pub(super) fn add_signature_pictures(
        &mut self,
        id: String,
        sources: Vec<Source>,
        at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        if sources.is_empty() {
            return;
        }
        self.sig_picture_busy = Some(id.clone());
        self.sig_picture_note = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let kept: Result<Vec<InlineImage>, Refused> = cx
                .background_executor()
                .spawn(async move { sources.into_iter().map(keep).collect() })
                .await;
            this.update(cx, |this, cx| {
                this.sig_picture_busy = None;
                match kept {
                    Ok(pictures) => this.insert_signature_pictures(&id, pictures, at, cx),
                    Err(refused) => this.sig_picture_note = Some((id, refused_note(refused))),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn insert_signature_pictures(
        &mut self,
        id: &str,
        pictures: Vec<InlineImage>,
        mut at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        if self.sig_loaded == Some(Edited::Signature(id.to_string(), SigMode::Text))
            && let Some(editor) = &self.sig_editor
        {
            for picture in pictures {
                editor.insert_image(
                    &picture.id,
                    &picture.data_uri,
                    at.take(),
                    picture.name.as_deref(),
                );
                self.sig_images.insert(picture.id.clone(), picture);
            }
            return;
        }
        let html = self
            .owner
            .read(cx)
            .settings
            .signature(id)
            .map(|signature| signature.html.clone());
        let Some(html) = html else {
            return;
        };
        // The text editor never opens on a signature it can't hold (a table): they go at
        // the start of its HTML.
        if !crate::signature::fits_text_editor(&html) {
            let added: String = pictures
                .iter()
                .map(|picture| format!("<div><img src=\"{}\"></div>", picture.data_uri))
                .collect();
            let added = crate::signature::from_message(&added);
            self.sig_ai_edited(id);
            self.change_signature(id, cx, |s| s.html = format!("{added}{html}"));
            // Text only says that it can't show this signature.
            if self.sig_mode == SigMode::Text {
                self.sig_mode = SigMode::Preview;
            }
            self.sig_source = None;
            self.sig_loaded = None;
            return;
        }
        // Chosen from another tab: the text editor opens with them in it.
        self.sig_pending_pictures.extend(pictures);
        self.sig_mode = SigMode::Text;
        self.sig_source = None;
        self.sig_loaded = None;
    }

    /// Opens the signature's HTML in the text editor, its pictures as the editor holds
    /// pictures, and any just chosen from another tab put in.
    pub(super) fn load_signature_text(&mut self, session: u64, html: &str) {
        self.load_editor_text(session, &signature_pictures::embed(html));
        let Some(editor) = &self.sig_editor else {
            return;
        };
        for picture in std::mem::take(&mut self.sig_pending_pictures) {
            editor.insert_image(
                &picture.id,
                &picture.data_uri,
                None,
                picture.name.as_deref(),
            );
            self.sig_images.insert(picture.id.clone(), picture);
        }
    }

    /// Opens HTML with its pictures in it (`data:`) in the text editor. The editor holds
    /// them by their ids, so it does not send them whole with each key typed.
    pub(super) fn load_editor_text(&mut self, session: u64, html: &str) {
        let Some(editor) = &self.sig_editor else {
            return;
        };
        self.sig_images.clear();
        let html = paste_media::ingest_data_images(html, &mut self.sig_images);
        editor.allow_images(true);
        editor.clear_images();
        for (id, picture) in &self.sig_images {
            editor.put_image(id, &picture.data_uri);
        }
        editor.load(session, &html, "", false);
    }

    /// The text editor's HTML as the signature keeps it: its pictures the kept ones again
    /// (`nimbra-sig:`), cleaned to what the text editor keeps (`kept_or_none`).
    pub(super) fn signature_from_text(&self, html: &str) -> String {
        let html = paste_media::expand_inline_images(html, &self.sig_images);
        kept_or_none(crate::signature::clean_simple(
            &crate::signature::from_message(&html),
        ))
    }
}

/// Empty lines alone are no signature: messages get none. A picture alone is one.
fn kept_or_none(html: String) -> String {
    if crate::signature::to_text(&html).trim().is_empty()
        && crate::signature::pictures(&html).is_empty()
    {
        String::new()
    } else {
        html
    }
}

/// Reads and keeps one picture, as a picture the text editor can hold: the kept bytes
/// themselves, so the signature finds the kept picture in them again.
fn keep(source: Source) -> Result<InlineImage, Refused> {
    let (bytes, name) = match source {
        Source::File(path) => {
            use std::io::Read;
            let mut bytes = Vec::new();
            // One byte past the limit is enough to know it is over.
            std::fs::File::open(&path)
                .and_then(|file| {
                    file.take(signature_pictures::MAX_INPUT as u64 + 1)
                        .read_to_end(&mut bytes)
                })
                .map_err(|_| None)?;
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
            (bytes, name)
        }
        Source::Clipboard(bytes) => (bytes, None),
    };
    let kept = signature_pictures::add(&bytes).map_err(Some)?;
    let (_, kept_bytes) = signature_pictures::load(&kept.id).ok_or(Some(PictureError::NotSaved))?;
    let mut picture =
        paste_media::prepare_image(&kept_bytes).map_err(|_| Some(PictureError::NotSaved))?;
    picture.name = name;
    Ok(picture)
}

fn refused_note(refused: Refused) -> SharedString {
    match refused {
        None => t!("settings-signature-picture-unreadable"),
        Some(PictureError::TooLarge) => t!("settings-signature-picture-too-large"),
        Some(PictureError::NotAPicture) => t!("settings-signature-picture-not-picture"),
        Some(PictureError::TooDetailed) => t!("settings-signature-picture-too-detailed"),
        Some(PictureError::NotSaved) => t!("settings-signature-picture-not-saved"),
    }
}

#[cfg(test)]
mod tests {
    use super::kept_or_none;

    #[test]
    fn a_signature_of_a_picture_alone_is_kept_and_empty_lines_are_none() {
        let id = "a".repeat(64);
        let logo =
            format!("<div><img src=\"nimbra-sig:{id}\" style=\"vertical-align:middle\"></div>");
        assert_eq!(kept_or_none(logo.clone()), logo);
        assert_eq!(kept_or_none("<div><br></div><div> </div>".into()), "");
        assert_eq!(kept_or_none("<div>Ana</div>".into()), "<div>Ana</div>");
    }
}

//! What an attached PDF or image looks like, small, in its card in place of its icon
//! (Settings › Reading): fetched and made off the main thread once its message shows, a few
//! at a time, the newest shown first, and kept for the session.
//!
//! An image is read here, as a sender's picture is (`pictures`). A PDF, and an image that
//! can't be, is drawn by Quick Look on the Mac, which reads the file in a process of its
//! own. Office files keep their icon: drawing one may ask the network for what it links to,
//! which would tell its sender it was seen.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use gpui::RenderImage;

use super::reading::{attachment_bytes, viewable};
use super::*;
use crate::checking::within;
use crate::data::Header;
use nimbra_core::mail::Attachment;

/// How large the picture is in its card, in points.
pub(super) const SIDE: f32 = 44.;
/// Its pixels a side, sharp at twice that and zoomed in.
const PIXELS: u32 = 128;
/// The most a message's files may come to, together, for their pictures: IMAP and JMAP fetch
/// the whole message to cut one file out of it.
const MOST_BYTES: u64 = 5 * 1024 * 1024;
/// How many are made at once, are waiting at most, and are kept.
const AT_ONCE: usize = 2;
const MOST_WAITING: usize = 24;
const MOST_KEPT: usize = 200;
/// How long until one whose file could not be fetched is asked for again.
const AGAIN: Duration = Duration::from_secs(60);

/// A file: its account, message, name and size. Not its attachment id, which Gmail changes
/// each time a message is fetched.
type Key = (String, String, String, u64);

fn key(account: &str, att: &Attachment) -> Key {
    (
        account.to_string(),
        att.message_id.clone(),
        att.name.clone(),
        att.size,
    )
}

#[derive(Default)]
pub(super) struct FilePictures {
    /// `None` for a file that has none, and keeps its icon.
    known: HashMap<Key, Option<Arc<RenderImage>>>,
    /// The known, oldest first.
    kept: VecDeque<Key>,
    /// Drawn without theirs yet, newest last.
    waiting: std::cell::RefCell<Vec<(Key, Attachment)>>,
    going: HashSet<Key>,
    failed: HashMap<Key, std::time::Instant>,
    /// No longer kept, to leave GPUI's atlas at the next frame.
    dropped: Vec<Arc<RenderImage>>,
}

impl FilePictures {
    fn keep(&mut self, key: Key, picture: Option<Arc<RenderImage>>) {
        if self.known.insert(key.clone(), picture).is_none() {
            self.kept.push_back(key);
        }
        while self.kept.len() > MOST_KEPT {
            let oldest = self.kept.pop_front();
            self.dropped
                .extend(oldest.and_then(|key| self.known.remove(&key)).flatten());
        }
    }

    /// Notes `att` as drawn without its picture: whether anything was waiting before it.
    fn wants(&self, key: Key, att: &Attachment) -> bool {
        if self.going.contains(&key) || self.failed.get(&key).is_some_and(|at| at.elapsed() < AGAIN)
        {
            return false;
        }
        let mut waiting = self.waiting.borrow_mut();
        if waiting.iter().any(|(k, _)| *k == key) {
            return false;
        }
        waiting.push((key, att.clone()));
        if waiting.len() > MOST_WAITING {
            waiting.remove(0);
        }
        waiting.len() == 1
    }

    pub(super) fn drain_dropped(&mut self, window: &mut Window) {
        for picture in self.dropped.drain(..) {
            let _ = window.drop_image(picture);
        }
    }
}

/// Whether a file can have one: a PDF or an image, by the name it would be opened with.
fn can_have(att: &Attachment) -> bool {
    viewable(&att.name, &att.mime).is_some_and(|name| {
        let ext = name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase());
        cfg!(target_os = "macos")
            || matches!(
                ext.as_deref(),
                Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "tif" | "tiff")
            )
    })
}

/// Whether a message's files are small enough, together, to fetch it unasked.
fn small_enough(files: &[Attachment]) -> bool {
    let total = files
        .iter()
        .fold(0u64, |total, att| total.saturating_add(att.size));
    total <= MOST_BYTES
}

/// Whether the message of `m` with this `header` is spam, wherever it is shown: listed in
/// Spam, or a message in Spam shown in a conversation that is not.
fn is_spam(m: &Mail, header: &Header) -> bool {
    m.listed_in == Some(mail::Bin::Spam)
        || header.bin == Some(mail::Bin::Spam)
        || m.labels.iter().any(|l| l == "SPAM")
}

impl Nimbra {
    /// The picture `att` shows in its card, in a message that `shows_file_pictures`. `None`
    /// where it can't have one, and keeps its small icon. `Some(None)`: the room is kept for
    /// it, with its icon until it comes, if it does.
    pub(super) fn file_picture(
        &self,
        att: &Attachment,
        account: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Option<Option<Arc<RenderImage>>> {
        if !can_have(att) {
            return None;
        }
        let key = key(account.unwrap_or(&self.account_id), att);
        if let Some(known) = self.file_pictures.known.get(&key) {
            return Some(known.clone());
        }
        if self.file_pictures.wants(key, att) {
            // Once this drawing is over.
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| this.make_file_pictures(cx)).ok();
            })
            .detach();
        }
        Some(None)
    }

    /// Whether the files of the message of `m` with this `header` show their pictures: they
    /// are on, it is not spam, which nothing is fetched for unasked, and it is not too large.
    pub(super) fn shows_file_pictures(&self, m: &Mail, header: &Header) -> bool {
        !self.look.no_file_pictures
            && self.mailbox.base() != View::Spam
            && !is_spam(m, header)
            && !self.in_shared_spam(m)
            && (!self.is_demo() || crate::eml_files::is_file_mail(m))
            && small_enough(&header.attachments)
    }

    /// Whether `m` is in a shared mailbox's Spam, wherever it is shown: a folder of its own
    /// there, which its mail is labelled with, never `SPAM` (`mail::Shared::role`).
    fn in_shared_spam(&self, m: &Mail) -> bool {
        self.labels_of(self.account_of(m)).iter().any(|label| {
            let role = label.shared.as_ref().and_then(|shared| shared.role);
            role == Some(mail::Role::Spam) && m.labels.contains(&label.id)
        })
    }

    /// Whether `att`'s card has the room for a picture, in a message that shows them
    /// (`shows_file_pictures`): known before it comes, so nothing moves when it does.
    pub(super) fn has_file_picture(shows: bool, att: &Attachment) -> bool {
        shows && can_have(att)
    }

    fn make_file_pictures(&mut self, cx: &mut Context<Self>) {
        while self.file_pictures.going.len() < AT_ONCE {
            let Some((key, att)) = self.file_pictures.waiting.borrow_mut().pop() else {
                return;
            };
            if self.file_pictures.known.contains_key(&key) {
                continue;
            }
            let client = if crate::eml_files::is_file(&att.message_id) {
                None
            } else {
                match self.client_for(Some(&key.0)) {
                    Some(client) => Some(client),
                    None => continue,
                }
            };
            self.file_pictures.going.insert(key.clone());
            let account = key.0.clone();
            cx.spawn(async move |this, cx| {
                let made = within(cx.background_executor(), move || {
                    let bytes = attachment_bytes(client.as_deref(), &att)?;
                    let name = viewable(&att.name, &att.mime).unwrap_or_default();
                    Ok(picture(&account, &name, &bytes))
                })
                .await;
                this.update(cx, |this, cx| {
                    let pictures = &mut this.file_pictures;
                    pictures.going.remove(&key);
                    match made {
                        Ok(made) => {
                            pictures.failed.remove(&key);
                            pictures.keep(key, made);
                            cx.notify();
                        }
                        Err(_) => {
                            pictures.failed.insert(key, std::time::Instant::now());
                        }
                    }
                    this.make_file_pictures(cx);
                })
                .ok();
            })
            .detach();
        }
    }
}

/// Blocking: call it off the main thread.
fn picture(account: &str, name: &str, bytes: &[u8]) -> Option<Arc<RenderImage>> {
    if !super::reading::is_what_it_says(name, bytes) {
        return None;
    }
    let from_top = name.to_ascii_lowercase().ends_with(".pdf");
    let own = (!from_top)
        .then(|| super::pictures::square(bytes, PIXELS, false))
        .flatten();
    #[cfg(all(target_os = "macos", not(test)))]
    let own = own.or_else(|| {
        let png = quick_look_picture(account, name, bytes)?;
        super::pictures::square(&png, PIXELS, from_top)
    });
    #[cfg(not(all(target_os = "macos", not(test))))]
    let _ = account;
    own
}

/// The file as Quick Look pictures it, a PNG: from a private temporary folder, gone after.
#[cfg(all(target_os = "macos", not(test)))]
fn quick_look_picture(account: &str, name: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    use objc2::AnyThread as _;
    use objc2_foundation::{NSError, NSSize, NSString, NSURL};
    use objc2_quick_look_thumbnailing::{
        QLThumbnailGenerationRequest, QLThumbnailGenerationRequestRepresentationTypes,
        QLThumbnailGenerator,
    };

    // It answers in well under a second, or never for a file it chokes on.
    const LONGEST: Duration = Duration::from_secs(10);
    let dir = super::reading::preview_dir(account).ok()?;
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    let (file, png) = (dir.join(format!("file.{ext}")), dir.join("picture.png"));
    let made = std::fs::write(&file, bytes).ok().and_then(|()| {
        let url = |path: &std::path::Path| {
            Some(NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?)))
        };
        let (from, to) = (url(&file)?, url(&png)?);
        let (done, answer) = std::sync::mpsc::channel();
        let over = block2::RcBlock::new(move |error: *mut NSError| {
            done.send(error.is_null()).ok();
        });
        // SAFETY: both URLs are files', the type is one ImageIO writes, and the block is
        // copied by the generator and only sends on a channel, from whatever queue.
        #[allow(deprecated)] // Its replacement takes a UTType, for one more framework.
        let (generator, request) = unsafe {
            let request =
                QLThumbnailGenerationRequest::initWithFileAtURL_size_scale_representationTypes(
                    QLThumbnailGenerationRequest::alloc(),
                    &from,
                    NSSize::new(PIXELS.into(), f64::from(PIXELS) * 2.),
                    1.,
                    QLThumbnailGenerationRequestRepresentationTypes::Thumbnail,
                );
            let generator = QLThumbnailGenerator::sharedGenerator();
            generator
                .saveBestRepresentationForRequest_toFileAtURL_withContentType_completionHandler(
                    &request,
                    &to,
                    &NSString::from_str("public.png"),
                    &over,
                );
            (generator, request)
        };
        match answer.recv_timeout(LONGEST) {
            Ok(true) => std::fs::read(&png).ok(),
            Ok(false) => None,
            Err(_) => {
                // SAFETY: the request is the one it was given.
                unsafe { generator.cancelRequest(&request) };
                None
            }
        }
    });
    std::fs::remove_dir_all(&dir).ok();
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    fn att(name: &str, mime: &str, size: u64) -> Attachment {
        Attachment {
            message_id: "m1".into(),
            attachment_id: "a1".into(),
            name: name.into(),
            mime: mime.into(),
            size,
            rfc_message_id: None,
        }
    }

    #[test]
    fn only_images_and_pdfs_have_a_picture() {
        assert!(can_have(&att("a.png", "image/png", 10)));
        assert!(!can_have(&att("a.docx", "application/msword", 10)));
        assert!(!can_have(&att("a.svg", "image/svg+xml", 10)));
        assert_eq!(
            can_have(&att("a.pdf", "application/pdf", 10)),
            cfg!(target_os = "macos")
        );
    }

    #[test]
    fn the_newest_are_made_first_and_the_oldest_kept_are_let_go() {
        let mut pictures = FilePictures::default();
        let one = |n: usize| att(&format!("{n}.png"), "image/png", 1);
        assert!(pictures.wants(key("a", &one(0)), &one(0)));
        assert!(
            !pictures.wants(key("a", &one(0)), &one(0)),
            "asked for once"
        );
        for n in 1..40 {
            assert!(!pictures.wants(key("a", &one(n)), &one(n)));
        }
        let waiting = pictures.waiting.borrow().len();
        assert_eq!(waiting, MOST_WAITING);
        let last = pictures.waiting.borrow_mut().pop().map(|(_, att)| att.name);
        assert_eq!(last.as_deref(), Some("39.png"));
        for n in 0..MOST_KEPT + 3 {
            pictures.keep(key("a", &one(n)), None);
        }
        assert_eq!(pictures.known.len(), MOST_KEPT);
        assert!(!pictures.known.contains_key(&key("a", &one(2))));
    }

    /// A conversation open in the reader, its message with a picture attached that the
    /// server has.
    fn with_a_picture(
        app: &mut gpui::TestAppContext,
    ) -> (
        super::super::app_tests::OneApp,
        Entity<Nimbra>,
        &mut gpui::VisualTestContext,
    ) {
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        fake.add(nimbra_core::testing::Fake::thread("t1", &["INBOX"], 1_000));
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(300, 200, image::Rgba([200, 30, 30, 255]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        fake.originals.lock().unwrap().insert("m1".into(), png);
        let (one, _ids, nimbra, cx) = super::super::app_tests::launched_with(app, &[fake]);
        super::super::app_tests::open_the_top(cx);
        (one, nimbra, cx)
    }

    fn attach(nimbra: &Entity<Nimbra>, files: Vec<Attachment>, cx: &mut gpui::VisualTestContext) {
        nimbra.update(cx, |n, cx| {
            let i = n.selected;
            n.mails[i].header.attachments = files;
            cx.notify();
        });
        cx.run_until_parked();
    }

    #[test]
    fn an_attached_image_is_pictured_once_its_message_shows() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = with_a_picture(&mut app);
        attach(&nimbra, vec![att("photo.png", "image/png", 900)], cx);
        nimbra.read_with(cx, |n, _| {
            let made = n.file_pictures.known.values().flatten().next();
            let size = made.map(|picture| picture.size(0).width.0);
            assert_eq!(size, Some(PIXELS as i32));
            assert!(n.file_pictures.going.is_empty());
        });
    }

    /// Fetching a small file fetches its whole message on IMAP and JMAP.
    #[test]
    fn a_small_picture_beside_a_large_file_is_not_fetched() {
        let small = || att("photo.png", "image/png", 900);
        let zip = |size| att("all.zip", "application/zip", size);
        assert!(small_enough(&[small(), zip(MOST_BYTES - 900)]));
        assert!(!small_enough(&[small(), zip(MOST_BYTES - 899)]));
        assert!(!small_enough(&[zip(u64::MAX), small()]));

        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = with_a_picture(&mut app);
        let has = |n: &Nimbra| {
            let m = &n.mails[n.selected];
            let shows = n.shows_file_pictures(m, &m.header);
            Nimbra::has_file_picture(shows, &m.header.attachments[0])
        };
        attach(&nimbra, vec![small(), zip(MOST_BYTES)], cx);
        nimbra.read_with(cx, |n, _| {
            assert!(!has(n), "its card has no room for one");
            assert!(n.file_pictures.known.is_empty());
        });
        attach(&nimbra, vec![small(), zip(900)], cx);
        nimbra.read_with(cx, |n, _| {
            assert!(has(n));
            assert_eq!(n.file_pictures.known.len(), 1);
        });
    }

    #[test]
    fn nothing_is_fetched_for_a_picture_that_is_off() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = with_a_picture(&mut app);
        nimbra.update(cx, |n, _| n.look.no_file_pictures = true);
        attach(&nimbra, vec![att("photo.png", "image/png", 900)], cx);
        assert!(nimbra.read_with(cx, |n, _| n.file_pictures.known.is_empty()));
    }

    /// Found by a search, or in a window of its own: the main window need not be in Spam.
    #[test]
    fn nothing_is_fetched_for_spam_wherever_it_is_shown() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = with_a_picture(&mut app);
        nimbra.update(cx, |n, _| {
            assert_ne!(n.mailbox.base(), View::Spam);
            let i = n.selected;
            n.mails[i].row.labels = vec!["SPAM".into()];
        });
        attach(&nimbra, vec![att("photo.png", "image/png", 900)], cx);
        nimbra.update(cx, |n, _| {
            assert!(n.file_pictures.known.is_empty());
            let mut m = n.mails[n.selected].clone();
            assert!(!n.shows_file_pictures(&m, &m.header));
            m.row.labels = vec!["INBOX".into()];
            assert!(n.shows_file_pictures(&m, &m.header));
            m.row.listed_in = Some(mail::Bin::Spam);
            assert!(!n.shows_file_pictures(&m, &m.header));
            // One message in Spam, shown in a conversation of the inbox.
            m.row.listed_in = None;
            let mut spam = m.header.clone();
            spam.bin = Some(mail::Bin::Spam);
            assert!(!n.shows_file_pictures(&m, &spam));
            n.mailbox = View::Spam;
            assert!(!n.shows_file_pictures(&m, &m.header));
        });
    }
}

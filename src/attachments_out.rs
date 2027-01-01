//! A message's files taken out of Nimbra: all saved at once (Save all, under a message's
//! attachments and in Files), or one dragged out of the window into a folder or onto the
//! desktop (`DraggedFile`).

use super::attachment_picks::MessageFiles;
use super::reader_keys::AsStop as _;
use super::reading::{self, Fetch, attachment_key};
use super::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex};

/// How long the pointer leaving the window waits for a dragged file still downloading. The
/// window stands still meanwhile, so not long: the download goes on, for the next drag.
const DRAG_WAIT: Duration = Duration::from_secs(3);

/// A file saved with others (`save_together`): through its account, or with none from the
/// email opened from a file it is in (`reading::attachment_bytes`).
pub(super) struct SaveJob {
    pub(super) client: Option<Arc<mail::Client>>,
    pub(super) att: mail::Attachment,
}

impl Nimbra {
    /// Saves every file of `jobs` together: in the folder Save uses, or one asked for once.
    /// Each shows busy, then its check mark, as Save does; the folder is shown after (the
    /// Mac's Finder), and how many were saved said in `shown_in` (`say_in`). One that fails
    /// does not stop the others, and is said; `saved` hears of each one saved, by its place
    /// in `jobs`.
    pub(super) fn save_together(
        &mut self,
        jobs: Vec<SaveJob>,
        shown_in: Option<gpui::AnyWindowHandle>,
        saved: impl Fn(&mut Self, usize) + 'static,
        cx: &mut Context<Self>,
    ) {
        if jobs.is_empty() {
            return;
        }
        let place = match reading::downloads_dir() {
            Ok(downloads) => self.save_to.place(&downloads),
            Err(error) => {
                self.say_failure_in(
                    shown_in,
                    t!("reading-save-failed", error = error.to_string()),
                );
                cx.notify();
                return;
            }
        };
        let asked = match &place {
            crate::saving::Place::Ask(_) => Some(cx.prompt_for_paths(gpui::PathPromptOptions {
                files: false,
                directories: true,
                multiple: false,
                prompt: Some(t!("files-save-all")),
            })),
            crate::saving::Place::Folder { .. } => None,
        };
        cx.spawn(async move |this, cx| {
            let dir = match (place, asked) {
                (crate::saving::Place::Folder { dir, .. }, _) => dir,
                (_, Some(asked)) => match crate::picker::answer(asked.await) {
                    Ok(Some(mut paths)) if !paths.is_empty() => paths.remove(0),
                    Ok(_) => return,
                    Err(said) => {
                        this.update(cx, |this, cx| {
                            this.say_failure_in(shown_in, said);
                            cx.notify();
                        })
                        .ok();
                        return;
                    }
                },
                (crate::saving::Place::Ask(_), None) => return,
            };
            let keys: Vec<_> = jobs.iter().map(|job| attachment_key(&job.att)).collect();
            let busy = keys.clone();
            let marked = this.update(cx, |this, cx| {
                for key in busy {
                    this.attachment_busy.insert(key, Fetch::Save);
                }
                cx.notify();
            });
            if marked.is_err() {
                return;
            }
            let folder = crate::saving::folder_name(&dir);
            let (mut count, mut last, mut failed) = (0, None, None);
            for (i, (job, key)) in jobs.into_iter().zip(keys).enumerate() {
                let name = mail::safe_file_name(&job.att.name);
                let (as_named, dir) = (name.clone(), dir.clone());
                let result = within(cx.background_executor(), move || {
                    let bytes = reading::attachment_bytes(job.client.as_deref(), &job.att)?;
                    // Given up on meanwhile: said as failed, so not saved either.
                    nimbra_core::quota::go_on()?;
                    reading::save_new(&dir, &as_named, &bytes)
                })
                .await;
                let ok = result.is_ok();
                match result {
                    Ok(path) => {
                        count += 1;
                        last = Some(path);
                    }
                    Err(error) => {
                        failed.get_or_insert_with(|| format!("{name}: {error}"));
                    }
                }
                let path = last.clone().filter(|_| ok);
                let kept = this.update(cx, |this, cx| {
                    this.attachment_busy.remove(&key);
                    if let Some(path) = path {
                        this.attachment_files.insert(key.clone(), path);
                        this.flash_saved(key, cx);
                        saved(this, i);
                    }
                    cx.notify();
                });
                if kept.is_err() {
                    return;
                }
            }
            this.update(cx, |this, cx| {
                if cfg!(all(target_os = "macos", not(test)))
                    && let Some(last) = last
                {
                    cx.reveal_path(&last);
                }
                let done = (count > 0).then(|| t!("files-saved", n = count, folder = &folder));
                match failed.map(|error| t!("reading-download-failed", error = error)) {
                    None => {
                        if let Some(done) = done {
                            this.say_in(shown_in, done);
                        }
                    }
                    Some(failed) => this.say_failure_in(
                        shown_in,
                        match done {
                            Some(done) => SharedString::from(format!("{done} {failed}")),
                            None => failed,
                        },
                    ),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A check mark on a saved attachment's Save, for a moment.
    pub(super) fn flash_saved(&mut self, key: (String, String), cx: &mut Context<Self>) {
        self.attachment_saved
            .insert(key.clone(), std::time::Instant::now());
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            this.update(cx, |this, cx| {
                this.attachment_saved.remove(&key);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Saves every file of a message (Save all), through `account`.
    pub(super) fn save_message_files(
        &mut self,
        attachments: &[mail::Attachment],
        account: Option<&str>,
        shown_in: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let files = attachments.iter().enumerate();
        self.save_files(files, account, shown_in, |_, _| {}, cx);
    }

    /// Saves some of a message's files, each with its place in it, which `saved` hears once
    /// it is saved.
    fn save_files<'a>(
        &mut self,
        files: impl Iterator<Item = (usize, &'a mail::Attachment)>,
        account: Option<&str>,
        shown_in: Option<gpui::AnyWindowHandle>,
        saved: impl Fn(&mut Self, usize) + 'static,
        cx: &mut Context<Self>,
    ) {
        let (mut jobs, mut places) = (Vec::new(), Vec::new());
        for (place, att) in files {
            let client = if crate::eml_files::is_file(&att.message_id) {
                None
            } else {
                let Some(client) = self.client_for(account) else {
                    self.say_in(shown_in, t!("reading-attachments-need-account"));
                    cx.notify();
                    return;
                };
                Some(client)
            };
            if !self.attachment_busy.contains_key(&attachment_key(att)) {
                jobs.push(SaveJob {
                    client,
                    att: att.clone(),
                });
                places.push(place);
            }
        }
        self.save_together(jobs, shown_in, move |this, i| saved(this, places[i]), cx);
    }

    /// Save all, after a message's attachments: it saves every one of them, those behind
    /// "+N more" too, or while any is picked only those ("Save 3"); one saved is picked no
    /// longer, so one that fails stays picked. Turning while any of them is saved.
    pub(super) fn save_all_card(
        &self,
        t: &Theme,
        of: &MessageFiles,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = ("save-all-files", of.base);
        let picked = self.picked_attachments(of).len();
        let label = if picked > 0 {
            t!("reading-save-picked", n = picked)
        } else {
            t!("reading-save-all")
        };
        let busy = of
            .files
            .iter()
            .any(|att| self.attachment_busy.get(&attachment_key(att)) == Some(&Fetch::Save));
        let tip = if self.save_to.ask {
            label.clone()
        } else if picked > 0 {
            t!("reading-save-to", folder = self.save_to.name())
        } else {
            t!("reading-save-all-to", folder = self.save_to.name())
        };
        let of = of.clone();
        let glyph = icon("download", reading::SAVE_ALL_ICON, t.text2);
        reading::files_button(t)
            .id(id)
            .debug_selector(move || format!("save-all-files-{}", id.1))
            .reader_stop(self.key_stop(id, cx), 8., t.violet)
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, tip, "")
            .cursor_pointer()
            .press(t)
            .child(if busy {
                crate::ui::spinning(glyph, Duration::from_millis(900)).into_any_element()
            } else {
                glyph.into_any_element()
            })
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| {
                let shown_in = reading::message_window_of(window);
                let picked = this.picked_attachments(&of);
                let files = of.files.iter().enumerate();
                let files = files.filter(|(i, _)| picked.is_empty() || picked.contains(i));
                let from = of.clone();
                this.save_files(
                    files,
                    of.account.as_deref(),
                    shown_in,
                    move |this, i| this.unpick_attachment(&from, i),
                    cx,
                )
            }))
    }

    /// Lets an attachment (`d`, its card's file part, or a row of Files) be dragged out of
    /// the window: dropped in a folder or on the desktop, it is saved there; dropped on a
    /// draft, it is attached (`attach_dragged`). `files` says, as the drag starts, which
    /// files go with their accounts: picked ones go together. They are downloaded,
    /// each to a private folder as Quick Look's copies are, from the moment the drag starts;
    /// the pointer leaving the window waits for them a little (`DRAG_WAIT`). Where GPUI
    /// hands no drag to the system (X11 so far), they still go to a draft. In
    /// the sample mail, which has no account to fetch from, nothing is dragged.
    pub(super) fn drags_out(
        &self,
        d: Stateful<Div>,
        local: bool,
        dark: bool,
        files: impl Fn(&Self) -> Vec<(mail::Attachment, Option<String>)> + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if self.is_demo() && !local {
            return d;
        }
        let dragged = DraggedFile {
            dark,
            taken: Rc::default(),
            out: Rc::default(),
        };
        let (app, told) = (cx.entity().downgrade(), cx.entity().downgrade());
        // From the drag, not the press: a click to open a file, or to pick rows of Files,
        // would download them all too.
        d.on_drag(dragged, move |dragged, grab, window, cx| {
            app.update(cx, |this, cx| {
                let mut jobs = Vec::new();
                let taken: Vec<_> = files(this)
                    .into_iter()
                    .filter_map(|(att, account)| {
                        let account = account.as_deref();
                        let download = this.download_for_drag(&att, account, &mut jobs, cx)?;
                        Some((att, download))
                    })
                    .collect();
                run_in_turn(jobs, cx);
                dragged.taken.replace(taken);
                this.dragging_files = Some(dragged.clone());
            })
            .ok();
            crate::glide::start(dragged, grab, window, cx)
        })
        .external_drag_payload(move |dragged: &DraggedFile, window, cx| {
            // Out over a draft's own window, it stays Nimbra's drag: let go there, it is
            // attached at once (`drop_dragged_files`), with no wait for the download here.
            // A drop handed to the system there landed only once held a moment.
            let at = window.bounds().origin + window.mouse_position();
            let over_draft = told
                .update(cx, |this, cx| this.composer_at(at, cx).is_some())
                .unwrap_or(false);
            if over_draft {
                return None;
            }
            let (paths, said) = wait_for(&dragged.downloads(), DRAG_WAIT);
            if let Some(said) = said {
                told.update(cx, |this, cx| {
                    this.say_failure(said);
                    cx.notify();
                })
                .ok();
            }
            (!paths.is_empty()).then(|| {
                gpui::ExternalDragPayload::Files(gpui::FileDragPaths::new(
                    paths.into_iter().map(|path| (path, false)),
                ))
            })
        })
    }

    /// Takes dragged files into the draft they were dropped on (the one in use as it
    /// draws), at the pointer in `window` (`take_dragged`).
    pub(super) fn attach_dragged(
        &mut self,
        dragged: &DraggedFile,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.dragging_files = None;
        if let Some(serial) = self.compose.as_ref().map(|c| c.serial) {
            let on_message = self.on_message(window.mouse_position());
            self.take_dragged(dragged, serial, on_message, cx);
        }
    }

    /// Files let go in the main window where nothing there took them: over a draft in a
    /// window of its own (or a reply in a message window) covering that spot, they go to
    /// it. GPUI hands a drag to such a window only once it leaves the window it started
    /// in, so one dropped where the two overlap, or past the edge, ends here.
    pub(super) fn drop_dragged_files(
        &mut self,
        dragged: &DraggedFile,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let at = window.bounds().origin + window.mouse_position();
        if let Some((origin, serial)) = self.composer_at(at, cx) {
            let on_message = self
                .on_serial(serial, cx, |this, _| this.on_message(at - origin))
                .flatten();
            self.take_dragged(dragged, serial, on_message, cx);
        }
    }

    /// The draft in a window of its own (or a reply in a message window) whose window
    /// covers the point `at` on the screen, with where that window is.
    fn composer_at(
        &self,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut App,
    ) -> Option<(gpui::Point<gpui::Pixels>, u64)> {
        self.composers_in_windows()
            .into_iter()
            .find_map(|(handle, serial)| {
                let bounds = handle.update(cx, |_, window, _| window.bounds()).ok()?;
                bounds.contains(&at).then_some((bounds.origin, serial))
            })
    }

    /// Where `at`, a point in the window of the desk in use, is on its message (the
    /// editor), in the page's own points: `None` off it.
    fn on_message(&self, at: gpui::Point<gpui::Pixels>) -> Option<(f32, f32)> {
        let ((left, top), (width, height)) = (self.editor_origin.get(), self.editor_size.get());
        let (x, y) = (f32::from(at.x) - left, f32::from(at.y) - top);
        (self.editor.is_some() && (0. ..width).contains(&x) && (0. ..height).contains(&y))
            .then_some((x, y))
    }

    /// Takes dragged files into the draft `serial` once they are downloaded: let go on its
    /// message (`on_message`), pictures go in there, as files dropped from Finder do, and
    /// the rest is attached; elsewhere on it, all are attached.
    fn take_dragged(
        &mut self,
        dragged: &DraggedFile,
        serial: u64,
        on_message: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        crate::glide::landed();
        let downloads = dragged.downloads();
        cx.spawn(async move |this, cx| {
            let (paths, said) = cx
                .background_spawn(async move { wait_for(&downloads, ATTACH_WAIT) })
                .await;
            this.update(cx, |this, cx| {
                if let Some(said) = said {
                    this.say_failure(said);
                }
                if !paths.is_empty() {
                    this.on_serial(serial, cx, |this, cx| match on_message {
                        Some(at) => this.take_files(serial, paths, Some(at), cx),
                        None => this.attach_files(paths, cx),
                    });
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Downloads files likely to be dragged next, so the drag has them at once. One with no
    /// account to fetch it through is left for the drag to say.
    pub(super) fn download_ahead(
        &mut self,
        files: Vec<(mail::Attachment, Option<String>)>,
        cx: &mut Context<Self>,
    ) {
        let mut jobs = Vec::new();
        for (att, account) in files {
            let account = account.as_deref();
            if crate::eml_files::is_file(&att.message_id)
                || (!self.is_demo() && self.client_for(account).is_some())
            {
                self.download_for_drag(&att, account, &mut jobs, cx);
            }
        }
        run_in_turn(jobs, cx);
    }

    /// The download of `att` for a drag, into a private folder of its own: the one there is
    /// (on its way, or done and its file still there), else a new one, whose work is added
    /// to `jobs`; `None` when there is no account to fetch it through, which is said.
    fn download_for_drag(
        &mut self,
        att: &mail::Attachment,
        account: Option<&str>,
        jobs: &mut Vec<Fetching>,
        cx: &mut Context<Self>,
    ) -> Option<Arc<Download>> {
        let key = attachment_key(att);
        if let Some(download) = self.drag_downloads.get(&key).filter(|d| d.usable()) {
            return Some(download.clone());
        }
        let client = if crate::eml_files::is_file(&att.message_id) {
            None
        } else {
            let Some(client) = self.client_for(account) else {
                self.say_in(None, t!("reading-attachments-need-account"));
                cx.notify();
                return None;
            };
            Some(client)
        };
        let from = account.unwrap_or(&self.account_id).to_string();
        let download = Arc::new(Download::default());
        let (done, att) = (download.clone(), att.clone());
        jobs.push(Box::new(move || {
            let saved = (|| {
                let bytes = reading::attachment_bytes(client.as_deref(), &att)?;
                reading::save_new(
                    &reading::preview_dir(&from)?,
                    &mail::safe_file_name(&att.name),
                    &bytes,
                )
            })();
            done.finish(saved.map_err(|error| error.to_string()));
        }));
        self.drag_downloads.insert(key, download.clone());
        Some(download)
    }
}

/// How long the drag card takes to fade out past the window's edge, or back in.
const CARD_FADE: Duration = Duration::from_millis(180);

/// How long a drop on a draft waits for the dragged files (`attach_dragged`), off the
/// main thread: as long as a big file takes.
const ATTACH_WAIT: Duration = Duration::from_secs(120);

/// The work of a download for a drag (`download_for_drag`). Blocking (network, disk).
type Fetching = Box<dyn FnOnce() + Send>;

/// Runs downloads one after the other: many picked files would take every background thread.
fn run_in_turn(jobs: Vec<Fetching>, cx: &App) {
    if !jobs.is_empty() {
        cx.background_spawn(async move { jobs.into_iter().for_each(|job| job()) })
            .detach();
    }
}

/// Dragged files, each with its download.
type Taken = Vec<(mail::Attachment, Arc<Download>)>;

/// Attachments dragged (`drags_out`): their card follows the pointer in the window, and out
/// of it the files are handed to the system.
#[derive(Clone)]
pub(super) struct DraggedFile {
    dark: bool,
    /// The files and their downloads, once the drag has started them.
    taken: Rc<RefCell<Taken>>,
    /// Whether the pointer is past the window's edge (`left_window`), over another
    /// window: the card, which the window can draw only inside it, fades out there (and
    /// back in on the way back). `None` until it has been out.
    out: Rc<std::cell::Cell<Option<bool>>>,
}

impl DraggedFile {
    /// Says whether the pointer, at `at` in the window `size` big, is out of it; true when
    /// that changed, so the card is drawn again.
    pub(super) fn left_window(
        &self,
        at: gpui::Point<gpui::Pixels>,
        size: gpui::Size<gpui::Pixels>,
    ) -> bool {
        let out = !gpui::Bounds::new(gpui::Point::default(), size).contains(&at);
        if self.out.get().is_none() && !out {
            return false;
        }
        self.out.replace(Some(out)) != Some(out)
    }

    /// Its files' names and downloads, to wait for on any thread (`wait_for`).
    fn downloads(&self) -> Vec<(String, Arc<Download>)> {
        self.taken
            .borrow()
            .iter()
            .map(|(att, download)| (att.name.clone(), download.clone()))
            .collect()
    }
}

/// Waits as long as `most` for every download: the files saved, and what to say of any
/// that failed or are not done by then (the first, by name).
fn wait_for(
    downloads: &[(String, Arc<Download>)],
    most: Duration,
) -> (Vec<PathBuf>, Option<SharedString>) {
    let until = std::time::Instant::now() + most;
    let (mut paths, mut said) = (Vec::new(), None);
    for (name, download) in downloads {
        let left = until.saturating_duration_since(std::time::Instant::now());
        match download.wait(left) {
            Some(Ok(path)) => paths.push(path),
            Some(Err(error)) => {
                said.get_or_insert_with(|| {
                    t!(
                        "reading-download-failed",
                        error = format!("{name}: {error}")
                    )
                });
            }
            None => {
                said.get_or_insert_with(|| t!("reading-drag-not-ready", name = name.clone()));
            }
        }
    }
    (paths, said)
}

impl crate::glide::Card for DraggedFile {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        _: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        let t = Theme::of(self.dark);
        let taken = self.taken.borrow();
        // One by its name; several by how many, on their kind's tile when they share one.
        let look_of = |att: &mail::Attachment| reading::file_look(&att.name, &att.mime);
        let first = taken.first().map(|(att, _)| att);
        let shared = first
            .map(look_of)
            .filter(|look| taken.iter().all(|(att, _)| look_of(att) == *look));
        let (glyph, tint) = shared.unwrap_or_else(|| reading::file_look("", ""));
        let says = match (first, taken.len()) {
            (Some(att), 1) => SharedString::from(att.name.clone()),
            (_, n) => t!("reading-files-dragged", n = n),
        };
        let look = div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .max_w(dp(280.))
            .pl(dp(6.))
            .pr(dp(12.))
            .py(dp(6.))
            .text_size(dp(13.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.text)
            .child(reading::file_tile(tint, 24.).child(icon(glyph, 13., gpui::white())))
            .child(div().min_w(dp(0.)).truncate().child(says));
        let card = crate::glide::lifted(look.into_any_element(), None, 9., pose.lift, &t);
        let Some(out) = self.out.get() else {
            return card;
        };
        if crate::system::reduces_motion() {
            return if out {
                gpui::Empty.into_any_element()
            } else {
                card
            };
        }
        let (id, from, to) = if out {
            ("drag-card-out", 1., 0.)
        } else {
            ("drag-card-in", 0., 1.)
        };
        div()
            .child(card)
            .with_animation(
                id,
                gpui::Animation::new(CARD_FADE).with_easing(gpui::ease_out_quint()),
                move |d, delta| d.opacity(from + (to - from) * delta),
            )
            .into_any_element()
    }
}

/// A dragged file's download: where it was saved, or why it was not, once it is done.
#[derive(Default)]
pub(super) struct Download {
    done: Mutex<Option<Result<PathBuf, String>>>,
    ready: Condvar,
}

impl Download {
    fn finish(&self, result: Result<PathBuf, String>) {
        *self.done.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
        self.ready.notify_all();
    }

    /// Still downloading, or downloaded to a file still there (a drop on a folder may
    /// have moved it).
    fn usable(&self) -> bool {
        match &*self.done.lock().unwrap_or_else(|e| e.into_inner()) {
            None => true,
            Some(Ok(path)) => path.is_file(),
            Some(Err(_)) => false,
        }
    }

    /// Waits as long as `most` for it to be done: `None` if it is not by then.
    fn wait(&self, most: Duration) -> Option<Result<PathBuf, String>> {
        let done = self.done.lock().unwrap_or_else(|e| e.into_inner());
        let (done, _) = self
            .ready
            .wait_timeout_while(done, most, |done| done.is_none())
            .unwrap_or_else(|e| e.into_inner());
        done.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drag_waits_for_its_download_and_no_longer() {
        let download = Arc::new(Download::default());
        assert_eq!(download.wait(Duration::from_millis(20)), None);
        let done = download.clone();
        let late = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            done.finish(Ok(PathBuf::from("/tmp/Plan.pdf")));
        });
        assert_eq!(
            download.wait(Duration::from_secs(5)),
            Some(Ok(PathBuf::from("/tmp/Plan.pdf")))
        );
        late.join().unwrap();
    }

    #[test]
    fn a_drag_takes_the_files_done_and_names_the_first_that_failed() {
        let done = |result: Result<PathBuf, String>| {
            let download = Arc::new(Download::default());
            download.finish(result);
            download
        };
        let downloads = vec![
            (
                "Plan.pdf".to_string(),
                done(Ok(PathBuf::from("/tmp/Plan.pdf"))),
            ),
            ("lost.pdf".to_string(), done(Err("gone".into()))),
            ("slow.zip".to_string(), Arc::new(Download::default())),
            (
                "photo.png".to_string(),
                done(Ok(PathBuf::from("/tmp/photo.png"))),
            ),
        ];
        let (paths, said) = wait_for(&downloads, Duration::from_millis(20));
        assert_eq!(
            paths,
            [
                PathBuf::from("/tmp/Plan.pdf"),
                PathBuf::from("/tmp/photo.png")
            ]
        );
        let said = said.expect("said");
        assert!(said.contains("lost.pdf") && said.contains("gone"), "{said}");
    }

    #[test]
    fn a_download_is_used_again_while_its_file_is_there() {
        let going = Download::default();
        assert!(going.usable());
        let dir = crate::folders::sandbox().join("drag-downloads");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Plan.pdf");
        std::fs::write(&file, b"pdf").unwrap();
        let done = Download::default();
        done.finish(Ok(file.clone()));
        assert!(done.usable());
        // Moved out by a drop on a folder.
        std::fs::remove_file(&file).unwrap();
        assert!(!done.usable());
        let failed = Download::default();
        failed.finish(Err("offline".into()));
        assert!(!failed.usable());
    }
}

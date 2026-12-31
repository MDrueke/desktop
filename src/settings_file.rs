//! The settings as a file someone edits (Settings › General › Backup): `preferences.json`,
//! beside the app's own files, once they ask for it. It holds what a backup does
//! (`settings_backup`) but for what is an account's or may name someone or a server
//! (`LEFT_OUT`), which is not read from it either. Its quick actions name the folders and
//! labels they use. Someone who keeps their configuration files together can put a link in
//! its place.
//!
//! What it says is put in effect as a backup is, with the same checks: when Nimbra opens,
//! and when a window of its comes to the front, back from the editor. What changes in
//! Settings is written to it when that window is left, and on quitting. A file that can't be
//! read as JSON is said, and left as it is until it can. One that can't be written is said
//! too, and what changed stays in effect here.

use super::*;
use nimbra_core::backup::{self, Backup};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// The file as this app last knew it.
#[derive(Default)]
pub(super) struct SettingsFile {
    /// `None` with no file, or one that can't be read, which nothing is written to.
    known: Option<Known>,
    /// The last bytes that could not be read, said once.
    broken: Option<Vec<u8>>,
    /// What is being written now. Nothing is read meanwhile: what is there may be from
    /// before it.
    writing: Option<Vec<u8>>,
    /// To be read once that is done.
    read_after: bool,
    /// The writes begun: a read that one began during is done again.
    writes: u64,
    /// A write that failed was said: the next ones are not, until one succeeds.
    said_unsaved: bool,
}

impl SettingsFile {
    /// There is no file.
    fn forget(&mut self) {
        self.known = None;
        self.broken = None;
    }
}

struct Known {
    /// What it holds, as it is and as read.
    bytes: Vec<u8>,
    said: Value,
    /// The settings once it was in effect: what differs from them since goes in the file.
    settings: Value,
}

/// What of a backup the file never holds, and is passed over in one that has it: what is an
/// account's, and what may name someone or a server.
const LEFT_OUT: [&[&str]; 10] = [
    &["accounts"],
    &["spaces"],
    &["templates"],
    // The senders whose pictures load.
    &["preferences", "images_from"],
    // The sections folded, by account and label.
    &["preferences", "collapsed"],
    &["preferences", "sidebar_order", "labels:every"],
    &["app", "notes"],
    &["app", "color_rules"],
    &["app", "smart_mailboxes"],
    &["app", "ai", "custom_base"],
];

fn leave_out(settings: &mut Value) {
    for path in LEFT_OUT {
        let Some((last, parts)) = path.split_last() else {
            continue;
        };
        let part = parts
            .iter()
            .try_fold(&mut *settings, |at, name| at.get_mut(*name));
        if let Some(Value::Object(part)) = part {
            part.remove(*last);
        }
    }
}

pub(super) fn path() -> Option<PathBuf> {
    crate::window_frame::kept()
        .then(|| crate::folders::data_file("preferences.json"))
        .flatten()
}

/// Blocking: call it off the main thread, but to quit. Through a link, to what it is of.
fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let real = match std::fs::canonicalize(path) {
        Ok(real) => real,
        // A link to a file that isn't there: a file in its place would undo the link.
        Err(error) if path.is_symlink() => return Err(error),
        Err(_) => path.to_path_buf(),
    };
    crate::folders::write_whole(&real, bytes)
}

/// Writes `bytes` over one of `known`: whether it did. Not when the file was edited since
/// (or is gone): that is read next, and wins.
fn write_over(path: &Path, known: &[Vec<u8>], bytes: &[u8]) -> std::io::Result<bool> {
    // One at a time: quitting may write while another write is under way.
    static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = WRITING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match std::fs::read(path) {
        Ok(there) if known.contains(&there) => write(path, bytes).map(|()| true),
        Ok(_) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn text(settings: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(settings).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// The settings that are a list of names each with its own: the file's in place of all.
const WHOLE: [&str; 1] = ["shortcuts"];

/// Puts in `mine` what `file` says, one setting at a time: one it does not have stays.
fn take_in(mine: &mut Value, file: &Value) {
    let (Some(into), Some(from)) = (mine.as_object_mut(), file.as_object()) else {
        mine.clone_from(file);
        return;
    };
    for (name, value) in from {
        match into.get_mut(name) {
            Some(setting) if value.is_object() && !WHOLE.contains(&name.as_str()) => {
                take_in(setting, value);
            }
            _ => drop(into.insert(name.clone(), value.clone())),
        }
    }
}

/// Puts in `file` what changed from `before` to `now`, and leaves the rest as written.
fn put_changes(file: &mut Value, before: &Value, now: &Value) {
    let (Some(before), Some(now)) = (before.as_object(), now.as_object()) else {
        file.clone_from(now);
        return;
    };
    if !file.is_object() {
        *file = Value::Object(Map::new());
    }
    let Some(file) = file.as_object_mut() else {
        return;
    };
    for (name, value) in now {
        match before.get(name) {
            Some(was) if was == value => {}
            Some(was) => put_changes(file.entry(name).or_insert(Value::Null), was, value),
            None => drop(file.insert(name.clone(), value.clone())),
        }
    }
    for name in before.keys().filter(|name| !now.contains_key(*name)) {
        file.remove(name);
    }
}

/// Keeps in `wanted` only the settings that differ from `mine`: putting the others in effect
/// again would do more than nothing (a save folder on an unplugged drive is given up).
pub(super) fn keep_changes(wanted: &mut Value, mine: &Value) {
    for part in ["preferences", "app"] {
        if let (Some(Value::Object(wanted)), Some(mine)) = (wanted.get_mut(part), mine.get(part)) {
            wanted.retain(|name, value| mine.get(name) != Some(value));
        }
    }
}

impl Nimbra {
    /// The settings that are no one account's, with what the file leaves out.
    fn settings_whole(&self) -> Option<Value> {
        serde_json::from_slice(&self.preferences_file().ok()?).ok()
    }

    /// The settings as the file has them.
    pub(super) fn settings_as_file(&self) -> Option<Value> {
        let mut all = self.settings_whole()?;
        leave_out(&mut all);
        Some(all)
    }

    /// The settings as the file would have them with `backup` in place.
    pub(super) fn settings_file_with(&self, backup: &Backup) -> Option<Value> {
        let bytes = self.preferences_file_with(backup).ok()?;
        let mut all: Value = serde_json::from_slice(&bytes).ok()?;
        leave_out(&mut all);
        Some(all)
    }

    /// Reads the file if it is there, and puts what changed in it in effect.
    pub(super) fn read_settings_file(&mut self, cx: &mut Context<Self>) {
        // Most people have none: nothing is started for them.
        match path().filter(|path| path.exists()) {
            Some(path) => self.read_settings_file_at(path, cx),
            None => self.settings_file.forget(),
        }
    }

    fn read_settings_file_at(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.settings_file.writing.is_some() {
            self.settings_file.read_after = true;
            return;
        }
        let writes = self.settings_file.writes;
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn({
                    let path = path.clone();
                    async move {
                        if std::fs::metadata(&path)?.len() > backup::MAX_BYTES as u64 {
                            return Err(std::io::ErrorKind::FileTooLarge.into());
                        }
                        std::fs::read(&path)
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                // A write began since: this may be the file from before it.
                if this.settings_file.writes != writes {
                    this.read_settings_file_at(path, cx);
                    return;
                }
                match read {
                    Ok(bytes) => this.take_settings_file(bytes, cx),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        this.settings_file.forget();
                    }
                    // Held by another program, say: read the next time.
                    Err(_) => {}
                }
            })
            .ok();
        })
        .detach();
    }

    fn take_settings_file(&mut self, bytes: Vec<u8>, cx: &mut Context<Self>) {
        let known = self.settings_file.known.as_ref().map(|known| &known.bytes);
        if known == Some(&bytes) || self.settings_file.broken.as_ref() == Some(&bytes) {
            return;
        }
        let said = match serde_json::from_slice::<Value>(&bytes) {
            Ok(file) if file.is_object() => file,
            other => {
                let why = other.err().map_or_else(
                    || t!("settings-file-not-an-object").to_string(),
                    |error| error.to_string(),
                );
                self.settings_file.known = None;
                self.settings_file.broken = Some(bytes);
                self.say_failure(t!("settings-file-not-read", error = why));
                cx.notify();
                return;
            }
        };
        let Some(mine) = self.settings_whole() else {
            return;
        };
        let mut file = said.clone();
        leave_out(&mut file);
        let mut wanted = mine.clone();
        for part in ["preferences", "app"] {
            if let (Some(into), Some(from)) = (wanted.get_mut(part), file.get(part)) {
                take_in(into, from);
            }
        }
        if wanted != mine {
            keep_changes(&mut wanted, &mine);
            if let Ok(backup) = Backup::read(&text(&wanted)) {
                self.import_backup(&backup, cx);
            }
        }
        self.settings_file.broken = None;
        self.settings_file.known = self.settings_as_file().map(|settings| Known {
            bytes,
            said,
            settings,
        });
    }

    /// The file with what changed in Settings since: `None` with no file, or nothing new.
    fn settings_file_due(&self) -> Option<Known> {
        let known = self.settings_file.known.as_ref()?;
        let settings = self.settings_as_file()?;
        if settings == known.settings {
            return None;
        }
        let mut said = known.said.clone();
        put_changes(&mut said, &known.settings, &settings);
        Some(Known {
            bytes: text(&said),
            said,
            settings,
        })
    }

    /// Writes to the file what changed in Settings.
    pub(super) fn write_settings_file(&mut self, quitting: bool, cx: &mut Context<Self>) {
        if let Some(path) = path() {
            self.write_settings_file_at(path, quitting, cx);
        }
    }

    fn write_settings_file_at(&mut self, path: PathBuf, quitting: bool, cx: &mut Context<Self>) {
        let file = &self.settings_file;
        // What changed since that one began goes with the next.
        if file.writing.is_some() && !quitting {
            return;
        }
        let Some(due) = self.settings_file_due() else {
            return;
        };
        // On quitting, what is being written may be there already.
        let before = (file.known.iter().map(|known| known.bytes.clone()))
            .chain(file.writing.clone())
            .collect::<Vec<_>>();
        if quitting {
            if let Err(error) = write_over(&path, &before, &due.bytes) {
                eprintln!("nimbra: could not save the settings file ({error})");
            }
            return;
        }
        let bytes = due.bytes.clone();
        self.settings_file.writing = Some(bytes.clone());
        self.settings_file.writes += 1;
        cx.spawn(async move |this, cx| {
            let written = cx
                .background_executor()
                .spawn({
                    let path = path.clone();
                    async move { write_over(&path, &before, &bytes) }
                })
                .await;
            this.update(cx, |this, cx| {
                let file = &mut this.settings_file;
                file.writing = None;
                match written {
                    Ok(true) => {
                        file.known = Some(due);
                        file.said_unsaved = false;
                    }
                    Ok(false) => {}
                    // The file is still known as it was: what changed here is not undone by
                    // it, and is written the next time.
                    Err(error) => {
                        if !std::mem::replace(&mut file.said_unsaved, true) {
                            this.tell_failure(t!(
                                "settings-file-not-saved",
                                error = error.to_string()
                            ));
                            cx.notify();
                        }
                    }
                }
                if std::mem::take(&mut this.settings_file.read_after) {
                    this.read_settings_file_at(path, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Settings › General: opens the file in the editor the system has for it, made first
    /// when there is none.
    pub(super) fn open_settings_file(&mut self, cx: &mut Context<Self>) {
        let (Some(path), Some(mine)) = (path(), self.settings_as_file()) else {
            return;
        };
        let now = text(&mine);
        cx.spawn(async move |this, cx| {
            let made = cx
                .background_executor()
                .spawn({
                    let (path, now) = (path.clone(), now.clone());
                    async move {
                        match path.exists() {
                            true => Ok(false),
                            false => write(&path, &now).map(|()| true),
                        }
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                match made {
                    Ok(made) => {
                        if made {
                            this.settings_file.broken = None;
                            this.settings_file.known = Some(Known {
                                bytes: now,
                                said: mine.clone(),
                                settings: mine,
                            });
                        }
                        cx.open_with_system(&path);
                    }
                    Err(error) => {
                        this.say_failure(t!("settings-file-not-made", error = error.to_string()))
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{OneApp, launched_with};
    use super::*;

    fn launched(
        app: &mut gpui::TestAppContext,
    ) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
        (one, nimbra, cx)
    }

    /// A folder of the test's own, gone once dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir = std::env::temp_dir().join(format!("nsettings-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }

    /// A settings file with `bytes`, read by the app.
    fn with_file(dir: &TempDir, bytes: &[u8], nimbra: &Entity<Nimbra>, cx: &mut App) -> PathBuf {
        let path = dir.0.join("preferences.json");
        std::fs::write(&path, bytes).unwrap();
        nimbra.update(cx, |n, cx| n.take_settings_file(bytes.to_vec(), cx));
        path
    }

    const UNDO_20: &[u8] = br#"{"preferences": {"undo_send": 20}}"#;

    #[test]
    fn it_holds_the_settings_and_nothing_of_the_accounts() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let file = nimbra.read_with(cx, |n, _| n.settings_as_file()).unwrap();
        assert!(file["preferences"]["undo_send"].is_number());
        assert_eq!(file["app"]["list"]["density"], "default");
        for path in LEFT_OUT {
            let at = path.iter().try_fold(&file, |at, name| at.get(*name));
            assert!(at.is_none(), "{path:?}");
        }
        assert!(!file.to_string().contains("me@example.com"));
    }

    #[test]
    fn who_and_what_it_leaves_out_stay_as_they_are_when_it_is_edited() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        cx.run_until_parked();
        let smart: crate::smart_mailboxes::SmartMailbox = serde_json::from_value(
            serde_json::json!({"id": "s1", "name": "Zoe", "any": true, "conditions": []}),
        )
        .unwrap();
        assert!(crate::smart_mailboxes::change(
            |list| *list = vec![smart.clone()]
        ));
        crate::ai::settings::change(|ai| ai.custom_base = "https://zoe.example/v1".into());
        let id = nimbra.update(cx, |n, _| {
            let id = n.settings.accounts[0].id.clone();
            n.settings.images_from = vec!["zoe@example.com".into()];
            n.settings.collapsed = vec![format!("labels:{id}")];
            let order = vec!["zoe".to_string()];
            n.settings
                .sidebar_order
                .insert("labels:every".into(), order);
            id
        });
        let file = nimbra.read_with(cx, |n, _| n.settings_as_file()).unwrap();
        let written = file.to_string().to_lowercase();
        // Written in it by hand, they are passed over.
        let edited = br#"{"preferences": {"undo_send": 20, "images_from": [], "collapsed": [],
                "sidebar_order": {"mailbox": ["sent", "drafts"], "labels:every": []}},
            "app": {"smart_mailboxes": [], "notes": {}, "color_rules": [],
                "ai": {"limit": 20000, "custom_base": "https://other.example/v1"}}}"#;
        nimbra.update(cx, |n, cx| n.take_settings_file(edited.to_vec(), cx));
        cx.run_until_parked();
        let ai = crate::ai::settings::load();
        let mailboxes = crate::smart_mailboxes::for_backup();
        // The run's, not this test's own: as they were for the next one.
        crate::smart_mailboxes::change(Vec::clear);
        crate::ai::settings::change(|ai| *ai = Default::default());

        assert!(!written.contains("zoe"), "{written}");
        assert!(!written.contains(&id.to_lowercase()), "{written}");
        assert_eq!(mailboxes, Some(vec![smart]));
        assert_eq!(ai.limit, 20_000, "what else is in that part is read");
        assert_eq!(ai.custom_base, "https://zoe.example/v1");
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.settings.undo_send, 20);
            assert_eq!(n.settings.images_from, ["zoe@example.com"]);
            assert_eq!(n.settings.collapsed, [format!("labels:{id}")]);
            assert_eq!(n.settings.sidebar_order["mailbox"], ["sent", "drafts"]);
            assert_eq!(n.settings.sidebar_order["labels:every"], ["zoe"]);
        });
    }

    #[test]
    fn quick_actions_edited_and_added_in_it_are_there_at_once() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let file_it: crate::quick_actions::QuickAction = serde_json::from_value(
            serde_json::json!({"id": "q1", "name": "File", "add_tags": ["Receipts"]}),
        )
        .unwrap();
        crate::quick_actions::set_current(vec![file_it.clone()]);
        let mut file = nimbra.read_with(cx, |n, _| n.settings_as_file()).unwrap();
        let held = file["app"]["quick_actions"].clone();
        file["app"]["quick_actions"] = serde_json::json!([
            {"id": "q1", "name": "File", "add_tags": ["Bills"]},
            {"id": "q2", "name": "Star", "key": "ctrl-alt-9", "star": true},
        ]);
        nimbra.update(cx, |n, cx| n.take_settings_file(text(&file), cx));
        cx.run_until_parked();
        let now = crate::quick_actions::current();
        let key = cx.update(|_, cx| {
            let keys = gpui::Keystroke::parse("ctrl-alt-9").unwrap();
            let bound = cx.key_bindings();
            let bound = bound.borrow();
            bound.bindings().any(|binding| {
                let runs = binding.action().as_any();
                let runs = runs.downcast_ref::<crate::quick_actions::RunQuickAction>();
                runs.is_some_and(|run| run.0 == "q2")
                    && binding.match_keystrokes(std::slice::from_ref(&keys)) == Some(false)
            })
        });
        // The run's, not this test's own: none for the next one.
        crate::quick_actions::set_current(Vec::new());
        cx.update(|_, cx| crate::apply_shortcuts(cx));

        assert_eq!(held, serde_json::to_value([&file_it]).unwrap());
        assert_eq!(now.len(), 2);
        assert_eq!(now[0].add_tags, ["Bills"]);
        assert_eq!((now[1].name.as_str(), now[1].star), ("Star", Some(true)));
        assert!(key, "its key runs it");
    }

    #[test]
    fn an_edit_puts_only_what_it_changed_in_effect() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        // On a drive that is not plugged in.
        let folder = PathBuf::from("/nowhere/nimbra-settings-file-test");
        nimbra.update(cx, |n, cx| {
            n.save_to.folder = Some(folder.clone());
            // A size only the app has: the engine's stop at 175%.
            n.settings.interface_zoom = 200;
            n.take_settings_file(UNDO_20.to_vec(), cx);
        });
        cx.run_until_parked();
        let zoom = nimbra.update(cx, |n, cx| {
            let zoom = n.settings.interface_zoom;
            n.set_interface_zoom(100, cx);
            zoom
        });
        assert_eq!(zoom, 200);
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.settings.undo_send, 20);
            assert_eq!(n.save_to.folder, Some(folder));
        });
    }

    #[test]
    fn an_edited_language_is_spoken_at_once() {
        use crate::i18n::Language;
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let edited = br#"{"preferences": {"language": "de"}}"#;
        nimbra.update(cx, |n, cx| n.take_settings_file(edited.to_vec(), cx));
        let spoken = crate::i18n::language();
        crate::i18n::set(Language::English);
        assert_eq!(spoken, Language::German);
        let kept = nimbra.read_with(cx, |n, _| n.settings.language.clone());
        assert_eq!(kept.as_deref(), Some("de"));
    }

    #[test]
    fn a_write_that_fails_undoes_nothing_and_is_said_once() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let dir = TempDir::new("unsaved");
        let path = cx.update(|_, cx| with_file(&dir, UNDO_20, &nimbra, cx));
        // A folder where the new file is first put: nothing can be written.
        let in_the_way = dir.0.join("preferences.json.partial");
        std::fs::create_dir(&in_the_way).unwrap();
        let mut said = Vec::new();
        for _ in 0..2 {
            nimbra.update(cx, |n, cx| {
                n.failures.clear();
                n.settings.undo_send = 10;
                n.write_settings_file_at(path.clone(), false, cx);
            });
            cx.run_until_parked();
            // Back in the window.
            nimbra.update(cx, |n, cx| n.read_settings_file_at(path.clone(), cx));
            cx.run_until_parked();
            said.push(nimbra.read_with(cx, |n, _| {
                assert_eq!(n.settings.undo_send, 10);
                n.failures.len()
            }));
        }
        assert_eq!(said, [1, 0]);
        assert_eq!(std::fs::read(&path).unwrap(), UNDO_20);
        // Written once it can be.
        std::fs::remove_dir(&in_the_way).unwrap();
        nimbra.update(cx, |n, cx| {
            n.write_settings_file_at(path.clone(), false, cx)
        });
        cx.run_until_parked();
        let there: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(there["preferences"]["undo_send"], 10);
    }

    #[test]
    fn a_read_beside_a_write_undoes_nothing() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let dir = TempDir::new("beside");
        let path = cx.update(|_, cx| with_file(&dir, UNDO_20, &nimbra, cx));
        for (undo_send, read_first) in [(10, true), (5, false)] {
            nimbra.update(cx, |n, cx| {
                if read_first {
                    n.read_settings_file_at(path.clone(), cx);
                }
                n.settings.undo_send = undo_send;
                n.write_settings_file_at(path.clone(), false, cx);
                if !read_first {
                    n.read_settings_file_at(path.clone(), cx);
                    assert!(n.settings_file.read_after, "once it is written");
                }
            });
            cx.run_until_parked();
            nimbra.read_with(cx, |n, _| {
                assert_eq!(n.settings.undo_send, undo_send);
                assert!(!n.settings_file.read_after);
            });
            let there: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            assert_eq!(there["preferences"]["undo_send"], undo_send);
        }
    }

    #[test]
    fn an_edit_not_read_yet_wins_over_a_change_in_settings() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let dir = TempDir::new("edited");
        let path = cx.update(|_, cx| with_file(&dir, UNDO_20, &nimbra, cx));
        let edited = br#"{"preferences": {"undo_send": 15}}"#;
        std::fs::write(&path, edited).unwrap();
        nimbra.update(cx, |n, cx| {
            n.settings.undo_send = 10;
            n.write_settings_file_at(path.clone(), false, cx);
        });
        cx.run_until_parked();
        assert_eq!(std::fs::read(&path).unwrap(), edited);
        nimbra.update(cx, |n, cx| n.read_settings_file_at(path.clone(), cx));
        cx.run_until_parked();
        assert_eq!(nimbra.read_with(cx, |n, _| n.settings.undo_send), 15);
    }

    #[test]
    fn what_is_edited_is_put_in_effect_and_the_rest_stays() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let (images, notes, accounts) = nimbra.update(cx, |n, _| {
            n.look.hide_row_notes = !n.look.hide_row_notes;
            let accounts = n.settings.accounts.len();
            (n.settings.load_images, n.look.hide_row_notes, accounts)
        });
        let edited = br#"{"preferences": {"undo_send": 20, "nothing": 1},
            "app": {"list": {"density": "compact"}}}"#;
        nimbra.update(cx, |n, cx| n.take_settings_file(edited.to_vec(), cx));
        cx.run_until_parked();
        nimbra.update(cx, |n, _| {
            assert_eq!(n.settings.undo_send, 20);
            assert_eq!(n.look.density, crate::list_look::Density::Compact);
            assert_eq!(n.settings.load_images, images);
            assert_eq!(n.settings.accounts.len(), accounts);
            assert_eq!(
                n.look.hide_row_notes, notes,
                "in the same part, and not in the file"
            );
            // Not written over until something changes here.
            assert!(n.settings_file_due().is_none());
            n.settings.undo_send = 10;
            let due = n.settings_file_due().unwrap();
            let now: Value = serde_json::from_slice(&due.bytes).unwrap();
            assert_eq!(now["preferences"]["undo_send"], 10);
            // As it was written but for that: what it never held is not added.
            assert_eq!(now["preferences"]["nothing"], 1);
            assert_eq!(
                now["app"]["list"],
                serde_json::json!({"density": "compact"})
            );
        });
    }

    #[test]
    fn a_file_that_is_not_json_is_said_and_never_written_over() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| {
            let before = n.settings.undo_send;
            n.take_settings_file(b"{\"preferences\": {".to_vec(), cx);
            assert!(n.notice.is_some());
            assert_eq!(n.settings.undo_send, before);
            n.settings.undo_send = 7;
            assert!(n.settings_file_due().is_none());
        });
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_its_place_stays_one() {
        let dir = TempDir::new("link");
        let (real, link) = (dir.0.join("mine.json"), dir.0.join("preferences.json"));
        std::os::unix::fs::symlink(&real, &link).unwrap();
        // To a file that is not there (yet): said, and no file put in its place.
        assert!(write(&link, b"{}").is_err());
        assert!(link.is_symlink());
        std::fs::write(&real, b"{}").unwrap();
        write(&link, b"{\"a\":1}").unwrap();
        assert!(link.is_symlink());
        assert_eq!(std::fs::read(&real).unwrap(), b"{\"a\":1}");
    }
}

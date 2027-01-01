//! Settings › General › Backup: everything set up in Nimbra, exported to one file and
//! imported from it (`nimbra_core::backup`). The engine keeps the settings and checks a
//! file to import; the desktop app adds what only it keeps under `app` (`AppPart`), and
//! checks those itself.
//!
//! Every setting someone can change in Settings goes in the file, the colour rules too (they
//! hold addresses and subject words, which the line under the buttons says). Left out on
//! purpose: what assistants may do (a file must never grant access to mail), Apple Contacts
//! (each Mac's own permission), Gatekeeper (it holds mail back from the moment it is turned
//! on, and is kept with each account's mail, as blocked senders are), Reply later (transient
//! per-conversation state kept locally on this computer), and state that is no
//! setting (where windows sit, what was seen).

use super::*;
use crate::store::Store;
use gpui::Role;
use nimbra_core::backup::{self, Backup, FilterPlan, Plan};
use nimbra_core::filters::{self, Filter};

/// A file picked to import, read and checked, waiting for the dialog's answer.
pub(super) struct Import {
    backup: Backup,
    plan: Plan,
    /// The file's name, as the dialog quotes it.
    name: String,
}

const SHORTCUTS: &str = "shortcuts";
const QUICK_ACTIONS: &str = "quick_actions";
const SWIPES: &str = "swipes";
const SIDEBAR: &str = "sidebar";
const APP_ICON: &str = "app_icon";
const LIST: &str = "list";
const CONVERSATIONS: &str = "conversations";
const SCROLLBARS: &str = "scrollbars";
const TRAY: &str = "tray";
const SAVING: &str = "saving";
const AI: &str = "ai";
const NOTES: &str = "notes";
const COLOR_RULES: &str = "color_rules";
const SMART_MAILBOXES: &str = "smart_mailboxes";
const DISPLAY: &str = "display";

/// The stores the accounts' filters are kept in (`Nimbra::filter_stores`).
struct FilterStores {
    open: HashMap<String, Arc<Store>>,
    /// The sample mail: no store of a real account is opened.
    only_open: bool,
}

impl FilterStores {
    /// An account's store: the one open, or opened now (an account signed out or off).
    /// Blocking: may wait on the keychain.
    fn store(&self, id: &str) -> Option<Arc<Store>> {
        if let Some(store) = self.open.get(id) {
            return Some(store.clone());
        }
        if self.only_open {
            return None;
        }
        Store::open_quietly(id).ok().map(Arc::new)
    }

    /// The filters of `accounts` (id, address) by id, and the addresses of those whose
    /// store could not be opened. Blocking, as `store`.
    fn read(&self, accounts: &[(String, String)]) -> (HashMap<String, Vec<Filter>>, Vec<String>) {
        let mut all = HashMap::new();
        let mut unread = Vec::new();
        for (id, email) in accounts {
            match self.store(id) {
                Some(store) => drop(all.insert(id.clone(), filters::list(&store))),
                None if self.only_open => {}
                None => unread.push(email.clone()),
            }
        }
        (all, unread)
    }
}

impl Nimbra {
    /// The accounts' stores, for their filters: those open, and the way to the others.
    fn filter_stores(&self) -> FilterStores {
        FilterStores {
            open: self
                .settings
                .accounts
                .iter()
                .filter_map(|a| Some((a.id.clone(), self.store_of(&a.id)?)))
                .collect(),
            only_open: self.is_demo(),
        }
    }

    /// This Mac's backup file, as bytes, with each account's `filters` by its id
    /// (`FilterStores::read`).
    pub(in crate::app) fn backup_file(
        &self,
        filters: &HashMap<String, Vec<Filter>>,
    ) -> anyhow::Result<Vec<u8>> {
        let app = app_values(&self.app_part_now())?;
        backup::export_with(&self.settings, app, |id| {
            filters.get(id).cloned().unwrap_or_default()
        })
    }

    /// The app's part of the settings, as they are.
    fn app_part_now(&self) -> AppPart {
        AppPart {
            shortcuts: Some(crate::shortcuts::current()),
            quick_actions: Some(crate::quick_actions::current()),
            swipes: Some(self.swipes),
            sidebar: Some(self.sidebar_prefs),
            icon: Some(crate::app_icon::current().to_string()),
            list: Some(self.look),
            conversations: Some(self.settings.conversations),
            scrollbars: Some(crate::scrollbars::ScrollbarPrefs {
                shown: crate::scrollbars::shown(),
            }),
            tray: Some(crate::tray::for_backup()),
            saving: Some(self.save_to.clone()),
            ai: Some(crate::ai::settings::load().for_backup()),
            notes: crate::notes::read(|notes| notes.for_backup(note_accounts(&self.settings))),
            color_rules: crate::color_rules_kept::read(Clone::clone),
            smart_mailboxes: crate::smart_mailboxes::for_backup(),
            display: Some(DisplayPart {
                prefs: crate::display_prefs::current(),
                interface_size: Some(crate::ui::interface_size(self.settings.interface_zoom)),
            }),
        }
    }

    /// The settings that are no one account's, as a backup's bytes: what the settings file
    /// holds, and what it leaves out of them (`settings_file::LEFT_OUT`).
    pub(in crate::app) fn preferences_file(&self) -> anyhow::Result<Vec<u8>> {
        preferences_of(self.settings.clone(), self.app_part_now())
    }

    /// `preferences_file` as it would be with `backup` in place: what of it can't be read is
    /// not there, or is as it was.
    pub(in crate::app) fn preferences_file_with(&self, backup: &Backup) -> anyhow::Result<Vec<u8>> {
        let mut settings = self.settings.clone();
        backup.apply(&mut settings);
        preferences_of(settings, app_part(&backup.app))
    }

    /// Puts a backup in place, and in effect at once.
    pub(in crate::app) fn import_backup(&mut self, backup: &Backup, cx: &mut Context<Self>) {
        // An empty Space shown before: given accounts, it opens on them.
        let away = self.shown_away();
        let mut next = self.settings.clone();
        backup.apply(&mut next);
        // The engine brings the size here to its own steps too, when the file has none.
        if backup.preferences.interface_zoom.is_none() {
            next.interface_zoom = self.settings.interface_zoom;
        }
        // Those that do more than keep a value go through their own setters first.
        if next.language != self.settings.language {
            self.set_language(next.language.clone(), cx);
        }
        self.set_theme(next.theme, cx);
        self.replace_colors(next.theme_colors, next.custom_colors.clone(), cx);
        self.set_interface_zoom(next.interface_zoom, cx);
        self.set_text_size(next.reader_text, cx);
        self.set_avatar_sources(next.avatar_sources.clone(), cx);
        // Accounts whose folders for Archive and the rest, or shared mailboxes, the file
        // changed: their connections read them from the settings.
        let rebuilt: Vec<String> = next
            .accounts
            .iter()
            .filter(|a| {
                self.settings.accounts.iter().any(|was| {
                    was.id == a.id
                        && (was.mailboxes != a.mailboxes
                            || was.shared_mailboxes != a.shared_mailboxes)
                })
            })
            .map(|a| a.id.clone())
            .collect();
        let hides = next.sidebar_auto_hide;
        // Changed by the file: hidden or back at once, not from the next launch.
        let slides = hides != self.settings.sidebar_auto_hide && hides == self.sidebar_open;
        let before = std::mem::replace(&mut self.settings, next);
        if slides {
            self.slide_sidebar(cx);
        }
        self.save_settings(cx);
        // Each account's window, the backup's for those without one of their own.
        self.apply_keep_mail(cx);
        // Accounts the file added are signed out. With none shown before (a new computer),
        // the default one comes up, on its Sign in.
        if let Some(id) = account_to_open(&self.settings, &self.account_id).map(str::to_string) {
            self.reset_account(id, cx);
            self.connect(false, cx);
        }
        for id in rebuilt {
            self.reconnect(&id, cx);
        }
        self.categories_changed(&before, cx);
        // The file's Spaces, when it had some: the switcher, sidebar and keys at once.
        self.spaces_imported(away, cx);
        // The Mac app's own part, each checked as its own file is when read.
        let part = app_part(&backup.app);
        // Before the shortcuts, which bind the keys of both.
        if let Some(actions) = part.quick_actions {
            crate::quick_actions::set_current(actions);
            cx.background_spawn(async { crate::quick_actions::save() })
                .detach();
            crate::apply_shortcuts(cx);
        }
        if let Some(overrides) = part.shortcuts {
            crate::shortcuts::set_current(overrides);
            cx.background_spawn(async { crate::shortcuts::save() })
                .detach();
            crate::apply_shortcuts(cx);
            // Bound again with the rest: the Space keys only while there are Spaces.
            super::spaces::sync_space_keys(self.spaces_shown(), cx);
        }
        if let Some(swipes) = part.swipes {
            self.set_swipes(swipes, cx);
        }
        if let Some(prefs) = part.sidebar {
            self.set_sidebar_prefs(prefs, cx);
        }
        if let Some(icon) = part.icon {
            crate::app_icon::choose(&icon);
        }
        if let Some(look) = part.list {
            self.set_look(look, cx);
        }
        // Lists the mailbox again when it changes.
        if let Some(on) = part.conversations {
            self.set_conversations(on, cx);
        }
        if let Some(prefs) = part.scrollbars {
            crate::scrollbars::set_shown(prefs.shown);
        }
        if let Some(prefs) = part.tray {
            crate::tray::import(prefs);
        }
        if let Some(to) = part.saving {
            self.set_save_to(to.here(), cx);
        }
        if let Some(ai) = part.ai {
            crate::ai::settings::change(|here| *here = ai.restored_over(here));
        }
        if let Some(notes) = part.notes {
            crate::notes::restore(notes.by_ids(note_accounts(&self.settings)));
        }
        if let Some(rules) = part.color_rules {
            crate::color_rules_kept::restore(rules);
        }
        if let Some(mailboxes) = part.smart_mailboxes {
            crate::smart_mailboxes::change(|list| *list = mailboxes);
        }
        if let Some(display) = part.display {
            // The engine keeps interface sizes to its own steps (175% at most): the app's
            // own part has the size as it was picked.
            if let Some(size) = display.interface_size {
                self.set_interface_zoom(size, cx);
            }
            self.set_display_prefs(display.prefs, cx);
        }
        // The Dock's and the menu bar's counts, with what they count, as the file has them.
        self.badge_changed(cx);
        cx.refresh_windows();
        cx.notify();
    }
}

impl SettingsWindow {
    /// The Backup group: Export… and Import…, and what the last one did.
    pub(super) fn backup_settings(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let detail = self
            .backup_note
            .clone()
            .unwrap_or_else(|| t!("settings-backup-detail"));
        let title = setting!(
            General,
            "backup",
            "settings-backup-title",
            "settings-backup-detail",
            target_id = |_| "backup-export".into()
        )
        .label();
        let buttons = div()
            // The two buttons, named for a screen reader by their row, with what the last
            // one did (or what a backup is) as its description.
            .id("backup-buttons")
            .role(Role::Group)
            .aria_label(title.clone())
            .aria_description(detail.clone())
            .flex()
            .gap(dp(8.))
            .child(
                button(
                    t,
                    ButtonKind::Secondary,
                    &setting!(
                        General,
                        "backup-export",
                        "settings-backup-export",
                        keywords = ["backup"]
                    )
                    .label(),
                    None,
                )
                .id("backup-export")
                .a11y_button(t!("settings-backup-export"))
                .stop(self.stops.get("backup-export", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.export_settings(cx))),
            )
            .child(
                button(
                    t,
                    ButtonKind::Secondary,
                    &setting!(
                        General,
                        "backup-import",
                        "settings-backup-import",
                        keywords = ["backup", "restore"]
                    )
                    .label(),
                    None,
                )
                .id("backup-import")
                .a11y_button(t!("settings-backup-import"))
                .stop(self.stops.get("backup-import", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.pick_import(cx))),
            )
            // What the last export or import did, said as it happens: drawn as the row's
            // explanation, this takes no room.
            .when_some(self.backup_note.clone(), |d, note| {
                // Out of the row's flow (no gap beside the buttons), and no size.
                d.child(
                    div()
                        .id("backup-note")
                        .role(Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(note)
                        .absolute()
                        .size_0(),
                )
            });
        let file = self.setting_row(
            t,
            setting!(
                General,
                "settings-file",
                "settings-file-title",
                "settings-file-detail",
                keywords = ["json", "preferences", "edit", "dotfiles", "configuration"]
            ),
            |id| {
                button(t, ButtonKind::Secondary, &t!("settings-file-open"), None)
                    .id(id)
                    .a11y_button(t!("settings-file-open"))
                    .stop(self.stops.get(id, cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.owner.update(cx, |n, cx| n.open_settings_file(cx));
                    }))
            },
        );
        group(
            t,
            Some(&t!("settings-backup")),
            vec![stacked_row(t, &title, &detail, buttons), file],
        )
    }

    fn note(&mut self, note: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.backup_note = Some(note.into());
        cx.notify();
    }

    /// Export…: the accounts' filters read, then the system's Save dialog, then the file.
    fn export_settings(&mut self, cx: &mut Context<Self>) {
        let owner = self.owner.read(cx);
        let stores = owner.filter_stores();
        let accounts: Vec<(String, String)> = owner
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.email.clone()))
            .collect();
        cx.spawn(async move |this, cx| {
            let (filters, unread) = cx
                .background_executor()
                .spawn(async move { stores.read(&accounts) })
                .await;
            this.update(cx, |this, cx| this.export_with(&filters, unread, cx))
                .ok();
        })
        .detach();
    }

    /// The Save dialog and the file, with the accounts' `filters`; those of `unread` could
    /// not be read, which is said.
    fn export_with(
        &mut self,
        filters: &HashMap<String, Vec<Filter>>,
        unread: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let bytes = match self.owner.read(cx).backup_file(filters) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.note(
                    t!("settings-backup-not-made", error = error.to_string()),
                    cx,
                );
                return;
            }
        };
        let dir = crate::folders::downloads()
            .or_else(|| std::env::var_os("HOME").map(std::path::PathBuf::from))
            .unwrap_or_default();
        let asked = cx.prompt_for_new_path(&dir, Some(backup::FILE_NAME));
        cx.spawn(async move |this, cx| {
            let path = match crate::picker::answer(asked.await) {
                Ok(Some(path)) => path,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| this.note(said, cx)).ok();
                    return;
                }
            };
            let name = file_name(&path);
            let written = cx
                .background_executor()
                .spawn(async move { std::fs::write(&path, bytes) })
                .await;
            this.update(cx, |this, cx| match written {
                Ok(()) => this.note(saved_note(&name, &unread), cx),
                Err(error) => this.note(
                    t!(
                        "settings-backup-not-saved",
                        name = &name,
                        error = error.to_string()
                    ),
                    cx,
                ),
            })
            .ok();
        })
        .detach();
    }

    /// Import…: the system's Open dialog, then the file read and checked, then the dialog.
    fn pick_import(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("settings-backup-import-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let paths = match crate::picker::answer(picked.await) {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| this.note(said, cx)).ok();
                    return;
                }
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let name = file_name(&path);
            let Ok((settings, stores)) = this.update(cx, |this, cx| {
                let owner = this.owner.read(cx);
                (owner.settings.clone(), owner.filter_stores())
            }) else {
                return;
            };
            let read = cx
                .background_executor()
                .spawn(async move {
                    let backup = read_backup(&path)?;
                    let plan = backup.plan_with(&settings, |id| {
                        stores
                            .store(id)
                            .map(|store| filters::list(&store))
                            .unwrap_or_default()
                    });
                    Ok::<_, String>((backup, plan))
                })
                .await;
            this.update(cx, |this, cx| match read {
                Ok((backup, plan)) => {
                    this.confirm_import = Some(Import { backup, plan, name });
                    this.dialog_return = Some(this.stops.handle("backup-import", cx));
                    this.pending_focus = Some(this.dialog_focus.clone());
                    this.backup_note = None;
                    cx.notify();
                }
                Err(why) => this.note(why, cx),
            })
            .ok();
        })
        .detach();
    }

    fn cancel_import(&mut self, cx: &mut Context<Self>) {
        self.confirm_import = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_import(&mut self, cx: &mut Context<Self>) {
        let Some(import) = self.confirm_import.take() else {
            return;
        };
        self.dialog_closed();
        self.owner
            .update(cx, |n, cx| n.import_backup(&import.backup, cx));
        let note = imported_note(&import.plan, &import.name);
        self.note(note.clone(), cx);
        if import.backup.accounts.iter().all(|a| a.filters.is_empty()) {
            return;
        }
        // The accounts as they are now: those the file added have their ids.
        let owner = self.owner.read(cx);
        let (settings, stores) = (owner.settings.clone(), owner.filter_stores());
        cx.spawn(async move |this, cx| {
            let done = cx
                .background_executor()
                .spawn(async move { import.backup.add_filters(&settings, |id| stores.store(id)) })
                .await;
            this.update(cx, |this, cx| {
                this.read_filters(cx);
                let left = filters_left_out(&done);
                if !left.is_empty() {
                    this.note(note + &left, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// "Replace your settings?": what the file brings, Cancel and Replace.
    pub(super) fn import_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let import = self.confirm_import.as_ref()?;
        let detail = replace_detail(&import.plan, &import.name, spaces_in(&import.backup));
        Some(self.question_dialog(
            t,
            Question {
                id: "import",
                title: t!("settings-backup-replace-title"),
                detail: Some(detail.into()),
                warnings: Vec::new(),
                confirm: t!("settings-backup-replace"),
                on_cancel: Self::cancel_import,
                on_confirm: Self::confirm_import,
            },
            cx,
        ))
    }
}

/// What the desktop app itself keeps in a backup (`Backup::app`), each part under its own
/// name. Read back, each is checked as its own file is when read: one that is missing or
/// not what it should be is `None`, and leaves what is set here.
#[derive(Debug, Default, PartialEq)]
struct AppPart {
    shortcuts: Option<crate::shortcuts::Overrides>,
    quick_actions: Option<Vec<crate::quick_actions::QuickAction>>,
    swipes: Option<crate::swipe::Swipes>,
    sidebar: Option<crate::sidebar_prefs::SidebarPrefs>,
    icon: Option<String>,
    /// Settings › Appearance: the list's layout and Inbox zero (`list_look.rs`).
    list: Option<crate::list_look::ListLook>,
    /// Settings › Appearance: messages grouped into conversations. The engine's part of a
    /// backup doesn't have it.
    conversations: Option<bool>,
    scrollbars: Option<crate::scrollbars::ScrollbarPrefs>,
    tray: Option<crate::tray::TrayPrefs>,
    /// Where attachments are saved (`SaveTo::here` once read).
    saving: Option<crate::saving::SaveTo>,
    /// AI without this computer's own parts (`ai::settings::Settings::for_backup`).
    ai: Option<crate::ai::settings::Settings>,
    /// Notes on conversations, by account address (`Notes::for_backup`), added to those here
    /// (`notes::restore`).
    notes: Option<crate::notes::Notes>,
    /// Colour rules, written whole; importing replaces those here (`color_rules_kept::restore`).
    color_rules: Option<crate::color_rules::ColorRules>,
    /// Smart mailboxes, written whole; importing replaces those here.
    smart_mailboxes: Option<Vec<crate::smart_mailboxes::SmartMailbox>>,
    /// Settings › Appearance: the system's text size followed, the contrast, and the
    /// interface size as picked (`display_prefs.rs`).
    display: Option<DisplayPart>,
}

/// The app's part of Appearance that follows the system's display settings.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct DisplayPart {
    #[serde(flatten)]
    prefs: crate::display_prefs::DisplayPrefs,
    /// Settings › Appearance › Interface size, in percent: kept here too, as the engine's
    /// part keeps it to the engine's steps (up to 175%), and 200% is the app's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interface_size: Option<u16>,
}

/// What `preferences_file` holds of these settings.
fn preferences_of(
    mut settings: nimbra_core::settings::Settings,
    app: AppPart,
) -> anyhow::Result<Vec<u8>> {
    settings.accounts.clear();
    settings.spaces.clear();
    settings.templates.clear();
    let app = app_values(&AppPart {
        notes: None,
        color_rules: None,
        ..app
    })?;
    backup::export_with(&settings, app, |_| Vec::new())
}

/// The app's part of a backup, as `backup_file` writes it: each part that is set.
fn app_values(
    part: &AppPart,
) -> anyhow::Result<std::collections::BTreeMap<String, serde_json::Value>> {
    fn json<T: serde::Serialize>(value: &Option<T>) -> anyhow::Result<Option<serde_json::Value>> {
        Ok(value.as_ref().map(serde_json::to_value).transpose()?)
    }
    let parts = [
        (SHORTCUTS, json(&part.shortcuts)?),
        (QUICK_ACTIONS, json(&part.quick_actions)?),
        (SWIPES, json(&part.swipes)?),
        (SIDEBAR, json(&part.sidebar)?),
        (APP_ICON, json(&part.icon)?),
        (LIST, json(&part.list)?),
        (CONVERSATIONS, json(&part.conversations)?),
        (SCROLLBARS, json(&part.scrollbars)?),
        (TRAY, json(&part.tray)?),
        (SAVING, json(&part.saving)?),
        (AI, json(&part.ai)?),
        (NOTES, json(&part.notes)?),
        (COLOR_RULES, json(&part.color_rules)?),
        (SMART_MAILBOXES, json(&part.smart_mailboxes)?),
        (DISPLAY, json(&part.display)?),
    ];
    Ok(parts
        .into_iter()
        .filter_map(|(key, value)| Some((key.to_string(), value?)))
        .collect())
}

/// The app's part of a backup read, each checked as its own file is when read.
fn app_part(app: &std::collections::BTreeMap<String, serde_json::Value>) -> AppPart {
    fn read<T: serde::de::DeserializeOwned>(
        app: &std::collections::BTreeMap<String, serde_json::Value>,
        key: &str,
    ) -> Option<T> {
        app.get(key)
            .and_then(|value| serde_json::from_value(value.clone()).ok())
    }
    AppPart {
        shortcuts: app
            .get(SHORTCUTS)
            .and_then(|keys| serde_json::to_vec(keys).ok())
            .and_then(|bytes| crate::shortcuts::parse(&bytes)),
        quick_actions: app
            .get(QUICK_ACTIONS)
            .and_then(|actions| serde_json::to_vec(actions).ok())
            .and_then(|bytes| crate::quick_actions::parse(&bytes)),
        swipes: read(app, SWIPES),
        sidebar: read(app, SIDEBAR),
        icon: read(app, APP_ICON),
        list: read(app, LIST),
        conversations: read(app, CONVERSATIONS),
        scrollbars: read(app, SCROLLBARS),
        tray: read(app, TRAY),
        saving: read(app, SAVING),
        ai: read(app, AI),
        notes: read(app, NOTES),
        color_rules: read(app, COLOR_RULES),
        smart_mailboxes: read(app, SMART_MAILBOXES),
        display: read(app, DISPLAY),
    }
}

/// Each account's id and address, which a backup's notes go by.
fn note_accounts(settings: &nimbra_core::settings::Settings) -> impl Iterator<Item = (&str, &str)> {
    let accounts = settings.accounts.iter();
    accounts.map(|a| (a.id.as_str(), a.email.as_str()))
}

/// The account to open once a backup is in place: none while the one `shown` is still
/// there, otherwise the default one (on a new computer, the first the file added).
fn account_to_open<'a>(
    settings: &'a nimbra_core::settings::Settings,
    shown: &str,
) -> Option<&'a str> {
    if settings.accounts.iter().any(|a| a.id == shown) {
        return None;
    }
    settings.default_account()
}

/// How many Spaces a file brings: no more than the engine reads (with none,
/// `Backup::apply` keeps this computer's).
fn spaces_in(backup: &Backup) -> usize {
    let ids: std::collections::HashSet<&str> =
        backup.spaces.iter().map(|s| s.id.as_str()).collect();
    ids.len().min(50)
}

/// What the dialog says a file named `name` would replace, by its `plan`, and the `spaces`
/// it brings (`spaces_in`).
fn replace_detail(plan: &Plan, name: &str, spaces: usize) -> String {
    let mut detail = match plan.accounts.as_slice() {
        [] => t!("settings-backup-replace-detail", name = name).to_string(),
        accounts => t!(
            "settings-backup-replace-detail-accounts",
            name = name,
            accounts = listed(accounts)
        )
        .to_string(),
    };
    let missing = match plan.missing.as_slice() {
        [] => None,
        [one] => Some(t!("settings-backup-replace-missing", accounts = one, n = 1)),
        more => Some(t!(
            "settings-backup-replace-missing",
            accounts = listed(more),
            n = more.len()
        )),
    };
    if let Some(missing) = missing {
        detail.push(' ');
        detail.push_str(&missing);
    }
    if !plan.added.is_empty() {
        detail.push(' ');
        detail.push_str(&t!(
            "settings-backup-replace-added",
            accounts = listed(&plan.added)
        ));
    }
    if spaces > 0 {
        detail.push(' ');
        detail.push_str(&t!("settings-backup-replace-spaces", n = spaces));
    }
    let count = |of: fn(&FilterPlan) -> usize| plan.filters.iter().map(of).sum::<usize>();
    let (added, trash) = (count(|f| f.added), count(|f| f.trash));
    if added > 0 {
        detail.push(' ');
        detail.push_str(&t!("settings-backup-replace-filters", n = added));
    }
    if trash > 0 {
        detail.push(' ');
        detail.push_str(&t!("settings-backup-replace-filters-trash", n = trash));
    }
    if plan.templates.added > 0 {
        detail.push(' ');
        detail.push_str(&t!(
            "settings-backup-replace-templates",
            n = plan.templates.added
        ));
    }
    detail
}

/// What Settings says once a file named `name` is imported, by its `plan`.
fn imported_note(plan: &Plan, name: &str) -> String {
    let mut note = match plan.missing.as_slice() {
        [] => t!("settings-backup-imported", name = name),
        [one] => t!(
            "settings-backup-imported-missing",
            name = name,
            accounts = one,
            n = 1
        ),
        more => t!(
            "settings-backup-imported-missing",
            name = name,
            accounts = listed(more),
            n = more.len()
        ),
    }
    .to_string();
    if !plan.added.is_empty() {
        note.push(' ');
        note.push_str(&t!(
            "settings-backup-imported-added",
            accounts = listed(&plan.added)
        ));
    }
    if plan.templates.skipped > 0 {
        note.push(' ');
        note.push_str(&t!(
            "settings-backup-imported-templates-skipped",
            n = plan.templates.skipped
        ));
    }
    note
}

/// What follows that once the file's filters are in, by what was `done`: those that could
/// not be added. Empty when all were.
fn filters_left_out(done: &[FilterPlan]) -> String {
    let mut left = String::new();
    let skipped: usize = done.iter().map(|f| f.skipped).sum();
    if skipped > 0 {
        left.push(' ');
        left.push_str(&t!("settings-backup-imported-filters-skipped", n = skipped));
    }
    let failed: Vec<String> = done
        .iter()
        .filter(|f| f.failed)
        .map(|f| f.email.clone())
        .collect();
    if !failed.is_empty() {
        left.push(' ');
        left.push_str(&t!(
            "settings-backup-imported-filters-failed",
            accounts = listed(&failed)
        ));
    }
    left
}

/// What Settings says once the backup is saved as `name`, without the filters of `unread`.
fn saved_note(name: &str, unread: &[String]) -> String {
    let mut note = t!("settings-backup-saved", name = name).to_string();
    if !unread.is_empty() {
        note.push(' ');
        note.push_str(&t!(
            "settings-backup-saved-without-filters",
            accounts = listed(unread)
        ));
    }
    note
}

/// Addresses as a sentence lists them: "a", "a and b", "a, b and c".
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => {
            let rest = rest.join(t!("settings-backup-list-separator").as_ref());
            t!("settings-backup-list", rest = rest, last = last).to_string()
        }
    }
}

fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| backup::FILE_NAME.to_string())
}

/// The backup in a file, read no further than a backup can be long.
fn read_backup(path: &std::path::Path) -> Result<Backup, String> {
    use std::io::Read as _;
    let file = std::fs::File::open(path)
        .map_err(|error| t!("settings-backup-not-opened", error = error.to_string()).to_string())?;
    let mut bytes = Vec::new();
    file.take(backup::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| t!("settings-backup-not-read", error = error.to_string()).to_string())?;
    Backup::read(&bytes).map_err(|why| why.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of its own in the temporary folder, with `bytes` in it, gone once dropped.
    struct TempFile(std::path::PathBuf);

    impl TempFile {
        fn with(name: &str, bytes: &[u8]) -> TempFile {
            let path = std::env::temp_dir().join(format!("nbackup-{}-{name}", std::process::id()));
            std::fs::write(&path, bytes).unwrap();
            TempFile(path)
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn with_accounts(ids: &[&str]) -> nimbra_core::settings::Settings {
        nimbra_core::settings::Settings {
            accounts: ids
                .iter()
                .map(|id| {
                    serde_json::from_value(
                        serde_json::json!({"id": id, "email": format!("{id}@x.example")}),
                    )
                    .unwrap()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn the_account_shown_stays_open_after_an_import() {
        assert_eq!(account_to_open(&with_accounts(&["", "k2"]), "k2"), None);
        assert_eq!(account_to_open(&with_accounts(&["", "k2"]), ""), None);
    }

    #[test]
    fn on_a_new_computer_the_default_account_opens_after_an_import() {
        // Nothing was signed in: the file's accounts, with their own ids, are all there is.
        let mut settings = with_accounts(&["k1", "k2"]);
        assert_eq!(account_to_open(&settings, ""), Some("k1"));
        settings.default_account = Some("k2".into());
        assert_eq!(account_to_open(&settings, ""), Some("k2"));
        // Nothing to open at all.
        assert_eq!(account_to_open(&with_accounts(&[]), ""), None);
    }

    fn plan(accounts: &[&str], added: &[&str], missing: &[&str]) -> Plan {
        let owned = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        Plan {
            accounts: owned(accounts),
            added: owned(added),
            missing: owned(missing),
            ..Plan::default()
        }
    }

    #[test]
    fn filters_added_are_said_before_and_those_left_out_after() {
        let of = |email: &str, added, trash, skipped, failed| FilterPlan {
            email: email.into(),
            added,
            trash,
            skipped,
            failed,
        };
        let mut plan = plan(&[], &[], &[]);
        let before = |plan: &Plan| replace_detail(plan, "b.json", 0);
        assert!(!before(&plan).contains("filter"));
        plan.filters = vec![of("a@x.example", 1, 0, 0, false)];
        assert!(before(&plan).ends_with(" It adds 1 filter to yours."));
        plan.filters.push(of("b@x.example", 2, 1, 1, false));
        assert!(
            before(&plan).ends_with(" It adds 3 filters to yours. 1 of them moves mail to Trash.")
        );
        assert_eq!(filters_left_out(&[of("a@x.example", 3, 1, 0, false)]), "");
        assert_eq!(
            filters_left_out(&[
                of("a@x.example", 0, 0, 2, false),
                of("b@x.example", 0, 0, 0, true)
            ]),
            " 2 filters could not be added. The filters of b@x.example could not be added."
        );
        assert_eq!(
            saved_note("b.json", &["a@x.example".into()]),
            "Saved as “b.json”. Keep it somewhere safe. The filters of a@x.example could not \
             be read, so they are not in it."
        );
    }

    #[test]
    fn filters_go_into_a_file_and_come_back_in_the_stores_of_their_accounts() {
        let store = Arc::new(Store::temp());
        let made = Filter {
            query: "from:shop".into(),
            star: true,
            ..Filter::default()
        };
        filters::save(&store, made).unwrap();
        // Only those open, as in the sample mail: no account's own store is opened.
        let stores = |store: &Arc<Store>| FilterStores {
            open: [("k1".to_string(), store.clone())].into(),
            only_open: true,
        };
        let settings = with_accounts(&["k1", "k2"]);
        let accounts: Vec<_> = settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.email.clone()))
            .collect();
        let (filters, unread) = stores(&store).read(&accounts);
        assert!(unread.is_empty());
        assert_eq!(filters.keys().collect::<Vec<_>>(), ["k1"]);
        let bytes = backup::export_with(&settings, Default::default(), |id| {
            filters.get(id).cloned().unwrap_or_default()
        })
        .unwrap();
        let backup = Backup::read(&bytes).unwrap();
        let empty = Arc::new(Store::temp());
        let here = stores(&empty);
        let done = backup.add_filters(&settings, |id| here.store(id));
        assert_eq!(done.len(), 1);
        assert_eq!((done[0].added, done[0].failed), (1, false));
        assert_eq!(filters::list(&empty)[0].query, "from:shop");
    }

    #[test]
    fn templates_added_are_said_before_and_those_left_out_after() {
        let mut plan = plan(&[], &[], &[]);
        let before = |plan: &Plan| replace_detail(plan, "b.json", 0);
        let after = |plan: &Plan| imported_note(plan, "b.json");
        assert!(!before(&plan).contains("template"));
        assert!(!after(&plan).contains("template"));
        plan.templates.added = 1;
        assert!(before(&plan).ends_with(" It adds 1 template to yours."));
        plan.templates.added = 3;
        plan.templates.skipped = 2;
        assert!(before(&plan).ends_with(" It adds 3 templates to yours."));
        assert!(after(&plan).ends_with(" 2 templates could not be added."));
    }

    #[test]
    fn the_dialog_says_what_the_file_replaces_and_adds() {
        let device = match crate::i18n::os() {
            "macos" => "Mac",
            "windows" => "PC",
            _ => "computer",
        };
        assert_eq!(
            replace_detail(&plan(&[], &[], &[]), "b.json", 0),
            "Your preferences, color rules, smart mailboxes, shortcuts, quick actions and swipe actions become the ones in “b.json”."
        );
        assert_eq!(
            replace_detail(
                &plan(
                    &["a@x.example", "b@x.example"],
                    &["c@x.example"],
                    &["m@x.example"]
                ),
                "b.json",
                0
            ),
            format!(
                "Your preferences, color rules, smart mailboxes, shortcuts, quick actions and swipe actions become the ones in “b.json”, and so do \
                 the signatures, addresses and label colors of a@x.example and b@x.example. \
                 m@x.example is not on this {device}: add it, then import again to bring back its \
                 signatures. It also adds c@x.example, signed out: sign in once it is done."
            )
        );
        assert!(
            replace_detail(
                &plan(&[], &[], &["m@x.example", "n@x.example"]),
                "b.json",
                0
            )
            .ends_with(&format!(
                " m@x.example and n@x.example are not on this {device}: add them, then import \
                     again to bring back their signatures."
            ))
        );
    }

    fn with_spaces(ids: &[&str]) -> Backup {
        let mut backup =
            Backup::read(&backup::export(&Default::default(), Default::default()).unwrap())
                .unwrap();
        backup.spaces = ids
            .iter()
            .map(|id| backup::SpaceBackup {
                id: id.to_string(),
                name: id.to_uppercase(),
                ..Default::default()
            })
            .collect();
        backup
    }

    #[test]
    fn the_dialog_says_the_files_spaces_replace_these_only_when_it_has_some() {
        assert_eq!(spaces_in(&with_spaces(&[])), 0);
        // One Space is enough: it replaces this computer's, as the engine does.
        assert_eq!(spaces_in(&with_spaces(&["a"])), 1);
        assert_eq!(spaces_in(&with_spaces(&["a", "b", "c"])), 3);
        assert_eq!(spaces_in(&with_spaces(&["a", "b", "a"])), 2);
        let none = replace_detail(&plan(&[], &[], &[]), "b.json", 0);
        assert!(!none.contains("Spaces"), "{none}");
        assert_eq!(
            replace_detail(&plan(&[], &[], &[]), "b.json", 3),
            format!("{none} Its 3 Spaces replace yours.")
        );
    }

    #[test]
    fn the_note_after_importing_says_what_is_left_to_do() {
        assert_eq!(
            imported_note(&plan(&["a@x.example"], &[], &[]), "b.json"),
            "Imported from “b.json”."
        );
        assert_eq!(
            imported_note(&plan(&[], &[], &["m@x.example"]), "b.json"),
            "Imported from “b.json”. Add m@x.example, then import again to bring back its signatures."
        );
        assert_eq!(
            imported_note(
                &plan(&[], &["c@x.example"], &["m@x.example", "n@x.example"]),
                "b.json"
            ),
            "Imported from “b.json”. Add m@x.example and n@x.example, then import again to bring \
             back their signatures. Sign in to c@x.example from the sidebar."
        );
    }

    fn mark_done_on_d() -> crate::shortcuts::Overrides {
        crate::shortcuts::parse(br#"{"mark-done": ["d"]}"#).unwrap()
    }

    fn done_and_read() -> Vec<crate::quick_actions::QuickAction> {
        crate::quick_actions::parse(
            br#"[{"id": "quick-1", "name": "Done", "key": "q", "read": true, "then": "archive"}]"#,
        )
        .unwrap()
    }

    /// Every part set, none at its default, as a computer someone set up would have them.
    fn every_part() -> AppPart {
        AppPart {
            shortcuts: Some(mark_done_on_d()),
            quick_actions: Some(done_and_read()),
            swipes: Some(crate::swipe::Swipes::default()),
            sidebar: Some(crate::sidebar_prefs::SidebarPrefs::default()),
            icon: Some("night".into()),
            list: Some(crate::list_look::ListLook {
                no_split: true,
                density: crate::list_look::Density::Compact,
                zero: crate::list_look::ZeroLook::Classic,
                landing: crate::list_look::Landing::Middle,
                ..Default::default()
            }),
            conversations: Some(false),
            scrollbars: Some(crate::scrollbars::ScrollbarPrefs { shown: true }),
            tray: Some(crate::tray::TrayPrefs {
                keep_in_tray: false,
                unread_count: true,
                told_running: false,
            }),
            saving: Some(crate::saving::SaveTo {
                folder: Some("/srv/attachments".into()),
                ask: true,
            }),
            ai: Some(crate::ai::settings::Settings {
                on: true,
                limit: 50_000,
                ..Default::default()
            }),
            notes: Some({
                let mut notes = crate::notes::Notes::default();
                notes.set("ana@example.com", "t1", "Call back Friday", "", 1);
                notes
            }),
            color_rules: Some(crate::color_rules::ColorRules {
                rules: vec![crate::color_rules::Rule {
                    id: "r1".into(),
                    on: true,
                    tint: crate::color_rules::Tint::Blue,
                    when: crate::color_rules::When::Search("from:ana@example.com".into()),
                }],
            }),
            smart_mailboxes: Some(crate::smart_mailboxes::samples()),
            display: Some(DisplayPart {
                prefs: crate::display_prefs::DisplayPrefs {
                    follow_text_size: false,
                    contrast: crate::display_prefs::Contrast::Increased,
                },
                interface_size: Some(200),
            }),
        }
    }

    #[test]
    fn color_rules_go_out_and_come_back_whole() {
        let rules = crate::color_rules::ColorRules {
            rules: ["from:dana@example.com", "invoice receipt"]
                .map(|search| crate::color_rules::Rule {
                    id: format!("id-{search}"),
                    on: search.starts_with("from"),
                    tint: crate::color_rules::Tint::Teal,
                    when: crate::color_rules::When::Search(search.into()),
                })
                .into(),
        };
        let part = AppPart {
            color_rules: Some(rules.clone()),
            ..Default::default()
        };
        let app = app_values(&part).unwrap();
        assert_eq!(app[COLOR_RULES]["rules"].as_array().map(Vec::len), Some(2));
        let back = app_part(&app).color_rules.expect("the rules");
        assert_eq!(back, rules);
        // Every part set, as a computer someone set up would have it.
        assert_eq!(app_part(&app_values(&every_part()).unwrap()), every_part());
    }

    #[test]
    fn smart_mailboxes_go_out_and_come_back_and_damaged_ones_leave_those_here() {
        let samples = crate::smart_mailboxes::samples();
        let part = AppPart {
            smart_mailboxes: Some(samples.clone()),
            ..Default::default()
        };
        let mut app = app_values(&part).unwrap();
        assert_eq!(app_part(&app).smart_mailboxes, Some(samples));
        app.insert(SMART_MAILBOXES.into(), serde_json::json!("nonsense"));
        assert_eq!(app_part(&app).smart_mailboxes, None);
        app.remove(SMART_MAILBOXES);
        assert_eq!(app_part(&app).smart_mailboxes, None);
    }

    #[test]
    fn a_backup_with_no_or_damaged_color_rules_leaves_those_here() {
        let mut app = app_values(&every_part()).unwrap();
        assert!(app_part(&app).color_rules.is_some());
        // Absent: an older file, or another app's.
        app.remove(COLOR_RULES);
        assert_eq!(app_part(&app).color_rules, None);
        // Damaged, which does not stop the other parts coming back.
        for damaged in [
            serde_json::json!("nonsense"),
            serde_json::json!(["a", "b"]),
            serde_json::json!({"rules": "all of them"}),
        ] {
            app.insert(COLOR_RULES.into(), damaged);
            let part = app_part(&app);
            assert_eq!(part.color_rules, None);
            assert_eq!(part.shortcuts, Some(mark_done_on_d()));
            assert_eq!(part.notes, every_part().notes);
        }
        // Nor do rules of which this version reads none; an empty list is no rules.
        let mauve =
            serde_json::json!({"id": "x", "on": true, "tint": "mauve", "when": {"search": "a"}});
        app.insert(
            COLOR_RULES.into(),
            serde_json::json!({"version": 2, "rules": [mauve]}),
        );
        assert_eq!(app_part(&app).color_rules, None);
        app.insert(
            COLOR_RULES.into(),
            serde_json::json!({"version": 1, "rules": []}),
        );
        assert_eq!(app_part(&app).color_rules, Some(Default::default()));
        // One rule that does not read is skipped alone.
        app.insert(
            COLOR_RULES.into(),
            serde_json::json!({"rules": [
                {"id": "x", "on": true, "tint": "mauve", "when": {"search": "a"}},
                {"id": "y", "on": true, "tint": "red", "when": {"search": "b"}},
            ]}),
        );
        let rules = app_part(&app).color_rules.expect("the rules that read");
        assert_eq!(rules.rules.len(), 1);
        assert_eq!(rules.rules[0].id, "y");
    }

    #[test]
    fn the_display_part_keeps_200_percent_and_an_older_file_reads_without_it() {
        let app = app_values(&every_part()).unwrap();
        assert_eq!(
            app[DISPLAY],
            serde_json::json!({
                "follow_text_size": false,
                "contrast": "increased",
                "interface_size": 200
            })
        );
        // Only the choices: the size comes from the engine's part.
        let mut only = std::collections::BTreeMap::new();
        only.insert(
            DISPLAY.to_string(),
            serde_json::json!({ "contrast": "increased" }),
        );
        let display = app_part(&only).display.unwrap();
        assert_eq!(display.interface_size, None);
        // A missing choice is its default: Follow the system's text size off.
        assert!(!display.prefs.follow_text_size);
        assert_eq!(
            display.prefs.contrast,
            crate::display_prefs::Contrast::Increased
        );
    }

    #[test]
    fn the_apps_part_reads_back_as_it_was_written() {
        let part = every_part();
        assert_eq!(app_part(&app_values(&part).unwrap()), part);
    }

    #[test]
    fn a_damaged_part_is_left_out_and_the_rest_still_comes_back() {
        let mut app = app_values(&every_part()).unwrap();
        app.insert(SWIPES.into(), serde_json::json!("sideways"));
        app.insert(APP_ICON.into(), serde_json::json!(7));
        app.insert(QUICK_ACTIONS.into(), serde_json::json!("none"));
        app.insert(LIST.into(), serde_json::json!({"zero": 3}));
        app.insert(AI.into(), serde_json::json!({"provider": "elsewhere"}));
        app.remove(SIDEBAR);
        let part = app_part(&app);
        assert_eq!(part.shortcuts, Some(mark_done_on_d()));
        assert_eq!((part.swipes, part.sidebar, part.icon), (None, None, None));
        assert_eq!((part.list, part.ai), (None, None));
        assert_eq!(part.quick_actions, None);
        assert_eq!(part.scrollbars, every_part().scrollbars);
        // Another app's file, or one from before these were kept: nothing.
        assert_eq!(app_part(&Default::default()), AppPart::default());
    }

    #[test]
    fn an_exported_file_reads_back() {
        let settings = nimbra_core::settings::Settings::default();
        let bytes = backup::export(&settings, Default::default()).unwrap();
        let file = TempFile::with("exported.json", &bytes);
        let read = read_backup(&file.0).expect("a backup");
        assert!(read.accounts.is_empty() && read.app.is_empty());
    }

    #[test]
    fn a_file_that_is_no_backup_says_why() {
        let missing = std::env::temp_dir().join(format!("nbackup-{}-none", std::process::id()));
        let why = read_backup(&missing).err().unwrap();
        assert!(why.starts_with("It could not be opened: "), "{why}");

        let file = TempFile::with("notes.json", br#"{"kind": "notes"}"#);
        let why = read_backup(&file.0).err().unwrap();
        assert_eq!(why, backup::BackupError::NotABackup.to_string());
    }

    #[test]
    fn a_file_past_the_size_of_a_backup_is_refused() {
        let file = TempFile::with("large.json", &vec![b' '; backup::MAX_BYTES + 1]);
        let why = read_backup(&file.0).err().unwrap();
        assert_eq!(why, backup::BackupError::TooLarge.to_string());
    }

    #[test]
    fn addresses_read_as_a_sentence() {
        let list =
            |items: &[&str]| listed(&items.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(list(&["a@x.example"]), "a@x.example");
        assert_eq!(
            list(&["a@x.example", "b@x.example"]),
            "a@x.example and b@x.example"
        );
        assert_eq!(list(&["a", "b", "c"]), "a, b and c");
    }
}

#[cfg(test)]
mod a11y_tests {
    //! What a screen reader is told about Settings › General › Backup.
    use super::*;
    use crate::app::a11y_tests::{A11yTree, redraw};

    #[test]
    fn backup_buttons_are_named_in_their_group_and_a_note_is_said() {
        let mut app = gpui::TestAppContext::single();
        let (_one, settings, mut scx) =
            super::super::settings_ai::a11y_tests::open_on(&mut app, Tab::General);
        let tree = A11yTree::of(&mut scx);
        let group = tree.expect("Group", &t!("settings-backup-title"));
        assert_eq!(
            group.description(),
            Some(t!("settings-backup-detail").as_ref())
        );
        let buttons: Vec<_> = tree
            .children(&group)
            .into_iter()
            .filter(|n| n.role() == "Button")
            .filter_map(|n| n.label().map(str::to_string))
            .collect();
        assert_eq!(
            buttons,
            [
                t!("settings-backup-export").to_string(),
                t!("settings-backup-import").to_string()
            ]
        );
        assert!(
            tree.with_role("Status")
                .iter()
                .all(|n| n.element_id().as_deref() != Some("backup-note"))
        );

        // What the last export did: said as a status, and the group's description.
        let saved = t!("settings-backup-saved", name = "nimbra.json");
        settings
            .update(&mut scx, |s, _, cx| s.note(saved.clone(), cx))
            .expect("the Settings window is open");
        redraw(&mut scx);
        let tree = A11yTree::of(&mut scx);
        tree.expect("Status", &saved);
        assert_eq!(
            tree.expect("Group", &t!("settings-backup-title"))
                .description(),
            Some(saved.as_ref())
        );
    }
}

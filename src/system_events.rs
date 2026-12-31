//! The app's side of `integration`: links from other apps and from mail, answers to
//! notifications, a quit put off, waking and the network coming back, the Mac's appearance
//! and display options; and what the Dock and menu bar reach while no window is in front.

use super::*;
use crate::integration::{Event, NoteAction};
use crate::settings::ThemeChoice;

actions!(
    nimbra,
    [
        DockInbox,
        DockStarred,
        DockSnoozed,
        DockDrafts,
        DockSent,
        UseSystemAppearance,
        UseLightAppearance,
        UseDarkAppearance,
        ZoomIn,
        ZoomOut,
        ActualSize,
        TextBigger,
        TextSmaller,
        TextDefault
    ]
);

/// How long the Mac waking or the network coming back settles before mail is checked.
const SETTLE: Duration = Duration::from_secs(2);

/// How long a notification's Archive or Mark as Read waits for its account to connect.
const NOTE_WAIT: Duration = Duration::from_secs(120);

/// What a flip of the shown appearance (⌘⇧L, the sidebar's button) stores: following the
/// Mac whenever that gives the same, so the same key always leads back to it.
pub(super) fn flipped(shown_dark: bool, mac_dark: bool) -> ThemeChoice {
    let dark = !shown_dark;
    if dark == mac_dark {
        ThemeChoice::System
    } else if dark {
        ThemeChoice::Dark
    } else {
        ThemeChoice::Light
    }
}

// The Dock badge's number: the engine's (both apps count the same).
use nimbra_core::notifying::badge;
use nimbra_core::settings::{BadgeCount, CategoryStyle, NotifyAbout};

thread_local! {
    /// What counting each account's own folders gave last (`log_elsewhere`), so the log says
    /// only what changed.
    static ELSEWHERE_LOGGED: std::cell::RefCell<HashMap<String, String>> =
        std::cell::RefCell::new(HashMap::new());
}

/// The theme's item in View › Appearance (the same messages the menu is built with).
pub(super) fn theme_label(choice: ThemeChoice) -> SharedString {
    match choice {
        ThemeChoice::System => t!("menu-appearance-system"),
        ThemeChoice::Light => t!("menu-appearance-light"),
        ThemeChoice::Dark => t!("menu-appearance-dark"),
    }
}

/// Whether the system shows dark, whatever Nimbra forces. GPUI reads it from NSApp on the
/// Mac, Windows' UI settings and Linux's settings portal; but NSApp takes the appearance
/// Nimbra forces (`set_app_appearance`), so while it does, the Mac's own comes from its
/// defaults.
pub(super) fn system_is_dark(cx: &App) -> bool {
    let forced = APPLIED.with(|applied| applied.get()).flatten().is_some();
    // Never the Mac's own in tests: it may turn dark at night.
    if cfg!(target_os = "macos") && forced && !cfg!(test) {
        crate::integration::mac_is_dark()
    } else {
        matches!(
            cx.window_appearance(),
            gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
        )
    }
}

thread_local! {
    /// What `NSApp.appearance` was last set to (None: following the Mac).
    static APPLIED: std::cell::Cell<Option<Option<bool>>> = const { std::cell::Cell::new(None) };
    /// Counts wakes and network returns, so a burst of them checks once.
    static SETTLING: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The app-wide actions: they work from the Dock and menu bar with no window in front.
pub fn install(cx: &mut App) {
    fn on_main(cx: &mut App, act: impl FnOnce(&mut Nimbra, &mut Context<Nimbra>) + 'static) {
        crate::show_main_window(cx);
        let Some(main) = crate::main_window(cx) else {
            return;
        };
        main.update(cx, |nimbra, _, cx| act(nimbra, cx)).ok();
    }
    cx.on_action(|_: &Compose, cx| {
        on_main(cx, |n, cx| n.open_compose_from(ComposeKind::New, None, cx))
    });
    cx.on_action(|_: &MenuCompose, cx| {
        on_main(cx, |n, cx| n.open_compose_from(ComposeKind::New, None, cx))
    });
    cx.on_action(|_: &DockInbox, cx| on_main(cx, |n, cx| n.go_to(View::Inbox, cx)));
    cx.on_action(|_: &DockStarred, cx| on_main(cx, |n, cx| n.go_to(View::Starred, cx)));
    cx.on_action(|_: &DockSnoozed, cx| on_main(cx, |n, cx| n.go_to(View::Snoozed, cx)));
    cx.on_action(|_: &DockDrafts, cx| on_main(cx, |n, cx| n.go_to(View::Drafts, cx)));
    cx.on_action(|_: &DockSent, cx| on_main(cx, |n, cx| n.go_to(View::Sent, cx)));
    let with_main = |cx: &mut App, act: fn(&mut Nimbra, &mut Context<Nimbra>)| {
        if let Some(main) = crate::main_window(cx) {
            main.update(cx, |nimbra, _, cx| act(nimbra, cx)).ok();
        }
    };
    cx.on_action(move |_: &ToggleTheme, cx| with_main(cx, Nimbra::toggle_theme));
    cx.on_action(move |_: &MenuToggleTheme, cx| with_main(cx, Nimbra::toggle_theme));
    cx.on_action(move |_: &ZoomIn, cx| with_main(cx, |n, cx| n.step_zoom(1, cx)));
    cx.on_action(move |_: &ZoomOut, cx| with_main(cx, |n, cx| n.step_zoom(-1, cx)));
    cx.on_action(move |_: &ActualSize, cx| with_main(cx, |n, cx| n.set_interface_zoom(100, cx)));
    cx.on_action(move |_: &TextBigger, cx| with_main(cx, |n, cx| n.step_text_size(1, cx)));
    cx.on_action(move |_: &TextSmaller, cx| with_main(cx, |n, cx| n.step_text_size(-1, cx)));
    cx.on_action(move |_: &TextDefault, cx| with_main(cx, Nimbra::default_text_size));
    cx.on_action(move |_: &UseSystemAppearance, cx| {
        with_main(cx, |n, cx| n.set_theme(ThemeChoice::System, cx))
    });
    cx.on_action(move |_: &UseLightAppearance, cx| {
        with_main(cx, |n, cx| n.set_theme(ThemeChoice::Light, cx))
    });
    cx.on_action(move |_: &UseDarkAppearance, cx| {
        with_main(cx, |n, cx| n.set_theme(ThemeChoice::Dark, cx))
    });
}

/// Which menu bar items would do something now. GPUI greys out an item whose action no
/// element listens for, so the main view listens only for these.
pub(super) struct MenuState {
    /// A thread is open: Print.
    pub open: bool,
    /// Reply, Reply All, Forward: they would not open a blank or second composer.
    pub answer: bool,
    /// Mark Done, in a mailbox where Done means something.
    pub done: bool,
    /// The open or picked threads: star, trash, move.
    pub targets: bool,
    /// Those outside Drafts: read or unread, snooze.
    pub received: bool,
    /// Report Spam: the targets, where it reports them (in Spam the key says Not spam).
    pub spam: bool,
    pub undo: bool,
    /// Original formatting or the reader, for a message that has both.
    pub original: bool,
    /// Raw RFC 5322 source (.eml) viewer for the open message.
    pub source: bool,
}

/// Whether `account`'s unread stays off the Dock badge: muted on its own (Settings ›
/// Notifications), or in a Space muted or kept off the badge (`Settings::badges_account`),
/// whether notifications are on app-wide or not. A Space kept off the badge still notifies.
pub(crate) fn off_badge(settings: &crate::settings::Settings, account: &str) -> bool {
    settings.muted_accounts.contains(account) || !settings.badges_account(account)
}

impl Nimbra {
    /// What the user has on screen, for an assistant that asks (`get_open`): the
    /// conversation in the message window used last, else the one open in the main
    /// window's reader; and the rows picked in the list, two or more. Sample mail (no
    /// thread id) and an email opened from a file are never named.
    pub(crate) fn on_screen(&self, cx: &App) -> crate::mcp::OnScreen {
        let shown = |mail: &Mail| {
            Some(crate::mcp::Shown {
                account: self.account_of(mail).to_string(),
                thread: mail.id.clone()?,
                subject: mail.subject.to_string(),
            })
        };
        let in_window = self.front.and_then(|front| {
            let handle = self
                .message_windows
                .iter()
                .find(|h| gpui::AnyWindowHandle::from(**h) == front)?;
            handle.read(cx).ok()?.shown(self)
        });
        let in_own_window = in_window.is_some();
        // The reader shows a conversation: not the list across the window, not the pane
        // waiting for one, not the picked rows' pane.
        let in_reader = || {
            (!self.in_empty_space()
                && !self.list_fills()
                && self.picked.len() < 2
                && !self.reader_waits())
            .then(|| self.mails.get(self.selected))
            .flatten()
            .and_then(shown)
        };
        let picked = if self.picked.len() >= 2 {
            self.targets()
                .into_iter()
                .filter_map(|row| shown(self.mails.get(row)?))
                .collect()
        } else {
            Vec::new()
        };
        crate::mcp::OnScreen {
            open: in_window.or_else(in_reader),
            in_own_window,
            picked,
        }
    }

    pub(super) fn menu_state(&self) -> MenuState {
        // A sheet or dialog over the window: nothing under it is acted on from the menu bar
        // either.
        let modal = self.modal_open();
        // No split with no row lit: nothing is aimed at (`aimless`).
        let aimed = self.group_cursor.is_none() && !self.subscriptions.is_open() && !self.aimless();
        let open = !modal && aimed && self.visible().contains(&self.selected);
        let targets = !modal
            && !self.palette
            && self.group_cursor.is_none()
            && !self.aimless()
            && !self.targets().is_empty();
        let source = open
            && !self.palette
            && !self.is_demo()
            && self.mailbox.base() != View::Drafts
            && self
                .mails
                .get(self.selected)
                .is_some_and(|m| !m.header.key.is_empty());
        MenuState {
            open,
            // With a message being written too: the answer takes its place.
            answer: open && !self.palette,
            done: targets && self.done_change().is_some(),
            targets,
            received: targets && !self.in_drafts(),
            spam: targets && self.spam_change() == Some(mail::Change::Spam),
            undo: !modal && self.can_undo(),
            original: open
                && (self.original || self.mails.get(self.selected).is_some_and(|m| m.has_html())),
            source,
        }
    }

    /// Looks for a new version a minute after launch and then every few hours, while
    /// Settings allows it; one that is ready is offered in the sidebar (`update.rs`).
    pub(super) fn watch_for_updates(&mut self, cx: &mut Context<Self>) {
        if !crate::update::enabled() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let mut wait = crate::update::FIRST;
            loop {
                cx.background_executor().timer(wait).await;
                wait = crate::update::EVERY;
                let Ok(allowed) = this.update(cx, |this, _| {
                    this.settings.auto_update
                        && this.update_ready.is_none()
                        && this.update_available.is_none()
                }) else {
                    break; // the window is gone
                };
                if !allowed {
                    continue;
                }
                let started = this
                    .update(cx, |this, cx| this.start_update_check(false, cx))
                    .unwrap_or(false);
                if !started {
                    continue;
                }
            }
        })
        .detach();
    }

    /// Nimbra › Check for Updates…, and the button in Settings › About: checks now, even
    /// with automatic updates off, and says what it found.
    pub(super) fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        // The sample shows what a check says when there is nothing newer, after a moment
        // of checking.
        if self.is_demo() {
            self.update_progress = Some(checking());
            cx.notify();
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1400))
                    .await;
                this.update(cx, |this, cx| {
                    if this.update_progress == Some(checking()) {
                        this.show_up_to_date(cx);
                    }
                })
                .ok();
            })
            .detach();
            return;
        }
        if !crate::update::enabled() {
            self.update_status = Some(t!("system-update-not-here"));
            self.notice = Some(t!("system-update-not-here-notice"));
            cx.notify();
            return;
        }
        if let Some(version) = self.update_ready.clone() {
            self.show_update_ready(&version, cx);
            return;
        }
        if let Some(version) = self.update_available.clone() {
            self.show_update_available(&version, cx);
            return;
        }
        self.start_update_check(true, cx);
    }

    /// Linux: the card's, the sidebar's or Settings' Update. The system installs the newer
    /// version (asking for the password itself), and then it opens with a restart. Windows:
    /// a portable copy that can't replace itself opens the download page instead.
    pub(super) fn install_update(&mut self, cx: &mut Context<Self>) {
        let Some(version) = self.update_available.clone() else {
            return;
        };
        if cfg!(target_os = "windows") {
            cx.open_url(crate::update::DOWNLOAD_PAGE);
            return;
        }
        self.run_update(true, Job::Install, cx, move |reporter| {
            crate::update::install(&version, reporter)
                .map(|()| crate::update::Found::Ready(version))
        });
    }

    /// Checks for a new version in the background. `told`: the person asked, so the
    /// answer is shown whatever it is (the timer only speaks up when one is ready).
    /// Returns whether a check started.
    fn start_update_check(&mut self, told: bool, cx: &mut Context<Self>) -> bool {
        self.run_update(told, Job::Check, cx, crate::update::check)
    }

    /// Runs `job` off the main thread (a check, or Linux's install), showing how far it has
    /// got, and then what it found. `told`: the person asked, so the answer is shown whatever
    /// it is. Returns whether it started.
    fn run_update(
        &mut self,
        told: bool,
        kind: Job,
        cx: &mut Context<Self>,
        job: impl FnOnce(&crate::update::Reporter) -> anyhow::Result<crate::update::Found>
        + Send
        + 'static,
    ) -> bool {
        if self.update_checking {
            return false;
        }
        self.update_checking = true;
        self.update_status = Some(match kind {
            Job::Check => t!("system-update-checking"),
            Job::Install => t!("system-update-installing"),
        });
        // Asked for: the card says so at once, and turns into the download, or the answer.
        if told {
            self.update_progress = Some(checking());
        }
        cx.notify();
        let reporter = crate::update::Reporter::default();
        // How far a download has got, read a few times a second while the check runs.
        let polled = reporter.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                let now = polled.lock().ok().and_then(|p| p.clone());
                let checking = this.update(cx, |this, cx| {
                    // Nothing downloading yet: the card keeps saying it is checking.
                    if this.update_checking && now.is_some() && this.update_progress != now {
                        this.update_progress = now;
                        cx.notify();
                    }
                    this.update_checking
                });
                if !matches!(checking, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move { job(&reporter) })
                .await;
            this.update(cx, |this, cx| {
                this.update_checking = false;
                this.update_progress = None;
                match found {
                    Ok(crate::update::Found::Ready(version)) => {
                        this.update_available = None;
                        // Count only; never more than the version.
                        eprintln!("nimbra: update {version} ready");
                        this.update_status = Some(t!("system-update-ready", version = &version));
                        // Said where the download was shown, in the same card, with its
                        // Restart button.
                        this.show_update_ready(&version, cx);
                        this.update_ready = Some(version);
                    }
                    Ok(crate::update::Found::Available(version)) => {
                        eprintln!("nimbra: update {version} available");
                        this.update_status =
                            Some(t!("system-update-available", version = &version));
                        this.show_update_available(&version, cx);
                        this.update_available = Some(version);
                    }
                    Ok(crate::update::Found::Current) => {
                        this.update_status = Some(t!("system-update-current"));
                        // Said in the card an update shows in, as asked for.
                        if told {
                            this.show_up_to_date(cx);
                        }
                    }
                    // Offline, or a download that was not right: tried again later.
                    Err(error) => {
                        eprintln!("nimbra: no update: {error:#}");
                        let (status, notice) = match kind {
                            Job::Check => (
                                t!("system-update-check-failed"),
                                t!(
                                    "system-update-check-failed-notice",
                                    error = error.to_string()
                                ),
                            ),
                            Job::Install => (
                                t!("system-update-install-failed"),
                                t!(
                                    "system-update-install-failed-notice",
                                    error = error.to_string()
                                ),
                            ),
                        };
                        this.update_status = Some(status);
                        if told {
                            this.say_failure(notice);
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// A new version offers its release notes in the sidebar, at every launch until they
    /// are opened or dismissed (only then is it marked as seen). Only builds that update
    /// themselves keep track, so other builds never do.
    pub(super) fn greet_new_version(&mut self, cx: &mut Context<Self>) {
        if !crate::update::enabled() {
            return;
        }
        let current = env!("CARGO_PKG_VERSION");
        if self.settings.last_version == current {
            return;
        }
        let used_before = !self.settings.accounts.is_empty();
        if crate::update::first_run_after_update(&self.settings.last_version, current, used_before)
        {
            self.just_updated = Some(current.to_string());
        } else {
            // A new install: nothing to tell, and nothing to tell later either.
            self.settings.last_version = current.to_string();
            self.save_settings(cx);
        }
    }

    /// The sidebar's link to what is new: opens the release notes and goes for good.
    pub(super) fn read_release_notes(&mut self, cx: &mut Context<Self>) {
        if let Some(version) = self.just_updated.take() {
            cx.open_url(&crate::update::release_notes(&version));
            self.release_notes_seen(version, cx);
        }
    }

    /// The sidebar's link to what is new, dismissed unread: gone for good too.
    pub(super) fn dismiss_release_notes(&mut self, cx: &mut Context<Self>) {
        if let Some(version) = self.just_updated.take() {
            self.release_notes_seen(version, cx);
        }
    }

    /// Marks `version` as seen, so the sidebar stops offering its release notes.
    fn release_notes_seen(&mut self, version: String, cx: &mut Context<Self>) {
        self.settings.last_version = version;
        self.save_settings(cx);
        cx.notify();
    }

    /// The sidebar's Restart: quits, and the new version opens in this one's place.
    pub(super) fn restart_to_update(&mut self, cx: &mut Context<Self>) {
        if self.update_ready.is_none() {
            return;
        }
        self.restart_for_update = true;
        cx.quit();
    }

    /// Reads what macOS says, for as long as the app runs.
    pub(super) fn watch_system(&mut self, cx: &mut Context<Self>) {
        // Quitting is decided inside AppKit's own call, so it is kept current here; and the
        // badge follows every change, whichever window is shown or none.
        cx.observe_self(|this, cx| {
            crate::quitting::set_would_lose(this.would_lose(cx));
            this.update_badge();
            this.follow_smart_counts(cx);
            #[cfg(target_os = "macos")]
            this.follow_widgets(cx);
            if !this.pending_notes.is_empty() {
                this.retry_notifications(cx);
            }
        })
        .detach();
        crate::notify::refresh_settings();
        self.update_badge();
        self.apply_theme(cx);
        let Some(mut events) = crate::integration::take_events() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            while let Some(event) = events.next().await {
                let shows = match &event {
                    Event::OpenUrls(_) | Event::QuitPutOff => true,
                    Event::Tray(clicked) => *clicked == crate::tray::Clicked::Open,
                    Event::Mailto { window, .. } => this
                        .read_with(cx, |this, cx| this.message_window_of(*window, cx).is_none())
                        .unwrap_or(true),
                    Event::Notification { action, .. } => action.brings_forward(),
                    _ => false,
                };
                // The window may be hidden (⌘W): brought back before it is acted in.
                if shows {
                    cx.update(crate::show_main_window);
                }
                if this
                    .update(cx, |this, cx| this.on_system_event(event, cx))
                    .is_err()
                {
                    break; // the window is gone
                }
            }
        })
        .detach();
    }

    pub(super) fn on_system_event(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Tray(crate::tray::Clicked::Open) => {}
            Event::Tray(crate::tray::Clicked::Check) => {
                self.reset_watches();
                crate::integration::end_pauses();
                self.refresh(cx);
            }
            // As Ctrl+Q: what has to be finished first still is (`finish_before_quit`).
            Event::Tray(crate::tray::Clicked::Quit) => cx.quit(),
            #[cfg(target_os = "linux")]
            Event::TrayCame => crate::tray::tray_came(),
            Event::OpenUrls(urls) => {
                // `.eml` files (Open with, a double-click), each in a window of its own.
                let files: Vec<std::path::PathBuf> = urls
                    .iter()
                    .filter_map(|url| crate::eml_files::path_of(url))
                    .collect();
                if !files.is_empty() {
                    for path in files {
                        self.open_eml_file(path, cx);
                    }
                    return;
                }
                // A desktop widget's, to an inbox (`widget_content`).
                #[cfg(target_os = "macos")]
                if urls.iter().any(|url| self.open_inbox_link(url, cx)) {
                    return;
                }
                // A link to an email opens it in a window of its own (`message_links`).
                if let Some(link) = urls.iter().find(|url| nimbra_core::links::is_link(url)) {
                    self.open_message_link(link, cx);
                    return;
                }
                // One composer at a time: the first link is the one opened.
                if let Some(link) = urls.into_iter().find(|url| crate::mailto::is_mailto(url)) {
                    // A script's link may say which of the user's addresses to write from.
                    let asked = self.asked_from(&link);
                    let account = asked.as_ref().map(|(id, _)| id.clone());
                    self.open_mailto(&link, account, None, cx);
                    if let Some((id, alias)) = asked {
                        self.set_compose_account(id, alias, cx);
                    }
                }
            }
            Event::WebLink {
                link,
                account,
                window,
            } => self.open_web_link(link, account, window, cx),
            Event::MailImage { image, act } => self.image_picked(image, act, cx),
            Event::Mailto {
                link,
                account,
                window,
            } => {
                // Written in the message window it was clicked in, if it was.
                let hosted = self.message_window_of(window, cx);
                // Unsaid, it is that window's account, or the open message's.
                let account = account
                    .or_else(|| hosted.as_ref().map(|(_, account)| account.clone()))
                    .or_else(|| {
                        let open = self.mails.get(self.selected)?;
                        Some(self.account_of(open).to_string())
                    });
                self.open_mailto(&link, account, hosted.map(|(host, _)| host), cx)
            }
            Event::Notification {
                account,
                thread,
                action,
            } => self.answer_notification(account, thread, action, cx),
            Event::CopyCode {
                account,
                thread,
                code,
            } => self.copy_notified_code(account, thread, code, cx),
            Event::QuitPutOff => {
                self.tell(t!("system-quit-would-lose"));
                cx.notify();
            }
            Event::Woke => self.check_when_settled(cx),
            Event::Online => {
                self.no_network = false;
                self.check_when_settled(cx);
            }
            Event::NoNetwork => self.no_network = true,
            Event::DisplayOptions => self.display_options_changed(cx),
            #[cfg(target_os = "windows")]
            Event::Wallpaper => self.notify_sidebar(cx),
            Event::Notes | Event::ColorRules => cx.refresh_windows(),
            Event::SmartMailboxes => self.smart_changed(cx),
            Event::Appearance => self.apply_theme(cx),
            // Settings says when macOS has turned these off.
            Event::BadgeSetting => {
                // The Dock may have ignored the same count before authorization.
                #[cfg(target_os = "macos")]
                {
                    self.badge = None;
                }
                self.update_badge();
                cx.notify();
            }
            #[cfg(target_os = "macos")]
            Event::WidgetAsked { kind, answer } => self.widget_asked(kind, answer, cx),
            #[cfg(target_os = "macos")]
            Event::WidgetGone(kind) => self.widget_gone(kind),
            Event::McpAccounts(answer) => {
                let linked = crate::mcp::linked(
                    &self.settings,
                    |id| self.client_for(Some(id)),
                    |id| self.new_protection(id),
                    |id| self.leaving_later(id),
                    |id| self.db_of(id),
                    |id| self.account_color(id).map(String::from),
                    |id| (self.waiting_from(id).to_vec(), self.sender_warnings(id)),
                );
                let _ = answer.send(linked);
            }
            Event::McpOnScreen(answer) => {
                let _ = answer.send(self.on_screen(cx));
            }
            Event::McpPair { client, answer } => {
                // One question at a time: while another sheet is up, this one waits its
                // turn (the assistant waits too, up to its limit).
                if self.asking(cx) {
                    cx.spawn(async move |_, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_secs(1))
                            .await;
                        if !answer.is_canceled() {
                            crate::integration::post(Event::McpPair { client, answer });
                        }
                    })
                    .detach();
                    return;
                }
                self.ask_in_sheet(Ask::AllowAssistant(client, Answer::new(answer)));
                // Nimbra may be in the background (the helper starts it that way), or
                // Settings in front of the window the sheet is in.
                cx.activate(true);
                cx.defer(crate::show_main_window);
                cx.notify();
            }
            Event::McpSend(asked) => self.ask_to_send_for_assistant(*asked, cx),
            Event::McpOpenDraft(asked) => self.open_draft_for_assistant(*asked, cx),
            Event::McpOpen(account) => self.open_for_assistant(account, cx),
            Event::McpPreview(asked) => {
                self.preview_file_of(asked.account, asked.name, asked.bytes, cx);
                // Nimbra may be behind the assistant's window, and the file with it.
                cx.activate(true);
            }
            Event::McpFilter(asked) => self.ask_about_filter_for_assistant(*asked, cx),
            Event::McpSetup(asked) => self.ask_about_setup_for_assistant(*asked, cx),
            Event::McpSuggest(asked) => self.suggest_for_assistant(*asked, cx),
            Event::McpTyped(asked) => self.typed_for_assistant(*asked),
            Event::McpSettings(asked) => self.tell_settings_to_assistant(*asked),
            Event::McpChoice(asked) => self.ask_about_mail_for_assistant(*asked, cx),
            Event::McpSnooze(asked) => self.snooze_for_assistant(*asked, cx),
            Event::McpConnected { client, on } => {
                if on {
                    self.assistants_connected.push(client);
                } else if let Some(at) = self.assistants_connected.iter().position(|c| *c == client)
                {
                    self.assistants_connected.remove(at);
                }
                cx.notify();
            }
        }
    }

    /// The account, and its alias (`None`: its own address), whose address a link from
    /// another app asks to write from (`from=`, `mailto::Mailto::from`): one of the user's
    /// own, on an account that is on and connected. Never asked of a link in mail, which
    /// writes from the account the mail is in.
    fn asked_from(&self, link: &str) -> Option<(String, Option<mail::Person>)> {
        let wanted = crate::mailto::parse(link)?.from?;
        self.settings
            .accounts
            .iter()
            .filter(|a| !self.settings.is_off(&a.id) && self.client_for(Some(&a.id)).is_some())
            .find_map(|a| {
                if a.email.eq_ignore_ascii_case(&wanted) {
                    Some((a.id.clone(), None))
                } else {
                    let alias = a.alias(&wanted)?;
                    Some((a.id.clone(), Some(super::composer::alias_person(alias))))
                }
            })
    }

    /// The open message window `window` is, and its account.
    fn message_window_of(
        &self,
        window: Option<gpui::AnyWindowHandle>,
        cx: &App,
    ) -> Option<(gpui::AnyWindowHandle, String)> {
        let window = window?;
        let handle = self
            .message_windows
            .iter()
            .find(|handle| gpui::AnyWindowHandle::from(**handle) == window)?;
        let account = handle.read(cx).ok()?.account().to_string();
        Some((window, account))
    }

    /// A web link clicked in an email's web view in `window`: opened as the reader opens a
    /// link in its text (`reading::open_mail_link`), asking first when its text shows one site
    /// and it opens another. Its text is the one the message's own text gives that link.
    fn open_web_link(
        &mut self,
        link: String,
        account: Option<String>,
        window: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        let hosted = self
            .message_windows
            .iter()
            .find(|handle| gpui::AnyWindowHandle::from(**handle) == window)
            .and_then(|handle| handle.read(cx).ok())
            .map(|w| (w.shown_mail().clone(), w.account().to_string()));
        let open = hosted.or_else(|| {
            let mail = self.mails.get(self.selected)?.clone();
            let account = account
                .clone()
                .unwrap_or_else(|| self.account_of(&mail).to_string());
            Some((mail, account))
        });
        let (text, allowed, account) = match open {
            Some((mail, account)) => {
                // The page says only where the link goes: of several links there, the one
                // whose text would ask.
                let warned = self.scam_verdict(&mail).is_some();
                let mut texts = super::scam_card::link_texts(&mail, &link)
                    .into_iter()
                    .map(|(header, text)| (text, self.link_allowances(&account, header, warned)));
                let asks = texts.find(|(text, allowed)| {
                    let check = allowed.as_deref();
                    check.is_some_and(|check| check.warning(text, &link).is_some())
                });
                let (text, allowed) = asks.unwrap_or_default();
                (text, allowed, account)
            }
            None => (String::new(), None, account.unwrap_or_default()),
        };
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    super::reading::open_mail_link(
                        &link,
                        &text,
                        allowed.as_deref(),
                        &account,
                        window,
                        cx,
                    )
                })
                .ok();
        });
    }

    /// A `mailto:` link: a new message, filled in as it asks, never sent by itself. From
    /// mail, it is written from the account the mail is in, in the window it was clicked in
    /// (`host`; `None` is the main window); from elsewhere, the default.
    pub(super) fn open_mailto(
        &mut self,
        link: &str,
        account: Option<String>,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        // In the composer of the window it is written in (`desk.rs`).
        self.on_desk(host, cx, |this, cx| {
            this.open_mailto_here(link, account, host, cx)
        });
    }

    fn open_mailto_here(
        &mut self,
        link: &str,
        account: Option<String>,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let Some(mail) = crate::mailto::parse(link) else {
            self.notice = Some(t!("system-mailto-invalid"));
            cx.notify();
            return;
        };
        // New Message, in the menu of the app's icon (Linux): the one being written is it.
        if self.compose.is_some() && mail == crate::mailto::Mailto::default() {
            return;
        }
        // Never into a message that is being written: it would gain the link's recipients.
        if self.compose.is_some() || self.palette {
            self.notice = Some(t!("system-mailto-busy"));
            cx.notify();
            return;
        }
        if host.is_none() {
            self.leave_sidebar(cx);
            // Written from an account of another Space: that Space, so From offers it.
            if let Some(account) = &account {
                self.show_space_of(account, cx);
            }
        }
        self.open_compose_from(ComposeKind::New, None, cx);
        if let Some(composer) = &mut self.compose
            && host.is_some()
        {
            // Floating over the message, as a reply there is.
            composer.position = None;
            self.compose_host = host;
            self.compose_detached = false;
        }
        let account = account.filter(|a| self.client_for(Some(a)).is_some());
        let editor_focus = self.editor_focus.clone();
        // From the account the link was for (the address it starts new mail from): with
        // that address's signature.
        let from = account.as_ref().map(|a| self.new_message_from(a));
        let signature = account
            .as_ref()
            .map(|a| self.default_signature_for(a, from.clone().flatten().as_ref()));
        let Some(composer) = &mut self.compose else {
            return;
        };
        if account.is_some() {
            composer.account = account;
        }
        if let Some(from) = from {
            composer.from = from;
        }
        if let Some(signature) = signature {
            composer.signature = signature;
            composer.show_signature = true;
        }
        for (field, input, addresses) in [
            (Field::To, &composer.to, &mail.to),
            (Field::Cc, &composer.cc, &mail.cc),
            (Field::Bcc, &composer.bcc, &mail.bcc),
        ] {
            if addresses.is_empty() {
                continue;
            }
            let text = addresses.join(", ");
            input.update(cx, |input, cx| input.set(text, usize::MAX, cx));
            let _ = field;
        }
        for field in [Field::To, Field::Cc, Field::Bcc] {
            composer.chipify(field, true, cx);
        }
        // A Bcc is never hidden: the user sees everyone the message goes to.
        composer.show_cc = !mail.cc.is_empty() || !mail.bcc.is_empty();
        let subject = mail.subject.clone();
        composer
            .subject
            .update(cx, |input, cx| input.set(subject, usize::MAX, cx));
        if !mail.body.is_empty() {
            if composer.rich {
                // Above the empty line that `open_compose_from` put there.
                let rest = composer.load.take().unwrap_or_default();
                composer.load = Some(format!("{}{rest}", crate::editor::text_to_html(&mail.body)));
            }
            // In the plain field too, as a draft's is: the editor may turn out not to start.
            if let Some(line) = composer.lines.first() {
                let text = mail.body.replace('\n', " ");
                line.update(cx, |input, cx| input.set(text, usize::MAX, cx));
            }
        }
        // Where the user goes on: the first thing the link left empty.
        if !mail.to.is_empty() {
            self.pending_focus = Some(if mail.subject.is_empty() {
                composer.subject.read(cx).focus_handle(cx)
            } else if composer.rich {
                composer.focus_body = true;
                editor_focus
            } else {
                composer.lines[0].read(cx).focus_handle(cx)
            });
        }
        cx.notify();
    }

    /// Archive or Mark as Read from a notification does what the same action does in the
    /// app, to the thread and account the notification is about; a click opens it.
    /// Copy code on a new mail's notification: Nimbra stays where it is, and says whether the
    /// code was copied. The click took the notification away, so on Windows and Linux another
    /// says so in its place, for a moment; a Mac's would be one banner too many.
    fn copy_notified_code(
        &mut self,
        account: Option<String>,
        thread: String,
        code: String,
        cx: &mut Context<Self>,
    ) {
        const SAID_FOR: Duration = Duration::from_secs(4);
        let account = account.unwrap_or_else(|| self.account_id.clone());
        let copying = crate::background_copy::copy(code.clone(), cx);
        cx.spawn(async move |this, cx| {
            let copied = copying.await;
            let said = if copied {
                t!("system-notification-code-copied")
            } else {
                t!("system-notification-code-failed")
            };
            this.update(cx, |this, cx| {
                this.tell(said.clone());
                cx.notify();
            })
            .ok();
            if cfg!(target_os = "macos") {
                return;
            }
            let id = format!("acct:{account}:{thread}");
            // Not copied, it stays: the code is there to type.
            let body = if copied { "" } else { code.as_str() };
            crate::notify::show(&id, &said, body, false);
            if copied {
                cx.background_executor().timer(SAID_FOR).await;
                crate::notify::withdraw(&account, &thread);
            }
        })
        .detach();
    }

    pub(super) fn answer_notification(
        &mut self,
        account: Option<String>,
        thread: String,
        action: NoteAction,
        cx: &mut Context<Self>,
    ) {
        let account = account.unwrap_or_else(|| self.account_id.clone());
        let change = match action {
            NoteAction::Open => {
                self.open_thread(format!("acct:{account}:{thread}"), cx);
                return;
            }
            NoteAction::Archive => mail::Change::Archive,
            NoteAction::MarkRead => mail::Change::MarkRead,
            NoteAction::Trash => mail::Change::Trash,
        };
        if thread == "more" {
            return;
        }
        if let Some(row) = self
            .mails
            .iter()
            .position(|m| m.matches_copy(&self.account_id, &account, &thread))
            .filter(|row| !self.done[*row] && self.visible().contains(row))
        {
            match change {
                // As Done does, but in the background: the window stays where it was.
                mail::Change::Archive if self.done_change() == Some(mail::Change::Archive) => {
                    self.remove_quietly(row, change, cx);
                    return;
                }
                mail::Change::Trash => {
                    self.remove_quietly(row, change, cx);
                    return;
                }
                mail::Change::MarkRead => {
                    self.set_unread(row, false, cx);
                    for (dup_account, dup_id) in self.mails[row].all_copy_targets(&self.account_id)
                    {
                        crate::notify::withdraw(dup_account, dup_id);
                    }
                    return;
                }
                _ => {}
            }
        }
        // Not in the open list: changed in Gmail all the same, through its account.
        let Some(client) = self.client_for(Some(&account)) else {
            // Not connected yet, as when the banner opened Nimbra: done once it is.
            self.pending_notes
                .push((std::time::Instant::now(), account, thread, action));
            // A last look once the wait is over, in case nothing else changes meanwhile.
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(NOTE_WAIT + Duration::from_secs(1))
                    .await;
                this.update(cx, |_, cx| cx.notify()).ok();
            })
            .detach();
            return;
        };
        // The new mail kept for when its mailbox opens (`arrived`), and the lists kept for a
        // return, follow the change: they would show it as it came in.
        let is = |m: &Mail| {
            m.id.as_deref() == Some(thread.as_str())
                && m.account.as_ref().unwrap_or(&self.account_id) == &account
        };
        let kept = self.cache.values().flatten().find(|m| is(m)).cloned();
        let arrived = self.pending.rows_of(&account, &thread).next().cloned();
        let Some(mut mail) = arrived.or(kept) else {
            self.sync_thread(client, account, thread, change, false, cx);
            return;
        };
        mail.account = Some(account.clone());
        // Where the list shows it as one row with other accounts' copies, it is one here too.
        let copies = if self.look.deduplicate_mail {
            self.copies_elsewhere(&mail)
        } else {
            Vec::new()
        };
        self.change_unlisted(&mail, &account, change, cx);
        for copy in copies {
            self.change_copy(&copy, change, cx);
        }
    }

    /// Carries out the notification answers whose account has connected since. One that
    /// waited too long is dropped, and the user told.
    fn retry_notifications(&mut self, cx: &mut Context<Self>) {
        for (since, account, thread, action) in std::mem::take(&mut self.pending_notes) {
            if self.client_for(Some(&account)).is_some() {
                self.answer_notification(Some(account), thread, action, cx);
            } else if since.elapsed() < NOTE_WAIT {
                self.pending_notes.push((since, account, thread, action));
            } else {
                self.say_failure(match action {
                    NoteAction::MarkRead => t!("system-notification-mark-read-failed"),
                    NoteAction::Trash => t!("system-notification-trash-failed"),
                    _ => t!("system-notification-archive-failed"),
                });
                cx.notify();
            }
        }
    }

    /// Drops idle push connections and wakes any in-flight `wait_for_change` on every
    /// connected account so the next look checks the server afresh.
    pub(super) fn reset_watches(&self) {
        if let Some(client) = &self.connection {
            client.reset_watch();
        }
        for client in self.others.values() {
            client.reset_watch();
        }
    }

    /// The Mac woke or the network came back: once that has settled, stale push connections
    /// are reset, mail is checked and anything waiting for the connection is sent, instead of
    /// waiting for the next pause's end.
    fn check_when_settled(&mut self, cx: &mut Context<Self>) {
        let turn = SETTLING.with(|n| {
            n.set(n.get() + 1);
            n.get()
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            if SETTLING.with(|n| n.get()) == turn {
                this.update(cx, |this, _| {
                    this.reset_watches();
                    this.wake_fills();
                    this.start_afresh();
                })
                .ok();
                crate::integration::end_pauses();
            }
        })
        .detach();
    }

    /// Unread threads in the shown account's inbox, for the Dock and the sidebar. While the
    /// whole inbox is on screen (open, and no further page), it is counted from the list,
    /// so an inbox that shows nothing unread never has a count: the server's own number can
    /// lag behind what was just read or archived, and IMAP's counts messages, not threads.
    pub(super) fn inbox_unread(&self) -> u32 {
        // Another Space's page (`space_swipe.rs`): the list on screen is not its.
        let listed_whole = !self.sidebar_preview
            && self.mailbox == View::Inbox
            && self.query.is_empty()
            && self.status == Status::Ready
            && self.paged.contains(&View::Inbox)
            && !self.next_pages.contains_key(&View::Inbox);
        if listed_whole {
            let unread = self
                .visible()
                .into_iter()
                .filter(|&i| self.mails[i].unread)
                .count();
            return u32::try_from(unread).unwrap_or(u32::MAX);
        }
        self.counts
            .get("INBOX")
            .map_or(0, |(unread, _)| *unread)
            .saturating_sub(self.screened_unread(&self.account_id, View::Inbox))
    }

    /// The Dock icon's number: unread conversations in every signed-in account's inbox, and
    /// with Count: All folders in their own folders and labels too. The menu bar icon shows
    /// the same number when its count is on, whether or not the Dock's is (with the Dock
    /// hidden, it is the only one seen) and whatever macOS allows the Dock icon. On Windows
    /// the tray icon shows what the taskbar button does, which goes when the window closes.
    pub(super) fn update_badge(&mut self) {
        let dock = self.settings.dock_badge && crate::notify::badges_allowed();
        let menu_bar = crate::tray::counts_unread();
        let count = if dock || menu_bar {
            self.badge_count()
        } else {
            0
        };
        let on_dock = if dock { count } else { 0 };
        if self.badge != Some(on_dock) {
            // A test's app has no icon there, and asking for one makes it known to the Mac.
            if !cfg!(test) {
                crate::system::set_badge(on_dock);
            }
            self.badge = Some(on_dock);
        }
        crate::tray::set_count(if menu_bar {
            count
        } else if cfg!(target_os = "windows") {
            on_dock
        } else {
            0
        });
    }

    /// Whether either icon or a desktop widget counts unread mail: Badge counts and the
    /// Spaces on the badge apply to all of them.
    pub(super) fn counts_unread(&self) -> bool {
        #[cfg(target_os = "macos")]
        if self.widgets_count() {
            return true;
        }
        self.settings.dock_badge || crate::tray::counts_unread()
    }

    /// The badge's number for every account connected, whatever Space is shown, leaving out
    /// the muted ones and the Spaces kept off it (`off_badge`): their unread still shows in
    /// the app.
    pub(super) fn badge_count(&self) -> u32 {
        if self.sample_with_spaces() {
            return self.sample_badge();
        }
        let shown = (self.connection.is_some() && !off_badge(&self.settings, &self.account_id))
            .then(|| self.inbox_unread());
        let unread: HashMap<String, u32> = self
            .account_unread
            .iter()
            .map(|(id, n)| {
                let waiting = self.screened_unread(id, View::Inbox);
                (id.clone(), n.saturating_sub(waiting))
            })
            .collect();
        let raw = badge(
            self.settings.badge_count,
            &self.account_id,
            shown,
            &unread,
            &self.unread_elsewhere,
            |id| self.others.contains_key(id) && !off_badge(&self.settings, id),
        );
        // With an account off the badge, its copies are not in the number: which of the
        // unread are extra is not known, and mail is never left uncounted.
        let all = self
            .settings
            .accounts
            .iter()
            .all(|a| !off_badge(&self.settings, &a.id));
        let extra = if self.look.deduplicate_mail && all {
            self.duplicate_unread_overlap
        } else {
            0
        };
        raw.saturating_sub(extra)
    }

    /// Whether the badge counts every folder now, so each account's unread outside its
    /// inbox is kept (`unread_elsewhere`).
    pub(super) fn wants_elsewhere(&self) -> bool {
        self.counts_unread() && self.settings.badge_count == BadgeCount::AllFolders
    }

    /// Whether new mail filed in the user's own folders notifies (Notify about: All folders).
    pub(super) fn notifies_filed(&self) -> bool {
        self.settings.notifications && self.settings.notify_about == NotifyAbout::AllFolders
    }

    /// Which of this account's new mail notifies: as `Settings::notifies_only` says, and
    /// none with a muted label or in a muted folder (`Settings::muted_labels_of`).
    pub(super) fn notifies_only(&self, account: &str) -> (CategoryStyle, super::mailbox::Muted) {
        let style = self
            .settings
            .accounts
            .iter()
            .find(|a| a.id == account)
            .map_or(CategoryStyle::Off, |a| self.settings.notifies_only(a));
        // Where mail is in folders (IMAP's and JMAP's), what is no tag is one.
        let in_folders =
            self.has_folders(account) || self.kind_of(account) == Some(AccountKind::Jmap);
        let tags: Vec<&str> = self
            .labels_of(account)
            .iter()
            .filter(|label| crate::keyboard::is_tag(label))
            .map(|label| label.id.as_str())
            .collect();
        let (folders, labels) = self
            .settings
            .muted_labels_of(account)
            .into_iter()
            .partition(|id| in_folders && !tags.contains(&id.as_str()));
        (style, super::mailbox::Muted { labels, folders })
    }

    /// Whether new mail filed in the user's own folders is screened for blocked senders:
    /// when it notifies, or when the badge counts it.
    pub(super) fn screens_filed(&self) -> bool {
        self.notifies_filed() || self.wants_elsewhere()
    }

    /// Asks `account` (every connected one with `None`) for its unread outside the inbox,
    /// in the background, while the badge counts every folder. A number asked for before a
    /// change made here is dropped, as the inbox's is (`Tally::fresh`): the next check asks
    /// again.
    pub(super) fn count_elsewhere(&mut self, account: Option<&str>, cx: &mut Context<Self>) {
        if !self.wants_elsewhere() {
            return;
        }
        let shown = self
            .connection
            .clone()
            .map(|client| (self.account_id.clone(), client));
        let clients: Vec<(String, Arc<mail::Client>)> = shown
            .into_iter()
            .chain(self.others.iter().map(|(id, c)| (id.clone(), c.clone())))
            .filter(|(id, _)| account.is_none_or(|only| only == id))
            .collect();
        let stamp = self.tally.stamp();
        for (id, client) in clients {
            cx.spawn(async move |this, cx| {
                let counted = cx
                    .background_executor()
                    .spawn(async move { nimbra_core::mail::Provider::unread_elsewhere(&*client) })
                    .await;
                this.update(cx, |this, cx| {
                    this.log_elsewhere(&id, &counted);
                    // Offline or refused: the last number stays until the next check.
                    let Ok(unread) = counted else {
                        return;
                    };
                    if this.wants_elsewhere() && this.tally.fresh(&id, stamp) {
                        this.unread_elsewhere.insert(id.clone(), unread);
                        this.keep_tally(&id);
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    /// Says in the log what counting `account`'s own folders gave, when it is not what it
    /// gave last time: a number, or why there is none. By the account's place in Settings ›
    /// Accounts, as Diagnostics lists them, never its address.
    fn log_elsewhere(&self, account: &str, counted: &anyhow::Result<u32>) {
        let said = match counted {
            Ok(unread) => format!("{unread} unread"),
            Err(error) => format!("not counted ({error:#})"),
        };
        let changed = ELSEWHERE_LOGGED.with(|logged| {
            logged
                .borrow_mut()
                .insert(account.to_string(), said.clone())
                != Some(said.clone())
        });
        if changed {
            let place = self
                .settings
                .accounts
                .iter()
                .position(|a| a.id == account)
                .map_or_else(|| "?".to_string(), |i| (i + 1).to_string());
            eprintln!("nimbra: account {place}'s own folders: {said}");
        }
    }

    /// Badge app icon, the menu bar's count or what they count changed in Settings: every
    /// account is counted at once, or what was counted is let go.
    pub(super) fn badge_changed(&mut self, cx: &mut Context<Self>) {
        if self.wants_elsewhere() {
            self.count_elsewhere(None, cx);
        } else {
            self.unread_elsewhere.clear();
        }
        self.update_badge();
    }

    /// Settings › Appearance › Interface size, ⌥⌘+, ⌥⌘- and ⌥⌘0: draws every window at
    /// `percent` (kept to a step, `ui::interface_size`), times the system's text size while
    /// it is followed.
    pub(super) fn set_interface_zoom(&mut self, percent: u16, cx: &mut Context<Self>) {
        self.settings.interface_zoom = crate::ui::interface_size(percent);
        crate::ui::apply_interface_size(self.settings.interface_zoom);
        self.zoom_changed(cx);
        self.save_settings(cx);
    }

    /// Every window at the zoom now set: the main window grown to its smallest size at it
    /// (as far as the screen has room), menus and toasts closed (their own windows, sized
    /// for the zoom they opened at), all drawn again.
    fn zoom_changed(&mut self, cx: &mut Context<Self>) {
        grow_to_fit_zoom(cx);
        self.close_menu_window(cx);
        cx.refresh_windows();
        cx.notify();
    }

    /// Settings › General › Language: speaks `language` (None: the system's) in every
    /// window and the menu bar from now on; remembered.
    pub(super) fn set_language(&mut self, language: Option<String>, cx: &mut Context<Self>) {
        self.settings.language = language;
        crate::i18n::set(crate::i18n::resolve(self.settings.language.as_deref()));
        if !self.is_demo() {
            self.relabel_times();
        }
        if self.palette {
            self.palette_language_changed(cx);
        }
        // Menus and toasts are their own windows, drawn in the language they opened in.
        self.close_menu_window(cx);
        crate::apply_shortcuts(cx);
        crate::notify::set_buttons();
        self.save_settings(cx);
        cx.refresh_windows();
        cx.notify();
    }

    /// The zoom drawn at again, from the interface size and the system's text size (which
    /// may have changed, or stopped being followed): every window redrawn if it changed.
    /// The main window moving to another screen asks too: the zoom is the same on every
    /// screen, but kept for when it isn't.
    pub(super) fn refit_zoom(&mut self, cx: &mut Context<Self>) {
        if crate::ui::apply_interface_size(self.settings.interface_zoom) {
            self.zoom_changed(cx);
        }
    }

    /// ⌥⌘+ and ⌥⌘-: the next interface size up or down, stopping at either end.
    pub(super) fn step_zoom(&mut self, by: isize, cx: &mut Context<Self>) {
        let steps = crate::ui::ZOOM_STEPS;
        let now = crate::ui::interface_size(self.settings.interface_zoom);
        let at = steps.iter().position(|s| *s == now).unwrap_or(1) as isize;
        let to = (at + by).clamp(0, steps.len() as isize - 1) as usize;
        self.set_interface_zoom(steps[to], cx);
    }

    /// Settings › Appearance: whether the system's text size is followed, and the contrast;
    /// remembered (`display.json`), and followed at once.
    pub(super) fn set_display_prefs(
        &mut self,
        prefs: crate::display_prefs::DisplayPrefs,
        cx: &mut Context<Self>,
    ) {
        crate::display_prefs::set(prefs);
        self.display_options_changed(cx);
    }

    /// The system's accessibility display settings changed (`Event::DisplayOptions`), or
    /// how they are followed did (Settings › Appearance): read again, then the zoom, the
    /// sidebar's glass, the colours and every window follow.
    pub(super) fn display_options_changed(&mut self, cx: &mut Context<Self>) {
        crate::integration::read_display_options();
        self.refit_zoom(cx);
        // After this update: the main window's view is this one, already being updated.
        if let Some(main) = crate::main_window(cx) {
            cx.defer(move |cx| {
                main.update(cx, |_, window, _| {
                    crate::blur::apply(window, crate::ui::sidebar_blur());
                    #[cfg(target_os = "linux")]
                    window.set_background_appearance(crate::ui::main_window_background());
                })
                .ok();
            });
        }
        self.apply_theme(cx);
        cx.refresh_windows();
    }

    pub(super) fn set_theme(&mut self, choice: ThemeChoice, cx: &mut Context<Self>) {
        self.settings.theme = choice;
        self.save_settings(cx);
        self.apply_theme(cx);
    }

    pub(super) fn set_theme_colors(
        &mut self,
        colors: crate::theme::Colors,
        cx: &mut Context<Self>,
    ) {
        // Custom the first time starts from the colours shown until then.
        if colors == crate::theme::Colors::Custom && self.settings.custom_colors.is_none() {
            self.set_custom_colors(crate::theme::custom_from(self.settings.theme_colors));
        }
        self.settings.theme_colors = colors;
        self.save_settings(cx);
        crate::theme::set_colors(colors);
        cx.refresh_windows();
    }

    /// The colours chosen and the custom ones, both at once (a pasted theme, or what it
    /// replaced).
    pub(super) fn replace_colors(
        &mut self,
        colors: crate::theme::Colors,
        custom: Option<crate::settings::CustomColors>,
        cx: &mut Context<Self>,
    ) {
        crate::theme::set_custom(custom.clone());
        self.settings.custom_colors = custom;
        self.set_theme_colors(colors, cx);
    }

    fn set_custom_colors(&mut self, custom: crate::settings::CustomColors) {
        crate::theme::set_custom(Some(custom.clone()));
        self.settings.custom_colors = Some(custom);
    }

    /// One of the custom colours (`theme::CUSTOM_ROLES`, in order) of the light or dark
    /// theme, as `0xRRGGBB`.
    pub(super) fn set_custom_color(
        &mut self,
        dark: bool,
        role: usize,
        hex: u32,
        cx: &mut Context<Self>,
    ) {
        let mut custom = self
            .settings
            .custom_colors
            .clone()
            .unwrap_or_else(|| crate::theme::custom_from(crate::theme::Colors::Nimbra));
        let side = if dark {
            &mut custom.dark
        } else {
            &mut custom.light
        };
        let slot = [
            &mut side.background,
            &mut side.text,
            &mut side.sidebar,
            &mut side.sidebar_text,
            &mut side.accent,
            &mut side.gradient_end,
            &mut side.alert,
            &mut side.star,
            &mut side.done,
        ]
        .into_iter()
        .nth(role);
        let Some(slot) = slot else { return };
        *slot = format!("#{hex:06x}");
        self.set_custom_colors(custom);
        self.save_settings(cx);
        cx.refresh_windows();
    }

    /// The custom sidebar's label icons all in its plain colour, or each in its own.
    pub(super) fn set_custom_icons_plain(
        &mut self,
        dark: bool,
        plain: bool,
        cx: &mut Context<Self>,
    ) {
        let mut custom = self
            .settings
            .custom_colors
            .clone()
            .unwrap_or_else(|| crate::theme::custom_from(crate::theme::Colors::Nimbra));
        if dark {
            custom.dark.sidebar_icons_plain = plain;
        } else {
            custom.light.sidebar_icons_plain = plain;
        }
        self.set_custom_colors(custom);
        self.save_settings(cx);
        cx.refresh_windows();
    }

    /// Custom colours copied from a preset, light and dark.
    pub(super) fn start_custom_from(
        &mut self,
        preset: crate::theme::Colors,
        cx: &mut Context<Self>,
    ) {
        self.set_custom_colors(crate::theme::custom_from(preset));
        self.save_settings(cx);
        cx.refresh_windows();
    }

    /// Makes every window, and AppKit's own panels and window buttons, follow the choice.
    pub(super) fn apply_theme(&mut self, cx: &mut Context<Self>) {
        let forced = match self.settings.theme {
            // NIMBRA_THEME (screenshots and test copies) wins over what is saved.
            _ if std::env::var_os("NIMBRA_THEME").is_some() => {
                Some(std::env::var("NIMBRA_THEME").as_deref() != Ok("light"))
            }
            ThemeChoice::Light => Some(false),
            ThemeChoice::Dark => Some(true),
            ThemeChoice::System => None,
        };
        if APPLIED.with(|applied| applied.replace(Some(forced))) != Some(forced) {
            crate::integration::set_app_appearance(forced);
        }
        // A Windows contrast theme is light or dark whatever was picked: its colours are
        // the interface's (`theme::forced`).
        let contrast_theme = crate::integration::display_options().forced_colors;
        self.dark = match contrast_theme {
            Some(colors) => colors.dark(),
            None => forced.unwrap_or_else(|| system_is_dark(cx)),
        };
        crate::theme::set_dark(self.dark);
        crate::integration::set_menu_check(
            &[t!("menu-view").as_ref(), t!("menu-appearance").as_ref()],
            &theme_label(self.settings.theme),
        );
        // Menus, cards and notices open now, in windows of their own, follow too.
        cx.refresh_windows();
        cx.notify();
    }
}

impl Nimbra {
    /// NIMBRA_SCREEN=update-download: the progress of a pretend download, then its notice.
    pub(super) fn pretend_update_download(&mut self, cx: &mut Context<Self>) {
        use crate::update::{Progress, Stage};
        const TOTAL: u64 = 24 * 1024 * 1024;
        cx.spawn(async move |this, cx| {
            let set = |progress: Option<Progress>,
                       this: &gpui::WeakEntity<Nimbra>,
                       cx: &mut gpui::AsyncApp| {
                this.update(cx, |this, cx| {
                    this.update_progress = progress;
                    cx.notify();
                })
                .is_ok()
            };
            cx.background_executor().timer(Duration::from_secs(1)).await;
            for step in 0..=60u64 {
                let stage = Stage::Downloading {
                    done: TOTAL * step / 60,
                    total: Some(TOTAL),
                };
                let progress = Progress {
                    version: "0.1.4".into(),
                    stage,
                };
                if !set(Some(progress), &this, cx) {
                    return;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
            }
            let verifying = Progress {
                version: "0.1.4".into(),
                stage: Stage::Verifying,
            };
            set(Some(verifying), &this, cx);
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.show_update_ready("0.1.4", cx);
                this.update_ready = Some("0.1.4".into());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The update's card says `version` is ready, with its Restart button, for as long as a
    /// notice would stay; the sidebar keeps offering the restart after that.
    pub(super) fn show_update_ready(&mut self, version: &str, cx: &mut Context<Self>) {
        let ready = crate::update::Progress {
            version: version.to_string(),
            stage: crate::update::Stage::Ready,
        };
        let seconds = (4. + update_notice(version).chars().count() as f32 / 25.).min(20.);
        self.show_update_card(ready, seconds, cx);
    }

    /// Linux: "Nimbra 0.1.28 is available", with its Update button, in the update's card.
    pub(super) fn show_update_available(&mut self, version: &str, cx: &mut Context<Self>) {
        let available = crate::update::Progress {
            version: version.to_string(),
            stage: crate::update::Stage::Available,
        };
        let seconds = (4. + available_notice(version).chars().count() as f32 / 25.).min(20.);
        self.show_update_card(available, seconds, cx);
    }

    /// "Already up to date", in the update's card, for a few seconds.
    pub(super) fn show_up_to_date(&mut self, cx: &mut Context<Self>) {
        let current = crate::update::Progress {
            version: env!("CARGO_PKG_VERSION").to_string(),
            stage: crate::update::Stage::Current,
        };
        self.show_update_card(current, 3.5, cx);
    }

    /// Shows `ready` in the update's card at the bottom of the window for `seconds`.
    fn show_update_card(
        &mut self,
        ready: crate::update::Progress,
        seconds: f32,
        cx: &mut Context<Self>,
    ) {
        self.update_progress = Some(ready.clone());
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs_f32(seconds))
                .await;
            this.update(cx, |this, cx| {
                if this.update_progress.as_ref() == Some(&ready) {
                    this.update_progress = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}

/// The update's card while a check that was asked for reads the feed.
fn checking() -> crate::update::Progress {
    crate::update::Progress {
        version: env!("CARGO_PKG_VERSION").to_string(),
        stage: crate::update::Stage::Checking,
    }
}

/// What the update's card says while it checks.
pub(super) fn checking_text() -> SharedString {
    t!("system-update-card-checking")
}

/// What the update's card says when asked and there is nothing newer.
pub(super) fn up_to_date_text() -> SharedString {
    t!("system-update-card-current")
}

/// Linux: what the update's card says when the system can install a newer version (beside
/// its Update button).
pub(super) fn available_notice(version: &str) -> SharedString {
    t!("system-update-available", version = version)
}

/// What an update run is doing, for what its error says.
#[derive(Clone, Copy)]
pub(super) enum Job {
    Check,
    Install,
}

/// What the update's card says once the new version is ready (beside its Restart button).
pub(super) fn update_notice(version: &str) -> SharedString {
    t!("system-update-card-ready", version = version)
}

/// A main window smaller than its smallest size at the zoom grows to it, as far as its
/// screen has room (`ui::min_window_size`): past that its panes give way. Deferred: it is
/// asked for while the app is being updated, and a resize tells the app again.
fn grow_to_fit_zoom(cx: &mut gpui::App) {
    cx.defer(|cx| {
        let Some(main) = crate::main_window(cx) else {
            return;
        };
        let room = crate::ui::main_screen_room(cx);
        main.update(cx, |_, window, _| {
            let now = window.bounds().size;
            let least = crate::ui::min_window_size(crate::ui::MIN_WINDOW, crate::ui::zoom(), room);
            if !window.is_maximized() && (now.width < least.width || now.height < least.height) {
                window.resize(gpui::size(
                    now.width.max(least.width),
                    now.height.max(least.height),
                ));
            }
        })
        .ok();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flip_to_what_the_mac_shows_follows_the_mac() {
        assert_eq!(flipped(true, false), ThemeChoice::System);
        assert_eq!(flipped(false, true), ThemeChoice::System);
    }

    #[test]
    fn the_badge_counts_what_was_kept_until_the_first_check() {
        // What each account's store kept at the last quit, read at launch.
        let kept = |inbox, elsewhere| crate::tally::Kept {
            counts: crate::tally::Counts::from([("INBOX".to_string(), (inbox, 0))]),
            inbox: Some(inbox),
            elsewhere: Some(elsewhere),
        };
        // The shown account's: its sidebar counts (the inbox's among them), its own folders.
        let mut counts = crate::tally::Counts::new();
        let mut a_elsewhere = None;
        kept(2, 5).restore(&mut counts, None, Some(&mut a_elsewhere));
        // Another's: its inbox and its own folders.
        let (mut b_inbox, mut b_elsewhere) = (None, None);
        kept(3, 4).restore(
            &mut crate::tally::Counts::new(),
            Some(&mut b_inbox),
            Some(&mut b_elsewhere),
        );
        let account_unread = HashMap::from([("b".to_string(), b_inbox.unwrap())]);
        let unread_elsewhere = HashMap::from([
            ("a".to_string(), a_elsewhere.unwrap()),
            ("b".to_string(), b_elsewhere.unwrap()),
        ]);
        let shown = counts.get("INBOX").map(|(unread, _)| *unread);
        let sum = |count| {
            badge(
                count,
                "a",
                shown,
                &account_unread,
                &unread_elsewhere,
                |_| true,
            )
        };
        assert_eq!(sum(BadgeCount::Inbox), 2 + 3);
        assert_eq!(sum(BadgeCount::AllFolders), 2 + 3 + 5 + 4);
    }

    #[test]
    fn a_flip_away_from_the_mac_is_kept() {
        assert_eq!(flipped(false, false), ThemeChoice::Dark);
        assert_eq!(flipped(true, true), ThemeChoice::Light);
    }
}

/// What reaches the app from the system (`integration`), as `on_system_event` gets it.
#[cfg(test)]
mod window_tests {
    use super::*;
    use crate::app::app_tests::{asked_of, rows, sent, signed_in, undo_time, wait, write_new};
    use nimbra_core::testing::Fake;

    fn event(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, event: Event) {
        nimbra.update(cx, |nimbra, cx| nimbra.on_system_event(event, cx));
        cx.run_until_parked();
    }

    /// A link as another app hands it over (a script, Alfred, Shortcuts).
    fn from_app(link: &str) -> Event {
        Event::OpenUrls(vec![link.into()])
    }

    /// The account the open composer writes from, and the address From shows.
    fn writes_from(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (String, String) {
        nimbra.read_with(cx, |nimbra, _| {
            let account = nimbra.compose_from().expect("a composer");
            let alias = nimbra.compose.as_ref().and_then(|c| c.from.clone());
            let address = alias.map_or_else(
                || {
                    nimbra
                        .account_ref(&account)
                        .map(|a| a.email.clone())
                        .unwrap_or_default()
                },
                |person| person.address,
            );
            (account, address)
        })
    }

    #[test]
    fn a_link_from_another_app_writes_from_the_address_it_names() {
        let (work, home) = (
            crate::app::app_tests::server_with("me@work.example", "w1"),
            crate::app::app_tests::server_with("me@home.example", "h1"),
        );
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) = crate::app::app_tests::launched_with(&mut app, &[work, home]);
        // The home account can also send as papers@uni.example (Settings › Composing).
        nimbra.update(cx, |nimbra, _| {
            let home = nimbra.settings.accounts.iter_mut().find(|a| a.id == ids[1]);
            home.expect("the home account")
                .aliases
                .push(crate::settings::Alias {
                    address: "papers@uni.example".into(),
                    name: "Me".into(),
                    ..Default::default()
                });
        });
        let close = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
            nimbra.update(cx, |nimbra, cx| {
                nimbra.compose = None;
                cx.notify();
            });
            cx.run_until_parked();
        };

        // The second account's own address, in any case.
        event(
            &nimbra,
            cx,
            from_app("mailto:ana@example.com?from=ME@home.example&subject=Hi"),
        );
        assert_eq!(
            writes_from(&nimbra, cx),
            (ids[1].clone(), "me@home.example".into())
        );
        close(&nimbra, cx);

        // One of its aliases: that account, From that address.
        event(
            &nimbra,
            cx,
            from_app("mailto:ana@example.com?from=papers@uni.example"),
        );
        assert_eq!(
            writes_from(&nimbra, cx),
            (ids[1].clone(), "papers@uni.example".into())
        );
        close(&nimbra, cx);

        // An address that is none of the user's: the default, as without it.
        event(
            &nimbra,
            cx,
            from_app("mailto:ana@example.com?from=someone@else.example"),
        );
        let default = writes_from(&nimbra, cx);
        assert_ne!(default.1, "someone@else.example");
        assert_eq!(
            default.0, ids[0],
            "the first account, as Send new messages from says"
        );
        close(&nimbra, cx);

        // A link clicked in mail never chooses: from= there is ignored.
        nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[0].clone(), cx));
        cx.run_until_parked();
        event(
            &nimbra,
            cx,
            mailto("mailto:ana@example.com?from=me@home.example"),
        );
        assert_ne!(
            writes_from(&nimbra, cx).0,
            ids[1],
            "not the account the link names"
        );
    }

    fn mailto(link: &str) -> Event {
        Event::Mailto {
            link: link.into(),
            account: None,
            window: None,
        }
    }

    fn notice(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<SharedString> {
        nimbra.read_with(cx, |nimbra, _| nimbra.notice.clone())
    }

    fn inbox() -> std::sync::Arc<Fake> {
        let fake = Fake::new("me@example.com");
        fake.add(Fake::thread("t1", &["INBOX", "UNREAD"], 3_000));
        fake.add(Fake::thread("t2", &["INBOX"], 2_000));
        fake.add(Fake::thread("t3", &["INBOX"], 1_000));
        fake
    }

    fn note(account: Option<String>, thread: &str, action: NoteAction) -> Event {
        Event::Notification {
            account,
            thread: thread.into(),
            action,
        }
    }

    #[test]
    fn a_mailto_message_keeps_its_text_when_the_editor_cannot_start() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        // The first message of the run, where the rich editor can't start (as in the tests,
        // or on Linux without WPE WebKit): it is written in the plain fields.
        let link = "mailto:mira@example.com?subject=Lunch&body=See%20you%20at%20noon";
        event(&nimbra, cx, mailto(link));
        let typed = nimbra.update(cx, |nimbra, cx| {
            let composer = nimbra.compose.as_ref().expect("a new message");
            (composer.rich, composer.typed(cx))
        });
        assert_eq!(typed, (false, "See you at noon".to_string()));
    }

    #[test]
    fn the_first_mailto_link_from_another_app_is_written_as_it_asks_and_sent() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let links = vec![
            "https://example.com/page".to_string(),
            "mailto:mira@example.com?subject=Lunch&body=See%20you%20at%20noon".to_string(),
            "mailto:other@example.com".to_string(),
        ];
        // The first message of the run, where the rich editor can't start (as in the tests,
        // or on Linux without WPE WebKit): it is written in the plain fields.
        event(&nimbra, cx, Event::OpenUrls(links));
        cx.simulate_keystrokes("secondary-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        let lunch = (
            "mira@example.com".to_string(),
            "Lunch".to_string(),
            "See you at noon".to_string(),
        );
        assert_eq!(sent(&fake), [lunch]);
    }

    #[test]
    fn a_web_link_from_another_app_opens_no_message() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        event(
            &nimbra,
            cx,
            Event::OpenUrls(vec!["https://example.com".into()]),
        );
        assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_none()));
        assert_eq!(notice(&nimbra, cx), None, "not taken for a mailto link");
    }

    #[test]
    fn a_mailto_link_never_goes_into_a_message_being_written() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "ana@example.com", "Plans", "Tomorrow");
        event(&nimbra, cx, mailto("mailto:mira@example.com?subject=Lunch"));
        assert_eq!(notice(&nimbra, cx), Some(t!("system-mailto-busy")));
        cx.simulate_keystrokes("secondary-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        let plans = (
            "ana@example.com".to_string(),
            "Plans".to_string(),
            "Tomorrow".to_string(),
        );
        assert_eq!(sent(&fake), [plans]);
    }

    #[test]
    fn new_message_from_the_apps_icon_opens_one_or_leaves_the_one_being_written() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        // What the launcher's action starts Nimbra with (linux/com.riangle.nimbra.desktop).
        event(&nimbra, cx, from_app("mailto:"));
        assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_some()));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        write_new(cx, "ana@example.com", "Plans", "Tomorrow");
        event(&nimbra, cx, from_app("mailto:"));
        assert_eq!(notice(&nimbra, cx), None, "it is no link to open again");
        cx.simulate_keystrokes("secondary-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        let plans = (
            "ana@example.com".to_string(),
            "Plans".to_string(),
            "Tomorrow".to_string(),
        );
        assert_eq!(sent(&fake), [plans]);
    }

    #[test]
    fn a_notification_marks_its_thread_read_archives_or_trashes_it() {
        let fake = inbox();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        event(&nimbra, cx, note(None, "t1", NoteAction::MarkRead));
        assert_eq!(asked_of(&fake, "t1"), ["MarkRead"]);
        assert_eq!(rows(&nimbra, cx)[0], "t1", "read, it stays listed");
        event(&nimbra, cx, note(None, "t2", NoteAction::Archive));
        assert_eq!(asked_of(&fake, "t2"), ["Archive"]);
        event(&nimbra, cx, note(None, "t3", NoteAction::Trash));
        assert_eq!(asked_of(&fake, "t3"), ["Trash"]);
        // "more" stands for several threads: only opening it means something.
        event(&nimbra, cx, note(None, "more", NoteAction::Archive));
        assert!(asked_of(&fake, "more").is_empty());
    }

    #[test]
    fn copy_code_on_a_notification_copies_the_code_and_says_so() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, inbox());
        let copy = Event::CopyCode {
            account: None,
            thread: "t1".into(),
            code: "482913".into(),
        };
        event(&nimbra, cx, copy);
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("482913"));
        assert_eq!(
            notice(&nimbra, cx),
            Some(t!("system-notification-code-copied"))
        );
    }

    #[test]
    fn only_a_click_on_a_notification_brings_nimbra_forward() {
        assert!(NoteAction::Open.brings_forward());
        for button in [NoteAction::Archive, NoteAction::MarkRead, NoteAction::Trash] {
            assert!(
                !button.brings_forward(),
                "{button:?} acts in the background"
            );
        }
    }

    #[test]
    fn a_notification_archives_a_listed_thread_without_the_undo_pill() {
        let fake = inbox();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let listed = |cx: &mut gpui::VisualTestContext| {
            rows(&nimbra, cx)
                .iter()
                .any(|row| row.trim_end_matches(['*', '+']) == "t2")
        };
        assert!(listed(cx));
        event(&nimbra, cx, note(None, "t2", NoteAction::Archive));
        assert_eq!(asked_of(&fake, "t2"), ["Archive"]);
        assert!(!listed(cx), "gone from the list");
        // The pill would bring the window forward (a child window of it on a Mac).
        assert!(nimbra.read_with(cx, |nimbra, _| nimbra.undo_window.is_none()));
    }

    #[test]
    fn a_notification_changes_a_new_thread_of_an_account_not_shown() {
        for (action, asked, left) in [
            (NoteAction::Trash, "Trash", None),
            (NoteAction::Archive, "Archive", None),
            (NoteAction::MarkRead, "MarkRead", Some(false)),
        ] {
            let work = crate::app::app_tests::server_with("me@work.example", "w1");
            let home = Fake::new("me@home.example");
            let mut app = gpui::TestAppContext::single();
            let (_one, ids, nimbra, cx) =
                crate::app::app_tests::launched_with(&mut app, &[work.clone(), home.clone()]);
            cx.run_until_parked();
            // Just arrived, as its notification shows.
            let new = Fake::thread("h1", &["INBOX", "UNREAD"], 1_000);
            home.add(new.clone());
            let unread_here = nimbra.update(cx, |nimbra, cx| {
                nimbra.arrived(&ids[1], vec![crate::data::Mail::from_summary(new)], cx);
                nimbra.account_unread.insert(ids[1].clone(), 1);
                nimbra.counts.get("INBOX").copied()
            });
            event(&nimbra, cx, note(Some(ids[1].clone()), "h1", action));
            assert_eq!(asked_of(&home, "h1"), [asked]);
            assert!(asked_of(&work, "h1").is_empty());
            nimbra.read_with(cx, |nimbra, _| {
                assert_eq!(nimbra.account_unread[&ids[1]], 0, "{asked}");
                assert_eq!(nimbra.counts.get("INBOX").copied(), unread_here);
            });
            // Its inbox, shown next, has it as the change left it.
            nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
            cx.run_until_parked();
            let listed = nimbra.read_with(cx, |nimbra, _| {
                nimbra.mails.iter().map(|m| m.unread).collect::<Vec<_>>()
            });
            assert_eq!(listed, Vec::from_iter(left), "{asked}");
        }
    }

    #[test]
    fn a_notification_for_an_account_not_connected_yet_waits_for_it() {
        let fake = inbox();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let elsewhere = Some("not-connected".to_string());
        event(&nimbra, cx, note(elsewhere, "t1", NoteAction::Archive));
        let waiting = nimbra.read_with(cx, |nimbra, _| nimbra.pending_notes.len());
        assert_eq!(waiting, 1);
        assert!(fake.asked().is_empty());
    }

    #[test]
    fn a_notification_clicked_opens_its_thread() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, inbox());
        event(&nimbra, cx, note(None, "t3", NoteAction::Open));
        let open = nimbra.read_with(cx, |nimbra, _| {
            nimbra.opened.as_ref()?;
            nimbra.mails.get(nimbra.selected)?.id.clone()
        });
        assert_eq!(open.as_deref(), Some("t3"));
    }

    #[test]
    fn a_quit_put_off_says_what_would_be_lost() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        event(&nimbra, cx, Event::QuitPutOff);
        assert_eq!(notice(&nimbra, cx), Some(t!("system-quit-would-lose")));
    }

    #[test]
    fn an_assistant_reaches_only_the_accounts_signed_in() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        nimbra.update(cx, |nimbra, _| {
            let mut away = nimbra.settings.accounts[0].clone();
            away.id = "not-connected".into();
            away.email = "away@example.com".into();
            nimbra.settings.accounts.push(away);
        });
        let (tell, mut answer) = futures::channel::oneshot::channel();
        event(&nimbra, cx, Event::McpAccounts(tell));
        let linked = answer.try_recv().expect("answered").expect("an answer");
        let emails: Vec<_> = linked.iter().map(|l| l.email.as_str()).collect();
        assert_eq!(emails, ["me@example.com"]);
    }

    #[test]
    fn an_assistants_snooze_is_kept_as_the_users_own_until_it_cancels_it() {
        use crate::mcp::show::{SnoozeAsked, SnoozeChange};
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
        let mut row =
            nimbra_core::listing::Row::from_summary(Fake::thread("t9", &["INBOX"], 1_000));
        row.account = Some(account.clone());
        let until = chrono::Utc::now().timestamp_millis() + 3_600_000;
        let mut ask = |change| {
            let (answer, mut answered) = futures::channel::oneshot::channel();
            let asked = SnoozeAsked {
                account: account.clone(),
                change,
                answer,
            };
            event(&nimbra, cx, Event::McpSnooze(Box::new(asked)));
            let Ok(Some(Ok(before))) = answered.try_recv() else {
                panic!("not kept");
            };
            let kept = nimbra.read_with(cx, |n, _| {
                let kept = n.snoozed.iter().map(|s| (s.thread_id.clone(), s.until_ms));
                kept.collect::<Vec<_>>()
            });
            (before, kept)
        };
        // Asked twice, it is kept once, with the last time.
        let (before, _) = ask(SnoozeChange::Put(vec![row.clone()], until));
        assert!(before.is_empty());
        let (before, kept) = ask(SnoozeChange::Put(vec![row], until + 1));
        assert_eq!(kept, [("t9".to_string(), until + 1)]);
        // Put back as it was before.
        let (_, kept) = ask(SnoozeChange::Back(before));
        assert_eq!(kept, [("t9".to_string(), until)]);
        let (_, kept) = ask(SnoozeChange::Forget(vec!["t9".into()]));
        assert!(kept.is_empty());
    }

    #[test]
    fn opened_from_the_conversation_nimbra_is_on_the_inbox_shown_there() {
        let mut app = gpui::TestAppContext::single();
        let servers = [Fake::new("me@work.example"), Fake::new("me@home.example")];
        let (_one, ids, nimbra, cx) = crate::app::app_tests::launched_with(&mut app, &servers);
        let open = |cx: &mut gpui::VisualTestContext, account: Option<&String>| {
            event(&nimbra, cx, Event::McpOpen(account.cloned()));
            cx.run_until_parked();
            nimbra.read_with(cx, |n, _| (n.account_id.clone(), n.mailbox))
        };
        assert_eq!(open(cx, Some(&ids[1])), (ids[1].clone(), View::Inbox));
        // Without one, or with one that is gone, it is left as it was.
        nimbra.update(cx, |n, cx| n.select_mailbox(View::Sent, cx));
        cx.run_until_parked();
        assert_eq!(open(cx, None), (ids[1].clone(), View::Sent));
        assert_eq!(open(cx, Some(&"gone".into())), (ids[1].clone(), View::Sent));
        assert_eq!(open(cx, Some(&ids[1])), (ids[1].clone(), View::Inbox));
    }

    #[test]
    fn a_draft_opened_from_the_conversation_is_in_the_composer() {
        use nimbra_core::mail::Provider as _;
        let mut app = gpui::TestAppContext::single();
        let mail = Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, mail.clone());
        let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
        let out = nimbra_core::mail::Outgoing {
            to: "ana@example.com".into(),
            subject: "Lunch".into(),
            body: "Friday?".into(),
            ..Default::default()
        };
        let id = mail.save_draft(None, &out).unwrap().id;
        let (answer, mut answered) = futures::channel::oneshot::channel();
        let asked = crate::mcp::OpenAsked {
            account,
            draft: mail.draft(&id).unwrap(),
            edited: false,
            answer,
        };
        event(&nimbra, cx, Event::McpOpenDraft(Box::new(asked)));
        assert_eq!(answered.try_recv(), Ok(Some(Ok(()))));
        nimbra.read_with(cx, |n, cx| {
            let composer = n.compose.as_ref().expect("the composer");
            assert_eq!(composer.subject.read(cx).text(), "Lunch");
        });
    }

    #[test]
    fn an_assistant_hears_which_drafts_the_user_scheduled() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let scheduled = |cx: &mut gpui::VisualTestContext| {
            let (tell, mut answer) = futures::channel::oneshot::channel();
            event(&nimbra, cx, Event::McpAccounts(tell));
            let linked = answer.try_recv().expect("answered").expect("an answer");
            linked[0].scheduled.clone()
        };
        assert!(scheduled(cx).is_empty());
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_compose(ComposeKind::New, cx);
            let composer = nimbra.compose.as_mut().expect("a composer");
            composer.chips[0].push("sam@example.com".into());
            composer
                .subject
                .clone()
                .update(cx, |input, cx| input.set("Offer".into(), usize::MAX, cx));
        });
        let at = chrono::Utc::now().timestamp_millis() + 3_600_000;
        nimbra.update(cx, |nimbra, cx| nimbra.schedule_send(at, cx));
        // The list is written on a thread of its own: it takes the time it takes.
        let mut waiting: Vec<String> = Vec::new();
        for _ in 0..1_000 {
            crate::app::app_tests::wait(cx, std::time::Duration::from_millis(10));
            waiting = nimbra.read_with(cx, |nimbra, _| {
                let drafts = nimbra.scheduled.iter().map(|s| s.draft_id.clone());
                drafts.collect()
            });
            if !waiting.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(waiting.len(), 1);
        assert_eq!(scheduled(cx), waiting);
    }

    /// What an assistant is told is on screen (`get_open`): (thread, subject) open, whether
    /// in its own window, and the threads picked.
    fn on_screen(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
    ) -> (Option<(String, String)>, bool, Vec<String>) {
        let (tell, mut answer) = futures::channel::oneshot::channel();
        event(nimbra, cx, Event::McpOnScreen(tell));
        let shown = answer.try_recv().expect("answered").expect("an answer");
        let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
        let mut all = shown.open.iter().chain(&shown.picked);
        assert!(all.all(|s| s.account == account), "named by its account");
        (
            shown.open.map(|s| (s.thread, s.subject)),
            shown.in_own_window,
            shown.picked.into_iter().map(|s| s.thread).collect(),
        )
    }

    #[test]
    fn an_assistant_is_told_the_conversation_open_and_the_rows_picked() {
        let mut app = gpui::TestAppContext::single();
        let fake = Fake::new("me@example.com");
        fake.add(Fake::thread("t1", &["INBOX"], 3_000));
        fake.add(Fake::thread("t2", &["INBOX"], 2_000));
        fake.add(Fake::thread("t3", &["INBOX"], 1_000));
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        assert_eq!(rows(&nimbra, cx), ["t1", "t2", "t3"]);
        // Nothing open yet: the reader waits.
        assert_eq!(on_screen(&nimbra, cx), (None, false, vec![]));
        // The second conversation opened beside the list.
        nimbra.update(cx, |n, cx| {
            n.selected = n.visible()[1];
            n.open_selected(cx);
        });
        cx.run_until_parked();
        let open = Some(("t2".to_string(), "Subject t2".to_string()));
        assert_eq!(on_screen(&nimbra, cx), (open.clone(), false, vec![]));
        // Two rows picked: those, and no conversation open (the reader shows the picked).
        nimbra.update(cx, |n, cx| {
            let rows = n.visible();
            n.picked.insert(rows[0]);
            n.picked.insert(rows[2]);
            cx.notify();
        });
        let picked = vec!["t1".to_string(), "t3".to_string()];
        assert_eq!(on_screen(&nimbra, cx), (None, false, picked));
        // Unpicked, and the list across the whole window: nothing is open.
        nimbra.update(cx, |n, cx| {
            n.picked.clear();
            n.look.no_split = true;
            n.list_open = true;
            cx.notify();
        });
        assert_eq!(on_screen(&nimbra, cx), (None, false, vec![]));
    }

    #[test]
    fn the_assistants_connected_are_listed_until_they_leave() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        for (client, on) in [("claude", true), ("cursor", true), ("claude", false)] {
            let client = client.to_string();
            event(&nimbra, cx, Event::McpConnected { client, on });
        }
        let connected = nimbra.read_with(cx, |nimbra, _| nimbra.assistants_connected.clone());
        assert_eq!(connected, ["cursor"]);
    }

    #[test]
    fn an_assistant_asking_to_pair_is_asked_about_one_at_a_time() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let asking = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
            nimbra.read_with(cx, |nimbra, _| match &nimbra.confirm {
                Some(Ask::AllowAssistant(client, _)) => Some(client.clone()),
                _ => None,
            })
        };
        let (first, _first_answer) = futures::channel::oneshot::channel();
        let client = "claude".to_string();
        event(
            &nimbra,
            cx,
            Event::McpPair {
                client,
                answer: first,
            },
        );
        assert_eq!(asking(&nimbra, cx).as_deref(), Some("claude"));
        let (second, _second_answer) = futures::channel::oneshot::channel();
        let client = "cursor".to_string();
        event(
            &nimbra,
            cx,
            Event::McpPair {
                client,
                answer: second,
            },
        );
        assert_eq!(
            asking(&nimbra, cx).as_deref(),
            Some("claude"),
            "the second waits"
        );
    }

    #[test]
    fn an_assistants_filter_waits_for_a_yes() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let ask = |delete| {
            let (answer, answered) = futures::channel::oneshot::channel();
            let asked = crate::mcp::FilterAsked {
                client: "claude".into(),
                email: "me@example.com".into(),
                filter: nimbra_core::filters::Filter {
                    query: "from:bank".into(),
                    trash: true,
                    ..Default::default()
                },
                delete,
                labels: Vec::new(),
                until: std::time::Instant::now() + crate::mcp::SEND_WAIT,
                answer,
            };
            (Event::McpFilter(Box::new(asked)), answered)
        };
        let asking = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
            nimbra.read_with(cx, |n, _| {
                matches!(n.confirm, Some(Ask::FilterForAssistant(_)))
            })
        };
        let (first, mut answered) = ask(false);
        event(&nimbra, cx, first);
        assert!(asking(&nimbra, cx));
        assert_eq!(
            answered.try_recv(),
            Ok(None),
            "nothing until the user answers"
        );
        // Another meanwhile is told to come back, and the first stays.
        let (second, mut busy) = ask(true);
        event(&nimbra, cx, second);
        assert_eq!(busy.try_recv(), Ok(Some(false)));
        assert!(asking(&nimbra, cx));
        // Yes, by the sheet's button.
        crate::app::a11y_tests::screen_reader_on(cx);
        crate::app::a11y_tests::redraw(cx);
        let tree = crate::app::a11y_tests::A11yTree::of(cx);
        let sheet = tree.expect("AlertDialog", "Let Claude add a filter?");
        assert!(
            sheet
                .description()
                .is_some_and(|d| d.contains("me@example.com"))
        );
        tree.expect("Button", &t!("settings-filter-create"));
        nimbra.update(cx, |n, cx| n.confirm_yes(cx));
        assert_eq!(answered.try_recv(), Ok(Some(true)));
        assert!(!asking(&nimbra, cx));
        // Closed: no.
        let (third, mut closed) = ask(true);
        event(&nimbra, cx, third);
        nimbra.update(cx, |n, _| n.confirm = None);
        assert!(closed.try_recv().is_err());
        // Nobody waits any more: the sheet goes, and one asked too late never opens.
        let (fourth, gone) = ask(true);
        event(&nimbra, cx, fourth);
        assert!(asking(&nimbra, cx));
        drop(gone);
        cx.run_until_parked();
        assert!(!asking(&nimbra, cx));
        let (Event::McpFilter(mut late), _late) = ask(true) else {
            unreachable!();
        };
        late.until = std::time::Instant::now();
        event(&nimbra, cx, Event::McpFilter(late));
        assert!(!asking(&nimbra, cx));
    }

    #[test]
    fn an_assistants_setting_changes_on_a_yes_only() {
        use crate::app::assistant_settings::tests::Allowed;
        use crate::mcp::setup::Knob;
        use crate::mcp::{Setup, SetupAsked};
        let _allowed = Allowed::to("claude", crate::mcp::access::Level::Triage);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let ask = |knob: Knob, to| {
            let (answer, answered) = futures::channel::oneshot::channel();
            let asked = SetupAsked {
                client: "claude".into(),
                what: Setup::Setting { knob, from: 0, to },
                until: std::time::Instant::now() + crate::mcp::SEND_WAIT,
                answer,
            };
            (Event::McpSetup(Box::new(asked)), answered)
        };
        let now = |knob: Knob, cx: &mut gpui::VisualTestContext| {
            nimbra.read_with(cx, |n, _| knob.now(&n.settings))
        };
        // Closed: no.
        let before = now(Knob::TextSize, cx);
        let (closed, mut answered) = ask(Knob::TextSize, 5);
        event(&nimbra, cx, closed);
        crate::app::a11y_tests::screen_reader_on(cx);
        crate::app::a11y_tests::redraw(cx);
        let tree = crate::app::a11y_tests::A11yTree::of(cx);
        tree.expect("AlertDialog", "Let Claude change a setting?");
        nimbra.update(cx, |n, _| n.confirm = None);
        assert!(answered.try_recv().is_err());
        assert_eq!(now(Knob::TextSize, cx), before);
        // Yes: every one of them takes each of its values.
        for knob in Knob::ALL {
            for to in (0..knob.values().len()).rev() {
                let (asked, mut answered) = ask(knob, to);
                event(&nimbra, cx, asked);
                nimbra.update(cx, |n, cx| n.confirm_yes(cx));
                assert_eq!(answered.try_recv(), Ok(Some(true)));
                assert_eq!(now(knob, cx), to, "{knob:?}");
            }
        }
    }
}

//! A conversation in a window of its own (double-click a row). It shows the thread as the
//! app knows it (the `Nimbra` entity), so it fills in when the content arrives, and acts on
//! it through the app.

use super::*;

pub(super) struct MessageWindow {
    owner: Entity<Nimbra>,
    /// The thread's id (or, for sample mail, its subject).
    key: String,
    /// The account it was opened from. The main window may switch to another; this stays.
    account: String,
    /// The thread as last seen, for when it is no longer in the open mailbox.
    last: Mail,
    /// Emails in their original formatting (web views) rather than drawn by the reader
    /// (the ⋯ menu's Original view / Reader view).
    pub(super) original: bool,
    /// Remote images loaded here although Settings holds them back ("Load images").
    images_loaded: bool,
    /// An email opened from a file, or attached to another (`eml_files`): in no account,
    /// so only read, answered, forwarded, printed and its source shown, and its remote
    /// images never loaded unasked (no one vouches for its sender).
    from_file: bool,
    /// The emails' web views (`mail_views.rs`).
    mail_views: crate::mail_views::MailViews,
    /// Holds the keyboard so R, A, F, E and ⌫ work here.
    focus: FocusHandle,
    focused_once: bool,
    /// A reply was open here at the last draw.
    had_reply: bool,
    /// The message source sheet was open here at the last frame (`hosted_raw_source`).
    had_source: bool,
    /// A reply was docked under the conversation at the last draw.
    had_dock: bool,
    /// A note was being written here at the last draw (`note_card.rs`).
    had_note: bool,
    /// The text blocks as last drawn here, for selecting (`selection.rs`).
    layouts: super::selection::Layouts,
    /// A message opening or folding here, for the emails under it (`reading::FoldLead`).
    fold_lead: super::reading::FoldLead,
    /// What the conversation is scrolled to, and whether it is scrolling, for its emails
    /// (`mail_views::Scrolled`).
    scroll: gpui::ScrollHandle,
    scrolled: crate::mail_views::Scrolled,
    /// A reply was just docked here (`reading::ToLatest`).
    to_latest: super::reading::ToLatest,
    /// The bar that finds words in it, while it is open, and what it tells of.
    find: Option<(Entity<super::find_bar::FindBar>, gpui::Subscription)>,
    /// What can be pressed in the conversation, for Tab (`reader_keys`).
    stops: super::reader_keys::Scope,
    /// Gives the keys back to the window when the stop that had them goes.
    _stop_lost: Option<gpui::Subscription>,
    /// The line under the toolbar while the thread or its emails load, as in the main
    /// window (`ui::LoadingLine`).
    loading_line: crate::ui::LoadingLine,
    /// When the loading line next changes on its own (`ui::redraw_at`).
    line_timer: Option<(std::time::Instant, gpui::Task<()>)>,
    /// When it opened, still unseen: it shows once its emails are drawn, or after
    /// `REVEAL_WITHIN` at most (`reveal`).
    unseen_since: Option<std::time::Instant>,
    /// The thread's content was asked for (`fetch_if_missing`), until it is here.
    asked: bool,
    /// Where this window's Snooze button's menu drops from (its bottom-left), as last drawn.
    snooze_anchor: std::rc::Rc<std::cell::Cell<Option<gpui::Point<gpui::Pixels>>>>,
    _observe: gpui::Subscription,
    /// Tells the app when this window is used (`watch_front`).
    _front: Option<gpui::Subscription>,
    /// Keeps this window's frame in `Nimbra::window_frames` as it moves (set up with the
    /// first frame): a move alone draws nothing.
    _placement: Option<gpui::Subscription>,
}

/// The longest a message window waits, unseen, for its emails before it shows anyway.
const REVEAL_WITHIN: std::time::Duration = std::time::Duration::from_millis(800);

/// The key a thread is known by here.
pub(super) fn key_of(mail: &Mail) -> String {
    key(mail).to_string()
}

/// `key_of`, borrowed: for looking through a whole list.
pub(super) fn key(mail: &Mail) -> &str {
    mail.id.as_deref().unwrap_or(mail.subject.as_str())
}

/// Whether `mail` is known by `key` (`key_of`), without making its key.
pub(super) fn has_key(mail: &Mail, known: &str) -> bool {
    key(mail) == known
}

impl MessageWindow {
    pub(super) fn new(
        owner: Entity<Nimbra>,
        mail: Mail,
        account: String,
        original: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = cx.observe(&owner, |_, _, cx| cx.notify());
        let (mail_views, mut events) = crate::mail_views::MailViews::new();
        // Each email's height, as its page works it out.
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            while let Some(event) = events.next().await {
                let changed = this
                    .update(cx, |this, cx| {
                        if matches!(event, crate::mail_views::Event::Pressed(_)) {
                            this.owner.update(cx, |n, cx| n.clear_reader_selection(cx));
                        }
                        this.mail_views.handle(event)
                    })
                    .unwrap_or(false);
                if changed {
                    this.update(cx, |_, cx| cx.notify()).ok();
                }
            }
        })
        .detach();
        // A note being written here goes on in the main window's reader (`note_card.rs`).
        cx.on_release(|this, cx| {
            let place = this.place();
            let mail = this.mail(cx);
            this.owner.update(cx, |n, cx| {
                n.leave_note_in(&place, cx);
                let thread = n.thread_key(&mail);
                n.leave_picks_in(&thread);
            });
        })
        .detach();
        MessageWindow {
            owner,
            key: key_of(&mail),
            account,
            from_file: crate::eml_files::is_file_mail(&mail),
            last: mail,
            original,
            images_loaded: false,
            mail_views,
            focus: cx.focus_handle(),
            focused_once: false,
            had_reply: false,
            had_source: false,
            had_dock: false,
            had_note: false,
            layouts: Default::default(),
            fold_lead: Default::default(),
            scroll: gpui::ScrollHandle::new(),
            scrolled: Default::default(),
            to_latest: Default::default(),
            stops: Default::default(),
            find: None,
            _stop_lost: None,
            loading_line: Default::default(),
            line_timer: None,
            unseen_since: Some(std::time::Instant::now()),
            asked: false,
            snooze_anchor: Default::default(),
            _observe: observe,
            _front: None,
            _placement: None,
        }
    }

    /// Shows the window once nothing in it is still being drawn (its content not fetched
    /// yet does not count: that can take a while, and the loading line says so), or once it
    /// has waited `REVEAL_WITHIN`. Until then it is drawn unseen.
    fn reveal(&mut self, drawing: bool, window: &mut Window, cx: &mut App) {
        let Some(since) = self.unseen_since else {
            return;
        };
        if drawing && since.elapsed() < REVEAL_WITHIN {
            window.request_animation_frame();
            return;
        }
        self.unseen_since = None;
        crate::blur::set_alpha(window, 1.);
        self.take_keyboard(window, cx);
    }

    /// The window is seen now: it takes the keyboard, so R, E and the rest work at once. It
    /// opened see-through, and the second click of the double-click that opened it went
    /// through it to the main window, which took the keyboard back; and an email loading
    /// may have taken it from the window's own view.
    fn take_keyboard(&self, window: &mut Window, cx: &mut App) {
        window.activate_window();
        window.focus(&self.focus, cx);
        self.mail_views.release_keyboard();
    }

    /// Asks the app for the thread's content once while it is not here. True when that
    /// failed (offline, say): then nothing is on its way.
    fn fetch_if_missing(&mut self, m: &Mail, cx: &mut Context<Self>) -> bool {
        if m.loaded {
            self.asked = false;
            return false;
        }
        let key = (self.key.clone(), self.account.clone());
        let failed = self.owner.read(cx).body_failed.contains(&key);
        if !self.asked && !failed && m.id.is_some() {
            self.asked = true;
            let (id, account) = key;
            self.owner.update(cx, |n, cx| n.load_body(id, account, cx));
        }
        failed
    }

    /// Shows the window now if it is still unseen: the guard for a window that draws no
    /// frames while unseen (macOS may count a transparent window as hidden).
    pub(super) fn reveal_now(&mut self, window: &mut Window, cx: &mut App) {
        if self.unseen_since.take().is_some() {
            crate::blur::set_alpha(window, 1.);
            self.take_keyboard(window, cx);
        }
    }

    pub(super) fn key(&self) -> &str {
        &self.key
    }

    /// Tells the app each time this window is used, so "the email I have open" is this
    /// window's while it is the last of Nimbra's used (`Nimbra::front`).
    pub(super) fn watch_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let owner = self.owner.clone();
        self._front = Some(cx.observe_window_activation(window, move |_, window, cx| {
            if window.is_window_active() {
                let handle = window.window_handle();
                owner.update(cx, |n, _| n.front = Some(handle));
            }
        }));
    }

    /// The conversation this window shows, as an assistant may be told of it: none for an
    /// email opened from a file (in no account) or sample mail (no thread id).
    pub(super) fn shown(&self, n: &Nimbra) -> Option<crate::mcp::Shown> {
        if self.from_file {
            return None;
        }
        let mail = self.found(n).unwrap_or(&self.last);
        Some(crate::mcp::Shown {
            account: self.account.clone(),
            thread: mail.id.clone()?,
            subject: mail.subject.to_string(),
        })
    }

    pub(super) fn account(&self) -> &str {
        &self.account
    }

    /// The mail it shows.
    pub(super) fn shown_mail(&self) -> &Mail {
        &self.last
    }

    /// The account the mail shown came from: none for a file on this computer.
    pub(super) fn mail_account(&self) -> Option<&str> {
        if self.from_file {
            crate::eml_files::account_of(&self.key)
        } else {
            Some(&self.account)
        }
    }

    /// Opens the bar that finds words in the conversation, or takes the keys back to it.
    pub(super) fn find_in_mail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use super::find_bar::{FindBar, FindEvent};
        if self.find.is_none() {
            let t = self.owner.read(cx).theme();
            let bar = FindBar::new(&t, cx);
            let events = cx.subscribe_in(&bar, window, |this, bar, event, window, cx| {
                match event {
                    FindEvent::Moved => {}
                    FindEvent::Unfold => {
                        let words = bar.read(cx).words().to_string();
                        let mail = this.mail(cx);
                        this.owner.update(cx, |n, _| n.unfold_found(&mail, &words));
                    }
                    FindEvent::Closed => {
                        this.find = None;
                        window.focus(&this.focus, cx);
                    }
                }
                cx.notify();
            });
            self.find = Some((bar, events));
        }
        if let Some((bar, _)) = &self.find {
            let field = bar.update(cx, |bar, cx| bar.take_keys(cx));
            window.focus(&field, cx);
            self.mail_views.release_keyboard();
        }
        cx.notify();
    }

    fn find_step(&mut self, next: bool, window: &mut Window, cx: &mut Context<Self>) {
        match &self.find {
            Some((bar, _)) => bar.clone().update(cx, |bar, cx| bar.step(next, cx)),
            None => self.find_in_mail(window, cx),
        }
    }

    pub(super) fn toggle_original(&mut self, cx: &mut Context<Self>) {
        if self.mail(cx).has_html() {
            self.original = !self.original;
            cx.notify();
        }
    }

    /// The thread's copy in the app, when it still has it.
    fn found<'a>(&self, n: &'a Nimbra) -> Option<&'a Mail> {
        n.mails
            .iter()
            .chain(n.cache.values().flatten())
            .find(|m| has_key(m, &self.key) && n.account_of(m) == self.account)
    }

    /// `found` with this window's content when that copy has none: a cached list keeps
    /// none (`listed_light`), and the thread is unchanged since (`data::merge`).
    fn with_content(&self, found: &Mail) -> Mail {
        if found.loaded || !self.last.loaded {
            return found.clone();
        }
        crate::data::merge(std::slice::from_ref(&self.last), vec![found.clone()])
            .pop()
            .unwrap_or_else(|| found.clone())
    }

    /// The thread as this window shows it: fresh from the app when it still has it, else
    /// as last seen, with the messages opened or folded here since.
    pub(super) fn current(&self, n: &Nimbra) -> Mail {
        let found = self.found(n);
        let mail = found.map_or_else(|| self.last.clone(), |m| self.with_content(m));
        self.as_shown(n, mail, found.is_some())
    }

    /// `current` of the thread as it was found (`found`: the app still has it).
    fn as_shown(&self, n: &Nimbra, mut mail: Mail, found: bool) -> Mail {
        // On a mail no account means the one shown, which may no longer be this one's.
        mail.account = (self.account != n.account_id).then(|| self.account.clone());
        if !found {
            n.opened_elsewhere(&mut mail);
        }
        mail
    }

    /// ⌘C here: the text picked in this window's reader, or else the email's own selection.
    pub(super) fn copy(&mut self, cx: &mut Context<Self>) {
        let place = super::selection::Place::Window(self.key.clone());
        let picked = self.owner.read(cx).selection_in(&place).is_some();
        if picked {
            let mail = self.mail(cx);
            self.owner
                .update(cx, |n, cx| n.copy_selection(&place, &mail, cx));
        } else {
            self.mail_views.copy();
        }
    }

    /// The text just picked in this window's reader, offered to the desktop
    /// (`crate::primary`).
    pub(super) fn offer_picked(&mut self, cx: &mut Context<Self>) {
        let place = super::selection::Place::Window(self.key.clone());
        let mail = self.mail(cx);
        if let Some(text) = self.owner.read(cx).picked_text(&place, &mail) {
            crate::primary::offer(text, cx);
        }
    }

    /// The thread, fresh from the app when it still has it.
    fn mail(&mut self, cx: &App) -> Mail {
        let n = self.owner.read(cx);
        // Opened before the account's id was known (a first sign-in): it is the one shown.
        // The first Google account's id is empty too, so only while no account has it.
        if self.account.is_empty() && !n.settings.accounts.iter().any(|a| a.id.is_empty()) {
            self.account = n.account_id.clone();
        }
        // Looked for once: the thread is drawn, and kept as last seen, from one copy.
        match self.found(n).map(|m| self.with_content(m)) {
            Some(mail) => {
                self.last = mail.clone();
                self.as_shown(n, mail, true)
            }
            None => self.as_shown(n, self.last.clone(), false),
        }
    }

    /// Runs `act` on this window's thread, and closes the window if it was done. Where the
    /// main window's list does not have the thread (it shows another mailbox, or is still
    /// loading), `change` is sent for it by its id instead (`change_unlisted`).
    fn act(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: mail::Change,
        act: impl FnOnce(&mut Nimbra, usize, &mut Context<Nimbra>) -> bool,
    ) {
        // In no account: there is nothing to archive, delete or move.
        if self.from_file {
            return;
        }
        let mail = self.mail(cx);
        let (key, account) = (self.key.clone(), self.account.clone());
        let done = self.owner.update(cx, |n, cx| {
            match n.row_of(&key, &account).filter(|i| !n.done[*i]) {
                Some(row) => act(n, row, cx),
                None => n.change_unlisted(&mail, &account, change, cx),
            }
        });
        if done {
            window.remove_window();
        }
    }

    /// Stars or unstars this window's thread: as the main window does when its list has
    /// it, otherwise by its id (`change_unlisted`).
    fn star(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.from_file {
            return;
        }
        let mail = self.mail(cx);
        let (key, account) = (self.key.clone(), self.account.clone());
        let listed = {
            let n = self.owner.read(cx);
            n.row_of(&key, &account).is_some_and(|i| !n.done[i])
        };
        if listed {
            self.on_thread(window, cx, |n, _, cx| n.toggle_star(cx));
            return;
        }
        let change = if mail.starred {
            mail::Change::Unstar
        } else {
            mail::Change::Star
        };
        if self
            .owner
            .update(cx, |n, cx| n.change_unlisted(&mail, &account, change, cx))
        {
            self.last.starred = !mail.starred;
            self.owner.update(cx, |n, _| {
                n.icon_moves.start(Act::Star, vec![(key, account)])
            });
            cx.notify();
        }
    }

    /// `U`: marks this window's thread unread, or read again, as `star` does a star.
    fn unread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.from_file {
            return;
        }
        let mail = self.mail(cx);
        let (key, account) = (self.key.clone(), self.account.clone());
        let listed = {
            let n = self.owner.read(cx);
            n.row_of(&key, &account).is_some_and(|i| !n.done[i])
        };
        if listed {
            self.on_thread(window, cx, |n, _, cx| n.toggle_unread(cx));
            return;
        }
        let change = if mail.unread {
            mail::Change::MarkRead
        } else {
            mail::Change::MarkUnread
        };
        if self
            .owner
            .update(cx, |n, cx| n.change_unlisted(&mail, &account, change, cx))
        {
            self.last.unread = !mail.unread;
            cx.notify();
        }
    }

    /// One of the main window's thread actions (star, label, move, the More menu), done to
    /// this window's thread: it is made the open one there first, which it usually already
    /// is (double-clicking its row opened this window). Menus open under this window's
    /// buttons, as `window` is this one.
    pub(super) fn on_thread(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut Nimbra, &mut Window, &mut Context<Nimbra>),
    ) {
        // The main window's thread actions are for its threads, never for an email from a
        // file.
        if self.from_file {
            return;
        }
        let original = self.original;
        self.owner.update(cx, |n, cx| {
            n.more_original = Some(original);
            let Some(row) = n.row_to_act_on(&self.key, &self.account, cx) else {
                return;
            };
            if n.selected != row || !n.picked.is_empty() {
                n.picked.clear();
                n.open(row);
                n.open_selected(cx);
            }
            act(n, window, cx);
        });
    }

    /// The card of whoever wrote message `at` here (`person_card.rs`). Of this window's own
    /// conversation, which the main window may not list: nothing is done to it.
    pub(super) fn open_person(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let mail = self.mail(cx);
        self.owner.update(cx, |n, cx| {
            n.open_person_card(mail, at, None, window, cx);
        });
    }

    /// The Snooze menu for this window's thread, under this window's Snooze button: as in
    /// the main window, which acts on it (it is made the open one there first).
    fn snooze(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.snooze_anchor.get();
        self.on_thread(window, cx, |n, window, cx| n.open_snooze(at, window, cx));
    }

    /// This window, as a place text is selected in and a note written in.
    fn place(&self) -> super::selection::Place {
        super::selection::Place::Window(self.key.clone())
    }

    /// N and the ⋯ menu's Add note: the conversation's note, written here. Not for an email
    /// from a file, which is in no account to keep it by.
    pub(super) fn edit_note(&mut self, cx: &mut Context<Self>) {
        if self.from_file {
            return;
        }
        let subject = self.mail(cx).shown_subject().to_string();
        let (place, key) = (self.place(), (self.key.clone(), self.account.clone()));
        self.owner.update(cx, |n, cx| {
            n.write_note_in(place, key, subject, cx);
        });
    }

    /// Reply, reply all or forward, written right here in this window.
    pub(super) fn reply(&mut self, kind: ComposeKind, window: &mut Window, cx: &mut Context<Self>) {
        let mail = self.mail(cx);
        let here = window.window_handle();
        self.owner.update(cx, |n, cx| {
            n.reply_in_window(kind, Some(Source::latest(&mail)), here, cx)
        });
    }

    /// View source: the message's own bytes, for an email from a file; otherwise the main
    /// window's, for this thread.
    fn view_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let here = window.window_handle();
        if !self.from_file {
            self.on_thread(window, cx, |n, _, cx| {
                n.view_message_source(0, Some(here), cx)
            });
            return;
        }
        let mail = self.mail(cx);
        let (account, subject) = (self.account.clone(), mail.shown_subject().to_string());
        let header = mail.header.clone();
        self.owner.update(cx, |n, cx| {
            n.open_raw_source(
                account,
                header.key,
                header.message_id,
                subject,
                header.from.label().to_string(),
                Some(here),
                cx,
            )
        });
    }

    /// Prints this window's email from a file (the main window prints its own threads).
    fn print(&mut self, scope: crate::print::Scope, cx: &mut Context<Self>) {
        if !self.from_file {
            return;
        }
        let (mail, original) = (self.mail(cx), self.original);
        self.owner
            .update(cx, |n, cx| n.print_mail(&mail, scope, None, original, cx));
    }

    /// The thread's key among its web views.
    fn thread(&self) -> String {
        format!("{}:{}", self.account, self.key)
    }
}

impl Nimbra {
    /// Reply, reply all or forward to `source`, written in the message window `here`.
    pub(super) fn reply_in_window(
        &mut self,
        kind: ComposeKind,
        source: Option<Source>,
        here: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        if self.awaits_text(kind, source.as_ref(), Some(here), cx) {
            return;
        }
        // An email from a file is in no account: the answer goes from the one a new message
        // is from, threaded by its headers alone, and a forward takes its files along from
        // the file's own bytes.
        let from_file = source
            .as_ref()
            .and_then(|s| s.thread.as_deref())
            .is_some_and(crate::eml_files::is_file);
        let source = source.map(|mut source| {
            if from_file {
                source.thread = None;
                source.account = self.new_message_account();
                if let Some(reply) = source.reply_to.as_mut() {
                    reply.thread_id.clear();
                }
            }
            source
        });
        // Written in this window's own composer (`desk.rs`), whatever is being written in
        // the others. One already open here gives way (`open_compose_from`).
        self.on_desk(Some(here), cx, |this, cx| {
            let before = this.compose.as_ref().map(|c| c.serial);
            this.open_compose_from(kind, source, cx);
            // Left as it was (the message its reply answers): nothing more to fill in.
            if this.compose.as_ref().map(|c| c.serial) == before {
                return;
            }
            if from_file && let Some(composer) = &mut this.compose {
                let read = composer
                    .kept
                    .iter()
                    .filter_map(|att| {
                        let bytes =
                            crate::eml_files::attachment(&att.message_id, &att.attachment_id)?;
                        let file = mail::OutgoingFile {
                            name: att.name.clone(),
                            mime: att.mime.clone(),
                            bytes,
                        };
                        Some((att.clone(), file))
                    })
                    .collect();
                super::composer::take_over(&mut composer.kept, &mut composer.files, read);
            }
            if let Some(composer) = &mut this.compose {
                // Floating over the message, as in the main window.
                composer.position = None;
                this.compose_host = Some(here);
                this.compose_detached = false;
            }
            cx.notify();
        });
    }
}

/// How wide this window's toolbar is: the room left for the traffic lights and its
/// padding, Done, Delete and Snooze (`worded`: with their words, `worded_action`, else
/// icons), the five icons on the right, with the 2pt gaps between them. A narrower
/// window drops the words, so nothing reaches its edge.
fn toolbar_width(done: &str, worded: bool, cx: &App) -> f32 {
    let action = |label: &str| {
        if worded {
            super::reading::worded_action(label, cx)
        } else {
            30.
        }
    };
    84. + 14.
        + action(done)
        + action(&t!("reading-delete"))
        + action(&t!("reading-snooze"))
        + 5. * 30.
        + 8. * 2.
}

impl Render for MessageWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Before anything is built: whether to build what only a screen reader needs (the
        // conversation's text, `reading::speak`), as the main window does.
        crate::a11y::note_listening(window);
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        // Messages that have finished folding here are folded, and the last frame's fold
        // lead is gone, as in the main window (`sync_html_view`).
        let (handle, frame) = (window.window_handle(), window.bounds());
        let display = crate::popup::display_of(window, cx);
        self.owner.update(cx, |n, _| {
            n.settle_folds();
            n.window_frames.insert(handle, (frame, display));
        });
        // A notice about something done here (an attached message that would not open,
        // say), shown over this window (`Nimbra::say_in`).
        self.owner
            .update(cx, |n, cx| n.sync_window_notice(window, cx));
        if self._placement.is_none() {
            self._placement = Some(cx.observe_window_bounds(window, |this, window, cx| {
                let (handle, frame) = (window.window_handle(), window.bounds());
                let display = crate::popup::display_of(window, cx);
                this.owner.update(cx, |n, _| {
                    n.window_frames.insert(handle, (frame, display));
                });
            }));
        }
        self.fold_lead.set(None);
        let m = self.mail(cx);
        let bin = super::reading::in_bin(&m);
        let (dark, darkened, images, text_scale, moving, folders, tags) = {
            let n = self.owner.read(cx);
            (
                n.dark,
                n.darkens_mail(),
                (n.settings.load_images && !self.from_file && !super::reading::images_wait(&m))
                    || self.images_loaded,
                crate::webview::zoom_for(n.settings.reader_text),
                n.folds_moving(),
                n.only_folders(&self.account),
                n.keeps_tags(&self.account),
            )
        };
        let t = Theme::of(dark);
        window.set_window_title(&m.shown_subject());
        // A reply written here covers the message (and its web view, which is native).
        let compose = self.owner.update(cx, |n, cx| n.hosted_compose(window, cx));
        // A reply floating here: the email's web view (native, so above everything the app
        // draws) keeps showing, with a hole where the reply is.
        let reply_rect = self.owner.update(cx, |n, cx| n.hosted_card(window, cx));
        // Or docked under the conversation, as in the main window: the emails end above it.
        let dock = self
            .owner
            .update(cx, |n, cx| n.hosted_dock_height(window, cx));
        if std::mem::replace(&mut self.had_dock, dock.is_some()) != dock.is_some() && dock.is_some()
        {
            // Docked: the message it answers in view above it, as in the main window.
            self.to_latest.set(true);
        }
        let full_reply = compose.is_some() && reply_rect.is_none() && dock.is_none();
        let raw_source = self
            .owner
            .update(cx, |n, cx| n.hosted_raw_source(&t, window, cx));
        let asked = window.has_active_prompt();
        if asked {
            self.mail_views.release_keyboard();
        }
        let covered = full_reply || raw_source.is_some() || asked;
        let original = self.original && m.has_html() && m.loaded;
        let thread = self.thread();
        // The open messages' emails, shown, and the folded ones' loaded hidden, as in the
        // main window.
        // An email from a file: no sender's images load by themselves (`from_file`).
        let from_file = self.from_file;
        let wanted = if original {
            let owner = self.owner.read(cx);
            let images_from = &owner.settings.images_from;
            crate::mail_views::wanted(
                &m,
                &thread,
                false,
                &owner.history_shown,
                &owner.light_shown,
                |header| !from_file && super::reading::sender_trusted(images_from, header, bin),
            )
        } else {
            Vec::new()
        };
        let shown: Vec<String> = wanted
            .iter()
            .filter(|w| w.open)
            .map(|w| w.key.clone())
            .collect();
        let look = crate::mail_views::Look {
            images,
            dark,
            darkened: darkened.then(crate::theme::Theme::dark_surface),
        };
        let cover = reply_rect
            .filter(|_| compose.is_some())
            .map(crate::mail_views::Cover::Hole);
        // The menu this window draws (`menus::NOTICES_IN_WINDOW`), cut out of its emails.
        let notches = self
            .owner
            .read(cx)
            .inline_menu_in(window.window_handle())
            .into_iter()
            .collect();
        self.mail_views.set_notches(notches);
        self.mail_views.take_over(&self.owner.read(cx).sent_copies);
        if !self.mail_views.sync(
            wanted,
            look,
            &self.account,
            text_scale,
            !covered,
            cover,
            window,
        ) {
            self.original = false;
            self.mail_views.clear();
        }
        self.mail_views.settle_link(window, cx);
        // Each email shows once its text is laid out, without waiting for its images.
        self.mail_views.measure_waiting();
        self.mail_views.follow_press(&self.scroll, window);
        // Pictures of the open emails, for while the conversation moves (`email_frame`).
        self.scrolled.note(self.scroll.offset());
        if self.scrolled.scrolling() {
            // Once it holds still, a frame gives the emails their views back and takes
            // the pictures put off meanwhile.
            window.request_animation_frame();
        }
        self.mail_views.take_snapshots(
            moving || self.scrolled.scrolling(),
            window.scale_factor(),
            cx,
        );
        // Its content, when the app does not have it (dropped since, or never fetched):
        // asked for here, as the main window only fetches the thread selected in it.
        let failed = self.fetch_if_missing(&m, cx);
        // Loading: the thread's content, or an open email not drawn yet. Not once it failed.
        let loading = !failed
            && (!m.loaded
                || shown
                    .iter()
                    .filter_map(|key| self.mail_views.slot(key))
                    .any(|slot| slot.waiting()));
        self.reveal(loading && m.loaded, window, cx);
        let at = self.loading_line.update(loading);
        crate::ui::redraw_at(at, &mut self.line_timer, cx);
        let width = from_screen(crate::csd::content_size(window).width);

        // As the main window's toolbar (`reading.rs`): the actions as words, then icons.
        let quick = self.owner.read(cx).quick_button();
        // Done as the main window has it for this thread when listed (`done_instead`).
        let instead = {
            let n = self.owner.read(cx);
            n.row_of(&self.key, &self.account)
                .filter(|i| !n.done[*i])
                .and_then(|i| n.done_instead(&[i]))
        };
        let (done_icon, done_word, done_tip) = match instead {
            Some((icon, word)) => (icon, word.clone(), word),
            None => ("done", t!("reading-done"), t!("reading-mark-done")),
        };
        let worded = width >= toolbar_width(&done_word, true, cx) + if quick { 32. } else { 0. };
        // Where this window's menu buttons are, for their menus to open under them.
        let anchors = self.owner.read(cx).menu_anchors.clone();
        let (star_moves, clock_moves) = {
            let thread = (self.key.clone(), self.account.clone());
            let moves = &self.owner.read(cx).icon_moves;
            (moves.on(Act::Star, &thread), moves.on(Act::Snooze, &thread))
        };
        let action = |name: &'static str, word: SharedString, label: SharedString, id: usize| {
            let motion = clock_moves.filter(|_| name == "clock");
            super::reading::action_button_moving(&t, name, &word, worded, motion)
                .id(("message-window-action", id))
                .press(&t)
                .role(gpui::Role::Button)
                .labelled_tip(
                    t.dark,
                    label,
                    crate::shortcuts::label(match id {
                        4 => "trash",
                        5 => "snooze",
                        _ => "mark-done",
                    }),
                )
        };
        let toolbar = div()
            .id("message-window-toolbar")
            .role(gpui::Role::Toolbar)
            .aria_label(t!("actions-menu-conversation-a11y"))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(2.))
            .h(dp(crate::ui::top_bar()))
            // On a Mac the first icon clears the window's traffic lights. Elsewhere the
            // window's buttons are in its own title bar: the icons sit as far from both
            // edges as the main window's reading pane toolbar's (`reading::toolbar`).
            .pl(dp(if cfg!(target_os = "macos") {
                84.
            } else {
                LIST_RIGHT - 7.
            }))
            .pr(dp(LIST_RIGHT - 7.))
            .border_b_1()
            .border_color(t.border)
            .on_mouse_down(MouseButton::Left, |event, window, cx| {
                drag_or_zoom(event, window, cx)
            })
            .child(
                action(done_icon, done_word, done_tip, 3).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.act(window, cx, mail::Change::Archive, |n, row, cx| {
                            n.press_done_thread(row, cx)
                        })
                    },
                )),
            )
            .child(
                action(
                    "trash",
                    t!("reading-delete"),
                    t!("reading-move-to-trash"),
                    4,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.act(window, cx, mail::Change::Trash, |n, row, cx| {
                        n.trash_thread(row, cx)
                    })
                })),
            )
            // Snooze after Delete, as in the main window; its menu drops from under it.
            .child({
                let anchor = self.snooze_anchor.clone();
                action("clock", t!("reading-snooze"), t!("reading-snooze"), 5)
                    .relative()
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
                    .on_click(cx.listener(|this, _, window, cx| this.snooze(window, cx)))
            })
            .child(div().flex_1())
            // Where it goes and what it is, as in the main window's toolbar (replying is
            // each message's own).
            .child({
                let (glyph, key) = if m.unread {
                    ("mail-open", "actions-menu-mark-read")
                } else {
                    ("mail-dot", "actions-menu-mark-unread")
                };
                icon_button(&t, glyph)
                    .id("message-window-read")
                    .accessibility_id("message-window-read")
                    .press(&t)
                    .role(gpui::Role::Button)
                    .labelled_tip(
                        t.dark,
                        crate::i18n::lookup(key, None),
                        crate::shortcuts::label("mark-unread"),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.on_thread(window, cx, |n, _, cx| n.toggle_unread(cx))
                    }))
            })
            .child(
                icon_button_moved(
                    &t,
                    crate::flags::icon(if m.starred { "star-fill" } else { "star" }),
                    |glyph| with_motion(glyph, star_moves),
                )
                .id("message-window-star")
                .accessibility_id("message-window-star")
                .aria_toggled(if m.starred {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
                .press(&t)
                .role(gpui::Role::Button)
                .labelled_tip(
                    t.dark,
                    t!("reading-star"),
                    crate::shortcuts::label("toggle-star"),
                )
                .when(m.starred, |d| d.bg(t.selected))
                .on_click(cx.listener(|this, _, window, cx| this.star(window, cx))),
            )
            // No Label where the mail is in folders: there it would move it, as Move to does.
            .when(!folders, |d| {
                d.child(
                    icon_button(&t, "tag")
                        .id("message-window-label")
                        .accessibility_id("message-window-label")
                        .relative()
                        .child(menus::anchor_for(&anchors, Menu::Labels))
                        .press(&t)
                        .role(gpui::Role::Button)
                        .labelled_tip(
                            t.dark,
                            menus::label_menu_words(tags),
                            crate::shortcuts::label("label"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.on_thread(window, cx, |n, window, cx| {
                                n.toggle_menu(Menu::Labels, window, cx)
                            })
                        })),
                )
            })
            .child(
                icon_button(&t, "folder-input")
                    .id("message-window-move")
                    .accessibility_id("message-window-move")
                    .relative()
                    .child(menus::anchor_for(&anchors, Menu::MoveTo))
                    .press(&t)
                    .role(gpui::Role::Button)
                    .labelled_tip(
                        t.dark,
                        t!("reading-move-to"),
                        crate::shortcuts::label("move-to"),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.on_thread(window, cx, |n, window, cx| {
                            n.toggle_menu(Menu::MoveTo, window, cx)
                        })
                    })),
            )
            .when(quick, |d| {
                d.child(
                    icon_button(&t, "zap")
                        .id("message-window-quick")
                        .accessibility_id("message-window-quick")
                        .relative()
                        .child(menus::anchor_for(&anchors, Menu::Quick))
                        .press(&t)
                        .role(gpui::Role::Button)
                        .labelled_tip(t.dark, t!("settings-quick-actions"), "")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.on_thread(window, cx, |n, window, cx| {
                                n.toggle_menu(Menu::Quick, window, cx)
                            })
                        })),
                )
            })
            .child(
                icon_button(&t, "more")
                    .id("message-window-more")
                    .accessibility_id("message-window-more")
                    .relative()
                    .child(menus::anchor_for(&anchors, Menu::More))
                    .press(&t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("reading-more-actions"), "")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.on_thread(window, cx, |n, window, cx| {
                            n.toggle_menu(Menu::More, window, cx)
                        })
                    })),
            );

        // An email from a file has nothing to archive, delete, snooze, star, label or move:
        // its toolbar prints it and shows its source. Replying is each message's own, as
        // ever.
        let toolbar = if self.from_file {
            div()
                .id("message-window-toolbar")
                .role(gpui::Role::Toolbar)
                .aria_label(t!("actions-menu-conversation-a11y"))
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(2.))
                .h(dp(crate::ui::top_bar()))
                .pl(dp(if cfg!(target_os = "macos") {
                    84.
                } else {
                    LIST_RIGHT - 7.
                }))
                .pr(dp(LIST_RIGHT - 7.))
                .border_b_1()
                .border_color(t.border)
                .on_mouse_down(MouseButton::Left, |event, window, cx| {
                    drag_or_zoom(event, window, cx)
                })
                .child(div().flex_1())
                .child(
                    icon_button(&t, "printer")
                        .id("message-window-print")
                        .accessibility_id("message-window-print")
                        .press(&t)
                        .role(gpui::Role::Button)
                        .labelled_tip(
                            t.dark,
                            t!("actions-menu-print"),
                            crate::shortcuts::label("print"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.print(crate::print::Scope::Message, cx)
                        })),
                )
                .child(
                    icon_button(&t, "file-code")
                        .id("message-window-source")
                        .accessibility_id("message-window-source")
                        .press(&t)
                        .role(gpui::Role::Button)
                        .labelled_tip(t.dark, t!("actions-menu-view-source"), "")
                        .on_click(cx.listener(|this, _, window, cx| this.view_source(window, cx))),
                )
        } else {
            toolbar
        };

        let body: AnyElement = if !m.loaded && m.body.is_empty() {
            self.owner
                .read(cx)
                .loading_pane(&t, &m, self.owner.clone())
                .into_any_element()
        } else {
            self.layouts.borrow_mut().clear();
            let selectable = super::selection::Selectable {
                place: super::selection::Place::Window(self.key.clone()),
                layouts: self.layouts.clone(),
            };
            // Emails in their own formatting take the window's whole width; the reader
            // keeps its lines a comfortable length.
            let widest = (!original).then_some(super::reading::READER_WIDEST);
            let mut conversation = super::reading::Conversation {
                finding: None,
                mail: &m,
                emails: original.then_some((&self.mail_views, thread.as_str())),
                selectable: &selectable,
                column: widest.map_or(width, |widest| width.min(widest)),
                widest,
                lead: 0.,
                fold_lead: &self.fold_lead,
                scrolling: self.scrolled.moving() && !self.mail_views.selecting(),
                to_latest: (&self.scroll, &self.to_latest),
                written: None,
                stops: &self.stops,
            };
            if let Some((bar, _)) = &self.find {
                conversation.finding = self.owner.read(cx).find_in(bar, &conversation, cx);
            }
            // Remote images held back: the buttons that load them here, or their sender's
            // from now on, as in the pane.
            let mut over = Vec::new();
            let held = (original && !images)
                .then(|| {
                    let images_from = &self.owner.read(cx).settings.images_from;
                    super::reading::first_held(&m, |header| {
                        !from_file && super::reading::sender_trusted(images_from, header, bin)
                    })
                    .cloned()
                })
                .flatten();
            if let Some(header) = held {
                // Never "always" for a sender no one vouches for.
                let always = (!from_file)
                    .then(|| super::reading::always_offer(&header, bin))
                    .flatten()
                    .map(|offer| {
                        let sender = header.from.address.clone();
                        // The window draws again as its owner changes (`observe`).
                        let owner = self.owner.downgrade();
                        super::reading::Trust::of(
                            offer,
                            std::rc::Rc::new(move |whole, _, cx| {
                                owner
                                    .update(cx, |n, cx| n.always_load_images(&sender, whole, cx))
                                    .ok();
                            }),
                        )
                    });
                over.push(
                    super::reading::images_hidden(
                        &t,
                        "message-window-load-images",
                        cx.listener(|this, _, _, cx| {
                            this.images_loaded = true;
                            cx.notify();
                        }),
                        always,
                        cx,
                    )
                    .into_any_element(),
                );
            }
            // The writing help's card asked for here, as the main window's reader has it.
            let here = Some(window.window_handle());
            let content = self.owner.update(cx, |n, cx| {
                over.splice(0..0, n.ai_card_view(&t, &m, here, &selectable, cx));
                n.conversation(&t, &conversation, Vec::new(), over, None, cx)
            });
            let scroll = div()
                .id("message-window-scroll")
                // The window's content: the conversation, named by its subject.
                .role(gpui::Role::Main)
                .aria_label(m.shown_subject())
                .accessibility_id("message-window-reader")
                .flex_1()
                .min_h(dp(0.))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .when(widest.is_some(), |d| d.flex().flex_col().items_center())
                .child(content);
            // With its scroll bar beside it, drawn only while the conversation is.
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h(dp(0.))
                .child(scroll)
                .child(crate::scrollbars::bar(&t, &self.scroll))
                .into_any_element()
        };

        // The link pill sits over a docked reply, never on its buttons.
        let peek_bottom = dock.map_or(8., |height| height + 8.);
        // First drawn, or the reply that had the keyboard gone (sent, closed or discarded):
        // the window's own view takes it, so its keys work again.
        let reply_gone =
            std::mem::replace(&mut self.had_reply, compose.is_some()) && compose.is_none();
        if self._stop_lost.is_none() {
            self._stop_lost = Some(cx.on_focus_lost(window, |this, window, cx| {
                if window
                    .focused(cx)
                    .is_some_and(|focus| this.stops.owns(&focus))
                {
                    window.focus(&this.focus, cx);
                }
            }));
        }
        // The source sheet opening here takes the keyboard to the window's own view, as one
        // over the main window does (`Nimbra::follow_modal`), so Esc closes it. And the
        // keyboard never stays with nothing, as in the main window: on Linux an email drawn
        // in the app lets go of it when the sheet hides it, and so does a menu drawn in the
        // window when it goes; the window would then take no key until clicked again.
        let source_opened =
            !std::mem::replace(&mut self.had_source, raw_source.is_some()) && raw_source.is_some();
        let keyboard_lost = compose.is_none() && window.focused(cx).is_none();
        if !self.focused_once || reply_gone || source_opened || keyboard_lost {
            self.focused_once = true;
            window.focus(&self.focus, cx);
            self.mail_views.release_keyboard();
        }
        // A note's field takes the keyboard as it opens here, and gives it back as it goes.
        let note = self.owner.read(cx).note_field(&self.place(), cx);
        let had_note = std::mem::replace(&mut self.had_note, note.is_some());
        if had_note != note.is_some() && compose.is_none() {
            window.focus(note.as_ref().unwrap_or(&self.focus), cx);
            self.mail_views.release_keyboard();
        }
        // Dragging to select follows the pointer over the whole window.
        let watch = self.owner.update(cx, |n, cx| {
            n.selection_watch(self.layouts.clone(), self.scroll.clone(), cx)
                .into_any_element()
        });
        // The notice over this window, said from here: its pop-up never has the focus
        // (`menus::notices`).
        let said = self
            .owner
            .read(cx)
            .window_notice_echo(window.window_handle());
        let root = div()
            // The node that has the keyboard (`track_focus`), so a screen reader has the
            // window's focus somewhere; what is in it is named by its own nodes.
            .id("message-window")
            .role(gpui::Role::Group)
            // Its last pixels at a fractional scale (`ui::backdrop`).
            .children(crate::ui::backdrop(t.surface))
            .children(crate::ui::title_band())
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .child(watch)
            .children(said)
            .on_action(cx.listener(|this, _: &crate::input::Copy, _, cx| this.copy(cx)))
            // The same single-letter keys as in the main window, unless a reply is open here.
            .key_context(if raw_source.is_some() {
                crate::shortcuts::MODAL
            } else if compose.is_some() {
                "Composer"
            } else {
                "Mail"
            })
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ToggleOriginal, _, cx| this.toggle_original(cx)))
            .on_action(
                cx.listener(|this, _: &FindInMessage, window, cx| this.find_in_mail(window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &MenuFindInMessage, window, cx| {
                    this.find_in_mail(window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &FindNext, window, cx| {
                this.find_step(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &FindPrev, window, cx| {
                this.find_step(false, window, cx);
            }))
            // Tab into the conversation and through it, as in the main window
            // (`reader_keys`); Esc on a stop gives the keys back to the window.
            .on_action(
                cx.listener(|this, _: &super::reader_keys::IntoReader, window, cx| {
                    this.stops.enter(true, window, cx);
                }),
            )
            .on_action(
                cx.listener(|this, _: &super::reader_keys::IntoReaderLast, window, cx| {
                    this.stops.enter(false, window, cx);
                }),
            )
            .on_action(
                cx.listener(|this, _: &super::reader_keys::StopNext, window, cx| {
                    if !this.stops.step(true, window, cx) {
                        window.focus(&this.focus, cx);
                    }
                }),
            )
            .on_action(
                cx.listener(|this, _: &super::reader_keys::StopPrev, window, cx| {
                    if !this.stops.step(false, window, cx) {
                        window.focus(&this.focus, cx);
                    }
                }),
            )
            .child(crate::ui::clicks_end_keyboard_focus())
            .capture_action(cx.listener(|this, _: &Dismiss, window, cx| {
                // On a button of the note being written, it lets the note go (below).
                if this.stops.has_focus(window)
                    && !super::note_card::on_buttons(&this.stops, window)
                {
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                }
            }))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                if this.find.take().is_some() {
                    window.focus(&this.focus, cx);
                    cx.notify();
                    return;
                }
                let (here, place) = (window.window_handle(), this.place());
                let stops = this.stops.clone();
                let mail = this.mail(cx);
                this.owner.update(cx, |n, cx| {
                    let thread = n.thread_key(&mail);
                    if n.raw_source_in(here) {
                        n.close_raw_source(cx);
                    } else if n.note_has_keys(&place, &stops, window, cx) {
                        n.close_note(&place, cx);
                    } else if !n.clear_picked_attachments(&thread, cx) {
                        // The notice over this window (`menus::notices`).
                        n.dismiss_window_notice(here, cx);
                    }
                });
            }))
            .on_action(
                cx.listener(|this, _: &MenuViewSource, window, cx| this.view_source(window, cx)),
            )
            // ⌘P here prints an email from a file; the main window prints its threads.
            .when(self.from_file, |d| {
                d.on_action(cx.listener(|this, _: &Print, _, cx| {
                    this.print(crate::print::Scope::Message, cx)
                }))
                .on_action(cx.listener(|this, _: &PrintMessage, _, cx| {
                    this.print(crate::print::Scope::Message, cx)
                }))
            })
            // ⌘W: with a reply open here that has something in it, asks about the draft
            // first; otherwise closes the window.
            .on_action(cx.listener(|this, _: &HideWindow, window, cx| {
                let handle = window.window_handle();
                if this
                    .owner
                    .update(cx, |n, cx| n.may_close_window(handle, cx))
                {
                    window.defer(cx, |window, _| window.remove_window());
                }
            }))
            .on_action(
                cx.listener(|this, _: &Reply, window, cx| {
                    this.reply(ComposeKind::Reply, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ReplyAll, window, cx| {
                this.reply(ComposeKind::ReplyAll, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ForwardMessage, window, cx| {
                this.reply(ComposeKind::Forward, window, cx)
            }))
            // T: the templates, to answer with one here.
            .on_action(cx.listener(|this, _: &ReplyWith, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.pick_answer(Some(window.window_handle()), window, cx)
                })
            }))
            .on_action(cx.listener(|this, _: &ToggleStar, window, cx| this.star(window, cx)))
            .on_action(cx.listener(|this, _: &MarkUnread, window, cx| this.unread(window, cx)))
            .on_action(cx.listener(|this, _: &MarkDone, window, cx| {
                this.act(window, cx, mail::Change::Archive, |n, row, cx| {
                    n.done_thread(row, cx)
                })
            }))
            .on_action(cx.listener(|this, _: &Trash, window, cx| {
                this.act(window, cx, mail::Change::Trash, |n, row, cx| {
                    n.trash_thread(row, cx)
                })
            }))
            // !: Report spam, or Not spam for a thread already in Spam.
            .on_action(cx.listener(|this, _: &ReportSpam, window, cx| {
                let mail = this.mail(cx);
                let Some(change) = this.owner.read(cx).spam_change_of(&mail) else {
                    return;
                };
                this.act(window, cx, change, move |n, row, cx| {
                    n.remove_thread(row, change, cx);
                    true
                })
            }))
            // ⌘J and the palette's writing help: its card shows here, for this thread.
            .on_action(cx.listener(|this, _: &AiSummarize, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.ai_message = None;
                    n.ai_summarize(Some(window.window_handle()), cx)
                })
            }))
            .on_action(cx.listener(|this, _: &AiTranslateMessage, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.ai_translate_message(Some(window.window_handle()), cx)
                })
            }))
            .on_action(cx.listener(|this, _: &AiTranslateTo, window, cx| {
                this.on_thread(window, cx, |n, window, cx| n.ai_translate_menu(window, cx))
            }))
            // H, and Message › Snooze… in the menu bar, while this window is key.
            .on_action(cx.listener(|this, _: &OpenSnooze, window, cx| this.snooze(window, cx)))
            // V: the Move to menu, under its button.
            .on_action(cx.listener(|this, _: &MoveTo, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.toggle_menu(Menu::MoveTo, window, cx)
                })
            }))
            // L: the Label menu, under its button, where the mail has labels.
            .on_action(cx.listener(|this, _: &AddLabel, window, cx| {
                if this.owner.read(cx).only_folders(&this.account) {
                    return;
                }
                this.on_thread(window, cx, |n, window, cx| {
                    n.toggle_menu(Menu::Labels, window, cx)
                })
            }))
            // A quick action's own key, as its button's menu does it.
            .on_action(cx.listener(
                |this, run: &crate::quick_actions::RunQuickAction, window, cx| {
                    this.on_thread(window, cx, |n, _, cx| n.run_quick_action(&run.0, cx))
                },
            ))
            // N: the conversation's note, written in this window.
            .on_action(cx.listener(|this, _: &AddNote, _, cx| this.edit_note(cx)))
            // ⇧R: on the Reply later pile, or off it.
            .on_action(cx.listener(|this, _: &ReplyLater, _, cx| {
                if this.from_file {
                    return;
                }
                let (account, key) = (this.account.clone(), this.key.clone());
                this.owner
                    .update(cx, |n, cx| n.toggle_later_key(&account, &key, cx));
            }))
            // Z, ⌘Z and Edit › Undo, as in the main window: a reply discarded here comes back
            // here.
            .on_action(
                cx.listener(|this, _: &Undo, _, cx| this.owner.update(cx, |n, cx| n.undo(cx))),
            )
            .on_action(
                cx.listener(|this, _: &MenuUndo, _, cx| this.owner.update(cx, |n, cx| n.undo(cx))),
            )
            .on_action(cx.listener(|this, _: &MenuSnooze, window, cx| this.snooze(window, cx)))
            .on_action(cx.listener(|this, _: &MenuMoveTo, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.toggle_menu(Menu::MoveTo, window, cx)
                })
            }))
            .bg(t.surface)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(toolbar)
            .child(self.loading_line.view(&t, "window-loading"))
            .children(
                (self.find.as_ref()).map(|(bar, _)| super::find_bar::FindBar::view(bar, &t, cx)),
            )
            // Floating over the conversation, or docked under it (`hosted_compose`).
            .child(body)
            .children(compose)
            .children(raw_source)
            // A menu opened here, drawn here (`menus::NOTICES_IN_WINDOW`).
            .children(
                self.owner
                    .update(cx, |n, cx| n.inline_menu_view(window.window_handle(), cx)),
            )
            .children(
                self.owner
                    .read(cx)
                    .peeked_link(&super::selection::Place::Window(self.key.clone()))
                    .map(|link| super::reading::link_peek(&t, link, peek_bottom))
                    .or_else(|| {
                        super::reading::emails_link_peek(&t, &self.mail_views, peek_bottom)
                    }),
            )
            // A docked reply's top edge, grabbed, followed anywhere in the window (floating,
            // its own layer follows it).
            .when(dock.is_some(), |d| {
                let size = crate::csd::content_size(window);
                let viewport = (from_screen(size.width), from_screen(size.height));
                let owner = self.owner.clone();
                let released = self.owner.clone();
                d.on_mouse_move(move |event, _, cx| {
                    owner.update(cx, |n, cx| n.drag_composer(event, viewport, cx));
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    released.update(cx, |n, cx| n.release_composer(cx));
                })
            })
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if this.mail_views.pointer_moved(event.position) {
                    cx.notify();
                }
            }))
            // A docked reply's recipient being dragged between To, Cc and Bcc (`glide`).
            .child(crate::glide::layer(window))
            // Its own frame where the desktop draws none (`csd`).
            .children(crate::csd::frame(window, &t, false, |window, cx| {
                window.dispatch_action(Box::new(HideWindow), cx)
            }));
        crate::csd::window(window, &t, root)
    }
}

impl Drop for MessageWindow {
    /// An email from a file lets its bytes go with its window.
    fn drop(&mut self) {
        if self.from_file {
            crate::eml_files::forget(&self.key);
        }
    }
}

#[cfg(test)]
#[path = "message_window_tests.rs"]
mod window_tests;

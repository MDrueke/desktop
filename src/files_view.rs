//! Files: every file attached to the mail kept on this device (`MailStore::files`), newest
//! first under the list's date headings, narrowed by kind, by sender and by name. A file
//! opens its conversation at the message it came in, its card outlined; Quick Look and Save
//! work from the row, and several picked files are saved together.
//!
//! The list holds files, not conversations: `mails` holds each listed file's conversation
//! once (what the reader and the toolbar act on), and `Files::shown` the file rows, each
//! with the row of its conversation.

use super::*;
use crate::when::Age;
use nimbra_core::mail::FileKind;
use nimbra_core::mailstore::{FileFilter, FileFrom, FileSender, KeptFile, MailStore};

/// How many files a page lists; scrolling to the end lists that many more.
const FILES_PAGE: usize = 200;
/// The most senders the sender menu lists (its search finds among them).
const SENDERS_LISTED: usize = 200;
/// A file row's height.
const FILE_ROW_H: f32 = 56.;
/// How long the name typed rests before the files are read for it.
const FIND_AFTER: Duration = Duration::from_millis(150);

/// A file across accounts and readings: its account, its message, its name and its size. Not
/// its attachment id, which Gmail changes each time a message is fetched. (A conversation's
/// files with one name and size are kept once: no two of a message share this.)
pub(super) type FileKey = (Option<String>, String, String, u64);

/// A sender the sender menu lists: whose files, and the name it shows.
pub(super) type Whose = (FileFrom, String);

/// A menu item: its icon, its words and their colour.
pub(super) type FileMenuItem = (&'static str, SharedString, Hsla);

/// A file on screen.
#[derive(Clone)]
pub(super) struct FileRow {
    /// The account it is kept in (every account's Files), `None` for the account shown.
    pub(super) account: Option<String>,
    pub(super) file: KeptFile,
    /// Its conversation's row in `mails`.
    pub(super) row: usize,
    /// When it came, as the list says it, and its date group.
    time: String,
    age: Age,
}

impl FileRow {
    pub(super) fn key(&self) -> FileKey {
        let att = &self.file.attachment;
        (
            self.account.clone(),
            att.message_id.clone(),
            att.name.clone(),
            att.size,
        )
    }
}

/// What the Files view shows and how it was asked for.
#[derive(Default)]
pub(super) struct Files {
    pub(super) filter: FileFilter,
    /// The sender picked's name, for its chip.
    from_name: String,
    pub(super) shown: Vec<FileRow>,
    /// Every kind among the files from the sender picked, with how many.
    kinds: Vec<(FileKind, usize)>,
    /// Those who sent the files of the kind picked, the most files first (you first).
    senders: Vec<FileSender>,
    /// What the type and sender menus list, item by item (`None`: All files, Anyone).
    pub(super) kind_items: Vec<Option<FileKind>>,
    pub(super) sender_items: Vec<Option<Whose>>,
    most: usize,
    more: bool,
    /// The files are being read (the first time, the kept mail indexed first).
    loading: bool,
    /// Bumped with each read: an answer for an older one is dropped.
    serial: u64,
    /// The file the keys are on, and the one whose card the reader outlines.
    pub(super) cursor: Option<FileKey>,
    pub(super) target: Option<mail::Attachment>,
    /// Files picked to save together.
    pub(super) picked: HashSet<FileKey>,
    /// Where Shift with Up or Down has picked to, from the file the keys are on.
    pick_end: Option<FileKey>,
    hovered: Option<usize>,
    pub(super) find: Option<Entity<TextInput>>,
    _find: Option<gpui::Subscription>,
}

/// What a read of the files brought: each with its account (`FileRow::account`).
struct Found {
    files: Vec<(Option<String>, KeptFile)>,
    kinds: Vec<(FileKind, usize)>,
    senders: Vec<FileSender>,
    more: bool,
}

/// A kind's name, as the type menu and its chip say it.
pub(super) fn kind_name(kind: FileKind) -> SharedString {
    match kind {
        FileKind::Image => t!("files-kind-image"),
        FileKind::Pdf => t!("files-kind-pdf"),
        FileKind::Document => t!("files-kind-document"),
        FileKind::Sheet => t!("files-kind-sheet"),
        FileKind::Slides => t!("files-kind-slides"),
        FileKind::Video => t!("files-kind-video"),
        FileKind::Audio => t!("files-kind-audio"),
        FileKind::Archive => t!("files-kind-archive"),
        FileKind::Invite => t!("files-kind-invite"),
        FileKind::Code => t!("files-kind-code"),
        FileKind::Other => t!("files-kind-other"),
    }
}

/// A kind's icon, as its files' cards have it (`file_look`).
fn kind_icon(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Image => "image",
        FileKind::Pdf | FileKind::Document => "file-text",
        FileKind::Sheet => "sheet",
        FileKind::Slides => "presentation",
        FileKind::Video => "film",
        FileKind::Audio => "music",
        FileKind::Archive => "archive",
        FileKind::Invite => "calendar",
        FileKind::Code => "file-code",
        FileKind::Other => "file",
    }
}

/// The same file in two accounts (a message to both): its Message-ID, name and size.
fn same_file(file: &KeptFile) -> Option<(String, String, u64)> {
    (!file.message_id.is_empty()).then(|| {
        (
            file.message_id.clone(),
            file.attachment.name.to_lowercase(),
            file.attachment.size,
        )
    })
}

/// Every account's files together, newest first, at most `most`; their kinds and senders
/// added up.
fn merge(mut found: Vec<Found>, most: usize) -> Found {
    let mut files: Vec<_> = found.iter_mut().flat_map(|f| f.files.drain(..)).collect();
    files.sort_by_key(|(_, f)| std::cmp::Reverse(f.date_ms));
    let more = files.len() > most || found.iter().any(|f| f.more);
    files.truncate(most);
    let mut kinds: HashMap<FileKind, usize> = HashMap::new();
    let mut senders: Vec<FileSender> = Vec::new();
    for f in found {
        for (kind, n) in f.kinds {
            *kinds.entry(kind).or_default() += n;
        }
        for sender in f.senders {
            match senders.iter_mut().find(|s| s.from == sender.from) {
                Some(s) => s.files += sender.files,
                None => senders.push(sender),
            }
        }
    }
    counted(files, kinds, senders, more)
}

/// `merge` with Combine duplicate emails on: a file several accounts have is listed, and
/// counted, once. `files` is every one with the filter's name, of any kind and sender: what
/// the accounts count apart cannot say which are the same.
fn merge_once(
    mut files: Vec<(Option<String>, KeptFile)>,
    filter: &FileFilter,
    most: usize,
) -> Found {
    files.sort_by_key(|(_, f)| std::cmp::Reverse(f.date_ms));
    let sender_of = |f: &KeptFile| match f.own {
        true => FileFrom::Me,
        false => FileFrom::Address(f.from.address.to_lowercase()),
    };
    let from = filter.from.clone().map(|from| match from {
        FileFrom::Address(address) => FileFrom::Address(address.trim().to_lowercase()),
        me => me,
    });
    let mut kinds: HashMap<FileKind, usize> = HashMap::new();
    let mut senders: HashMap<String, FileSender> = HashMap::new();
    let mut listed = Vec::new();
    // Once for the list and its kinds, once for each sender: a file sent from one account
    // to another is both yours and, there, from you by address.
    let (mut seen, mut seen_kinds, mut seen_from) = Default::default();
    let new = |seen: &mut HashSet<_>, whose: &str, f: &KeptFile| {
        same_file(f).is_none_or(|same| seen.insert((whose.to_string(), same)))
    };
    for (account, f) in files {
        let sender = sender_of(&f);
        let kind_asked = filter.kinds.is_empty() || filter.kinds.contains(&f.kind);
        let address = match &sender {
            FileFrom::Me => String::new(),
            FileFrom::Address(address) => address.clone(),
        };
        // As a store counts them (`file_senders`): no one without an address.
        if kind_asked && (f.own || !address.is_empty()) && new(&mut seen_from, &address, &f) {
            senders
                .entry(address.clone())
                .or_insert_with(|| FileSender {
                    from: sender.clone(),
                    person: f.from.clone(),
                    files: 0,
                })
                .files += 1;
        }
        if from.as_ref().is_none_or(|from| *from == sender) {
            if new(&mut seen_kinds, "", &f) {
                *kinds.entry(f.kind).or_default() += 1;
            }
            if kind_asked && new(&mut seen, "", &f) {
                listed.push((account, f));
            }
        }
    }
    let more = listed.len() > most;
    listed.truncate(most);
    counted(listed, kinds, senders.into_values().collect(), more)
}

/// Kinds in the menu's order; you, then who sent the most files.
fn counted(
    files: Vec<(Option<String>, KeptFile)>,
    kinds: HashMap<FileKind, usize>,
    mut senders: Vec<FileSender>,
    more: bool,
) -> Found {
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by_key(|(kind, _)| FileKind::ALL.iter().position(|k| k == kind));
    senders.sort_by(|a, b| {
        let rank = |s: &FileSender| (s.from != FileFrom::Me, std::cmp::Reverse(s.files));
        rank(a)
            .cmp(&rank(b))
            .then_with(|| a.person.address.cmp(&b.person.address))
    });
    senders.truncate(SENDERS_LISTED);
    Found {
        files,
        kinds,
        senders,
        more,
    }
}

/// Indexes the kept mail's files where they are not yet: the first time they are asked for.
/// Blocking (disk).
pub(super) fn settle(db: &MailStore) -> anyhow::Result<()> {
    while !db.files_settled()? {
        if db.settle_files(2000)? == 0 {
            break;
        }
    }
    Ok(())
}

/// The accounts' files as `filter` asks, from their stores: the first time, once the kept
/// mail's files are indexed (`settle_files`). `once`: Combine duplicate emails
/// (`merge_once`). With each listed conversation's row, without its messages' text (read
/// again when it is opened).
fn read(
    sources: &[(Option<String>, Arc<MailStore>)],
    filter: &FileFilter,
    most: usize,
    once: bool,
) -> (Found, Vec<Mail>) {
    let each = |account: &Option<String>, db: &MailStore| -> anyhow::Result<Found> {
        settle(db)?;
        let mut found = Found {
            files: Vec::new(),
            kinds: Vec::new(),
            senders: Vec::new(),
            more: false,
        };
        let mut files = if once {
            let named = FileFilter {
                name: filter.name.clone(),
                ..Default::default()
            };
            db.files(&named, i64::MAX as usize)?
        } else {
            found.kinds = db.file_kinds(filter)?;
            found.senders = db.file_senders(filter, SENDERS_LISTED)?;
            db.files(filter, most + 1)?
        };
        if !once {
            found.more = files.len() > most;
            files.truncate(most);
        }
        found.files = files.into_iter().map(|f| (account.clone(), f)).collect();
        Ok(found)
    };
    let found: Vec<Found> = sources
        .iter()
        .filter_map(|(account, db)| {
            each(account, db)
                .inspect_err(|error| eprintln!("nimbra: could not list the kept files: {error:#}"))
                .ok()
        })
        .collect();
    let mut found = if once {
        merge_once(
            found.into_iter().flat_map(|f| f.files).collect(),
            filter,
            most,
        )
    } else {
        merge(found, most)
    };
    let mut asked = HashSet::new();
    let mut rows = Vec::new();
    for (account, file) in &found.files {
        if !asked.insert((account.clone(), file.thread_id.clone())) {
            continue;
        }
        let db = sources
            .iter()
            .find(|(of, _)| of == account)
            .map(|(_, db)| db);
        if let Some(mut row) = db.and_then(|db| db.thread(&file.thread_id).ok().flatten()) {
            super::mailbox::without_text(&mut row);
            rows.push(kept::kept_mail(row, account.as_deref()));
        } else {
            asked.remove(&(account.clone(), file.thread_id.clone()));
        }
    }
    found
        .files
        .retain(|(account, file)| asked.contains(&(account.clone(), file.thread_id.clone())));
    (found, rows)
}

/// The sample mail's files, as a store would list them for `filter` (no store to read).
fn sample_files(mails: &[Mail], filter: &FileFilter) -> Vec<(usize, KeptFile)> {
    mails
        .iter()
        .enumerate()
        .flat_map(|(i, m)| {
            std::iter::once(&m.header)
                .chain(m.earlier.iter().map(|e| &e.header))
                .filter(|h| !h.draft)
                .flat_map(move |h| {
                    h.attachments.iter().map(move |att| {
                        (
                            i,
                            KeptFile {
                                thread_id: m.id.clone().unwrap_or_default(),
                                subject: m.subject.clone(),
                                attachment: att.clone(),
                                kind: FileKind::of(&att.name, &att.mime),
                                from: mail::Person {
                                    name: m.sender.clone(),
                                    address: m.sender_address.clone(),
                                },
                                own: false,
                                message_id: String::new(),
                                date_ms: m.timestamp_ms,
                            },
                        )
                    })
                })
        })
        .filter(|(_, f)| {
            filter.name.is_empty()
                || f.attachment
                    .name
                    .to_lowercase()
                    .contains(&filter.name.to_lowercase())
        })
        .collect()
}

/// Whether a sample file is from `from`.
fn sample_from(file: &KeptFile, from: &Option<FileFrom>) -> bool {
    match from {
        None => true,
        Some(FileFrom::Me) => file.own,
        Some(FileFrom::Address(address)) => file.from.address.eq_ignore_ascii_case(address),
    }
}

impl Nimbra {
    /// Whether Files is shown.
    pub(super) fn in_files(&self) -> bool {
        self.mailbox.base() == View::Files
    }

    /// Files entered: listed from the kept mail, as last narrowed.
    pub(super) fn show_files(&mut self, view: View, cx: &mut Context<Self>) {
        self.enter_mailbox(view);
        // The sample's one list stays (`shows` picks its rows with files).
        if !self.is_demo() {
            self.mails.clear();
            self.done.clear();
            // Its rows were the mailbox left's: what was done there is undone by thread
            // (`undo_away`).
            self.forget_undo();
            self.undo_in_place = None;
            self.undo_nested = None;
            self.selected = 0;
        }
        self.files.shown.clear();
        self.files.most = FILES_PAGE;
        self.files.target = None;
        self.files.picked.clear();
        self.files.cursor = None;
        if self.files.find.is_none() {
            let t = self.theme();
            let find = cx.new(|cx| TextInput::new(cx, &t!("files-find"), t.faint, t.violet));
            self._files_find(&find, cx);
            self.files.find = Some(find);
        }
        if !self.is_demo() {
            self.loaded();
        }
        self.load_files(cx);
        cx.notify();
    }

    fn _files_find(&mut self, find: &Entity<TextInput>, cx: &mut Context<Self>) {
        self.files._find = Some(cx.subscribe(find, |this, find, event, cx| {
            if matches!(event, InputEvent::Changed) {
                let name = find.read(cx).text().trim().to_string();
                if name != this.files.filter.name {
                    this.files.filter.name = name;
                    this.files.most = FILES_PAGE;
                    this.find_soon(cx);
                }
            }
        }));
    }

    /// Reads the files for the name typed once it rests (`FIND_AFTER`), unless they are read
    /// for another reason first.
    fn find_soon(&mut self, cx: &mut Context<Self>) {
        // What is being read is for the name before.
        self.files.serial += 1;
        let serial = self.files.serial;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FIND_AFTER).await;
            this.update(cx, |this, cx| {
                if this.files.serial == serial && this.in_files() {
                    this.load_files(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The accounts whose files are listed, with their stores: every one on in the Space
    /// shown (named), or the account shown (`None`).
    fn files_sources(&self) -> Vec<(Option<String>, Arc<MailStore>)> {
        if !self.mailbox.is_every() {
            let db = self.db_of(&self.account_id);
            return db.map(|db| (None, db)).into_iter().collect();
        }
        self.settings
            .space_accounts()
            .filter(|a| !self.settings.is_off(&a.id))
            .filter_map(|a| Some((Some(a.id.clone()), self.db_of(&a.id)?)))
            .collect()
    }

    /// Brings the files up to date from the servers: the account shown's change feed is
    /// brought into its kept mail, as no mailbox on screen does it here (the others' is, by
    /// their own checks), and the newest conversations kept without their messages get them,
    /// which is what says what files they have. Then the files are listed again.
    pub(super) fn sync_files(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        if self.fetching() {
            self.sync_owed = true;
            return;
        }
        let check = self.checks.start(self.mailbox, &self.query);
        let asked = Asked::now(self.changes_seen());
        let stamp = self.tally.stamp();
        let generation = self.account_gen;
        let count_ids = nimbra_core::listing::count_ids(self.labels.iter().map(|l| l.id.as_str()));
        let mut looks = Vec::new();
        for (account, db) in self.files_sources() {
            let account = account.unwrap_or_else(|| self.account_id.clone());
            let Some(client) = self.client_for(Some(&account)) else {
                continue;
            };
            let here = account == self.account_id;
            // A fill under way reads the messages itself.
            let filling = self.fills.get(&account).is_some_and(|fill| {
                let progress = fill.progress();
                progress.running && !progress.done
            });
            let count_ids = count_ids.clone();
            let (executor, stop) = (
                cx.background_executor().clone(),
                self.checks.stop_for(check),
            );
            looks.push(async move {
                let look = within_unless(&executor, stop, move || {
                    use nimbra_core::mailstore::{Step, backfill_step, sync};
                    let counts = if here {
                        sync(&*client, &db, &count_ids)?.counts
                    } else {
                        None
                    };
                    let left = !filling && matches!(backfill_step(&*client, &db), Ok(Step::More));
                    Ok((counts.map(|c| kept::drafts_listed(Some(&db), c)), left))
                });
                (account, here, look.await)
            });
        }
        cx.spawn(async move |this, cx| {
            let looked = futures::future::join_all(looks).await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                let shown = this.shows_checking();
                if !this.finish_check(check, cx) {
                    return;
                }
                let (mut left, mut passed) = (Vec::new(), true);
                for (account, here, look) in looked {
                    match look {
                        Ok((counts, more)) => {
                            if here {
                                this.check_failures = 0;
                                this.check_passed();
                                this.answered(&account);
                                this.take_counts(counts.unwrap_or_default(), stamp, asked);
                            }
                            if more {
                                left.push(account);
                            }
                        }
                        Err(error) if here => {
                            passed = false;
                            this.check_failed(shown, error, cx);
                        }
                        // Its own checks say so.
                        Err(_) => {}
                    }
                }
                // Signed out by its answer: nothing to list.
                if !this.in_files() || this.status != Status::Ready {
                    return;
                }
                this.load_files(cx);
                // More than a step's worth: the fill goes on (`watch_fills` lists them).
                this.refill(&left, cx);
                // A change seen while this was looking may have come after it. What failed
                // waits for the next look.
                if passed {
                    this.keep_up(cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Reads the files again as the filter asks, in the background, and shows them.
    pub(super) fn load_files(&mut self, cx: &mut Context<Self>) {
        self.files.serial += 1;
        let serial = self.files.serial;
        let filter = self.files.filter.clone();
        let most = self.files.most.max(FILES_PAGE);
        if self.is_demo() {
            self.install_sample_files(cx);
            return;
        }
        let sources = self.files_sources();
        let once = self.mailbox.is_every() && self.look.deduplicate_mail;
        self.files.loading = true;
        cx.spawn(async move |this, cx| {
            let (found, rows) = cx
                .background_spawn(async move { read(&sources, &filter, most, once) })
                .await;
            this.update(cx, |this, cx| {
                if this.files.serial == serial && this.in_files() {
                    this.install_files(found, rows, cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Puts what was read on screen, as `install` does a listing: each conversation once in
    /// `mails`, with the messages already here; the open one kept open; what was changed
    /// here and is not kept yet left out; and what was cleared here kept, with its files,
    /// for Undo.
    fn install_files(&mut self, found: Found, mut fresh: Vec<Mail>, cx: &mut Context<Self>) {
        let shown = self.account_id.clone();
        let key = |account: Option<&str>, thread: &str| -> ThreadKey {
            (thread.to_string(), account.unwrap_or(&shown).to_string())
        };
        let mail_key = |m: &Mail| key(m.account.as_deref(), m.id.as_deref().unwrap_or_default());
        let cleared: HashSet<ThreadKey> = self
            .history
            .iter()
            .filter_map(|&row| self.mails.get(row))
            .map(mail_key)
            .collect();
        // Not `listed`: a filter leaves conversations out too.
        self.pending.apply(
            self.mailbox,
            &shown,
            &mut fresh,
            false,
            |m| cleared.contains(&mail_key(m)),
            |m| m.account.clone().unwrap_or_else(|| shown.clone()),
            |a| spaces::in_shown_space(&self.settings, a),
        );
        self.leave_out_gone(&mut fresh);
        let listed: HashSet<ThreadKey> = fresh.iter().map(mail_key).collect();
        let relisted = crate::listing::relist(
            &self.mails,
            fresh,
            &self.history,
            |m| {
                let elsewhere = m.account.as_deref().filter(|account| *account != shown);
                (message_window::key(m), elsewhere)
            },
            |m| m.timestamp_ms,
        );
        let now = |row: usize| relisted.moved.get(row).copied().flatten();
        let aimed = (!self.aimless()).then_some(self.selected);
        let open = self
            .mails
            .get(self.selected)
            .filter(|m| m.loaded && !self.reader_waits())
            .cloned();
        self.mails = crate::data::merge(&self.mails, relisted.list);
        // Changed since: the reader shows what it had until it is read again.
        if let Some(open) = open
            && now(self.selected).is_some_and(|row| !self.mails[row].loaded)
        {
            self.held = Some(open);
        }
        for &position in relisted.back.iter().rev() {
            self.forget_cleared(position, cx);
        }
        self.history = self.history.iter().filter_map(|&row| now(row)).collect();
        self.done = vec![false; self.mails.len()];
        for &row in &self.history {
            self.done[row] = true;
        }
        // Rows of the list before: none of them is a row of this one.
        self.back.clear();
        self.forward.clear();
        self.picked.clear();
        self.pick_end = None;

        let rows: HashMap<ThreadKey, usize> = self
            .mails
            .iter()
            .enumerate()
            .map(|(row, m)| (mail_key(m), row))
            .collect();
        let row_of = |account: &Option<String>, file: &KeptFile| {
            rows.get(&key(account.as_deref(), &file.thread_id)).copied()
        };
        let before = std::mem::take(&mut self.files.shown);
        self.files.shown = found
            .files
            .into_iter()
            .filter_map(|(account, file)| {
                let row = row_of(&account, &file)?;
                let (time, age) = crate::data::format_time(file.date_ms);
                Some(FileRow {
                    account,
                    file,
                    row,
                    time,
                    age,
                })
            })
            .collect();
        self.files.shown.extend(before.into_iter().filter_map(|f| {
            let of = key(f.account.as_deref(), &f.file.thread_id);
            let row = row_of(&f.account, &f.file)
                .filter(|_| cleared.contains(&of) && !listed.contains(&of))?;
            Some(FileRow { row, ..f })
        }));
        self.files
            .shown
            .sort_by_key(|f| std::cmp::Reverse(f.file.date_ms));
        self.files.kinds = found.kinds;
        self.files.senders = found.senders;
        self.files.more = found.more;
        self.files.loading = false;
        self.files.picked.retain(|k| self_has(&self.files.shown, k));
        let gone = |k: &mut FileKey| !self_has(&self.files.shown, k);
        self.files.cursor.take_if(gone);
        match aimed.and_then(now).filter(|&row| !self.done[row]) {
            Some(row) => self.selected = row,
            None => {
                // The conversation the keys were on is not listed any more: none is until
                // another is chosen, never the one now in its place.
                if aimed.is_some() {
                    self.reader_idle = true;
                    self.list_cursor = false;
                    self.files.cursor = None;
                    self.show_list(true, cx);
                }
                let listed = self.listed_files();
                self.selected = self
                    .file_at_cursor(&listed)
                    .or(listed.first().copied())
                    .map_or(0, |k| self.files.shown[k].row);
            }
        }
        self.load_selected(cx);
        cx.notify();
    }

    /// The sample's files, from its one list of mail (nothing to read).
    fn install_sample_files(&mut self, cx: &mut Context<Self>) {
        let filter = self.files.filter.clone();
        let all = sample_files(&self.mails, &filter);
        let mut kinds: Vec<(FileKind, usize)> = Vec::new();
        let mut senders: Vec<FileSender> = Vec::new();
        for (_, f) in &all {
            if sample_from(f, &filter.from) {
                match kinds.iter_mut().find(|(k, _)| *k == f.kind) {
                    Some((_, n)) => *n += 1,
                    None => kinds.push((f.kind, 1)),
                }
            }
            if filter.kinds.is_empty() || filter.kinds.contains(&f.kind) {
                let from = FileFrom::Address(f.from.address.to_lowercase());
                match senders.iter_mut().find(|s| s.from == from) {
                    Some(s) => s.files += 1,
                    None => senders.push(FileSender {
                        from,
                        person: f.from.clone(),
                        files: 1,
                    }),
                }
            }
        }
        kinds.sort_by_key(|(kind, _)| FileKind::ALL.iter().position(|k| k == kind));
        senders.sort_by_key(|s| std::cmp::Reverse(s.files));
        self.files.shown = all
            .into_iter()
            .filter(|(_, f)| sample_from(f, &filter.from))
            .filter(|(_, f)| filter.kinds.is_empty() || filter.kinds.contains(&f.kind))
            .map(|(row, file)| FileRow {
                account: None,
                row,
                time: self.mails[row].time.to_string(),
                age: self.mails[row].age,
                file,
            })
            .collect();
        self.files.kinds = kinds;
        self.files.senders = senders;
        self.files.more = false;
        self.files.loading = false;
        cx.notify();
    }

    /// Whether a file listed is in the conversation of row `row`.
    pub(super) fn files_hold(&self, row: usize) -> bool {
        self.files.shown.iter().any(|f| f.row == row)
    }

    /// The files listed now: those of conversations not cleared away since (`done`).
    pub(super) fn listed_files(&self) -> Vec<usize> {
        self.files
            .shown
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                self.mails.get(f.row).is_some_and(|m| {
                    m.id.as_deref().unwrap_or_default() == f.file.thread_id || self.is_demo()
                }) && !self.done.get(f.row).copied().unwrap_or(true)
            })
            .map(|(k, _)| k)
            .collect()
    }

    /// Whether the file the keys are on, in conversation `row`, is lit: with no split,
    /// while the keys are on it (as J lights a row); beside the reader, while its
    /// conversation is open there.
    pub(super) fn file_lit(&self, row: usize) -> bool {
        if self.list_fills() {
            self.list_cursor
        } else {
            !self.reader_idle && row == self.selected
        }
    }

    /// The row of the file the keys are on, among those listed: always one of the
    /// conversation they act on (`selected`), while they are on one, so what is lit is what
    /// a key changes. Another file of it when that is not the one chosen last (the next
    /// conversation, once one is cleared).
    pub(super) fn file_at_cursor(&self, listed: &[usize]) -> Option<usize> {
        let row = |k: usize| self.files.shown[k].row;
        let chosen = self.files.cursor.as_ref().and_then(|cursor| {
            let mut listed = listed.iter().copied();
            listed.find(|&k| self.files.shown[k].key() == *cursor)
        });
        if self.aimless() {
            return chosen;
        }
        chosen
            .filter(|&k| row(k) == self.selected)
            .or_else(|| listed.iter().copied().find(|&k| row(k) == self.selected))
    }

    /// Puts the keys on file `k`, and on its conversation with it, not marked read.
    fn aim_at_file(&mut self, k: usize, cx: &mut Context<Self>) {
        self.target_file(k);
        let row = self.files.shown[k].row;
        if row != self.selected {
            self.open(row);
            self.load_selected(cx);
        }
    }

    /// `aim` in Files: the file chosen last, or the first, lights (no split) or opens.
    pub(super) fn aim_in_files(&mut self, cx: &mut Context<Self>) {
        let listed = self.listed_files();
        if let Some(k) = self.file_at_cursor(&listed).or(listed.first().copied()) {
            self.open_file(k, cx);
            self.reveal_row.set(true);
        }
    }

    /// Shift with Up or Down in Files: picks the files from the one the keys are on to one
    /// further along, as `pick_more` picks conversations, each row ticked.
    pub(super) fn files_pick_more(&mut self, delta: isize, cx: &mut Context<Self>) {
        let listed = self.listed_files();
        if listed.is_empty() {
            return;
        }
        let Some(open) = self
            .file_at_cursor(&listed)
            .and_then(|k| listed.iter().position(|&x| x == k))
        else {
            // None yet: the first file, as J starts there.
            self.aim_at_file(listed[0], cx);
            self.files.picked = HashSet::from([self.files.shown[listed[0]].key()]);
            self.files.pick_end = None;
            cx.notify();
            return;
        };
        let end = self
            .files
            .pick_end
            .clone()
            .filter(|end| self.files.picked.contains(end))
            .and_then(|end| {
                listed
                    .iter()
                    .position(|&x| self.files.shown[x].key() == end)
            })
            .unwrap_or(open);
        let (end, picked) = keyboard::extend(open, end, delta, listed.len());
        self.files.picked = picked
            .into_iter()
            .map(|p| self.files.shown[listed[p]].key())
            .collect();
        self.files.pick_end = Some(self.files.shown[listed[end]].key());
        self.aim_at_file(listed[open], cx);
        self.list_cursor = true;
        self.reveal_row.set(true);
        cx.notify();
    }

    /// X in Files: the file the keys are on in or out of the picked ones.
    pub(super) fn files_pick_one(&mut self, cx: &mut Context<Self>) {
        let listed = self.listed_files();
        let Some(k) = self.file_at_cursor(&listed) else {
            return;
        };
        let key = self.files.shown[k].key();
        if !self.files.picked.remove(&key) {
            self.files.picked.insert(key);
        }
        self.files.pick_end = None;
        cx.notify();
    }

    /// Space in Files while the list is in view: Quick Look of the file the keys are on
    /// (or, with none yet, the first), as Finder. Where there is no Quick Look, a PDF or a
    /// picture opens in the system's viewer, as its card's click does there; anything else
    /// is shown in its folder, as the row's button does: never opened in its own app by a
    /// key this easy to press (a document can run macros). Whether it was Files' to answer: with No split's
    /// conversation shown in the list's place, Space pages it as anywhere else.
    pub(super) fn files_look(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.in_files() || (self.no_split() && !self.list_open) {
            return false;
        }
        let listed = self.listed_files();
        let Some(k) = self.file_at_cursor(&listed).or(listed.first().copied()) else {
            return true;
        };
        self.aim_at_file(k, cx);
        self.list_cursor = true;
        self.reveal_row.set(true);
        let what = space_fetch(
            &self.files.shown[k].file.attachment,
            cfg!(target_os = "macos"),
        );
        self.fetch_file(k, what, cx);
        cx.notify();
        true
    }

    /// The keys are on file `k`, and its card is the one the reader outlines.
    fn target_file(&mut self, k: usize) {
        let file = &self.files.shown[k];
        self.files.cursor = Some(file.key());
        // Its Message-ID too, which tells it where the message moved since.
        let mut target = file.file.attachment.clone();
        if target.rfc_message_id.is_none() && !file.file.message_id.is_empty() {
            target.rfc_message_id = Some(file.file.message_id.clone());
        }
        self.files.target = Some(target);
    }

    /// A file chosen: its conversation opens at the message it came in (`show_file`).
    fn open_file(&mut self, k: usize, cx: &mut Context<Self>) {
        let Some(row) = self.files.shown.get(k).map(|f| f.row) else {
            return;
        };
        self.target_file(k);
        self.picked.clear();
        self.list_cursor = true;
        let again = row == self.selected && !self.reader_idle;
        self.open(row);
        if self.list_fills() {
            self.load_selected(cx);
        } else {
            self.open_selected(cx);
        }
        // Already open: `open_found` is not called again for it.
        if again {
            self.show_file(row);
        }
        cx.notify();
    }

    /// The file the reader is to show: the one chosen in Files, or in a person's card, which
    /// opens its conversation in a search (`person_card.rs`).
    fn sought_file(&self) -> Option<&mail::Attachment> {
        match self.mailbox.base() {
            View::Files => self.files.target.as_ref(),
            // Another search since has nothing to do with it.
            View::Search => self
                .person_file
                .as_ref()
                .filter(|(query, _)| *query == self.query)
                .map(|(_, file)| file),
            _ => None,
        }
    }

    /// The message of row `row` the file chosen (`sought_file`) came in comes open, and the
    /// reader brings its card into view (`found_scroll`). False where none was, but in
    /// Files.
    pub(super) fn show_file(&mut self, row: usize) -> bool {
        let in_files = self.in_files();
        let Some(target) = self.sought_file().cloned() else {
            return in_files;
        };
        let Some(mail) = self.mails.get(row) else {
            return in_files;
        };
        let holds = |h: &crate::data::Header| h.attachments.iter().any(|a| is_file(a, &target));
        if !in_files && !holds(&mail.header) && !mail.earlier.iter().any(|e| holds(&e.header)) {
            return false;
        }
        if holds(&mail.header) {
            self.found_scroll.set(true);
        } else if let Some(e) = mail.earlier.iter().position(|e| holds(&e.header)) {
            self.mails[row].earlier[e].expanded = true;
            self.found_scroll.set(true);
        }
        true
    }

    /// Whether the reader outlines this card: the file chosen (`sought_file`).
    pub(super) fn file_target(&self, att: &mail::Attachment) -> bool {
        self.sought_file().is_some_and(|t| is_file(t, att))
    }

    /// J and K in Files: the next file, its conversation opened as a row's is.
    pub(super) fn files_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let listed = self.listed_files();
        if listed.is_empty() {
            return;
        }
        let next = match self.file_at_cursor(&listed) {
            Some(k) => {
                let at = listed.iter().position(|&x| x == k).unwrap_or(0);
                keyboard::step(at, delta, listed.len())
            }
            None => 0,
        };
        self.open_file(listed[next], cx);
        self.reveal_row.set(true);
    }

    /// A click on a file: plain opens it; ⌘ (Ctrl) adds it to the picked or takes it out,
    /// Shift picks every file from the one the keys are on to it.
    pub(super) fn click_file(
        &mut self,
        k: usize,
        modifiers: gpui::Modifiers,
        cx: &mut Context<Self>,
    ) {
        let Some(key) = self.files.shown.get(k).map(FileRow::key) else {
            return;
        };
        if modifiers.platform || modifiers.control {
            // The keys go on from it: Shift with Up or Down picks on from here.
            self.aim_at_file(k, cx);
            self.files.pick_end = None;
            if !self.files.picked.remove(&key) {
                self.files.picked.insert(key);
            }
        } else if modifiers.shift {
            let listed = self.listed_files();
            let from = self.file_at_cursor(&listed).unwrap_or(k);
            let (a, b) = (
                listed.iter().position(|&x| x == from).unwrap_or(0),
                listed.iter().position(|&x| x == k).unwrap_or(0),
            );
            for &x in &listed[a.min(b)..=a.max(b)] {
                self.files.picked.insert(self.files.shown[x].key());
            }
        } else {
            self.files.picked.clear();
            // No split: the conversation takes the window first, so it opens as a clicked
            // row's does (`open_selected`), not only lit as J lights one.
            self.show_list(false, cx);
            self.open_file(k, cx);
        }
        cx.notify();
    }

    /// Quick Look (Save, Show in folder) of a listed file, from its row.
    fn fetch_file(&mut self, k: usize, what: Fetch, cx: &mut Context<Self>) {
        if let Some(f) = self.files.shown.get(k).cloned() {
            let account = f.account.or_else(|| self.mails.get(f.row)?.account.clone());
            self.fetch_attachment(f.file.attachment, account.as_deref(), what, None, cx);
        }
    }

    /// Saves every picked file together: in the folder Save uses, or one asked for once;
    /// the folder shown after, and how many were saved said. One that fails (each has the
    /// time a single Save has) does not stop the others: it stays picked, and is said.
    pub(super) fn save_picked(&mut self, cx: &mut Context<Self>) {
        let mut jobs = Vec::new();
        for f in &self.files.shown {
            if !self.files.picked.contains(&f.key()) {
                continue;
            }
            let account = f
                .account
                .clone()
                .or_else(|| self.mails.get(f.row)?.account.clone());
            let Some(client) = self.client_for(account.as_deref()) else {
                self.say_failure(t!("reading-attachments-need-account"));
                cx.notify();
                return;
            };
            jobs.push((f.key(), client, f.file.attachment.clone()));
        }
        if jobs.is_empty() {
            return;
        }
        let place = match reading::downloads_dir() {
            Ok(downloads) => self.save_to.place(&downloads),
            Err(error) => {
                self.say_failure(t!("reading-save-failed", error = error.to_string()));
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
                            this.say_failure(said);
                            cx.notify();
                        })
                        .ok();
                        return;
                    }
                },
                (crate::saving::Place::Ask(_), None) => return,
            };
            let folder = crate::saving::folder_name(&dir);
            let (mut saved, mut last, mut failed) = (0, None, None);
            for (key, client, att) in jobs {
                let (name, dir) = (mail::safe_file_name(&att.name), dir.clone());
                let as_named = name.clone();
                let result = within(cx.background_executor(), move || {
                    let bytes = reading::download_attachment(&*client, &att)?;
                    // Given up on meanwhile: said as failed, so not saved either.
                    nimbra_core::quota::go_on()?;
                    reading::save_new(&dir, &as_named, &bytes)
                })
                .await;
                match result {
                    Ok(path) => {
                        saved += 1;
                        last = Some(path);
                        let kept = this.update(cx, |this, cx| {
                            this.files.picked.remove(&key);
                            cx.notify();
                        });
                        if kept.is_err() {
                            return;
                        }
                    }
                    Err(error) => {
                        failed.get_or_insert_with(|| format!("{name}: {error}"));
                    }
                }
            }
            this.update(cx, |this, cx| {
                if cfg!(all(target_os = "macos", not(test)))
                    && let Some(last) = last
                {
                    cx.reveal_path(&last);
                }
                let done = (saved > 0).then(|| t!("files-saved", n = saved, folder = &folder));
                match failed.map(|error| t!("reading-download-failed", error = error)) {
                    None => this.notice = done,
                    Some(failed) => this.say_failure(match done {
                        Some(done) => format!("{done} {failed}").into(),
                        None => failed,
                    }),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Back to every file: no kind, no sender, no name.
    pub(super) fn show_all_files(&mut self, cx: &mut Context<Self>) {
        self.files.filter = FileFilter::default();
        if let Some(find) = &self.files.find {
            find.update(cx, |find, cx| find.set(String::new(), 0, cx));
        }
        self.files.most = FILES_PAGE;
        self.load_files(cx);
    }

    /// The type menu's items: All files, then each kind there is, with how many.
    pub(super) fn file_kind_items(&mut self, t: &Theme) -> (Vec<FileMenuItem>, Vec<SharedString>) {
        let picked = self.files.filter.kinds.first().copied();
        let mut kinds: Vec<(FileKind, usize)> = self.files.kinds.clone();
        if let Some(kind) = picked
            && !kinds.iter().any(|(k, _)| *k == kind)
        {
            kinds.push((kind, 0));
        }
        let total: usize = kinds.iter().map(|(_, n)| n).sum();
        let item = |icon: &'static str, label: SharedString, on: bool| {
            if on {
                ("done", label, t.text)
            } else {
                (icon, label, t.text2)
            }
        };
        self.files.kind_items = std::iter::once(None)
            .chain(kinds.iter().map(|(k, _)| Some(*k)))
            .collect();
        let items = std::iter::once(item("clip", t!("files-all"), picked.is_none()))
            .chain(
                kinds
                    .iter()
                    .map(|(k, _)| item(kind_icon(*k), kind_name(*k), picked == Some(*k))),
            )
            .collect();
        let counts = std::iter::once(total)
            .chain(kinds.iter().map(|(_, n)| *n))
            .map(|n| SharedString::from(n.to_string()))
            .collect();
        (items, counts)
    }

    /// The sender menu's items: Anyone, you, then who sent the most files.
    pub(super) fn file_sender_items(
        &mut self,
        t: &Theme,
    ) -> (Vec<FileMenuItem>, Vec<SharedString>) {
        let picked = self.files.filter.from.clone();
        let mut choices: Vec<(Option<Whose>, Option<usize>)> = vec![(None, None)];
        choices.extend(self.files.senders.iter().map(|s| {
            let name = if s.from == FileFrom::Me {
                t!("files-you").to_string()
            } else {
                s.person.label().to_string()
            };
            (Some((s.from.clone(), name)), Some(s.files))
        }));
        if let Some(from) = &picked
            && !choices
                .iter()
                .any(|(c, _)| c.as_ref().is_some_and(|(f, _)| f == from))
        {
            choices.push((Some((from.clone(), self.files.from_name.clone())), Some(0)));
        }
        let items = choices
            .iter()
            .map(|(choice, _)| {
                let on = choice.as_ref().map(|(f, _)| f) == picked.as_ref();
                let (icon, label) = match choice {
                    None => ("users", t!("files-anyone")),
                    Some((_, name)) => ("user", SharedString::from(name.clone())),
                };
                if on {
                    ("done", label, t.text)
                } else {
                    (icon, label, t.text2)
                }
            })
            .collect();
        let counts = choices
            .iter()
            .map(|(_, n)| n.map(|n| n.to_string()).unwrap_or_default().into())
            .collect();
        self.files.sender_items = choices.into_iter().map(|(c, _)| c).collect();
        (items, counts)
    }

    /// The sender menu as the label picker's flat list, to search.
    pub(super) fn file_sender_tree(&self) -> Vec<labels::PickLabel> {
        self.files
            .sender_items
            .iter()
            .enumerate()
            .map(|(item, choice)| {
                let (name, also) = match choice {
                    None => (t!("files-anyone").to_string(), String::new()),
                    Some((FileFrom::Me, name)) => (name.clone(), String::new()),
                    Some((FileFrom::Address(address), name)) => (name.clone(), address.clone()),
                };
                labels::PickLabel {
                    item,
                    depth: 0,
                    own: name.clone(),
                    whole: name,
                    above: Vec::new(),
                    parent: false,
                    inbox: false,
                    // Each address apart: one person can send from several, under
                    // several names, and two people can share a name.
                    note: also.clone(),
                    also,
                }
            })
            .collect()
    }

    /// An item of the type or sender menu picked.
    pub(super) fn pick_file_filter(&mut self, menu: Menu, index: usize, cx: &mut Context<Self>) {
        match menu {
            Menu::FileKinds => {
                let Some(kind) = self.files.kind_items.get(index).copied() else {
                    return;
                };
                self.files.filter.kinds = kind.into_iter().collect();
            }
            Menu::FileSenders => {
                let Some(choice) = self.files.sender_items.get(index).cloned() else {
                    return;
                };
                (self.files.filter.from, self.files.from_name) = match choice {
                    Some((from, name)) => (Some(from), name),
                    None => (None, String::new()),
                };
            }
            _ => return,
        }
        self.files.most = FILES_PAGE;
        self.files.picked.clear();
        self.load_files(cx);
    }

    /// Files, listing all of `from`'s, who goes by `name`, of the accounts of `scope`: another
    /// than the one shown is gone to.
    pub(super) fn show_files_from(
        &mut self,
        from: FileFrom,
        name: String,
        scope: super::finder::Scope,
        cx: &mut Context<Self>,
    ) {
        if let super::finder::Scope::Account(account) = &scope
            && *account != self.account_id
            && !self.show_space_of(account, cx)
        {
            self.switch_account(account.clone(), cx);
        }
        let every = matches!(scope, super::finder::Scope::All) && self.several_accounts();
        let view = if every {
            View::every(View::Files)
        } else {
            View::Files
        };
        self.files.filter = FileFilter {
            from: Some(from),
            ..Default::default()
        };
        self.files.from_name = name;
        if let Some(find) = &self.files.find {
            find.update(cx, |find, cx| find.set(String::new(), 0, cx));
        }
        if self.mailbox == view {
            self.files.most = FILES_PAGE;
            self.files.picked.clear();
            self.load_files(cx);
        } else {
            self.select_mailbox(view, cx);
        }
    }

    /// What the footer says the list covers: since when, from the Keep mail setting.
    fn files_period(&self) -> (SharedString, bool) {
        let accounts: Vec<String> = if self.mailbox.is_every() {
            self.settings
                .space_accounts()
                .filter(|a| !self.settings.is_off(&a.id))
                .map(|a| a.id.clone())
                .collect()
        } else {
            vec![self.account_id.clone()]
        };
        let windows: HashSet<_> = accounts
            .iter()
            .map(|a| kept::window_of(&self.settings, a))
            .collect();
        match windows.into_iter().collect::<Vec<_>>()[..] {
            [window] => match window.cutoff_ms(chrono::Utc::now().timestamp_millis()) {
                Some(cutoff) => (
                    t!(
                        "files-since",
                        date = crate::when::millis(cutoff, crate::when::MONTH_YEAR)
                    ),
                    true,
                ),
                None => (t!("files-everything"), false),
            },
            _ => (t!("files-kept"), true),
        }
    }

    /// The Keep mail setting: the account's page, or Privacy for several.
    fn open_keep_mail(&mut self, cx: &mut Context<Self>) {
        let accounts: Vec<String> = self
            .settings
            .space_accounts()
            .filter(|a| !self.settings.is_off(&a.id))
            .map(|a| a.id.clone())
            .collect();
        let one = if self.mailbox.is_every() {
            match &accounts[..] {
                [only] => Some(only.clone()),
                _ => None,
            }
        } else {
            Some(self.account_id.clone())
        };
        match one {
            Some(account) => self.open_account_page(account, cx),
            None => self.open_settings_on(Some(settings_window::Tab::Privacy), None, cx),
        }
    }

    /// The list header in Files: the type and sender chips (the name field is under it,
    /// `files_find_row`), or what is picked and Save all.
    pub(super) fn files_header(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let hover = t.hover;
        let picked = self.files.picked.len();
        if picked > 0 {
            return div()
                .flex()
                .flex_1()
                .min_w(dp(0.))
                .items_center()
                .gap(dp(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate()
                        .text_size(dp(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text)
                        .child(t!("files-picked", n = picked)),
                )
                .child(
                    super::reading::action_button(t, "download", &t!("files-save-all"), true)
                        .id("files-save-all")
                        .press(t)
                        .role(gpui::Role::Button)
                        .on_click(cx.listener(|this, _, _, cx| this.save_picked(cx))),
                )
                .child(
                    super::reading::action_button(t, "x", &t!("files-clear"), true)
                        .id("files-clear")
                        .press(t)
                        .role(gpui::Role::Button)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.files.picked.clear();
                            cx.notify();
                        })),
                )
                .into_any_element();
        }
        let kind = self.files.filter.kinds.first().copied();
        let (kind_label, kind_icon_name) = match kind {
            Some(k) => (kind_name(k), kind_icon(k)),
            None => (t!("files-all"), "clip"),
        };
        let from_label = match &self.files.filter.from {
            None => t!("files-anyone"),
            Some(FileFrom::Me) => t!("files-you"),
            Some(FileFrom::Address(_)) => SharedString::from(self.files.from_name.clone()),
        };
        let chip = |id: &'static str, glyph: &'static str, label: SharedString, on: bool| {
            div()
                .id(id)
                .flex()
                .flex_none()
                .max_w(dp(150.))
                .items_center()
                .gap(dp(6.))
                .h(dp(30.))
                .px(dp(9.))
                .rounded(dp(8.))
                .text_size(dp(13.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if on { t.violet } else { t.text })
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .role(gpui::Role::Button)
                .aria_label(label.clone())
                .child(icon(glyph, 16., if on { t.violet } else { t.text2 }))
                .child(div().min_w(dp(0.)).truncate().child(label))
                .child(icon("down", 13., t.text3))
        };
        div()
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .items_center()
            .gap(dp(2.))
            .child(
                chip("files-kinds", kind_icon_name, kind_label, kind.is_some())
                    .aria_description(t!("files-kinds-a11y"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_menu(Menu::FileKinds, window, cx)
                    }))
                    .child(anchor_for(&self.menu_anchors, Menu::FileKinds)),
            )
            .child(
                chip(
                    "files-senders",
                    "user",
                    from_label,
                    self.files.filter.from.is_some(),
                )
                .aria_description(t!("files-senders-a11y"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.toggle_menu(Menu::FileSenders, window, cx)
                }))
                .child(anchor_for(&self.menu_anchors, Menu::FileSenders)),
            )
            .into_any_element()
    }

    /// Find a file, on a row of its own under the top bar: up there macOS takes a drag for
    /// moving the window, before the field could select with it.
    pub(super) fn files_find_row(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let find = self.files.find.clone()?;
        let focus = find.focus_handle(cx);
        let field = div()
            .id("files-find")
            // A press beside the text puts the caret in it.
            .on_click(move |_, window, cx| window.focus(&focus, cx))
            .cursor_text()
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .items_center()
            .gap(dp(6.))
            .h(dp(30.))
            .px(dp(8.))
            .rounded(dp(8.))
            .border_1()
            .border_color(t.border)
            .text_size(dp(13.))
            .child(icon("search", 14., t.text3))
            .child(div().flex_1().min_w(dp(0.)).overflow_hidden().child(find));
        Some(
            div()
                .flex_none()
                .flex()
                .items_center()
                .px(dp(12.))
                .pt(dp(8.))
                .pb(dp(4.))
                .child(field),
        )
    }

    /// The file rows under their date headings, with the footer saying what they cover.
    pub(super) fn files_rows(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let listed = self.listed_files();
        let mut slots = slots(
            listed.iter().map(|&k| (k, self.files.shown[k].age)),
            self.files.more || (self.files.loading && listed.is_empty()),
        );
        if self.files.loading && listed.is_empty() {
            slots.retain(|s| matches!(s, Slot::Waiting(_)));
            slots.extend((2..6).map(Slot::Waiting));
        }
        let cursor = self.file_at_cursor(&listed);
        let listening = window.is_a11y_active();
        let view_h = from_screen(self.list_scroll.bounds().size.height);
        if view_h > 0.
            && self.reveal_row.replace(false)
            && let Some(k) = cursor
            && let Some(at) = slots.iter().position(|s| *s == Slot::Row(k))
        {
            let top = slot_top(&slots, at, FILE_ROW_H);
            let scroll = -from_screen(self.list_scroll.offset().y);
            if let Some(to) = reveal_scroll(top, top + FILE_ROW_H, scroll, view_h, 40.) {
                self.list_scroll
                    .set_offset(gpui::point(px(0.), to_screen(-to)));
            }
        }
        let scroll = (-from_screen(self.list_scroll.offset().y)).max(0.);
        let tallest = from_screen(crate::csd::content_size(window).height);
        let (range, above, below) =
            window_of(&slots, scroll - 400., scroll + tallest + 400., FILE_ROW_H);
        // The date scrolled past stays pinned at the top, as in the list of conversations,
        // until the next date pushes it up.
        let pinned = pinned_header(&slots, scroll, FILE_ROW_H).map(|(age, top, past)| {
            let cut = cut_under(&slots, scroll + top + HEADER_H, FILE_ROW_H);
            let fade = gpui::Hsla {
                a: t.surface.a * (past.min(cut) / (PINNED_FADE / 2.)).clamp(0., 1.),
                ..t.surface
            };
            div()
                .debug_selector(|| "files-pinned-heading".into())
                .absolute()
                .top(dp(top))
                .left(dp(LIST_LEFT))
                .right(dp(LIST_RIGHT))
                .child(
                    div()
                        .bg(t.surface)
                        .flex()
                        .items_center()
                        .h(dp(HEADER_H))
                        .pl(dp(14.))
                        .pt(dp(14.))
                        .pb(dp(6.))
                        .child(overline(age.heading(), t.faint)),
                )
                .child(div().h(dp(PINNED_FADE)).bg(crate::theme::gradient(
                    180.,
                    fade,
                    gpui::Hsla { a: 0., ..t.surface },
                )))
        });
        let (period, more_kept) = self.files_period();
        let downloading = self.downloading().is_some();
        let empty = listed.is_empty() && !self.files.loading;
        let filtered = self.files.filter != FileFilter::default();
        let footer = div()
            .flex()
            .flex_wrap()
            .gap_x(dp(4.))
            .flex_none()
            // In line with the file tiles and the date headings.
            .pl(dp(14.))
            .pr(dp(4.))
            .pt(dp(16.))
            .pb(dp(8.))
            .text_size(dp(12.5))
            .text_color(t.text3)
            .child(period)
            .when(downloading, |d| d.child("·").child(t!("files-downloading")))
            .when(more_kept, |d| {
                let accent = t.violet;
                d.child("·").child(
                    div()
                        .id("files-keep-more")
                        .text_color(accent)
                        .cursor_pointer()
                        .role(gpui::Role::Link)
                        .hover(|s| s.underline())
                        .child(t!("files-keep-more"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_keep_mail(cx))),
                )
            });
        let empty_state = empty.then(|| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(dp(6.))
                .pt(dp(80.))
                .px(dp(20.))
                .child(icon("clip", 28., t.faint))
                .child(
                    div()
                        .text_size(dp(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child(if filtered {
                            t!("files-empty-match")
                        } else {
                            t!("files-empty")
                        }),
                )
                .when(!filtered, |d| {
                    d.child(
                        div()
                            .text_size(dp(13.))
                            .text_color(t.text2)
                            .child(t!("files-empty-line")),
                    )
                })
                .when(filtered, |d| {
                    d.child(
                        super::reading::action_button(t, "clip", &t!("files-show-all"), true)
                            .id("files-show-all")
                            .press(t)
                            .role(gpui::Role::Button)
                            .on_click(cx.listener(|this, _, _, cx| this.show_all_files(cx))),
                    )
                })
        });
        let rows = slots[range]
            .iter()
            .enumerate()
            .map(|(n, slot)| {
                let el = match *slot {
                    Slot::Header(age) => div()
                        .id(("files-heading", n))
                        .flex()
                        .items_center()
                        .h(dp(32.))
                        .pl(dp(14.))
                        .pt(dp(14.))
                        .pb(dp(6.))
                        .role(gpui::Role::Heading)
                        .aria_level(2)
                        .child(overline(age.heading(), t.faint))
                        .into_any_element(),
                    Slot::Row(k) => self.file_row(t, k, cursor == Some(k), listening, cx),
                    _ => div()
                        .h(dp(FILE_ROW_H))
                        .mx(dp(4.))
                        .rounded(dp(12.))
                        .bg(t.hover.opacity(0.5))
                        .into_any_element(),
                };
                let first = n == 0 && above == 0.;
                div()
                    .flex_none()
                    .when(!first, |d| d.pt(dp(SLOT_GAP)))
                    .child(el)
            })
            .collect::<Vec<_>>();
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .overflow_hidden()
            .child(
                div()
                    .id("file-rows")
                    .role(gpui::Role::ListBox)
                    .aria_label(t!("app-view-files"))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .pl(dp(LIST_LEFT))
                    .pr(dp(LIST_RIGHT))
                    .pb(dp(10.))
                    .overflow_y_scroll()
                    .track_scroll(&self.list_scroll)
                    .on_scroll(cx.listener(|this, _, _, cx| {
                        if this.files.more && !this.files.loading && this.near_list_end() {
                            this.files.most += FILES_PAGE;
                            this.load_files(cx);
                        }
                    }))
                    .children(empty_state)
                    .child(div().flex_none().h(dp(above)))
                    .children(rows)
                    .child(div().flex_none().h(dp(below)))
                    .when(!self.files.loading || !listed.is_empty(), |d| {
                        d.child(footer)
                    }),
            )
            .children(pinned)
            .child(crate::scrollbars::bar(t, &self.list_scroll))
            .into_any_element()
    }

    /// A file's tile, which turns into its checkbox under the pointer and stays one while
    /// the file is picked; the other rows keep their tiles (`pick_box` shows every row's
    /// checkbox while any is picked: here the tiles are what the eye goes by). A click on it
    /// picks the file (or not) without opening it; with Shift, every file up to it.
    fn file_pick_box(
        &self,
        t: &Theme,
        k: usize,
        picked: bool,
        glyph: &str,
        tint: (u32, u32),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let side = 22.;
        let mark = div()
            .flex()
            .items_center()
            .justify_center()
            .size(dp(side))
            .rounded(dp(side * 0.3))
            .map(|d| {
                if picked {
                    d.bg(t.violet)
                        .child(icon("done", side * 0.75, gpui::white()))
                } else {
                    d.border_2().border_color(t.text3)
                }
            });
        div()
            .id(("file-pick", k))
            .relative()
            .flex_none()
            .size(dp(34.))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(dp(9.))
                    .bg(gradient(135., c(tint.0, 1.), c(tint.1, 1.)))
                    .child(icon(glyph, 17., gpui::white()))
                    .map(|d| {
                        if picked {
                            d.invisible()
                        } else {
                            d.group_hover("file-row", |s| s.invisible())
                        }
                    }),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(mark)
                    .when(!picked, |d| {
                        d.invisible().group_hover("file-row", |s| s.visible())
                    }),
            )
            .tooltip(tip(
                t.dark,
                if picked {
                    t!("list-deselect")
                } else {
                    t!("list-select")
                },
                "",
            ))
            // On press, kept from the row: it does not open.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let mut modifiers = event.modifiers;
                    if !modifiers.shift {
                        modifiers.platform = true;
                        modifiers.control = true;
                    }
                    this.click_file(k, modifiers, cx);
                }),
            )
    }

    /// One file's row: its card's tile, its name, who sent it and in what, when and how
    /// big; Quick Look and Save in their place while pointed at, and on the row the keys are
    /// on. `listening`: a screen reader is on, and has them on every row, clear, as the
    /// list's quick actions are.
    fn file_row(
        &self,
        t: &Theme,
        k: usize,
        at: bool,
        listening: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let f = &self.files.shown[k];
        let (glyph, tint) = reading::file_look(&f.file.attachment.name, &f.file.attachment.mime);
        let open = at && self.file_lit(f.row);
        let picked = self.files.picked.contains(&f.key());
        let hovered = self.files.hovered == Some(k);
        let sender = if f.file.own {
            t!("files-you").to_string()
        } else {
            f.file.from.label().to_string()
        };
        let hover = t.hover;
        let (look, look_icon, look_label) =
            if reading::is_calendar(&f.file.attachment.name, &f.file.attachment.mime) {
                (Fetch::Open, "calendar", t!("reading-add-to-calendar"))
            } else if cfg!(target_os = "macos") {
                (Fetch::Preview, "eye", t!("reading-quick-look"))
            } else {
                (Fetch::Show, "folder", t!("reading-show-in-folder"))
            };
        let busy = |what: Fetch| {
            self.attachment_busy
                .get(&reading::attachment_key(&f.file.attachment))
                == Some(&what)
        };
        // Each button takes the row's height and more than its own width, and keeps the
        // press: one a little off its icon never opens the row instead.
        let hit = |id: &'static str, glyph: &str, what: Fetch, tip: SharedString| {
            div()
                .id((id, k))
                .group(id)
                .flex()
                .items_center()
                .justify_center()
                .w(dp(38.))
                .h(dp(FILE_ROW_H))
                .cursor_pointer()
                .role(gpui::Role::Button)
                .labelled_tip(t.dark, tip, "")
                .own_press()
                .child(
                    reading::attachment_button(t, glyph, busy(what), false)
                        .group_hover(id, move |s| s.bg(hover)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.fetch_file(k, what, cx)
                }))
        };
        let buttons = div()
            .flex()
            .flex_none()
            .items_center()
            // Out to the row's edge.
            .mr(dp(-10.))
            .child(hit("file-look", look_icon, look, look_label))
            .child(hit(
                "file-save",
                "download",
                Fetch::Save,
                t!("reading-save-ask"),
            ));
        let meta = div()
            .flex()
            .flex_col()
            .flex_none()
            .items_end()
            .gap(dp(4.))
            .child(mono(f.time.clone(), t.text3).text_size(dp(11.)))
            .child(mono(reading::file_size(f.file.attachment.size), t.text3).text_size(dp(11.)));
        div()
            .id(("file-row", k))
            .group("file-row")
            .role(gpui::Role::ListBoxOption)
            .aria_label(f.file.attachment.name.clone())
            .aria_description(format!("{sender} · {}", f.file.subject))
            .aria_selected(open || picked)
            .flex()
            .items_center()
            .gap(dp(12.))
            .h(dp(FILE_ROW_H))
            .px(dp(14.))
            .rounded(dp(12.))
            .cursor_pointer()
            .when(open || picked, |d| d.bg(t.selected))
            .when(!(open || picked), |d| d.hover(move |s| s.bg(hover)))
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                let now = if *hovered {
                    Some(k)
                } else {
                    this.files.hovered.filter(|h| *h != k)
                };
                if this.files.hovered != now {
                    this.files.hovered = now;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                this.click_file(k, event.modifiers(), cx)
            }))
            .child(self.file_pick_box(t, k, picked, glyph, tint, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(dp(0.))
                    .gap(dp(2.))
                    .child(
                        div()
                            .truncate()
                            .text_size(dp(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text)
                            .child(f.file.attachment.name.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .min_w(dp(0.))
                            .text_size(dp(12.5))
                            .text_color(t.text3)
                            // Who sent it, their address said when pointed at.
                            .child(
                                div()
                                    .id(("file-from", k))
                                    .flex_shrink_0()
                                    .max_w(relative(0.6))
                                    .truncate()
                                    .text_color(t.text2)
                                    .when(!f.file.from.address.is_empty(), |d| {
                                        d.tooltip(tip(t.dark, f.file.from.address.clone(), ""))
                                    })
                                    .child(sender.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .truncate()
                                    .child(format!(" · {}", f.file.subject)),
                            ),
                    ),
            )
            .child(if hovered || open {
                buttons.into_any_element()
            } else if listening {
                div()
                    .relative()
                    .flex_none()
                    .child(meta)
                    .child(
                        div()
                            .absolute()
                            .right_0()
                            .top_0()
                            .bottom_0()
                            .flex()
                            .items_center()
                            .opacity(0.)
                            .child(buttons),
                    )
                    .into_any_element()
            } else {
                meta.into_any_element()
            })
            .into_any_element()
    }
}

/// Whether a file with this key is among those shown.
fn self_has(shown: &[FileRow], key: &FileKey) -> bool {
    shown.iter().any(|f| f.key() == *key)
}

/// The same file of the same message, however it was read: Gmail gives a file a new id
/// each time a message is fetched, and an IMAP message's id changes when it moves (or the
/// copy in Sent stands for it), so its Message-ID and its name and size tell it.
fn is_file(a: &mail::Attachment, b: &mail::Attachment) -> bool {
    let message = a.message_id == b.message_id
        || a.rfc_message_id.is_some() && a.rfc_message_id == b.rfc_message_id;
    message && a.name == b.name && a.size == b.size
}

/// What Space does to a file (`files_look`): Quick Look on the Mac; elsewhere a PDF or a
/// picture opens in the system's viewer, anything else is shown in its folder.
pub(super) fn space_fetch(att: &mail::Attachment, mac: bool) -> Fetch {
    if mac {
        Fetch::Preview
    } else if reading::viewable(&att.name, &att.mime).is_some() {
        Fetch::Open
    } else {
        Fetch::Show
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(message_id: &str, name: &str, date_ms: i64, kind: FileKind) -> KeptFile {
        KeptFile {
            thread_id: format!("t-{name}"),
            subject: "Plans".into(),
            attachment: mail::Attachment {
                message_id: String::new(),
                attachment_id: String::new(),
                name: name.into(),
                mime: String::new(),
                size: 10,
                rfc_message_id: None,
            },
            kind,
            from: mail::Person {
                name: "Ana".into(),
                address: "ana@example.com".into(),
            },
            own: false,
            message_id: message_id.into(),
            date_ms,
        }
    }

    fn found(account: &str, files: Vec<KeptFile>, more: bool) -> Found {
        Found {
            kinds: vec![(FileKind::Pdf, files.len())],
            senders: vec![FileSender {
                from: FileFrom::Address("ana@example.com".into()),
                person: files[0].from.clone(),
                files: files.len(),
            }],
            files: files
                .into_iter()
                .map(|f| (Some(account.to_string()), f))
                .collect(),
            more,
        }
    }

    #[test]
    fn every_accounts_files_merge_newest_first_each_once() {
        let a = found(
            "a",
            vec![
                file("<1@x>", "plan.pdf", 30, FileKind::Pdf),
                file("<2@x>", "old.pdf", 10, FileKind::Pdf),
            ],
            false,
        );
        // The same message in both accounts, and one only in the second.
        let b = found(
            "b",
            vec![
                file("<1@x>", "Plan.PDF", 30, FileKind::Pdf),
                file("<3@x>", "mid.pdf", 20, FileKind::Pdf),
            ],
            false,
        );
        let all: Vec<_> = a.files.iter().chain(&b.files).cloned().collect();
        let names = |found: &Found| -> Vec<String> {
            let names = found.files.iter().map(|(_, f)| f.attachment.name.clone());
            names.collect()
        };
        // Counted as they are listed: each once.
        let once = merge_once(all, &FileFilter::default(), 10);
        assert_eq!(names(&once), ["plan.pdf", "mid.pdf", "old.pdf"]);
        assert_eq!(once.kinds, [(FileKind::Pdf, 3)]);
        assert_eq!(once.senders.len(), 1);
        assert_eq!(once.senders[0].files, 3);
        assert!(!once.more);
        // Combine duplicate emails off: each account's, and counted so.
        let merged = merge(vec![a, b], 10);
        assert_eq!(
            names(&merged),
            ["plan.pdf", "Plan.PDF", "mid.pdf", "old.pdf"]
        );
        assert_eq!(merged.kinds, [(FileKind::Pdf, 4)]);
        assert_eq!(merged.senders[0].files, 4);
    }

    #[test]
    fn a_merge_past_the_page_says_more_is_there() {
        let a = found(
            "a",
            vec![
                file("<1@x>", "a.pdf", 3, FileKind::Pdf),
                file("<2@x>", "b.pdf", 2, FileKind::Pdf),
            ],
            false,
        );
        let merged = merge(vec![a], 1);
        assert_eq!(merged.files.len(), 1);
        assert!(merged.more);
        // A file with no Message-ID is never taken for another.
        let b = found(
            "b",
            vec![
                file("", "a.pdf", 3, FileKind::Pdf),
                file("", "a.pdf", 3, FileKind::Pdf),
            ],
            true,
        );
        let once = merge_once(b.files.clone(), &FileFilter::default(), 10);
        assert_eq!(once.files.len(), 2);
        let merged = merge(vec![b], 10);
        assert_eq!(merged.files.len(), 2);
        assert!(merged.more);
    }

    #[test]
    fn files_counted_once_follow_the_kind_and_the_sender_picked() {
        // Sent from one account to the other: yours here, from you by address there.
        let mut sent = file("<1@x>", "plan.pdf", 30, FileKind::Pdf);
        sent.own = true;
        let all = vec![
            (Some("a".to_string()), sent),
            (
                Some("b".to_string()),
                file("<1@x>", "plan.pdf", 30, FileKind::Pdf),
            ),
            (
                Some("b".to_string()),
                file("<2@x>", "photo.png", 20, FileKind::Image),
            ),
        ];
        let ask = |kinds: &[FileKind], from: Option<FileFrom>| {
            let filter = FileFilter {
                kinds: kinds.to_vec(),
                from,
                name: String::new(),
            };
            let found = merge_once(all.clone(), &filter, 10);
            let senders: Vec<_> = found.senders.iter().map(|s| s.files).collect();
            (found.files.len(), found.kinds, senders)
        };
        let both = vec![(FileKind::Image, 1), (FileKind::Pdf, 1)];
        let sorted = |mut kinds: Vec<(FileKind, usize)>| {
            kinds.sort_by_key(|(k, _)| both.iter().position(|(b, _)| b == k));
            kinds
        };
        let (files, kinds, senders) = ask(&[], None);
        assert_eq!(
            (files, sorted(kinds), senders),
            (2, both.clone(), vec![1, 2])
        );
        let (files, kinds, senders) = ask(&[FileKind::Pdf], None);
        assert_eq!(
            (files, sorted(kinds), senders),
            (1, both.clone(), vec![1, 1])
        );
        let ana = FileFrom::Address("Ana@example.com".into());
        assert_eq!(ask(&[], Some(ana)).0, 2);
        assert_eq!(ask(&[], Some(FileFrom::Me)).0, 1);
    }

    #[test]
    fn a_chosen_file_is_known_again_by_its_message_name_and_size_not_its_id() {
        let kept = file("<a@x>", "taxes.zip", 1, FileKind::Archive).attachment;
        let at = |message_id: &str, rfc: Option<&str>, name: &str, size: u64| mail::Attachment {
            message_id: message_id.into(),
            attachment_id: "new-id".into(),
            name: name.into(),
            mime: String::new(),
            size,
            rfc_message_id: rfc.map(Into::into),
        };
        let kept = mail::Attachment {
            message_id: "INBOX/7".into(),
            attachment_id: "2".into(),
            rfc_message_id: Some("<a@x>".into()),
            ..kept
        };
        // Fetched again (Gmail's new id), or moved to a folder (IMAP's new id).
        assert!(is_file(&kept, &at("INBOX/7", None, "taxes.zip", 10)));
        assert!(is_file(
            &kept,
            &at("Taxes/3", Some("<a@x>"), "taxes.zip", 10)
        ));
        // Another file of it, or another message.
        assert!(!is_file(&kept, &at("INBOX/7", None, "other.zip", 10)));
        assert!(!is_file(&kept, &at("INBOX/7", None, "taxes.zip", 11)));
        assert!(!is_file(
            &kept,
            &at("Taxes/3", Some("<b@x>"), "taxes.zip", 10)
        ));
        assert!(!is_file(&kept, &at("Taxes/3", None, "taxes.zip", 10)));
    }
}

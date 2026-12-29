//! Settings › Filters: each account's filters (`nimbra_core::filters`), and the page that
//! makes or edits one. A filter is kept as a search; the page shows it as Gmail's form
//! does (From, To, Subject, Has the words, Doesn't have, Has an attachment) and writes the
//! search back from it. Words the form has no field for stay in Has the words.
//!
//! An account that keeps mail in folders (`Nimbra::has_folders`) moves matching mail to
//! one folder; elsewhere a filter adds a label and may skip the inbox, as on Gmail.

use super::*;
use nimbra_core::filters::Filter;
use nimbra_core::query::{Query, What};

/// One account's filters, as read from its store.
pub(super) struct AccountFilters {
    pub id: String,
    pub list: Vec<Filter>,
}

/// The filter a dialog asks about before deleting it, as its row says it.
#[derive(Clone)]
pub(super) struct Deleting {
    account: String,
    id: String,
    title: String,
    detail: String,
}

/// The filter being made or edited.
pub(super) struct Edit {
    account: String,
    /// The filter's id when editing one; `None` for a new one.
    id: Option<String>,
    archive: bool,
    read: bool,
    star: bool,
    trash: bool,
    attachment: bool,
    /// The labels picked, or the one folder.
    places: Vec<String>,
    /// Also do it to the conversations that match now.
    also: bool,
    error: Option<SharedString>,
    /// How many conversations match now, once counted (`None`: not known).
    count: Option<usize>,
    /// The search last counted, so a count is asked again only when it changed.
    counted: String,
    /// Being saved: a second Save meanwhile does nothing.
    saving: bool,
}

pub(super) struct FiltersPane {
    /// The filter asking to be deleted, in a dialog.
    pub(super) deleting: Option<Deleting>,
    pub(super) list: Option<Vec<AccountFilters>>,
    reading: bool,
    edit: Option<Edit>,
    from: Entity<TextInput>,
    to: Entity<TextInput>,
    subject: Entity<TextInput>,
    words: Entity<TextInput>,
    without: Entity<TextInput>,
    /// The account field's place in the window, as `SettingsWindow::sig_anchor`.
    pub(super) account_anchor: ChoiceAnchor,
    /// What was last done ("Done to 12 conversations", or why not), under the list.
    note: Option<SharedString>,
}

impl FiltersPane {
    pub(super) fn new(
        subscriptions: &mut Vec<gpui::Subscription>,
        cx: &mut Context<SettingsWindow>,
        field: impl Fn(&mut Context<SettingsWindow>, fn() -> SharedString) -> Entity<TextInput>,
    ) -> FiltersPane {
        let from = field(cx, || t!("settings-filter-from-placeholder"));
        let to = field(cx, || t!("settings-filter-any"));
        let subject = field(cx, || t!("settings-filter-any"));
        let words = field(cx, || t!("settings-filter-words-placeholder"));
        let without = field(cx, || t!("settings-filter-none"));
        for input in [&from, &to, &subject, &words, &without] {
            subscriptions.push(cx.subscribe(
                input,
                |this: &mut SettingsWindow, _, event: &InputEvent, cx| match event {
                    InputEvent::Enter => this.save_filter(cx),
                    InputEvent::Blur => this.count_filter(cx),
                    InputEvent::Changed => {
                        if let Some(edit) = &mut this.filters.edit
                            && edit.error.take().is_some()
                        {
                            cx.notify();
                        }
                    }
                    _ => {}
                },
            ));
        }
        FiltersPane {
            deleting: None,
            list: None,
            reading: false,
            edit: None,
            from,
            to,
            subject,
            words,
            without,
            account_anchor: Default::default(),
            note: None,
        }
    }

    /// The account of the filter being made or edited.
    pub(super) fn account(&self) -> Option<&str> {
        self.edit.as_ref().map(|edit| edit.account.as_str())
    }

    /// Leaves the filter's page; whether one was open.
    pub(super) fn leave(&mut self) -> bool {
        self.note = None;
        self.deleting = None;
        self.edit.take().is_some()
    }

    /// Whether the lists were read: what is shown stays until they are read again.
    pub(super) fn listed(&self) -> bool {
        self.list.is_some()
    }

    /// The page's title while a filter is made or edited.
    pub(super) fn title(&self) -> Option<SharedString> {
        let edit = self.edit.as_ref()?;
        Some(if edit.id.is_some() {
            t!("settings-filter-edit")
        } else {
            t!("settings-filter-new")
        })
    }

    fn inputs(&self) -> [&Entity<TextInput>; 5] {
        [
            &self.from,
            &self.to,
            &self.subject,
            &self.words,
            &self.without,
        ]
    }
}

/// What a value typed in a field is as search words for `key` ("from"): one word, or a
/// phrase in quotes; "a OR b" is either. With brackets that group words, the value as typed
/// in a pair of them, the key going to each word (`from:({a b})`). A subject that only has
/// some in it ("Invoice (123)") is a phrase like any other.
fn keyed(key: &str, value: &str) -> String {
    let groups = value.starts_with(['(', '{']) || value.contains(" OR ");
    if groups && paired(value) {
        return format!("{key}:({value})");
    }
    value
        .split(" OR ")
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| {
            // One phrase: a quote inside would end it early.
            let v = v.replace('"', " ");
            let v = v.split_whitespace().collect::<Vec<_>>().join(" ");
            if v.contains(' ') || v.starts_with(['(', '{']) {
                format!("{key}:\"{v}\"")
            } else {
                format!("{key}:{v}")
            }
        })
        .collect::<Vec<_>>()
        .join(" OR ")
}

/// Whether `value` has brackets, each closed by its own kind. Those in quotes are text.
fn paired(value: &str) -> bool {
    let (mut open, mut any, mut quoted) = (Vec::new(), false, false);
    for c in value.chars() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '{' => {
                open.push(if c == '(' { ')' } else { '}' });
                any = true;
            }
            ')' | '}' if open.pop() != Some(c) => return false,
            _ => {}
        }
    }
    any && open.is_empty() && !quoted
}

/// The search the form's fields make.
pub(super) fn search_of(
    from: &str,
    to: &str,
    subject: &str,
    words: &str,
    without: &str,
    attachment: bool,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (key, value) in [("from", from), ("to", to), ("subject", subject)] {
        let value = value.trim();
        if !value.is_empty() {
            parts.push(keyed(key, value));
        }
    }
    if !words.trim().is_empty() {
        parts.push(words.trim().to_string());
    }
    let mut quoted = false;
    // With brackets: none of what it says, as typed.
    let brackets = paired(without);
    if brackets {
        parts.push(format!("-{{{}}}", without.trim()));
    }
    for word in without.split_whitespace().filter(|_| !brackets) {
        // A phrase in quotes is left out whole.
        // One left open is not: it would take in all that follows.
        let word = if quoted {
            word
        } else {
            word.trim_start_matches(['(', '{'])
        };
        if quoted {
            if let Some(part) = parts.last_mut() {
                part.push(' ');
                part.push_str(word);
            }
        } else if !word.is_empty() && word != "OR" {
            parts.push(format!("-{word}"));
        }
        if word.matches('"').count() % 2 == 1 {
            quoted = !quoted;
        }
    }
    if attachment {
        parts.push("has:attachment".into());
    }
    parts.join(" ")
}

/// The form's fields for a search: From, To, Subject, Has the words, Doesn't have, and
/// Has an attachment. What fits no field (an `OR` of different kinds, dates, folders) is
/// written into Has the words, so nothing is lost.
pub(super) fn fields_of(search: &str) -> [String; 5] {
    let mut fields: [String; 5] = Default::default();
    let mut rest = Query::default();
    let Ok(query) = Query::parse(search) else {
        fields[3] = search.to_string();
        return fields;
    };
    let add = |field: &mut String, words: &str| {
        if !field.is_empty() {
            field.push(' ');
        }
        field.push_str(words);
    };
    // Its own brackets are text: in quotes, they don't group words when it is saved.
    let bracketed = |v: &str| v.contains(['(', ')', '{', '}']);
    let phrase = |v: &str| {
        if v.contains(char::is_whitespace) || bracketed(v) {
            format!("\"{v}\"")
        } else {
            v.to_string()
        }
    };
    for group in query.groups {
        let one_kind = |pick: fn(&What) -> Option<&String>| -> Option<Vec<String>> {
            group
                .0
                .iter()
                .map(|t| (!t.not).then(|| pick(&t.what)).flatten().cloned())
                .collect()
        };
        let from = one_kind(|w| if let What::From(v) = w { Some(v) } else { None });
        let to = one_kind(|w| if let What::To(v) = w { Some(v) } else { None });
        let subject = one_kind(|w| {
            if let What::Subject(v) = w {
                Some(v)
            } else {
                None
            }
        });
        let joined = |values: Vec<String>| {
            let several = values.len() > 1;
            values
                .iter()
                .map(|v| {
                    if v.starts_with(['(', '{']) || (several && bracketed(v)) {
                        format!("\"{v}\"")
                    } else {
                        v.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join(" OR ")
        };
        if let Some(values) = from.filter(|_| fields[0].is_empty()) {
            fields[0] = joined(values);
        } else if let Some(values) = to.filter(|_| fields[1].is_empty()) {
            fields[1] = joined(values);
        } else if let Some(values) = subject.filter(|_| fields[2].is_empty()) {
            fields[2] = joined(values);
        } else if let [term] = group.0.as_slice()
            && term.not
            && let What::Text(word) = &term.what
        {
            add(&mut fields[4], &phrase(word));
        } else {
            rest.groups.push(group);
        }
    }
    if !rest.is_empty() {
        fields[3] = rest.to_string();
    }
    fields
}

/// Whether a search asks for a file attached, as the checkbox does (a lone
/// `has:attachment`, not one side of an `OR` nor words in a phrase), and the search
/// without it.
fn split_attachment(search: &str) -> (String, bool) {
    let Ok(mut query) = Query::parse(search) else {
        return (search.to_string(), false);
    };
    let before = query.groups.len();
    query
        .groups
        .retain(|g| !matches!(g.0.as_slice(), [t] if !t.not && t.what == What::Attachment));
    if query.groups.len() == before {
        return (search.to_string(), false);
    }
    (query.to_string(), true)
}

/// What a filter matches, in a line: its search, as typed.
fn matches_line(filter: &Filter) -> String {
    filter.query.clone()
}

impl SettingsWindow {
    /// Reads each account's filters from its store (open stores only), off the main
    /// thread. Blocking (disk), in the background.
    pub(super) fn read_filters(&mut self, cx: &mut Context<Self>) {
        if self.filters.reading {
            return;
        }
        self.filters.reading = true;
        let n = self.owner.read(cx);
        let stores: Vec<(String, Option<Arc<crate::store::Store>>)> = n
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), n.store_of(&a.id)))
            .collect();
        cx.spawn(async move |this, cx| {
            let lists = cx
                .background_spawn(async move {
                    stores
                        .into_iter()
                        .filter_map(|(id, store)| {
                            let list = nimbra_core::filters::list(&*store?);
                            Some(AccountFilters { id, list })
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                this.filters.reading = false;
                this.filters.list = Some(lists);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Opens the page for a new filter in `account`, its form filled from `search`
    /// (Filter messages like this, Create filter from a search).
    pub(super) fn new_filter(&mut self, account: String, search: &str, cx: &mut Context<Self>) {
        self.open_filter(account, None, search, &Filter::default(), cx);
    }

    fn open_filter(
        &mut self,
        account: String,
        id: Option<String>,
        search: &str,
        filter: &Filter,
        cx: &mut Context<Self>,
    ) {
        let (search, attachment) = split_attachment(search);
        let fields = fields_of(&search);
        for (input, text) in self.filters.inputs().into_iter().zip(fields) {
            input.update(cx, |input, cx| input.set(text, usize::MAX, cx));
        }
        let labels = !self.owner.read(cx).has_folders(&account);
        self.filters.note = None;
        self.filters.edit = Some(Edit {
            account,
            id,
            // A move, where mail has labels: the label, and out of the inbox.
            archive: filter.archive || (labels && filter.move_to.is_some()),
            read: filter.read,
            star: filter.star,
            trash: filter.trash,
            attachment,
            places: filter
                .labels
                .iter()
                .chain(&filter.move_to)
                .cloned()
                .collect(),
            also: false,
            error: None,
            count: None,
            counted: String::new(),
            saving: false,
        });
        self.count_filter(cx);
        cx.notify();
    }

    /// The filter being made is for this account.
    pub(super) fn pick_filter_account(&mut self, id: String, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.filters.edit
            && edit.account != id
        {
            edit.account = id;
            // Labels are each account's own.
            edit.places.clear();
            edit.counted.clear();
            self.count_filter(cx);
        }
        cx.notify();
    }

    /// The search the form makes now.
    fn filter_search(&self, cx: &App) -> String {
        let f = &self.filters;
        let text = |input: &Entity<TextInput>| input.read(cx).text();
        search_of(
            &text(&f.from),
            &text(&f.to),
            &text(&f.subject),
            &text(&f.words),
            &text(&f.without),
            f.edit.as_ref().is_some_and(|e| e.attachment),
        )
    }

    /// Counts the conversations the form's search matches now, when it changed since the
    /// last count. Blocking (network: the account's search count), in the background.
    fn count_filter(&mut self, cx: &mut Context<Self>) {
        let search = self.filter_search(cx);
        let Some(edit) = &mut self.filters.edit else {
            return;
        };
        if edit.counted == search {
            return;
        }
        edit.counted = search.clone();
        edit.count = None;
        let valid = Filter {
            query: search.clone(),
            ..Filter::default()
        }
        .search()
        .is_ok();
        let Some(client) = self
            .owner
            .read(cx)
            .client_for(Some(&edit.account))
            .filter(|_| valid)
        else {
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let count = cx
                .background_spawn({
                    let search = search.clone();
                    async move {
                        matching(&*client, &search, COUNT_AT_MOST).map(|ids| conversations(&ids))
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(edit) = &mut this.filters.edit
                    && edit.counted == search
                {
                    edit.count = count;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Saves the filter on its page, and with Also, does it to what matches now.
    pub(super) fn save_filter(&mut self, cx: &mut Context<Self>) {
        let search = self.filter_search(cx);
        let Some(edit) = self.filters.edit.as_mut().filter(|e| !e.saving) else {
            return;
        };
        let n = self.owner.read(cx);
        let folders = n.has_folders(&edit.account);
        let Some(store) = n.store_of(&edit.account) else {
            edit.error = Some(t!("settings-filter-not-saved"));
            cx.notify();
            return;
        };
        edit.saving = true;
        let account = edit.account.clone();
        let long = search.len() > nimbra_core::query::MAX_LEN;
        let client = n.client_for(Some(&edit.account));
        let filter = Filter {
            id: edit.id.clone().unwrap_or_default(),
            query: search,
            archive: edit.archive && !(folders && !edit.places.is_empty()),
            read: edit.read,
            star: edit.star,
            labels: if folders {
                Vec::new()
            } else {
                edit.places.clone()
            },
            move_to: edit.places.first().cloned().filter(|_| folders),
            trash: edit.trash,
            made_ms: 0,
        };
        let also = edit.also;
        let working = n.writes.begin();
        let applying = also.then(|| n.writes.begin());
        cx.spawn(async move |this, cx| {
            let saved = cx
                .background_spawn({
                    let store = store.clone();
                    async move {
                        let _working = working;
                        nimbra_core::filters::save(&store, filter)
                    }
                })
                .await;
            let filter = match saved {
                Ok(filter) => filter,
                Err(error) => {
                    this.update(cx, |this, cx| {
                        if let Some(edit) = this.filters.edit.as_mut().filter(|e| e.saving) {
                            edit.saving = false;
                            edit.error = Some(refusal(&error.to_string(), long));
                        }
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            this.update(cx, |this, cx| {
                // Not another's page, opened meanwhile.
                if this.filters.edit.as_ref().is_some_and(|e| e.saving) {
                    this.filters.edit = None;
                }
                this.filters.list = None;
                this.filters.note = None;
                cx.notify();
            })
            .ok();
            if !also {
                return;
            }
            // None: not connected, or the mail it matches could not be listed or changed.
            let done = cx
                .background_spawn(async move {
                    let _applying = applying;
                    let client = client?;
                    let ids = matching(&*client, &filter.query, APPLY_AT_MOST)?;
                    let done = nimbra_core::filters::apply_to(&*client, &store, &filter, &ids);
                    (done > 0 || ids.is_empty()).then(|| done.min(conversations(&ids)))
                })
                .await;
            this.update(cx, |this, cx| {
                this.filters.note = Some(match done {
                    Some(done) => t!("settings-filter-applied", count = done as i64),
                    None => t!("settings-filter-not-applied"),
                });
                cx.notify();
                // What it moved leaves the list on screen now, not at the next check.
                if done.is_some_and(|done| done > 0) {
                    this.owner.update(cx, |n, cx| {
                        if n.account_id == account && !n.fetching() {
                            n.refresh(cx);
                        }
                    });
                }
            })
            .ok();
        })
        .detach();
    }

    /// The dialog asking whether to delete a filter: what it matches, then what it does.
    pub(super) fn filter_delete_dialog(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let Deleting { title, detail, .. } = self.filters.deleting.clone()?;
        Some(self.question_dialog(
            t,
            Question {
                id: "delete-filter-ask",
                title: t!("quick-delete-question", name = title),
                detail: Some(detail.into()),
                warnings: Vec::new(),
                confirm: t!("settings-filter-delete"),
                on_cancel: Self::cancel_delete_filter,
                on_confirm: Self::confirm_delete_filter,
            },
            cx,
        ))
    }

    fn cancel_delete_filter(&mut self, cx: &mut Context<Self>) {
        self.filters.deleting = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_delete_filter(&mut self, cx: &mut Context<Self>) {
        if let Some(gone) = self.filters.deleting.take() {
            self.delete_filter(gone.account, gone.id, cx);
        }
        // Its row is gone, with the button that asked.
        self.dialog_return = Some(self.stops.handle("new-filter", cx));
        self.dialog_closed();
        cx.notify();
    }

    fn delete_filter(&mut self, account: String, id: String, cx: &mut Context<Self>) {
        let n = self.owner.read(cx);
        let Some(store) = n.store_of(&account) else {
            return;
        };
        let working = n.writes.begin();
        if let Some(lists) = &mut self.filters.list {
            for list in lists.iter_mut().filter(|l| l.id == account) {
                list.list.retain(|f| f.id != id);
            }
        }
        cx.notify();
        cx.background_spawn(async move {
            let _working = working;
            if nimbra_core::filters::delete(&store, &id).is_err() {
                eprintln!("nimbra: could not delete a filter");
            }
        })
        .detach();
    }

    /// Settings › Filters: its list (a card per account), or the page of one filter.
    pub(super) fn filters(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if let Some(pending) = self.owner.update(cx, |n, _| n.pending_filter.take()) {
            self.new_filter(pending.0, &pending.1, cx);
        }
        if self.filters.edit.is_some() {
            return self.filter_page(t, cx);
        }
        if self.filters.list.is_none() {
            self.read_filters(cx);
        }
        let mut out = Vec::new();
        let accounts: Vec<(String, String)> = self
            .owner
            .read(cx)
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.email.clone()))
            .collect();
        let first = accounts.first().map(|(id, _)| id.clone());
        out.push(group(
            t,
            None,
            vec![row(
                t,
                &setting!(
                    Filters,
                    "new-filter",
                    "settings-filter-new",
                    "settings-filters-what",
                    keywords = ["rule", "rules", "sort", "label", "folder", "skip inbox"],
                    available = |n| !n.settings.accounts.is_empty()
                )
                .label(),
                &t!("settings-filters-what"),
                button(t, ButtonKind::Secondary, &t!("settings-filter-new"), None)
                    .id("new-filter")
                    .a11y_button(t!("settings-filter-new"))
                    .stop(self.stops.get("new-filter", cx), t)
                    .press_soft()
                    .when(first.is_none(), |b| b.opacity(0.45))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(account) = first.clone() {
                            this.new_filter(account, "", cx);
                        }
                    })),
            )],
        ));
        let Some(lists) = &self.filters.list else {
            // Still reading: nothing yet, rather than a flash of "No filters".
            return out;
        };
        let several = accounts.len() > 1;
        let mut i = 0usize;
        let rows_of: Vec<(String, String, Vec<Filter>)> = accounts
            .iter()
            .map(|(id, email)| {
                let list = lists
                    .iter()
                    .find(|l| &l.id == id)
                    .map(|l| l.list.clone())
                    .unwrap_or_default();
                (id.clone(), email.clone(), list)
            })
            .collect();
        for (account, email, list) in rows_of {
            if list.is_empty() {
                // One account: a line saying there are none; several: only those with some.
                if !several {
                    out.push(group(
                        t,
                        None,
                        vec![note_row(
                            t,
                            &t!("settings-filters-none"),
                            &t!("settings-filters-how"),
                        )],
                    ));
                }
                continue;
            }
            let labels = self.owner.read(cx).labels_of(&account).to_vec();
            let rows = list
                .into_iter()
                .map(|filter| {
                    i += 1;
                    let (does, gone) = does_line(&filter, &labels);
                    let detail = if gone {
                        format!("{does} · {}", t!("settings-filter-gone"))
                    } else {
                        does
                    };
                    let editing = (account.clone(), filter.clone());
                    let title = matches_line(&filter);
                    let deleting = Deleting {
                        account: account.clone(),
                        id: filter.id.clone(),
                        title: title.clone(),
                        detail: detail.clone(),
                    };
                    let stop = ("delete-filter", i);
                    row(
                        t,
                        &title,
                        &detail,
                        div()
                            .flex()
                            .gap(dp(8.))
                            .child(
                                button(
                                    t,
                                    ButtonKind::Secondary,
                                    &t!("settings-filter-edit-button"),
                                    None,
                                )
                                .id(("edit-filter", i))
                                .a11y_button(t!("settings-filter-edit-button"))
                                .aria_description(title.clone())
                                .stop(self.stops.get(("edit-filter", i), cx), t)
                                .press_soft()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        let (account, filter) = editing.clone();
                                        let search = filter.query.clone();
                                        this.open_filter(
                                            account,
                                            Some(filter.id.clone()),
                                            &search,
                                            &filter,
                                            cx,
                                        );
                                    },
                                )),
                            )
                            .child(
                                button(
                                    t,
                                    ButtonKind::Secondary,
                                    &t!("settings-filter-delete"),
                                    None,
                                )
                                .id(stop)
                                .a11y_button(t!("settings-filter-delete"))
                                .aria_description(title.clone())
                                .stop(self.stops.get(stop, cx), t)
                                .press_soft()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.filters.deleting = Some(deleting.clone());
                                        this.dialog_return = Some(this.stops.handle(stop, cx));
                                        this.pending_focus = Some(this.dialog_focus.clone());
                                        cx.notify();
                                    },
                                )),
                            ),
                    )
                })
                .collect();
            out.push(group(t, several.then_some(email.as_str()), rows));
        }
        if several && lists.iter().all(|l| l.list.is_empty()) {
            out.push(group(
                t,
                None,
                vec![note_row(
                    t,
                    &t!("settings-filters-none"),
                    &t!("settings-filters-how"),
                )],
            ));
        }
        let mut what = t!("settings-filters-when").to_string();
        if let Some(note) = &self.filters.note {
            what = format!("{note} {what}");
        }
        out.push(
            div()
                .id("filters-when")
                .role(Role::Label)
                .aria_label(what.clone())
                .px(dp(4.))
                .mt(dp(-4.))
                .child(meta(what, t.text3))
                .into_any_element(),
        );
        out
    }

    /// The page of the filter being made or edited.
    fn filter_page(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(edit) = &self.filters.edit else {
            return Vec::new();
        };
        let n = self.owner.read(cx);
        let account = edit.account.clone();
        let folders = n.has_folders(&account);
        let mut labels = n.labels_of(&account).to_vec();
        // A tag is no folder to move to.
        labels.retain(|l| !(folders && l.is_tag()));
        let (archive, read, star, trash, attachment, also) = (
            edit.archive,
            edit.read,
            edit.star,
            edit.trash,
            edit.attachment,
            edit.also,
        );
        let places = edit.places.clone();
        let new = edit.id.is_none();
        let count = edit.count;
        let error = edit.error.clone();
        let mut out = Vec::new();

        // Whose filter: picked only while making one, and only with several accounts.
        if new && self.accounts_for(AccountPick::Filter, &account, cx).len() > 1 {
            let label = t!("settings-addresses-account");
            let n = self.owner.read(cx);
            let email = n.email_of(&account).unwrap_or_default();
            let photo = n.photos.get(&account).cloned();
            let field = self
                .account_field(t, AccountPick::Filter, &email, photo.as_ref(), true, cx)
                .spoken(label.clone(), "");
            out.push(group(t, None, vec![row(t, &label, "", field)]));
        }

        // When new mail matches.
        let input = |input: &Entity<TextInput>| {
            div()
                .flex()
                .items_center()
                .h(dp(34.))
                .px(dp(12.))
                .rounded(dp(9.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .flex_1()
                .min_w(dp(0.))
                .child(div().w_full().child(input.clone()))
        };
        let field_row = |label: SharedString,
                         field: &Entity<TextInput>,
                         this: &Self,
                         cx: &mut Context<Self>| {
            field.update(cx, |input, _| input.set_label(label.clone()));
            let focus = field.read(cx).focus_handle(cx);
            div()
                .flex()
                .items_center()
                .gap(dp(12.))
                .px(dp(16.))
                .py(dp(8.))
                .child(
                    div()
                        .w(dp(120.))
                        .flex_none()
                        .text_color(t.text2)
                        .child(label),
                )
                .child(
                    input(field)
                        .relative()
                        .child(this.stops.reveal_for(&focus, 9., t)),
                )
                .into_any_element()
        };
        let mut rows = vec![
            field_row(
                t!("settings-filter-from"),
                &self.filters.from.clone(),
                self,
                cx,
            ),
            field_row(t!("settings-filter-to"), &self.filters.to.clone(), self, cx),
            field_row(
                t!("settings-filter-subject"),
                &self.filters.subject.clone(),
                self,
                cx,
            ),
            field_row(
                t!("settings-filter-words"),
                &self.filters.words.clone(),
                self,
                cx,
            ),
            field_row(
                t!("settings-filter-without"),
                &self.filters.without.clone(),
                self,
                cx,
            ),
        ];
        rows.push(row(
            t,
            &t!("settings-filter-attachment"),
            "",
            self.edit_switch(
                t,
                "filter-attachment",
                t!("settings-filter-attachment"),
                attachment,
                cx,
                |e| e.attachment = !e.attachment,
            ),
        ));
        out.push(group(t, Some(&t!("settings-filter-matches")), rows));
        let counted = match count {
            Some(n) if n >= COUNT_AT_MOST => {
                t!("settings-filter-count-many", count = COUNT_AT_MOST as i64)
            }
            Some(n) => t!("settings-filter-count", count = n as i64),
            None => SharedString::default(),
        };
        if !counted.is_empty() {
            out.push(
                div()
                    .id("filter-count")
                    .role(Role::Label)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(counted.clone())
                    .px(dp(4.))
                    .mt(dp(-4.))
                    .child(meta(counted, t.text3))
                    .into_any_element(),
            );
        }

        // Do this.
        let mut rows = Vec::new();
        if !(folders && !places.is_empty()) {
            rows.push(row(
                t,
                &t!("settings-filter-archive"),
                "",
                self.edit_switch(
                    t,
                    "filter-archive",
                    t!("settings-filter-archive"),
                    archive && !trash,
                    cx,
                    |e| e.archive = !e.archive,
                ),
            ));
        }
        rows.push(row(
            t,
            &t!("settings-filter-read"),
            "",
            self.edit_switch(
                t,
                "filter-read",
                t!("settings-filter-read"),
                read,
                cx,
                |e| e.read = !e.read,
            ),
        ));
        rows.push(row(
            t,
            &t!("settings-filter-star"),
            "",
            self.edit_switch(
                t,
                "filter-star",
                t!("settings-filter-star"),
                star,
                cx,
                |e| e.star = !e.star,
            ),
        ));
        let place_label = if folders {
            t!("settings-filter-move")
        } else {
            t!("settings-filter-label")
        };
        let picks = super::labels::pick_tree(&labels, &t!("app-view-inbox"));
        let mut options: Vec<String> = vec![t!("settings-filter-place-none").to_string()];
        let mut ids: Vec<Option<String>> = vec![None];
        let mut tree = vec![OptionTree::default()];
        let at = |item: usize| picks.iter().position(|p| p.item == item).map(|i| i + 1);
        for pick in &picks {
            options.push(pick.whole.clone());
            ids.push(Some(labels[pick.item].id.clone()));
            tree.push(OptionTree {
                depth: pick.depth,
                own: if pick.inbox {
                    pick.whole.clone()
                } else {
                    pick.own.clone()
                },
                above: pick.above.iter().filter_map(|a| at(*a)).collect(),
                parent: pick.parent,
                heading: false,
            });
        }
        // One picker per label picked, and one more to add another (a folder: one only),
        // stacked in one row.
        let shown = if folders {
            1
        } else {
            (places.len() + 1).min(PLACE_IDS.len())
        };
        let mut pickers = Vec::new();
        let mut any_gone = false;
        for (n, id) in PLACE_IDS.iter().copied().enumerate().take(shown) {
            let place = places.get(n);
            // A label or folder that is gone shows as none, and says so.
            let gone = place.is_some_and(|p| {
                !labels.is_empty() && !ids.iter().any(|id| id.as_ref() == Some(p))
            });
            let selected = place
                .and_then(|p| ids.iter().position(|id| id.as_ref() == Some(p)))
                .unwrap_or(0);
            any_gone |= gone;
            // The empty one past those picked invites another.
            let mut options = options.clone();
            if n > 0 && place.is_none() {
                options[0] = t!("settings-filter-place-more").to_string();
            }
            let option_refs: Vec<&str> = options.iter().map(String::as_str).collect();
            let ids = ids.clone();
            pickers.push(self.choice_tree(
                t,
                id,
                &place_label,
                "",
                trash,
                &option_refs,
                Some(tree.clone()),
                selected,
                cx,
                move |this, i, cx| {
                    if let Some(edit) = &mut this.filters.edit {
                        pick_place(&mut edit.places, n, ids.get(i).cloned().flatten());
                        edit.error = None;
                    }
                    cx.notify();
                },
            ));
        }
        let detail = if any_gone {
            t!("settings-filter-gone").to_string()
        } else {
            String::new()
        };
        rows.push(row(
            t,
            &place_label,
            &detail,
            div()
                .flex()
                .flex_col()
                .items_end()
                .gap(dp(6.))
                .children(pickers),
        ));
        rows.push(row(
            t,
            &t!("settings-filter-trash"),
            "",
            self.edit_switch(
                t,
                "filter-trash",
                t!("settings-filter-trash"),
                trash,
                cx,
                |e| e.trash = !e.trash,
            ),
        ));
        out.push(group(t, Some(&t!("settings-filter-do")), rows));

        // Also to the ones there now, and Save.
        let also_label = match count {
            Some(n) if n > 0 && n < COUNT_AT_MOST => {
                t!("settings-filter-also-count", count = n as i64)
            }
            _ => t!("settings-filter-also"),
        };
        out.push(group(
            t,
            None,
            vec![row(
                t,
                &also_label,
                "",
                self.edit_switch(t, "filter-also", also_label.clone(), also, cx, |e| {
                    e.also = !e.also
                }),
            )],
        ));
        let save_label = if new {
            t!("settings-filter-create")
        } else {
            t!("settings-filter-save")
        };
        out.push(
            div()
                .flex()
                .flex_col()
                .items_end()
                .gap(dp(8.))
                .children(error.map(|why| {
                    meta(why.clone(), t.error)
                        .id("filter-error")
                        .role(Role::Alert)
                        .aria_live(gpui::Live::Assertive)
                        .aria_label(why)
                }))
                .child(
                    button(t, ButtonKind::Primary, &save_label, None)
                        .id("save-filter")
                        .a11y_button(save_label.clone())
                        .stop(self.stops.get("save-filter", cx), t)
                        .on_click(cx.listener(|this, _, _, cx| this.save_filter(cx))),
                )
                .into_any_element(),
        );
        out
    }

    /// A switch on the filter's page, named as its row for a screen reader, flipping part of
    /// what is being edited.
    fn edit_switch(
        &self,
        t: &Theme,
        id: &'static str,
        name: SharedString,
        on: bool,
        cx: &mut Context<Self>,
        flip: fn(&mut Edit),
    ) -> Stateful<Div> {
        switch(t, id, on)
            .aria_label(name)
            .stop(self.stops.get(id, cx).tab_stop(true).round(10.5), t)
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(edit) = &mut this.filters.edit {
                    flip(edit);
                    edit.error = None;
                    if id == "filter-attachment" {
                        this.count_filter(cx);
                    }
                }
                cx.notify();
            }))
    }
}

/// The label pickers' ids: a filter adds at most this many labels.
const PLACE_IDS: [&str; 8] = [
    "filter-place",
    "filter-place-2",
    "filter-place-3",
    "filter-place-4",
    "filter-place-5",
    "filter-place-6",
    "filter-place-7",
    "filter-place-8",
];

/// Puts `picked` in picker `n`'s place (past the end: adds it); none takes that one out.
/// A label picked twice is kept once.
fn pick_place(places: &mut Vec<String>, n: usize, picked: Option<String>) {
    match picked {
        Some(id) if places.contains(&id) => {}
        Some(id) if n < places.len() => places[n] = id,
        Some(id) => places.push(id),
        None if n < places.len() => {
            places.remove(n);
        }
        None => {}
    }
}

/// How many matching messages are counted at most, and done at most with Also.
const COUNT_AT_MOST: usize = 500;
const APPLY_AT_MOST: usize = 5000;

/// The messages a search finds now, each its own row (`mail::message_row`), at most
/// `limit`: only those that match, never the rest of their conversations, and none the
/// user wrote, as with new mail. Trash and Spam are left out, as search leaves them.
/// Blocking (network: pages of the account's search).
fn matching(client: &mail::Client, search: &str, limit: usize) -> Option<Vec<String>> {
    let mut ids = Vec::new();
    let mut page: Option<String> = None;
    while ids.len() < limit {
        let (messages, next) = client
            .messages_page(mail::View::Search, Some(search), 100, page.as_deref())
            .ok()?;
        ids.extend(
            messages
                .into_iter()
                .filter(|m| !m.labels.iter().any(|l| l == "SENT" || l == "DRAFT"))
                .map(|m| m.id)
                .filter(|id| mail::is_message_row(id)),
        );
        match next {
            Some(next) => page = Some(next),
            None => break,
        }
    }
    ids.truncate(limit);
    Some(ids)
}

/// How many conversations these message rows are in.
fn conversations(ids: &[String]) -> usize {
    let threads: std::collections::HashSet<&str> =
        ids.iter().map(|id| mail::thread_of_row(id)).collect();
    threads.len()
}

/// Why a filter could not be saved, as the core said it (`filters::save`), in the
/// app's words. `long`: its search is longer than one may be.
fn refusal(error: &str, long: bool) -> SharedString {
    if error.contains("to do") {
        t!("settings-filter-needs-action")
    } else if error.contains("at most") {
        t!("settings-filter-too-many")
    } else if long || error.contains("only Gmail knows") {
        t!("settings-filter-cannot-use")
    } else if error.contains("Add something") || error.contains("Type something") {
        t!("settings-filter-needs-match")
    } else {
        t!("settings-filter-not-saved")
    }
}

/// What a filter does, in a line ("Skip the inbox, mark as read, label Deliveries"), and
/// whether its label or folder is gone.
pub(in crate::app) fn does_line(filter: &Filter, labels: &[mail::Label]) -> (String, bool) {
    let name = |id: &str| {
        let label = labels.iter().find(|l| l.id == id)?;
        Some(crate::keyboard::label_said(&label.name).into_owned())
    };
    let mut parts: Vec<String> = Vec::new();
    let mut gone = false;
    if filter.trash {
        parts.push(t!("settings-filter-does-trash").to_string());
    }
    if filter.archive {
        parts.push(t!("settings-filter-does-archive").to_string());
    }
    if filter.read {
        parts.push(t!("settings-filter-does-read").to_string());
    }
    if filter.star {
        parts.push(t!("settings-filter-does-star").to_string());
    }
    for id in &filter.labels {
        match name(id) {
            Some(n) => parts.push(t!("settings-filter-does-label", name = n).to_string()),
            None => gone |= !labels.is_empty(),
        }
    }
    if let Some(id) = &filter.move_to {
        match name(id) {
            Some(n) => parts.push(t!("settings-filter-does-move", name = n).to_string()),
            None => gone |= !labels.is_empty(),
        }
    }
    let line = parts.join(", ");
    // Its first word starts the line.
    (crate::i18n::capitalized(&line), gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_added_changed_and_taken_out_one_picker_at_a_time() {
        let mut places = Vec::new();
        pick_place(&mut places, 0, Some("A".into()));
        pick_place(&mut places, 1, Some("B".into()));
        pick_place(&mut places, 2, Some("A".into()));
        assert_eq!(places, ["A", "B"]);
        pick_place(&mut places, 0, Some("C".into()));
        pick_place(&mut places, 2, None);
        assert_eq!(places, ["C", "B"]);
        pick_place(&mut places, 0, None);
        assert_eq!(places, ["B"]);
    }

    #[test]
    fn the_form_writes_a_search_and_reads_it_back() {
        let search = search_of(
            "parcel.example",
            "",
            "your order",
            "delivery OR shipped",
            "ad promo",
            true,
        );
        assert_eq!(
            search,
            "from:parcel.example subject:\"your order\" delivery OR shipped -ad -promo has:attachment"
        );
        let (rest, attachment) = split_attachment(&search);
        assert!(attachment);
        let fields = fields_of(&rest);
        assert_eq!(fields[0], "parcel.example");
        assert_eq!(fields[2], "your order");
        assert_eq!(fields[3], "delivery OR shipped");
        assert_eq!(fields[4], "ad promo");
    }

    #[test]
    fn either_sender_is_one_field_and_what_fits_none_stays_in_words() {
        let search = search_of("a@x.example OR b@y.example", "", "", "", "", false);
        assert_eq!(search, "from:a@x.example OR from:b@y.example");
        assert_eq!(fields_of(&search)[0], "a@x.example OR b@y.example");
        let fields = fields_of("from:ana before:2026/01/01 in:Work");
        assert_eq!(fields[0], "ana");
        assert!(fields[3].contains("before:") && fields[3].contains("Work"));
    }

    #[test]
    fn existing_mail_is_only_the_messages_that_match_and_none_of_ones_own() {
        use nimbra_core::testing::Fake;
        let fake = Fake::new("me@example.com");
        fake.add_message("t", "boss", &["INBOX"], 1);
        fake.add_message("t", "bot", &["INBOX"], 2);
        fake.add_message("t", "mine", &["SENT"], 3);
        fake.add_message("u", "bot2", &["INBOX"], 4);
        let client = fake.clone() as Arc<mail::Client>;
        let ids = matching(&*client, "Subject", 100).unwrap();
        assert!(ids.iter().all(|id| mail::is_message_row(id)), "{ids:?}");
        assert!(!ids.contains(&mail::message_row_id("t", "mine")));
        assert_eq!((ids.len(), conversations(&ids)), (3, 2));
        // One message to Trash: the rest of its conversation stays.
        let filter = Filter {
            query: "from:bot".into(),
            trash: true,
            ..Filter::default()
        };
        let store = crate::store::Store::temp();
        let one = [mail::message_row_id("t", "bot")];
        assert_eq!(
            nimbra_core::filters::apply_to(&*client, &store, &filter, &one),
            1
        );
        let kept = |message: &str| {
            let id = mail::message_row_id("t", message);
            let messages = fake.messages.lock().unwrap();
            let row = messages.iter().find(|m| m.id == id).unwrap();
            !row.labels.iter().any(|l| l == "TRASH")
        };
        assert!(kept("boss") && kept("mine") && !kept("bot"));
        // Offline: not known, which is not none.
        fake.offline
            .store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(matching(&*client, "Subject", 100).is_none());
    }

    #[test]
    fn an_attachment_beside_an_or_or_in_a_phrase_stays_there() {
        for search in ["from:a OR has:attachment", "\"a has:attachment b\""] {
            assert_eq!(split_attachment(search), (search.to_string(), false));
        }
        assert_eq!(
            split_attachment("has:attachment from:a"),
            ("from:a".to_string(), true)
        );
    }

    #[test]
    fn a_quote_inside_a_field_does_not_break_its_phrase() {
        assert_eq!(
            search_of("", "", "\"black friday\" sale", "", "", false),
            "subject:\"black friday sale\""
        );
    }

    #[test]
    fn a_phrase_left_out_stays_whole() {
        assert_eq!(
            search_of("", "", "", "x", "\"black friday\" sale", false),
            "x -\"black friday\" -sale"
        );
    }

    #[test]
    fn brackets_in_a_field_go_to_the_search_as_typed() {
        let search = search_of(
            "{amazon ebay}",
            "",
            "(invoice receipt)",
            "",
            "(a b) c",
            false,
        );
        assert_eq!(
            search,
            "from:({amazon ebay}) subject:((invoice receipt)) -{(a b) c}"
        );
        assert_eq!(
            Query::parse(&search).unwrap().to_string(),
            "from:amazon OR from:ebay subject:invoice subject:receipt -a OR -b -c"
        );
        let subject = |typed: &str| search_of("", "", typed, "", "", false);
        // Not grouping words: a phrase, the same once opened in the form and saved again.
        for typed in ["Invoice (123)", "Hi :)", "(draft"] {
            assert_eq!(subject(typed), format!("subject:\"{typed}\""));
        }
        // Opened in the form and saved again, a filter is the same.
        for search in [
            "subject:\"Invoice (123)\"",
            "subject:\"(draft) plan\"",
            "subject:\"Invoice (1)\" OR subject:paid",
        ] {
            assert_eq!(subject(&fields_of(search)[2]), search);
        }
        assert_eq!(subject("a (b OR c)"), "subject:(a (b OR c))");
        // One left open never takes in the words after it.
        assert_eq!(
            search_of("", "", "", "x", "(a b", true),
            "x -a -b has:attachment"
        );
    }
}

//! Color mail like this…: a small sheet over the list that makes a colour rule for mail like
//! one conversation, by its sender, the sender's domain or its subject. What it is about is
//! read as it opens, so mail that arrives meanwhile does not change it. "More options…" turns
//! it into the full form (`color_rule_form.rs`), which Settings opens for a rule new or kept.

#[path = "color_rule_form.rs"]
mod form;
#[path = "color_rule_tips.rs"]
mod tips;

use super::row_tints::tint_name;
use super::settings_keys::{Keyed as _, ListChoose, ListDown, ListUp, Stops};
use super::settings_window::{ChoiceAnchor, ChoiceAnchorPlace};
use super::*;
use crate::color_rules::{
    Caveats, Condition, Ready, Rule, Tint, When, as_search, newest_sender, read_search,
};
use crate::color_rules_kept;
use form::rule_preview;
use gpui::ScrollHandle;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use tips::{Tips, note_place, rule_search_events};

gpui::actions!(
    rule_sheet,
    [
        /// Tab on a control of the sheet: the next one.
        RuleSheetNext,
        /// Shift-Tab: the one before.
        RuleSheetPrev,
        /// ← or ↑ on the choices or the colours: the one before.
        RuleSheetBefore,
        /// → or ↓: the one after.
        RuleSheetAfter,
        /// Return on a choice or a colour: Add rule, as in the subject.
        RuleSheetSubmit,
        /// Page Down anywhere in the sheet: what is below scrolls in.
        RuleSheetPageDown,
        /// Page Up: what is above.
        RuleSheetPageUp,
    ]
);

/// The sheet's keys, on its controls (`Stop`): Tab and Shift-Tab go through them, the arrows
/// through the choices and the colours, and Return adds the rule. Return or Space presses a
/// button or opens a list (GPUI clicks a focused element on either).
pub(crate) fn rule_sheet_bindings() -> Vec<gpui::KeyBinding> {
    let stop = Some("RuleSheetStop");
    let choice = Some("RuleSheetChoice");
    let sheet = Some("RuleSheet");
    vec![
        gpui::KeyBinding::new("tab", RuleSheetNext, stop),
        gpui::KeyBinding::new("shift-tab", RuleSheetPrev, stop),
        gpui::KeyBinding::new("left", RuleSheetBefore, choice),
        gpui::KeyBinding::new("up", RuleSheetBefore, choice),
        gpui::KeyBinding::new("right", RuleSheetAfter, choice),
        gpui::KeyBinding::new("down", RuleSheetAfter, choice),
        gpui::KeyBinding::new("enter", RuleSheetSubmit, choice),
        gpui::KeyBinding::new("pagedown", RuleSheetPageDown, sheet),
        gpui::KeyBinding::new("pageup", RuleSheetPageUp, sheet),
    ]
}

/// What the sheet opens on.
pub(super) enum Start {
    /// A rule for mail like the conversation at this row.
    Row(usize),
    /// An empty one. (Settings' list of rules opens these two.)
    New,
    /// The rule with this id.
    Edit(String),
}

/// Which mail the rule takes.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Choice {
    Address(String),
    Domain(String),
    /// By the words in the sheet's field.
    Subject,
}

/// What the sheet offers as it opens.
struct Offer {
    choices: Vec<Choice>,
    /// The place among `choices` of the one it starts on.
    picked: usize,
    subject: String,
}

/// A place the keyboard can be in the sheet, in the order Tab goes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stop {
    /// The choices: one stop, on the picked one; the arrows pick.
    Choice,
    /// The subject's words: only with that choice picked.
    Subject,
    /// The colours, as the choices.
    Color,
    /// Only in the quick form.
    More,
    /// Only with something to match: greyed until then.
    Submit,
    // The rest are only in the full form. The form or the search text: one stop, as Choice.
    Mode,
    /// What the condition with this id (`Line::id`) looks at.
    Field(usize),
    /// How it matches.
    Match(usize),
    /// What it was given: words, or a label.
    Value(usize),
    Remove(usize),
    AddCondition,
    /// The search text.
    Search,
    Cancel,
    /// The X.
    Close,
}

impl Stop {
    fn id(self) -> gpui::ElementId {
        match self {
            Stop::Choice => "rule-sheet-choice".into(),
            Stop::Subject => "rule-sheet-subject".into(),
            Stop::Color => "rule-sheet-color".into(),
            Stop::More => "rule-sheet-more".into(),
            Stop::Submit => "rule-sheet-submit".into(),
            Stop::Mode => "rule-sheet-mode".into(),
            Stop::Field(id) => ("rule-sheet-field", id).into(),
            Stop::Match(id) => ("rule-sheet-match", id).into(),
            Stop::Value(id) => ("rule-sheet-value", id).into(),
            Stop::Remove(id) => ("rule-sheet-remove", id).into(),
            Stop::AddCondition => "rule-sheet-add-condition".into(),
            Stop::Search => "rule-sheet-search".into(),
            Stop::Cancel => "rule-sheet-cancel".into(),
            Stop::Close => "rule-sheet-close".into(),
        }
    }
}

/// What a condition of the full form looks at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Field {
    Domain,
    Sender,
    Subject,
    Label,
    Attachment,
    /// Unread or read.
    Status,
}

impl Field {
    /// Whether it is given something: words, or a label.
    fn has_value(self) -> bool {
        !matches!(self, Field::Attachment | Field::Status)
    }
}

/// A condition of the full form as it is being set up.
struct Line {
    /// Its own as long as the sheet is open, whichever are removed.
    id: usize,
    field: Field,
    /// `is`, `contains`, `has` or unread; false for the opposite.
    is: bool,
    /// The words typed. They stay while another field is looked at.
    text: Entity<TextInput>,
    /// The label chosen; blank until one is.
    label: String,
    _events: gpui::Subscription,
}

impl Line {
    /// The condition as it would be kept; `None` while its value is blank.
    fn condition(&self, cx: &App) -> Option<Condition> {
        let is = self.is;
        let typed = || self.text.read(cx).text();
        match self.field {
            Field::Domain => Condition::Domain {
                is,
                domain: typed(),
            },
            Field::Sender => Condition::Sender {
                is,
                address: typed(),
            },
            Field::Subject => Condition::Subject {
                has: is,
                text: typed(),
            },
            Field::Label => Condition::Label {
                is,
                name: self.label.clone(),
            },
            Field::Attachment => Condition::Attachment { has: is },
            Field::Status => Condition::Unread { is },
        }
        .clean()
    }
}

/// A list open under one of the full form's fields.
struct OpenList {
    of: Stop,
    options: Vec<SharedString>,
    /// The place of the one the field has now.
    picked: Option<usize>,
    /// The place the arrows are on.
    at: usize,
    /// Where the field is, and the window's width and height in design points.
    field: ChoiceAnchorPlace,
    window: (f32, f32),
    focus: FocusHandle,
    scroll: ScrollHandle,
}

/// A row of the list that the rule would colour, as the preview shows it.
struct Previewed {
    who: SharedString,
    subject: SharedString,
    snippet: String,
}

/// Where the search field was last drawn, and the window's width and height
/// (`color_rule_tips.rs`).
type SearchPlace = Rc<Cell<Option<(ChoiceAnchorPlace, (f32, f32))>>>;

/// The most rows the preview shows.
const PREVIEWS: usize = 3;

/// The full form.
struct Full {
    lines: Vec<Line>,
    /// The id of the next condition added.
    next: usize,
    /// The search text is what matches, not the conditions. The other is kept as it was left.
    by_search: bool,
    /// When that last changed: its highlight slides.
    switched: Option<std::time::Instant>,
    search: Entity<TextInput>,
    /// The list of what to type under it, where the field is for it, and its scroll.
    tips: Option<Tips>,
    search_place: SearchPlace,
    tips_scroll: ScrollHandle,
    /// The search text as last written from the form; blank until it is.
    written: String,
    /// What the search text cannot do; `None` while it does not read.
    caveats: Option<Caveats>,
    /// The names of the labels there are to choose from.
    labels: Vec<String>,
    /// The rows of the list that match, and the match they were found for.
    preview: Vec<Previewed>,
    previewed: Option<When>,
    /// How many times they were looked for.
    #[cfg(test)]
    previews: usize,
    list: Option<OpenList>,
    /// Where each field with a list was last drawn (`OpenList::field`).
    places: Rc<RefCell<HashMap<Stop, ChoiceAnchor>>>,
    _search_events: gpui::Subscription,
}

impl Full {
    fn line(&self, id: usize) -> Option<&Line> {
        self.lines.iter().find(|line| line.id == id)
    }

    fn line_mut(&mut self, id: usize) -> Option<&mut Line> {
        self.lines.iter_mut().find(|line| line.id == id)
    }

    /// What the rule matches as set up; `None` while a condition is blank or could never
    /// match, or the search text does not read.
    fn when(&self, cx: &App) -> Option<When> {
        if self.by_search {
            self.caveats.as_ref()?;
            return Some(When::Search(self.search.read(cx).text().trim().to_string()));
        }
        let conditions = self.lines.iter().map(|line| line.condition(cx));
        let conditions = conditions.collect::<Option<Vec<_>>>()?;
        (!conditions.is_empty() && conditions.iter().all(Condition::can_match))
            .then_some(When::All(conditions))
    }

    /// The place its value is typed or chosen in, on the condition `line`.
    fn first_of(line: &Line) -> Stop {
        if line.field.has_value() {
            Stop::Value(line.id)
        } else {
            Stop::Field(line.id)
        }
    }

    /// Where the keys go as it opens: the first thing there is to fill in or change.
    fn first(&self) -> Stop {
        match self.lines.first() {
            _ if self.by_search => Stop::Search,
            Some(line) => Self::first_of(line),
            None => Stop::AddCondition,
        }
    }

    /// The places Tab goes through before the colours.
    fn order(&self) -> Vec<Stop> {
        let mut order = vec![Stop::Mode];
        if self.by_search {
            order.push(Stop::Search);
            return order;
        }
        for line in &self.lines {
            order.extend([Stop::Field(line.id), Stop::Match(line.id)]);
            if line.field.has_value() {
                order.push(Stop::Value(line.id));
            }
            order.push(Stop::Remove(line.id));
        }
        order.push(Stop::AddCondition);
        order
    }
}

/// What the sheet holds while it is open.
pub(super) struct RuleSheet {
    /// The rule being edited; `None` for a new one.
    editing: Option<String>,
    /// For mail like a conversation's, also once "More options…" has opened the full form.
    from_row: bool,
    choices: Vec<Choice>,
    picked: usize,
    subject: Entity<TextInput>,
    /// The colour picked. Until one is, the colour of the rule with the same match, else
    /// `unused`.
    tint: Option<Tint>,
    /// The first colour no rule had as the sheet opened.
    unused: Tint,
    /// The full form, in place of the choices and the subject.
    full: Option<Full>,
    /// Opened from Settings: drawn there, not in the main window.
    in_settings: bool,
    /// Where its top left corner goes (design points), as far as the window has room;
    /// `None` for the middle.
    at: Option<(f32, f32)>,
    /// Its controls' focus (the subject has its own), and the scroll that keeps the one the
    /// keyboard is on in view.
    stops: Stops,
    _subject_events: gpui::Subscription,
}

impl RuleSheet {
    fn title(&self) -> SharedString {
        if self.from_row {
            t!("color-rules-mail")
        } else if self.editing.is_some() {
            t!("color-rules-title-edit")
        } else {
            t!("color-rules-title-new")
        }
    }

    /// The focus handle of the place `stop`.
    fn focus(&self, stop: Stop, cx: &mut App) -> FocusHandle {
        let input = match (stop, &self.full) {
            (Stop::Subject, _) => Some(&self.subject),
            (Stop::Search, Some(full)) => Some(&full.search),
            (Stop::Value(id), Some(full)) => full
                .line(id)
                .filter(|line| line.field != Field::Label)
                .map(|line| &line.text),
            _ => None,
        };
        match input {
            Some(input) => input.read(cx).focus_handle(cx),
            None => self.stops.handle(stop.id(), cx),
        }
    }

    fn by_subject(&self) -> bool {
        self.choices.get(self.picked) == Some(&Choice::Subject)
    }

    /// What the rule matches as set up; `None` while there is nothing to keep.
    fn when(&self, cx: &App) -> Option<When> {
        if let Some(full) = &self.full {
            return full.when(cx);
        }
        Some(When::All(vec![self.chosen(cx)?.clean()?]))
    }

    /// The quick form's choice as a condition, its words as typed.
    fn chosen(&self, cx: &App) -> Option<Condition> {
        Some(match self.choices.get(self.picked)? {
            Choice::Address(address) => Condition::Sender {
                is: true,
                address: address.clone(),
            },
            Choice::Domain(domain) => Condition::Domain {
                is: true,
                domain: domain.clone(),
            },
            Choice::Subject => Condition::Subject {
                has: true,
                text: self.subject.read(cx).text(),
            },
        })
    }

    fn tint(&self, same: Option<&Rule>) -> Tint {
        self.tint
            .or(same.map(|rule| rule.tint))
            .unwrap_or(self.unused)
    }

    /// What keeping this rule does to `same`, the one that matches the same mail: the sheet
    /// says so first.
    fn same_note(&self, same: Option<&Rule>) -> Option<SharedString> {
        match &self.editing {
            None => same.map(|_| t!("color-rules-update-note")),
            Some(id) => same
                .filter(|rule| rule.id != *id)
                .map(|_| t!("color-rules-replace-note")),
        }
    }

    /// How far what it holds is scrolled.
    #[cfg(test)]
    pub(super) fn scrolled(&self) -> gpui::Pixels {
        self.stops.scroll.offset().y
    }

    /// How many times the preview was worked out.
    #[cfg(test)]
    pub(super) fn previews(&self) -> usize {
        self.full.as_ref().map_or(0, |full| full.previews)
    }

    /// The text beside each subject in the preview.
    #[cfg(test)]
    pub(super) fn preview_texts(&self) -> Vec<String> {
        let rows = self.full.iter().flat_map(|full| &full.preview);
        rows.map(|row| row.snippet.clone()).collect()
    }

    /// The places Tab goes through now.
    fn order(&self, cx: &App) -> Vec<Stop> {
        let mut order = match &self.full {
            Some(full) => full.order(),
            None if self.by_subject() => vec![Stop::Choice, Stop::Subject],
            None => vec![Stop::Choice],
        };
        // In the title's row, after the full form's mode.
        order.insert(usize::from(self.full.is_some()), Stop::Close);
        order.push(Stop::Color);
        order.push(match self.full {
            Some(_) => Stop::Cancel,
            None => Stop::More,
        });
        if self.when(cx).is_some() {
            order.push(Stop::Submit);
        }
        order
    }
}

/// The kept rule that matches just what `when` does.
fn same_rule(when: Option<&When>) -> Option<Rule> {
    color_rules_kept::read(|rules| rules.same(when?).cloned()).flatten()
}

/// The sheet: its width, padding, radius, the gap between its parts, and the least room
/// between it and the window's edges.
const SHEET_W: f32 = 380.;
/// The full form's width: a condition on one line.
const FULL_W: f32 = 580.;
const SHEET_PAD: f32 = 16.;
const SHEET_RADIUS: f32 = 14.;
const SHEET_GAP: f32 = 14.;
const SHEET_MARGIN: f32 = 8.;
const CHOICE_RADIUS: f32 = 7.;
/// The room at the sides of a choice's words.
const CHOICE_PAD: f32 = 9.;
/// The room around the choices, inside their frame.
const CHOICES_PAD: f32 = 3.;
/// As in the Space sheet.
const SWATCH_GAP: f32 = 8.;

impl Nimbra {
    /// The one conversation an action would be on; `None` with several picked.
    pub(super) fn one_target(&self) -> Option<usize> {
        match self.targets()[..] {
            [row] => Some(row),
            _ => None,
        }
    }

    /// Whether Color mail like this… has something to go by at `row`.
    pub(super) fn can_color_mail(&self, row: usize) -> bool {
        self.color_offer(row).is_some()
    }

    /// What a rule for mail like `row` can match: its newest sender, where that is known, and
    /// its subject. `None` with neither, or before the kept rules are read.
    fn color_offer(&self, row: usize) -> Option<Offer> {
        color_rules_kept::read(|_| ())?;
        let mail = self.mails.get(row).filter(|_| !self.in_scheduled())?;
        let sender = self.with_about(mail, |about| {
            newest_sender(&mail.row, about).map(|(person, _)| person.address)
        });
        let subject = super::finder::topic(&mail.subject).trim().to_string();
        let mut choices = Vec::new();
        let mut picked = 0;
        if let Some(address) = sender {
            let domain = address.rsplit_once('@').map(|(_, domain)| domain.trim());
            let domain = domain
                .filter(|domain| !domain.is_empty())
                .map(str::to_string);
            choices.push(Choice::Address(address.trim().to_string()));
            if let Some(domain) = domain {
                // Everyone at gmail.com is no one in particular.
                picked = usize::from(!nimbra_core::avatars::is_personal(&domain));
                choices.push(Choice::Domain(domain));
            }
        }
        if !subject.is_empty() {
            choices.push(Choice::Subject);
        }
        (!choices.is_empty()).then_some(Offer {
            choices,
            picked,
            subject,
        })
    }

    /// Color mail like this… for the conversation at `row`: the sheet, its corner at `at`
    /// (design points), or in the middle of the window.
    pub(super) fn color_mail(
        &mut self,
        row: usize,
        at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        if let Some(focus) = self.open_rule_sheet(Start::Row(row), false, cx) {
            self.pending_focus = Some(focus);
            if let Some(sheet) = &mut self.rule_sheet {
                sheet.at = at;
            }
        }
    }

    /// The sheet is open in the main window (not in Settings).
    pub(super) fn rule_sheet_here(&self) -> bool {
        self.rule_sheet.as_ref().is_some_and(|s| !s.in_settings)
    }

    /// The sheet is open in Settings.
    pub(super) fn rule_sheet_in_settings(&self) -> bool {
        self.rule_sheet.as_ref().is_some_and(|s| s.in_settings)
    }

    /// Opens the sheet, in Settings (`in_settings`) or the main window. The focus of its first
    /// control, for the window it is in to take. `None`, and no sheet, with nothing to go by
    /// or before the kept rules are read. `None` too while the full form is open, in either
    /// window: what was set up there stays, and it comes forward instead.
    pub(super) fn open_rule_sheet(
        &mut self,
        start: Start,
        in_settings: bool,
        cx: &mut Context<Self>,
    ) -> Option<FocusHandle> {
        if self.rule_sheet.as_ref().is_some_and(|s| s.full.is_some()) {
            self.rule_sheet_forward(cx);
            return None;
        }
        let unused = color_rules_kept::read(|kept| {
            let used = |tint: &Tint| kept.rules.iter().any(|rule| rule.tint == *tint);
            Tint::ALL.into_iter().find(|tint| !used(tint))
        })?
        .unwrap_or(Tint::Red);
        let nothing = Offer {
            choices: Vec::new(),
            picked: 0,
            subject: String::new(),
        };
        let from_row = matches!(start, Start::Row(_));
        let (offer, editing, full) = match start {
            Start::Row(row) => (self.color_offer(row)?, None, None),
            Start::New => (nothing, None, Some(self.rule_form(Vec::new(), None, cx))),
            Start::Edit(id) => {
                let rule = color_rules_kept::read(|kept| {
                    kept.rules.iter().find(|rule| rule.id == id).cloned()
                })??;
                let full = match &rule.when {
                    When::All(conditions) => self.rule_form(conditions.clone(), None, cx),
                    When::Search(text) => self.rule_form(Vec::new(), Some(text.clone()), cx),
                };
                (nothing, Some(rule), Some(full))
            }
        };
        let t = self.theme();
        let subject = cx.new(|cx| {
            let mut input =
                TextInput::translated(cx, || t!("color-rules-subject"), t.faint, t.violet);
            input.fit_text();
            input.set(offer.subject, usize::MAX, cx);
            input
        });
        let events = cx.subscribe(&subject, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Enter => this.submit_rule_sheet(cx),
            InputEvent::Changed => cx.notify(),
            _ => {}
        });
        let sheet = RuleSheet {
            tint: editing.as_ref().map(|rule| rule.tint),
            editing: editing.map(|rule| rule.id),
            from_row,
            choices: offer.choices,
            picked: offer.picked,
            subject,
            unused,
            full,
            in_settings,
            at: None,
            stops: Stops::new(),
            _subject_events: events,
        };
        // With only the subject to go by, its words are what there is to change.
        let first = match &sheet.full {
            Some(full) => full.first(),
            None if sheet.by_subject() => Stop::Subject,
            None => Stop::Choice,
        };
        let focus = sheet.focus(first, cx);
        // In place of the small sheet in the main window, whose keys go back to the list.
        if in_settings && self.rule_sheet_here() {
            self.pending_focus = Some(self.focus.clone());
        }
        self.rule_sheet = Some(sheet);
        self.rule_match_changed(cx);
        self.close_menu_window(cx);
        self.close_space_menu(cx);
        self.close_home_menu(cx);
        if !in_settings {
            self.mail_views.hide();
        }
        cx.notify();
        Some(focus)
    }

    /// Brings the window the sheet is in forward, the keys in the sheet.
    fn rule_sheet_forward(&self, cx: &mut Context<Self>) {
        let app = cx.entity();
        let settings = self
            .settings_window
            .filter(|_| self.rule_sheet_in_settings());
        // Once this is over: the window asked from, or the app, is busy with it.
        cx.defer(move |cx| match settings {
            Some(settings) => {
                settings
                    .update(cx, |_, window, cx| {
                        window.activate_window();
                        app.update(cx, |n, cx| n.rule_sheet_keys_back(window, cx));
                    })
                    .ok();
            }
            None => {
                super::diagnostics::show_main(cx);
                if let Some(main) = crate::main_window(cx) {
                    main.update(cx, |n, window, cx| n.rule_sheet_keys_back(window, cx))
                        .ok();
                }
            }
        });
    }

    /// The keys in the sheet, in `window`, which it is open in: where they were in it, or on
    /// its first place.
    pub(super) fn rule_sheet_keys_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.rule_sheet else {
            return;
        };
        let full = sheet.full.as_ref();
        let first = full.map_or(Stop::Choice, Full::first);
        let focus = match full.and_then(|full| full.list.as_ref()) {
            Some(list) => list.focus.clone(),
            None => sheet
                .order(cx)
                .into_iter()
                .map(|stop| sheet.focus(stop, cx))
                .find(|focus| focus.is_focused(window))
                .unwrap_or_else(|| sheet.focus(first, cx)),
        };
        window.focus(&focus, cx);
        if !sheet.in_settings {
            // What asked for it (the palette) may have given them to the list as it closed.
            self.pending_focus = Some(focus);
        }
        cx.notify();
    }

    /// The full form on these conditions (a blank one for none), or on search text.
    fn rule_form(
        &self,
        conditions: Vec<Condition>,
        search: Option<String>,
        cx: &mut Context<Self>,
    ) -> Full {
        let t = self.theme();
        let conditions = if conditions.is_empty() {
            vec![blank(Field::Domain)]
        } else {
            conditions
        };
        let lines: Vec<_> = conditions
            .into_iter()
            .enumerate()
            .map(|(id, condition)| self.rule_line(id, condition, cx))
            .collect();
        let by_search = search.is_some();
        let search = cx.new(|cx| {
            let mut input = TextInput::new(cx, "", t.faint, t.violet);
            input.set_label(t!("color-rules-search"));
            input.fit_text();
            input.set(search.unwrap_or_default(), usize::MAX, cx);
            input
        });
        Full {
            next: lines.len(),
            lines,
            by_search,
            switched: None,
            _search_events: rule_search_events(&search, cx),
            tips: None,
            search_place: Rc::default(),
            tips_scroll: ScrollHandle::new(),
            search,
            written: String::new(),
            caveats: None,
            labels: self.rule_labels(),
            preview: Vec::new(),
            previewed: None,
            #[cfg(test)]
            previews: 0,
            list: None,
            places: Rc::default(),
        }
    }

    /// A condition of the full form, with the id `id`.
    fn rule_line(&self, id: usize, condition: Condition, cx: &mut Context<Self>) -> Line {
        let (field, is, value) = match condition {
            Condition::Domain { is, domain } => (Field::Domain, is, domain),
            Condition::Sender { is, address } => (Field::Sender, is, address),
            Condition::Subject { has, text } => (Field::Subject, has, text),
            Condition::Label { is, name } => (Field::Label, is, name),
            Condition::Attachment { has } => (Field::Attachment, has, String::new()),
            Condition::Unread { is } => (Field::Status, is, String::new()),
        };
        let (typed, label) = match field {
            Field::Label => (String::new(), value),
            _ => (value, String::new()),
        };
        let text = self.rule_words(field, typed, cx);
        Line {
            id,
            field,
            is,
            _events: rule_input_events(&text, cx),
            text,
            label,
        }
    }

    /// The input for what `field` is given, with `text` in it.
    fn rule_words(&self, field: Field, text: String, cx: &mut Context<Self>) -> Entity<TextInput> {
        let t = self.theme();
        let hint = match field {
            Field::Domain => || t!("color-rules-domain-hint"),
            Field::Sender => || t!("color-rules-sender-hint"),
            _ => || t!("color-rules-subject"),
        };
        cx.new(|cx| {
            let mut input = TextInput::translated(cx, hint, t.faint, t.violet);
            input.set_label(field.name());
            input.fit_text();
            input.set(text, usize::MAX, cx);
            input
        })
    }

    /// The names of the labels on the accounts signed in, each once.
    fn rule_labels(&self) -> Vec<String> {
        let accounts = self.settings.accounts.iter().map(|a| a.id.as_str());
        // The account shown is not in Settings in the sample.
        let mut ids: Vec<&str> = accounts.collect();
        if !ids.contains(&self.account_id.as_str()) {
            ids.push(&self.account_id);
        }
        let labels = ids.into_iter().map(|id| (id, self.labels_of(id)));
        let named = nimbra_core::listing::labels_by_name(labels);
        named.into_iter().map(|label| label.name).collect()
    }

    /// More options…: the full form, on what was chosen, in the colour shown.
    fn rule_sheet_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.rule_sheet else {
            return;
        };
        let tint = sheet.tint(same_rule(sheet.when(cx).as_ref()).as_ref());
        let full = self.rule_form(Vec::from_iter(sheet.chosen(cx)), None, cx);
        let first = full.first();
        if let Some(sheet) = &mut self.rule_sheet {
            sheet.tint = Some(tint);
            sheet.full = Some(full);
            // Too large for beside the pointer.
            sheet.at = None;
        }
        self.rule_match_changed(cx);
        self.rule_sheet_focus(first, window, cx);
    }

    /// The full form, to change.
    fn full_mut(&mut self) -> Option<&mut Full> {
        self.rule_sheet.as_mut()?.full.as_mut()
    }

    /// The form's conditions or the search text. The form is always as it was left. The search
    /// text is written from the form each time, blank for an empty one, unless it is the
    /// person's own: typed, changed by hand or a saved search. That stays as it is, whatever
    /// the form says, until it is blanked.
    fn rule_sheet_mode(&mut self, by_search: bool, cx: &mut Context<Self>) {
        let Some(full) = self.full_mut() else {
            return;
        };
        if full.by_search != by_search {
            full.switched = Some(std::time::Instant::now());
        }
        full.by_search = by_search;
        if by_search {
            let now = full.search.read(cx).text();
            if now.trim().is_empty() || now == full.written {
                let form = full.lines.iter().filter_map(|line| line.condition(cx));
                let text = as_search(&form.collect::<Vec<_>>());
                full.written = text.clone();
                full.search
                    .update(cx, |input, cx| input.set(text, usize::MAX, cx));
            }
        }
        self.rule_match_changed(cx);
    }

    /// Add condition: a blank one, the keys on its first list.
    fn rule_sheet_add_condition(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(full) = self.full_mut() else {
            return;
        };
        let id = full.next;
        full.next += 1;
        // Mail has one sender: with a condition there already, the subject is the likely next.
        let field = if full.lines.is_empty() {
            Field::Domain
        } else {
            Field::Subject
        };
        let line = self.rule_line(id, blank(field), cx);
        if let Some(full) = self.full_mut() {
            full.lines.push(line);
        }
        self.rule_match_changed(cx);
        self.rule_sheet_focus(Stop::Field(id), window, cx);
    }

    /// Removes the condition `id`. The keys go to the one in its place, or the last.
    fn rule_sheet_remove(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(full) = self.full_mut() else {
            return;
        };
        let Some(at) = full.lines.iter().position(|line| line.id == id) else {
            return;
        };
        full.lines.remove(at);
        let next = full.lines.get(at).or(full.lines.last());
        let to = next.map_or(Stop::AddCondition, |line| Stop::Field(line.id));
        self.rule_match_changed(cx);
        self.rule_sheet_focus(to, window, cx);
    }

    /// Opens the list under the field at `of`, the keys on what it has now.
    fn rule_list_open(&mut self, of: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let labels = self.rule_labels();
        let Some(full) = self.full_mut() else {
            return;
        };
        full.labels = labels;
        let field = full
            .places
            .borrow()
            .get(&of)
            .map(|place| place.get())
            .unwrap_or_default();
        let (options, picked) = match of {
            Stop::Field(id) => {
                let now = full.line(id).map(|line| line.field);
                (
                    Field::ALL.map(Field::name).to_vec(),
                    Field::ALL.iter().position(|field| Some(*field) == now),
                )
            }
            Stop::Match(id) => {
                let Some(line) = full.line(id) else { return };
                let words = [true, false].map(|is| line.field.how(is));
                (words.to_vec(), Some(usize::from(!line.is)))
            }
            Stop::Value(id) => {
                let Some(line) = full.line(id) else { return };
                let mut names = full.labels.clone();
                let now = line.label.to_lowercase();
                let mut at = names.iter().position(|name| name.to_lowercase() == now);
                // One that is on no account any more is still there to keep.
                if at.is_none() && !now.is_empty() {
                    names.insert(0, line.label.clone());
                    at = Some(0);
                }
                (names.into_iter().map(SharedString::from).collect(), at)
            }
            _ => return,
        };
        if options.is_empty() {
            return;
        }
        let size = window.viewport_size();
        let list = OpenList {
            of,
            options,
            picked,
            at: picked.unwrap_or(0),
            field,
            window: (from_screen(size.width), from_screen(size.height)),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        };
        list.scroll.scroll_to_item(list.at);
        window.focus(&list.focus, cx);
        full.list = Some(list);
        cx.notify();
    }

    /// ↑ or ↓ in the open list.
    fn rule_list_step(&mut self, by: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        if let Some(list) = self.full_mut().and_then(|full| full.list.as_mut()) {
            list.at = list
                .at
                .saturating_add_signed(by)
                .min(list.options.len().saturating_sub(1));
            list.scroll.scroll_to_item(list.at);
            cx.notify();
        }
    }

    /// Closes the open list as it was, the keys back on its field. The field, if one was open.
    fn rule_list_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Stop> {
        let of = self.full_mut()?.list.take()?.of;
        self.rule_sheet_focus(of, window, cx);
        Some(of)
    }

    /// Picks the open list's option at `at`.
    fn rule_list_choose(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(list) = self.full_mut().and_then(|full| full.list.take()) else {
            return;
        };
        let (Stop::Field(id) | Stop::Match(id) | Stop::Value(id)) = list.of else {
            return;
        };
        let Some(line) = self.full_mut().and_then(|full| full.line_mut(id)) else {
            return;
        };
        match list.of {
            Stop::Field(_) if let Some(field) = Field::ALL.get(at) => {
                let typed = line.text.read(cx).text();
                line.field = *field;
                // What was typed goes on in an input named and hinted for the new field.
                let text = self.rule_words(*field, typed, cx);
                let events = rule_input_events(&text, cx);
                if let Some(line) = self.full_mut().and_then(|full| full.line_mut(id)) {
                    line.text = text;
                    line._events = events;
                }
            }
            Stop::Match(_) => line.is = at == 0,
            Stop::Value(_) if let Some(name) = list.options.get(at) => {
                line.label = name.to_string();
            }
            _ => {}
        }
        self.rule_match_changed(cx);
        self.rule_sheet_focus(list.of, window, cx);
    }

    /// After anything that may change what the full form matches: what its search text cannot
    /// do, and the rows of the list it matches, looked for again only if the match did
    /// change. Nothing is fetched.
    fn rule_match_changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let words = crate::when::date_words();
        let Some(full) = self.full_mut() else {
            return;
        };
        full.caveats = if full.by_search {
            read_search(&full.search.read(cx).text(), &words).map(|(_, caveats)| caveats)
        } else {
            None
        };
        let when = full.when(cx);
        if when == full.previewed {
            return;
        }
        let preview = when.as_ref().map_or_else(Vec::new, |when| {
            let ready = Ready::one(when, &words);
            self.visible()
                .into_iter()
                .map(|row| &self.mails[row])
                .filter(|mail| {
                    self.with_about(mail, |about| ready.takes(&mail.row, about))
                        && !self.scam_warned(mail)
                })
                .take(PREVIEWS)
                .map(|mail| Previewed {
                    who: self.row_names(mail).0,
                    subject: mail.shown_subject(),
                    snippet: mail.preview().to_string(),
                })
                .collect()
        });
        if let Some(full) = self.full_mut() {
            full.preview = preview;
            full.previewed = when;
            #[cfg(test)]
            {
                full.previews += 1;
            }
        }
    }

    /// Escape: the list of what to type closes first, then the sheet.
    pub(super) fn dismiss_rule_sheet(&mut self, cx: &mut Context<Self>) {
        if !self.rule_tips_close(cx) {
            self.close_rule_sheet(cx);
        }
    }

    pub(super) fn close_rule_sheet(&mut self, cx: &mut Context<Self>) {
        let here = self.rule_sheet_here();
        self.rule_sheet = None;
        if here {
            self.pending_focus = Some(self.focus.clone());
        }
        cx.notify();
    }

    /// Add rule, Update rule or Save rule. Nothing while there is nothing to keep.
    pub(super) fn submit_rule_sheet(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.rule_sheet else {
            return;
        };
        let Some(when) = sheet.when(cx) else {
            return;
        };
        let tint = sheet.tint(same_rule(Some(&when)).as_ref());
        let editing = sheet.editing.clone();
        self.close_rule_sheet(cx);
        color_rules_kept::change(|rules| match editing {
            // Gone meanwhile (a backup read in): what was set up is a new rule.
            Some(id) if rules.change(&id, tint, when.clone()) => true,
            _ => {
                rules.add(tint, when);
                true
            }
        });
    }

    /// The keys to the sheet's place `to`, scrolled into view.
    fn rule_sheet_focus(&mut self, to: Stop, window: &mut Window, cx: &mut Context<Self>) {
        self.rule_tips_set((to == Stop::Search).then(Tips::default), cx);
        let Some(sheet) = &self.rule_sheet else {
            return;
        };
        window.focus(&sheet.focus(to, cx), cx);
        sheet.stops.reveal();
        cx.notify();
    }

    /// Tab (`by` 1) or Shift-Tab from `from`: the keys to the sheet's next place, round.
    fn rule_sheet_step(
        &mut self,
        from: Stop,
        by: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = &self.rule_sheet else {
            return;
        };
        let order = sheet.order(cx);
        let at = order.iter().position(|s| *s == from).unwrap_or(0) as isize;
        let to = order[(at + by).rem_euclid(order.len() as isize) as usize];
        crate::ui::set_keyboard_focus(true);
        self.rule_sheet_focus(to, window, cx);
    }

    /// Page Down (`by` 1) or Page Up: most of a sheet's height further.
    fn rule_sheet_page(&mut self, by: f32, cx: &mut Context<Self>) {
        let Some(sheet) = &self.rule_sheet else {
            return;
        };
        let scroll = &sheet.stops.scroll;
        let mut offset = scroll.offset();
        let page = scroll.bounds().size.height * 0.8;
        offset.y = (offset.y - page * by).clamp(-scroll.max_offset().y, px(0.));
        scroll.set_offset(offset);
        cx.notify();
    }

    /// An arrow on the choices or the colours: the one before or after picked. Past an end
    /// nothing moves.
    fn rule_sheet_arrow(&mut self, stop: Stop, by: isize, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.rule_sheet else {
            return;
        };
        crate::ui::set_keyboard_focus(true);
        let step = |at: usize, count: usize| at.saturating_add_signed(by).min(count - 1);
        match stop {
            Stop::Choice => sheet.picked = step(sheet.picked, sheet.choices.len()),
            Stop::Color => {
                let now = sheet.tint(same_rule(sheet.when(cx).as_ref()).as_ref());
                let at = Tint::ALL.iter().position(|tint| *tint == now).unwrap_or(0);
                sheet.tint = Some(Tint::ALL[step(at, Tint::ALL.len())]);
            }
            Stop::Mode => {
                sheet.stops.reveal();
                return self.rule_sheet_mode(by > 0, cx);
            }
            _ => {}
        }
        sheet.stops.reveal();
        cx.notify();
    }

    /// `el` as the sheet's place `stop`: Tab on it, and the arrows and Return where it is a
    /// choice. What has the focus is tracked apart: in a row of choices, the picked one.
    fn rule_sheet_keys(&self, el: Stateful<Div>, stop: Stop, cx: &Context<Self>) -> Stateful<Div> {
        let el = el
            .on_action(cx.listener(move |this, _: &RuleSheetNext, window, cx| {
                this.rule_sheet_step(stop, 1, window, cx)
            }))
            .on_action(cx.listener(move |this, _: &RuleSheetPrev, window, cx| {
                this.rule_sheet_step(stop, -1, window, cx)
            }));
        if !matches!(stop, Stop::Choice | Stop::Mode | Stop::Color) {
            return el.key_context("RuleSheetStop");
        }
        el.key_context("RuleSheetStop RuleSheetChoice")
            .on_action(cx.listener(move |this, _: &RuleSheetBefore, _, cx| {
                this.rule_sheet_arrow(stop, -1, cx)
            }))
            .on_action(cx.listener(move |this, _: &RuleSheetAfter, _, cx| {
                this.rule_sheet_arrow(stop, 1, cx)
            }))
            .on_action(cx.listener(|this, _: &RuleSheetSubmit, _, cx| this.submit_rule_sheet(cx)))
    }

    /// The choices of which mail, rows with a check on the one picked, as in a menu.
    fn rule_sheet_choices(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let count = sheet.choices.len();
        let rows: Vec<_> = sheet
            .choices
            .iter()
            .enumerate()
            .map(|(n, choice)| {
                let picked = n == sheet.picked;
                let words = match choice {
                    Choice::Address(address) => {
                        t!("color-rules-from-address", address = address.clone())
                    }
                    Choice::Domain(domain) => {
                        t!("color-rules-from-domain", domain = domain.clone())
                    }
                    Choice::Subject => t!("color-rules-with-subject"),
                };
                let to = if *choice == Choice::Subject {
                    Stop::Subject
                } else {
                    Stop::Choice
                };
                let stop = sheet.stops.get(Stop::Choice.id(), cx);
                rule_choice(t, ("rule-sheet-choice", n), words, (n, count), picked, stop).on_click(
                    cx.listener(move |this, _, window, cx| {
                        if let Some(sheet) = &mut this.rule_sheet {
                            sheet.picked = n;
                        }
                        this.rule_sheet_focus(to, window, cx);
                    }),
                )
            })
            .collect();
        div()
            .id("rule-sheet-choices")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("color-rules-which-a11y"))
            .map(|d| self.rule_sheet_keys(d, Stop::Choice, cx))
            .flex()
            .flex_col()
            .gap(dp(2.))
            // As wide as the subject's field under it, their words in line with its text.
            .p(dp(CHOICES_PAD))
            .rounded(dp(CHOICE_RADIUS + CHOICES_PAD))
            .border_1()
            .border_color(t.border)
            .children(rows)
            .into_any_element()
    }

    /// The eight colours, `now` picked.
    fn rule_sheet_colors(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        now: Tint,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let swatches: Vec<_> = Tint::ALL
            .into_iter()
            .enumerate()
            .map(|(n, tint)| {
                let picked = tint == now;
                let id = ("rule-sheet-color", n);
                super::space_menu::swatch_of(t, id, Some(t.tint_hue(tint)), picked)
                    .role(gpui::Role::RadioButton)
                    .labelled_tip(t.dark, tint_name(tint), "")
                    .aria_toggled(toggled(picked))
                    .aria_position_in_set(n + 1)
                    .aria_size_of_set(Tint::ALL.len())
                    .when(picked, |d| {
                        d.stop(sheet.stops.get(Stop::Color.id(), cx).pill(), t)
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(sheet) = &mut this.rule_sheet {
                            sheet.tint = Some(tint);
                        }
                        this.rule_sheet_focus(Stop::Color, window, cx);
                    }))
            })
            .collect();
        let row = div()
            .flex()
            .flex_wrap()
            .gap(dp(SWATCH_GAP))
            .children(swatches);
        div()
            .id("rule-sheet-colors")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("color-rules-color"))
            .map(|d| self.rule_sheet_keys(d, Stop::Color, cx))
            .flex()
            .flex_col()
            .items_start()
            .gap(dp(8.))
            .child(meta(t!("color-rules-color"), t.text3))
            .child(row)
            .into_any_element()
    }

    /// The sheet over the window: at its place, moved in from the window's edges, or in the
    /// middle. What the window has no room for scrolls. A click outside it cancels.
    pub(super) fn rule_sheet_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(sheet) = &self.rule_sheet else {
            return div().into_any_element();
        };
        let in_settings = sheet.in_settings;
        let quick = sheet.full.is_none();
        let when = sheet.when(cx);
        let same = same_rule(when.as_ref());
        let note = sheet
            .same_note(same.as_ref())
            .map(|words| rule_note("rule-sheet-note", words, t));
        let words = if sheet.full.is_some() {
            t!("color-rules-save")
        } else if same.is_some() {
            t!("color-rules-update")
        } else {
            t!("color-rules-add")
        };
        let blank = when.is_none();
        let submit = button(t, ButtonKind::Primary, &words, Some("↵"))
            .id("rule-sheet-submit")
            .a11y_button(words)
            .map(|d| self.rule_sheet_keys(d, Stop::Submit, cx))
            .stop(sheet.stops.get(Stop::Submit.id(), cx).round(9.), t)
            .press_soft()
            .when(blank, |d| d.opacity(0.4).cursor_default())
            .aria_disabled(blank)
            .on_click(cx.listener(|this, _, _, cx| this.submit_rule_sheet(cx)));
        // Beside it: the way to the full form, or out of it.
        let (stop, words) = match sheet.full {
            Some(_) => (Stop::Cancel, t!("app-cancel")),
            None => (Stop::More, t!("color-rules-more")),
        };
        let other = button(t, ButtonKind::Ghost, &words, None)
            .id(stop.id())
            .a11y_button(words)
            .map(|d| self.rule_sheet_keys(d, stop, cx))
            .stop(sheet.stops.get(stop.id(), cx).round(9.), t)
            .press_soft()
            .on_click(cx.listener(move |this, _, window, cx| match stop {
                Stop::More => this.rule_sheet_more(window, cx),
                _ => this.close_rule_sheet(cx),
            }))
            .into_any_element();
        let tint = sheet.tint(same.as_ref());
        let what: Vec<AnyElement> = match &sheet.full {
            Some(full) => vec![self.rule_form_view(t, sheet, full, cx)],
            None => {
                let field = sheet.by_subject().then(|| {
                    self.rule_sheet_input(t, sheet, Stop::Subject, &sheet.subject, 36., cx)
                });
                std::iter::once(self.rule_sheet_choices(t, sheet, cx))
                    .chain(field)
                    .collect()
            }
        };
        let modes = sheet
            .full
            .as_ref()
            .map(|full| self.rule_modes(t, sheet, full, cx));
        let close = crate::ui::icon_button(t, "x")
            .size(dp(28.))
            // Its glyph ends where the parts below do, and the title's row grows little.
            .my(dp(-3.))
            .mr(dp(-6.))
            .id(Stop::Close.id())
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, t!("accounts-close"), "esc")
            .map(|d| self.rule_sheet_keys(d, Stop::Close, cx))
            .stop(sheet.stops.get(Stop::Close.id(), cx), t)
            .press(t)
            .on_click(cx.listener(|this, _, _, cx| this.close_rule_sheet(cx)));
        let preview = sheet.full.as_ref().map(|full| rule_preview(t, full, tint));
        let parts = div()
            .id("rule-sheet-parts")
            .flex()
            .flex_col()
            .gap(dp(SHEET_GAP))
            .p(dp(SHEET_PAD))
            .min_h(dp(0.))
            .overflow_y_scroll()
            .track_scroll(&sheet.stops.scroll)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(dp(8.))
                    .child(title_text(&sheet.title(), 15., t.text))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(dp(10.))
                            .children(modes)
                            .child(close),
                    ),
            )
            .children(what.into_iter().map(|part| div().flex_none().child(part)))
            .children(note.map(|note| note.flex_none()))
            .child(
                div()
                    .flex_none()
                    .child(self.rule_sheet_colors(t, sheet, tint, cx)),
            )
            .children(preview.map(|preview| div().flex_none().child(preview)))
            .child(crate::ui::dialog_buttons(None, [other, submit.into_any_element()]).flex_none());
        let width = if sheet.full.is_some() {
            FULL_W
        } else {
            SHEET_W
        };
        // The room the window has; Settings' own is not known here, its middle keeps it in.
        let room = self
            .frame
            .filter(|_| !in_settings)
            .map(|f| (from_screen(f.size.width), from_screen(f.size.height)))
            .map(|(w, h)| (w - 2. * SHEET_MARGIN, h - 2. * SHEET_MARGIN));
        let panel = div()
            .id("rule-sheet")
            .debug_selector(|| "rule-sheet".into())
            .role(gpui::Role::Dialog)
            .aria_label(sheet.title())
            .key_context("RuleSheet")
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.dismiss_rule_sheet(cx)))
            .on_action(
                cx.listener(|this, _: &RuleSheetPageDown, _, cx| this.rule_sheet_page(1., cx)),
            )
            .on_action(
                cx.listener(|this, _: &RuleSheetPageUp, _, cx| this.rule_sheet_page(-1., cx)),
            )
            .w(dp(room.map_or(width, |(w, _)| width.min(w))))
            .max_w_full()
            .map(|d| match room {
                Some((_, h)) => d.max_h(dp(h)),
                None => d.max_h_full(),
            })
            .flex()
            .flex_col()
            .rounded(dp(SHEET_RADIUS))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.5 } else { 0.16 }),
                14.,
                36.,
                -6.,
            )])
            .own_press()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.rule_tips_close(cx);
                    cx.stop_propagation();
                }),
            )
            .child(parts);
        div()
            .id("rule-sheet-outside")
            .absolute()
            .inset_0()
            .when(in_settings, |d| d.bg(t.scrim))
            .occlude()
            // Esc cancels, in Settings too (the main window's Cancel does there).
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    this.dismiss_rule_sheet(cx);
                    cx.stop_propagation();
                }
            }))
            // Of the full form only the list of what to type: a stray click would lose what
            // was typed.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if quick {
                        this.close_rule_sheet(cx);
                    } else {
                        this.rule_tips_close(cx);
                    }
                }),
            )
            .map(|d| match sheet.at {
                Some((x, y)) => d.child(
                    gpui::anchored()
                        .position(gpui::point(to_screen(x), to_screen(y)))
                        .snap_to_window_with_margin(to_screen(SHEET_MARGIN))
                        .child(panel),
                ),
                None => d
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(dp(SHEET_MARGIN))
                    .child(panel),
            })
            .children(self.rule_list_view(t, sheet, cx))
            .children(self.rule_tips_view(t, sheet, cx))
            .into_any_element()
    }

    /// The text field `input` as the sheet's place `stop`, `height` tall.
    fn rule_sheet_input(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        stop: Stop,
        input: &Entity<TextInput>,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focus = sheet.focus(stop, cx);
        let radius = if height < 36. { 8. } else { 10. };
        div()
            // Tab in the field goes on through the sheet, in either window.
            .capture_action(cx.listener(move |this, _: &crate::input::Tab, window, cx| {
                cx.stop_propagation();
                this.rule_sheet_step(stop, 1, window, cx);
            }))
            .capture_action(
                cx.listener(move |this, _: &crate::input::BackTab, window, cx| {
                    cx.stop_propagation();
                    this.rule_sheet_step(stop, -1, window, cx);
                }),
            )
            .h(dp(height))
            .flex()
            .flex_none()
            .items_center()
            .px(dp(12.))
            .rounded(dp(radius))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            // Beside fields with a list, in their size.
            .when(height < 36., |d| d.text_size(dp(12.5)))
            .relative()
            .child(div().w_full().child(input.clone()))
            .child(sheet.stops.reveal_for(&focus, radius, t))
            .into_any_element()
    }
}

/// A blank condition on `field`.
fn blank(field: Field) -> Condition {
    let is = true;
    match field {
        Field::Domain => Condition::Domain {
            is,
            domain: String::new(),
        },
        Field::Sender => Condition::Sender {
            is,
            address: String::new(),
        },
        Field::Subject => Condition::Subject {
            has: is,
            text: String::new(),
        },
        Field::Label => Condition::Label {
            is,
            name: String::new(),
        },
        Field::Attachment => Condition::Attachment { has: is },
        Field::Status => Condition::Unread { is },
    }
}

/// Return in one of the full form's text fields saves, and a change to it is a change of the
/// match.
fn rule_input_events(input: &Entity<TextInput>, cx: &mut Context<Nimbra>) -> gpui::Subscription {
    cx.subscribe(input, |this, _, event: &InputEvent, cx| match event {
        InputEvent::Enter => this.submit_rule_sheet(cx),
        InputEvent::Changed => this.rule_match_changed(cx),
        _ => {}
    })
}

/// Something the sheet says about the rule as it is set up, told to a screen reader as it
/// changes.
fn rule_note(id: impl Into<gpui::ElementId>, words: SharedString, t: &Theme) -> Stateful<Div> {
    meta(words.clone(), t.text2)
        .id(id)
        .role(gpui::Role::Status)
        .aria_label(words)
        .aria_live(gpui::Live::Polite)
}

/// The same for what keeps the rule from being saved, in the colour of an error. No alert: it
/// comes and goes while typing.
pub(super) fn rule_error(
    id: impl Into<gpui::ElementId>,
    words: SharedString,
    t: &Theme,
) -> Stateful<Div> {
    rule_note(id, words, t).text_color(t.error)
}

/// One of a few choices, `(place, count)` among them: a row with a check on the picked one,
/// which has the keys (`stop`).
fn rule_choice(
    t: &Theme,
    id: (&'static str, usize),
    words: SharedString,
    (place, count): (usize, usize),
    picked: bool,
    stop: super::settings_keys::Stop,
) -> Stateful<Div> {
    let hover = t.hover;
    div()
        .id(id)
        .role(gpui::Role::RadioButton)
        .aria_label(words.clone())
        .aria_toggled(toggled(picked))
        .aria_position_in_set(place + 1)
        .aria_size_of_set(count)
        .when(picked, |d| d.stop(stop.round(CHOICE_RADIUS), t).bg(t.hover))
        .flex()
        .items_center()
        .gap(dp(10.))
        .min_h(dp(32.))
        .px(dp(CHOICE_PAD))
        .py(dp(6.))
        .rounded(dp(CHOICE_RADIUS))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .press(t)
        // A long address goes on to the next line: whose it is has to be seen whole.
        .child(div().flex_1().min_w(dp(0.)).child(words))
        // The check's room is kept, so that picking one moves no words.
        .child(
            div()
                .flex_none()
                .size(dp(14.))
                .when(picked, |d| d.child(icon("done", 14., t.violet))),
        )
}

fn toggled(on: bool) -> gpui::Toggled {
    if on {
        gpui::Toggled::True
    } else {
        gpui::Toggled::False
    }
}

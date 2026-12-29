//! Settings › Appearance › Color rules, a page of its own: the rules in order, the one that wins on top, each
//! with its colour and what it matches in words. A rule is opened in the full form
//! (`color_rule_sheet.rs`, drawn over this window), switched on or off, moved (dragged, or
//! from its menu) and deleted. The rules can change while the page is open, so everything
//! here goes by a rule's id.

use super::super::color_rule_sheet::Start;
use super::super::row_tints::tint_name;
use super::*;
use crate::color_rules::{ColorRules, Condition, Rule, Tint, When};
use crate::color_rules_kept;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The list the rules reorder in.
const LIST: &str = "settings-color-rules";
/// The menu's width, and the least room between it and the window's edges.
const MENU_W: f32 = 180.;
const MENU_EDGE: f32 = 8.;
/// The most lines a rule's words take; the rest is cut short.
const WORD_LINES: usize = 3;
/// The most of a rule's words the question before it is deleted has: about as many lines.
const QUESTION_CHARS: usize = 160;

/// What the page holds besides the rules.
#[derive(Default)]
pub(super) struct Pane {
    /// Its page is open, from its row on Appearance.
    page: bool,
    menu: Option<Menu>,
    /// Where each rule's menu button was last drawn, by the rule's id.
    buttons: RefCell<HashMap<String, Rc<Cell<gpui::Bounds<gpui::Pixels>>>>>,
    /// The rule asking to be deleted, in a dialog.
    deleting: Option<String>,
    /// While the form is open in this window: the rule it was opened from, or New rule.
    opened_from: Option<Option<String>>,
}

impl Pane {
    /// A question is open, in a dialog.
    pub(super) fn asks(&self) -> bool {
        self.deleting.is_some()
    }
}

/// A rule's open menu.
struct Menu {
    /// The rule.
    id: String,
    /// The item the keys are on.
    at: Item,
    focus: FocusHandle,
}

/// What a rule's menu offers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Up,
    Down,
    Delete,
}

impl Item {
    /// Those for the rule `id`, in order: a move only where there is a place to go. None for
    /// a rule that is gone.
    fn all(rules: &ColorRules, id: &str) -> Vec<Item> {
        let Some(at) = place(rules, id) else {
            return Vec::new();
        };
        let up = (at > 0).then_some(Item::Up);
        let down = (at + 1 < rules.rules.len()).then_some(Item::Down);
        up.into_iter().chain(down).chain([Item::Delete]).collect()
    }

    /// Its element's id, icon, words and the icon's colour.
    fn look(self, t: &Theme) -> (&'static str, &'static str, SharedString, Hsla) {
        match self {
            Item::Up => ("color-rule-up", "up", t!("actions-menu-move-up"), t.text2),
            Item::Down => (
                "color-rule-down",
                "down",
                t!("actions-menu-move-down"),
                t.text2,
            ),
            Item::Delete => (
                "color-rule-delete",
                "trash",
                t!("color-rules-delete"),
                t.rose,
            ),
        }
    }
}

/// A control of a rule's row.
#[derive(Clone, Copy)]
enum Part {
    Grip,
    Edit,
    Switch,
    More,
}

impl Part {
    /// Its stop on the rule `id`: the rule's wherever it is moved to.
    fn stop(self, id: &str) -> gpui::ElementId {
        let part = match self {
            Part::Grip => "grip",
            Part::Edit => "edit",
            Part::Switch => "switch",
            Part::More => "more",
        };
        SharedString::from(format!("color-rule-{part}-{id}")).into()
    }
}

/// New rule's stop.
const NEW: &str = "color-rule-new";
/// The stop of the row on Appearance that opens the page.
const ROW: &str = "color-rules";

/// A rule being dragged to another place, and what follows the pointer meanwhile: its row.
#[derive(Clone)]
struct DraggedRule {
    id: String,
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedRule {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        size: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        lifted_row(&self.look, size, pose.lift, self.dark)
    }

    fn scales(&self) -> bool {
        false
    }
}

/// The place of the rule `id`.
fn place(rules: &ColorRules, id: &str) -> Option<usize> {
    rules.rules.iter().position(|rule| rule.id == id)
}

/// What a rule matches, in words: its conditions as a sentence, or its search text.
fn in_words(when: &When) -> SharedString {
    let conditions = match when {
        When::Search(text) => return text.clone().into(),
        When::All(conditions) => conditions,
    };
    let mut words: Vec<_> = conditions
        .iter()
        .enumerate()
        .map(|(n, condition)| condition_words(condition, n == 0))
        .collect();
    let last = words.pop().unwrap_or_default();
    if words.is_empty() {
        return last;
    }
    let rest = words.join(&*t!("color-rules-words-separator"));
    t!("color-rules-words-list", rest = rest, last = last)
}

/// One condition in words. `first`: the sentence starts with it.
fn condition_words(condition: &Condition, first: bool) -> SharedString {
    let place = if first { "first" } else { "later" };
    match condition {
        Condition::Domain { is, domain } => {
            let domain = domain.clone();
            if *is {
                t!("color-rules-words-domain", place = place, domain = domain)
            } else {
                t!(
                    "color-rules-words-domain-not",
                    place = place,
                    domain = domain
                )
            }
        }
        Condition::Sender { is, address } => {
            let address = address.clone();
            if *is {
                t!("color-rules-words-sender", place = place, address = address)
            } else {
                t!(
                    "color-rules-words-sender-not",
                    place = place,
                    address = address
                )
            }
        }
        Condition::Subject { has, text } => {
            let text = text.clone();
            if *has {
                t!("color-rules-words-subject", place = place, text = text)
            } else {
                t!("color-rules-words-subject-not", place = place, text = text)
            }
        }
        Condition::Label { is, name } => {
            let label = name.clone();
            if *is {
                t!("color-rules-words-label", place = place, label = label)
            } else {
                t!("color-rules-words-label-not", place = place, label = label)
            }
        }
        Condition::Attachment { has: true } => t!("color-rules-words-attachment", place = place),
        Condition::Attachment { has: false } => {
            t!("color-rules-words-attachment-not", place = place)
        }
        Condition::Unread { is: true } => t!("color-rules-words-unread", place = place),
        Condition::Unread { is: false } => t!("color-rules-words-read", place = place),
    }
}

/// How a rule's row looks, for the row and its card while it is dragged.
#[derive(Clone)]
struct Face {
    words: SharedString,
    by_search: bool,
    tint: Tint,
    on: bool,
    /// There are others to move it past.
    several: bool,
}

impl Face {
    fn of(rule: &Rule, several: bool) -> Self {
        Self {
            words: in_words(&rule.when),
            by_search: matches!(rule.when, When::Search(_)),
            tint: rule.tint,
            on: rule.on,
            several,
        }
    }

    /// The row: a `grip` where there are others to move it past, the colour and the words
    /// with the colour's name under them, then `controls`, which go under the words where
    /// there is no room beside them.
    fn row(&self, t: &Theme, grip: Option<AnyElement>, controls: [AnyElement; 3]) -> Div {
        let words = div()
            .w_full()
            .line_clamp(WORD_LINES)
            .text_ellipsis()
            .text_color(if self.on { t.text } else { t.text3 })
            .when(self.by_search, |d| d.font_family(crate::theme::MONO))
            .child(self.words.clone());
        // Some colours are close to each other to some eyes.
        let color = t!(
            "color-rules-row-a11y",
            color = tint_name(self.tint).to_string()
        );
        let words = div()
            .flex_1()
            .min_w(dp(0.))
            .flex()
            .flex_col()
            .gap(dp(2.))
            .child(words)
            .child(meta(color, t.text3));
        let swatch = div()
            .flex_none()
            .size(dp(14.))
            .rounded_full()
            .bg(t.tint_hue(self.tint));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(dp(16.))
            .gap_y(dp(8.))
            .min_h(dp(48.))
            .pl(dp(12.))
            .pr(dp(16.))
            .py(dp(9.))
            .child(
                div()
                    .flex()
                    .flex_grow(1.)
                    .flex_basis(dp(ROW_TEXT_MIN))
                    .min_w(dp(0.))
                    .items_center()
                    .gap(dp(12.))
                    .children(grip)
                    .child(swatch)
                    .child(words),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .ml_auto()
                    .gap(dp(10.))
                    .children(controls),
            )
    }

    /// The row with its controls still.
    fn still(&self, t: &Theme) -> Div {
        let edit = button(t, ButtonKind::Secondary, &t!("color-rules-edit"), None);
        let controls = [
            edit.into_any_element(),
            still_switch(t, self.on).into_any_element(),
            crate::ui::icon_button(t, "more").into_any_element(),
        ];
        let grip = self.several.then(|| Self::grip(t).into_any_element());
        self.row(t, grip, controls)
    }

    /// What says the row can be moved, as on an account's.
    fn grip(t: &Theme) -> Div {
        div()
            .flex_none()
            .p(dp(4.))
            .m(dp(-4.))
            .rounded(dp(6.))
            .child(icon("grip", 16., t.text3))
    }
}

impl SettingsWindow {
    /// Appearance's row that opens the page, how many rules there are as its value. `None`
    /// before the saved ones are read.
    pub(super) fn color_rules_row(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let setting = setting!(
            Appearance,
            "color-rules",
            "settings-color-rules",
            "color-rules-empty",
            keywords = [
                "rules",
                "highlight",
                "tint",
                "background",
                "sender",
                "domain"
            ],
            available = |_| color_rules_kept::read(|_| ()).is_some()
        );
        let count = color_rules_kept::read(|kept| kept.rules.len())?;
        let shown = (count > 0).then(|| count.to_string());
        let hover = t.hover;
        let row = div()
            .id(ROW)
            .role(Role::Button)
            .spoken(setting.label(), setting.detail())
            .when_some(shown.clone(), |d, shown| d.aria_value(shown))
            .stop(self.stops.get(ROW, cx), t)
            .rounded(dp(14.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .child(row(
                t,
                &setting.label(),
                &setting.detail(),
                div()
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .text_color(t.text3)
                    .children(shown)
                    .child(icon("next", 14., t.text3)),
            ))
            .on_click(cx.listener(|this, _, _, cx| this.open_color_rules(cx)));
        Some(group(t, None, vec![row.into_any_element()]))
    }

    /// The page, the keys on its way back.
    pub(super) fn open_color_rules(&mut self, cx: &mut Context<Self>) {
        self.color_rules.page = true;
        self.focus_on_page("settings-back", cx);
    }

    /// Whether the page is what Settings shows.
    pub(super) fn on_color_rules(&self) -> bool {
        self.tab == Tab::Appearance
            && self.color_rules.page
            && color_rules_kept::read(|_| ()).is_some()
    }

    /// Back from the page, the keys on the row it was opened from; whether it was open.
    pub(super) fn close_color_rules(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.on_color_rules();
        self.color_rules.page = false;
        if open {
            self.focus_on_page(ROW, cx);
        }
        open
    }

    /// The keys to the control `stop`, scrolled into view. Return may be what moved them
    /// there, and still be down.
    fn focus_on_page(&mut self, stop: impl Into<gpui::ElementId>, cx: &mut Context<Self>) {
        let target = self.stops.handle(stop.into(), cx);
        self.stops.reveal();
        self.held_target = Some(target.clone());
        self.pending_focus = Some(target);
        cx.notify();
    }

    /// The page: the rules, or what they are for while there are none, and New rule.
    pub(super) fn color_rules_page(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(rules) = color_rules_kept::read(|kept| kept.rules.clone()) else {
            return Vec::new();
        };
        self.color_rules
            .buttons
            .borrow_mut()
            .retain(|id, _| rules.iter().any(|rule| rule.id == *id));
        let count = rules.len();
        let words = if count == 0 {
            t!("color-rules-empty")
        } else {
            t!("color-rules-order")
        };
        let note = spoken_text("color-rules-note", words.clone(), meta(words, t.text3)).px(dp(4.));
        let rows: Vec<_> = rules
            .iter()
            .enumerate()
            .map(|(i, rule)| self.color_rule_row(t, (i, count), rule, cx))
            .collect();
        let list = (count > 0).then(|| {
            div()
                .id("color-rules-list")
                .role(Role::List)
                .aria_label(t!("settings-color-rules"))
                .child(group_divided(t, None, rows))
        });
        let new = button(t, ButtonKind::Secondary, &t!("color-rules-new"), None)
            .id(NEW)
            .a11y_button(t!("color-rules-new"))
            .stop(self.stops.get(NEW, cx).round(9.), t)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| this.open_rule_sheet_here(None, cx)));
        let content = div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(note)
            .children(list)
            .child(div().flex().child(new));
        vec![content.into_any_element()]
    }

    /// The rule at place `i` of `count`. Dragged, it lifts and the rows between slide aside.
    fn color_rule_row(
        &self,
        t: &Theme,
        (i, count): (usize, usize),
        rule: &Rule,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let face = Face::of(rule, count > 1);
        let words = face.words.clone();
        let grip = face.several.then(|| {
            let stop = Part::Grip.stop(&rule.id);
            let (up, down) = (rule.id.clone(), rule.id.clone());
            Face::grip(t)
                .id(stop.clone())
                .role(Role::Button)
                .aria_description(words.clone())
                .stop(self.stops.get(stop, cx).round(6.), t)
                .key_context("SettingsGrip")
                .on_action(
                    cx.listener(move |this, _: &MoveUp, _, cx| this.move_color_rule(&up, -1, cx)),
                )
                .on_action(
                    cx.listener(move |this, _: &MoveDown, _, cx| {
                        this.move_color_rule(&down, 1, cx)
                    }),
                )
                .cursor(gpui::CursorStyle::OpenHand)
                .labelled_tip(t.dark, t!("settings-drag-to-reorder"), "")
                .into_any_element()
        });
        let edit = {
            let (stop, id) = (Part::Edit.stop(&rule.id), rule.id.clone());
            button(t, ButtonKind::Secondary, &t!("color-rules-edit"), None)
                .id(stop.clone())
                .a11y_button(t!("color-rules-edit"))
                .aria_description(words.clone())
                .stop(self.stops.get(stop, cx).round(9.), t)
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_rule_sheet_here(Some(id.clone()), cx)
                }))
        };
        let flip = {
            let (stop, id, on) = (Part::Switch.stop(&rule.id), rule.id.clone(), rule.on);
            switch(t, stop.clone(), on)
                .aria_label(words.clone())
                .stop(self.stops.get(stop, cx).round(10.5), t)
                .on_click(cx.listener(move |_, _, _, cx| {
                    color_rules_kept::change(|rules| rules.set_on(&id, !on));
                    cx.notify();
                }))
        };
        let more = {
            let (stop, id) = (Part::More.stop(&rule.id), rule.id.clone());
            let open = self
                .color_rules
                .menu
                .as_ref()
                .is_some_and(|m| m.id == rule.id);
            let at = {
                let mut buttons = self.color_rules.buttons.borrow_mut();
                buttons.entry(rule.id.clone()).or_default().clone()
            };
            crate::ui::icon_button(t, "more")
                .id(stop.clone())
                .role(Role::Button)
                .labelled_tip(t.dark, t!("reading-more-actions"), "")
                .aria_description(words.clone())
                .aria_expanded(open)
                .stop(self.stops.get(stop, cx), t)
                .when(open, |d| d.bg(t.hover))
                .child(
                    gpui::canvas(move |bounds, _, _| at.set(bounds), |_, _, _, _| {})
                        .absolute()
                        .inset_0(),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.open_color_rule_menu(&id, cx)))
        };
        let look: crate::glide::Look = {
            let (face, dark) = (face.clone(), t.dark);
            Rc::new(move || face.still(&Theme::of(dark)).into_any_element())
        };
        let dragged = DraggedRule {
            id: rule.id.clone(),
            look,
            dark: t.dark,
        };
        let controls = [
            edit.into_any_element(),
            flip.into_any_element(),
            more.into_any_element(),
        ];
        let row = face
            .row(t, grip, controls)
            .id(("color-rule", i))
            .role(Role::ListItem)
            .aria_label(words)
            .aria_description(t!(
                "color-rules-row-a11y",
                color = tint_name(rule.tint).to_string()
            ))
            .aria_position_in_set(i + 1)
            .aria_size_of_set(count);
        let key = crate::glide::key_of(&rule.id);
        let row = divided(t, crate::glide::lined(LIST, key, i), row);
        let onto = rule.id.clone();
        crate::glide::slot::<DraggedRule>(LIST, key, row)
            .debug_selector(move || format!("color-rule-{i}"))
            .when(count > 1, |d| {
                d.on_drag(dragged, move |dragged, grab, window, cx| {
                    crate::glide::start_in(LIST, key, true, dragged, grab, window, cx)
                })
            })
            .on_drop(cx.listener(move |_, dragged: &DraggedRule, _, cx| {
                crate::glide::landed();
                put_rule(&dragged.id, |rules, _| place(rules, &onto));
                cx.notify();
            }))
            .into_any_element()
    }

    /// ↑ or ↓ on a rule's grip: a place up or down, the grip keeping the keys.
    fn move_color_rule(&mut self, id: &str, by: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        put_rule(id, |_, at| at.checked_add_signed(by));
        self.stops.reveal();
        cx.notify();
    }

    /// The full form over this window, for the rule `editing` or a new one, the keys in it.
    fn open_rule_sheet_here(&mut self, editing: Option<String>, cx: &mut Context<Self>) {
        let start = editing.clone().map_or(Start::New, Start::Edit);
        let focus = self
            .owner
            .update(cx, |n, cx| n.open_rule_sheet(start, true, cx));
        if let Some(focus) = focus {
            self.pending_focus = Some(focus);
            self.color_rules.opened_from = Some(editing);
        }
        cx.notify();
    }

    /// The form, while it is open in this window.
    pub(super) fn rule_sheet_view(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.owner
            .read(cx)
            .rule_sheet_in_settings()
            .then(|| self.owner.update(cx, |n, cx| n.rule_sheet_view(t, cx)))
    }

    /// The form or a rule's menu is over the page: the window's own keys wait.
    pub(super) fn over_color_rules(&self, cx: &App) -> bool {
        self.color_rules.menu.is_some() || self.owner.read(cx).rule_sheet_in_settings()
    }

    /// Closes the form or the menu; whether one was open.
    pub(super) fn close_over_color_rules(&mut self, cx: &mut Context<Self>) -> bool {
        if self.owner.read(cx).rule_sheet_in_settings() {
            self.owner.update(cx, |n, cx| n.dismiss_rule_sheet(cx));
            return true;
        }
        self.close_color_rule_menu(cx)
    }

    /// Before a frame: what was open for a rule that is gone closes, and once the form has
    /// closed, the control it was opened from has the keys again.
    pub(super) fn follow_color_rules(&mut self, cx: &mut Context<Self>) {
        let gone =
            |id: &str| color_rules_kept::read(|rules| place(rules, id).is_none()).unwrap_or(true);
        let pane = &mut self.color_rules;
        let menu = pane.menu.take_if(|menu| gone(&menu.id)).is_some();
        let asked = pane.deleting.take_if(|id| gone(id)).is_some();
        if asked {
            self.dialog_return = None;
        }
        if menu || asked {
            self.focus_color_rule(None, cx);
        }
        if !self.owner.read(cx).rule_sheet_in_settings()
            && let Some(from) = self.color_rules.opened_from.take()
        {
            let from = from.filter(|id| !gone(id));
            self.focus_color_rule(from.as_deref().map(|id| (Part::Edit, id)), cx);
        }
    }

    /// A section shows in the page's place: the menu and the question close too, the keys on
    /// the section.
    pub(super) fn leave_color_rules(&mut self, cx: &mut Context<Self>) {
        self.color_rules.page = false;
        let menu = self.color_rules.menu.take().is_some();
        let asked = self.color_rules.deleting.take().is_some();
        if asked {
            self.dialog_return = None;
        }
        if menu || asked {
            self.focus_color_rule(None, cx);
        }
    }

    /// The keys to a control of a rule, or to New rule. Where the page shows neither: to the
    /// sections, or the way back to them in a window too narrow for both.
    fn focus_color_rule(&mut self, to: Option<(Part, &str)>, cx: &mut Context<Self>) {
        let shown = self.on_color_rules();
        let target = if !shown && (!self.single || self.listing) {
            self.sidebar_focus.clone()
        } else {
            self.stops.reveal();
            let stop = match to {
                _ if !shown => "settings-back".into(),
                Some((part, id)) => part.stop(id),
                None => NEW.into(),
            };
            self.stops.handle(stop, cx)
        };
        // Return may be what closed the menu, the question or the form, and still be down.
        self.held_target = Some(target.clone());
        self.pending_focus = Some(target);
        cx.notify();
    }

    fn open_color_rule_menu(&mut self, id: &str, cx: &mut Context<Self>) {
        let items = color_rules_kept::read(|rules| Item::all(rules, id)).unwrap_or_default();
        let Some(at) = items.first() else { return };
        let focus = cx.focus_handle();
        self.pending_focus = Some(focus.clone());
        self.color_rules.menu = Some(Menu {
            id: id.to_string(),
            at: *at,
            focus,
        });
        cx.notify();
    }

    /// Closes the menu, the keys back on its button; whether it was open.
    fn close_color_rule_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.color_rules.menu.take() else {
            return false;
        };
        self.focus_color_rule(Some((Part::More, &menu.id)), cx);
        true
    }

    /// ↑ or ↓ in the menu, round its ends.
    fn color_rule_menu_step(&mut self, by: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        if let Some(menu) = &mut self.color_rules.menu {
            let items = color_rules_kept::read(|rules| Item::all(rules, &menu.id));
            let items = items.unwrap_or_default();
            // On one that has gone (it is the first now): from the top.
            let to = items.iter().position(|item| *item == menu.at);
            let to = to.map_or(0, |at| {
                (at as isize + by).rem_euclid(items.len() as isize) as usize
            });
            menu.at = items.get(to).copied().unwrap_or(menu.at);
            cx.notify();
        }
    }

    /// Does what `item` says to the menu's rule.
    fn choose_color_rule_item(&mut self, item: Item, cx: &mut Context<Self>) {
        let Some(id) = self.color_rules.menu.as_ref().map(|menu| menu.id.clone()) else {
            return;
        };
        self.close_color_rule_menu(cx);
        match item {
            Item::Up => {
                put_rule(&id, |_, at| at.checked_sub(1));
            }
            Item::Down => {
                put_rule(&id, |_, at| Some(at + 1));
            }
            Item::Delete => {
                // Asked first, as for a Space or a signature.
                self.dialog_return = self.pending_focus.replace(self.dialog_focus.clone());
                self.color_rules.deleting = Some(id);
            }
        }
    }

    /// The open menu, under its button or over it, inside the window. A click beside it
    /// closes it.
    pub(super) fn color_rule_menu(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.color_rules.menu.as_ref()?;
        let items = color_rules_kept::read(|rules| Item::all(rules, &menu.id))?;
        let button = self
            .color_rules
            .buttons
            .borrow()
            .get(&menu.id)
            .map(|at| at.get())
            .unwrap_or_default();
        let hover = t.hover;
        let lit = crate::ui::keyboard_focus();
        let count = items.len();
        let rows: Vec<_> = items
            .into_iter()
            .enumerate()
            .map(|(n, item)| {
                let (id, glyph, words, ink) = item.look(t);
                let at = menu.at == item;
                div()
                    .id(id)
                    .role(Role::MenuItem)
                    .aria_label(words.clone())
                    .aria_position_in_set(n + 1)
                    .aria_size_of_set(count)
                    .when(at, |d| d.aria_active_descendant())
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(10.))
                    .px(dp(10.))
                    .py(dp(7.))
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .when(at && lit, |d| d.bg(hover))
                    .press(t)
                    .child(icon(glyph, 16., ink))
                    .child(div().flex_1().min_w(dp(0.)).child(words))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.choose_color_rule_item(item, cx)),
                    )
            })
            .collect();
        let card = div()
            .id("color-rule-menu")
            .debug_selector(|| "color-rule-menu".into())
            .role(Role::Menu)
            .aria_label(t!("reading-more-actions"))
            // The keys of Settings' lists.
            .key_context("SettingsList")
            .track_focus(&menu.focus)
            .on_action(cx.listener(|this, _: &ListUp, _, cx| this.color_rule_menu_step(-1, cx)))
            .on_action(cx.listener(|this, _: &ListDown, _, cx| this.color_rule_menu_step(1, cx)))
            .on_action(cx.listener(|this, _: &ListChoose, _, cx| {
                if let Some(at) = this.color_rules.menu.as_ref().map(|menu| menu.at) {
                    this.choose_color_rule_item(at, cx);
                }
            }))
            // Tab closes it and goes on from its button.
            .on_action(cx.listener(|this, _: &FocusNext, window, cx| {
                this.tab_from_color_rule_menu(false, window, cx)
            }))
            .on_action(cx.listener(|this, _: &FocusPrev, window, cx| {
                this.tab_from_color_rule_menu(true, window, cx)
            }))
            .w(dp(MENU_W))
            .flex()
            .flex_col()
            .p(dp(6.))
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(t.shadow, 14., 36., -6.)])
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(rows);
        let gap = gpui::point(px(0.), to_screen(4.));
        Some(
            div()
                .id("color-rule-menu-outside")
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.close_color_rule_menu(cx);
                    }),
                )
                .child(
                    gpui::anchored()
                        .anchor(gpui::Anchor::TopRight)
                        .position(gpui::point(button.right(), button.bottom()) + gap)
                        .snap_to_window_with_margin(to_screen(MENU_EDGE))
                        .child(card),
                )
                .into_any_element(),
        )
    }

    fn tab_from_color_rule_menu(
        &mut self,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.close_color_rule_menu(cx)
            && let Some(button) = self.pending_focus.take()
        {
            window.focus(&button, cx);
            self.tab_on(back, window, cx);
        }
    }

    fn cancel_delete_color_rule(&mut self, cx: &mut Context<Self>) {
        self.color_rules.deleting = None;
        self.dialog_closed();
        // Return on Cancel may still be down, as in `focus_color_rule`.
        self.held_target = self.pending_focus.clone();
        cx.notify();
    }

    /// Deletes the rule asked about. The keys go to the one now in its place, the last, or
    /// New rule.
    fn confirm_delete_color_rule(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.color_rules.deleting.take() else {
            return;
        };
        self.dialog_return = None;
        let mut next = None;
        color_rules_kept::change(|rules| {
            let Some(at) = place(rules, &id) else {
                return false;
            };
            let removed = rules.remove(&id);
            let rule = rules.rules.get(at).or(rules.rules.last());
            next = rule.map(|rule| rule.id.clone());
            removed
        });
        self.focus_color_rule(next.as_deref().map(|id| (Part::More, id)), cx);
    }

    /// The dialog asking whether to delete a rule.
    pub(super) fn color_rule_delete_dialog(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = self.color_rules.deleting.as_ref()?;
        let words = color_rules_kept::read(|rules| {
            let rule = rules.rules.iter().find(|rule| rule.id == *id)?;
            Some(in_words(&rule.when))
        })??;
        let question = Question {
            id: "delete-color-rule",
            title: t!("color-rules-delete-title"),
            detail: Some(cut_short(words)),
            warnings: Vec::new(),
            confirm: t!("color-rules-delete-confirm"),
            on_cancel: Self::cancel_delete_color_rule,
            on_confirm: Self::confirm_delete_color_rule,
        };
        let dialog = div()
            .absolute()
            .inset_0()
            // Return still held from the menu that asked is no answer, nor a press of a button.
            .capture_key_down(|event, window, cx| {
                if event.is_held && event.keystroke.key == "enter" {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .child(self.question_dialog(t, question, cx));
        Some(dialog.into_any_element())
    }
}

/// A rule's words as the question before it is deleted has them: the start of very long ones.
fn cut_short(words: SharedString) -> SharedString {
    match words.char_indices().nth(QUESTION_CHARS) {
        Some((end, _)) => format!("{}…", words[..end].trim_end()).into(),
        None => words,
    }
}

/// Moves the rule `id` to the place `to` finds among the rules as they are now, given the one
/// it has.
fn put_rule(id: &str, to: impl FnOnce(&ColorRules, usize) -> Option<usize>) -> bool {
    color_rules_kept::change(|rules| {
        let Some(at) = place(rules, id) else {
            return false;
        };
        match to(rules, at).filter(|to| *to != at && *to < rules.rules.len()) {
            Some(to) => rules.move_to(id, to),
            None => false,
        }
    })
}

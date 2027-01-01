//! Settings › Shortcuts › Quick actions: the list of them (their order, New, Edit, Delete)
//! and the page one is made and changed on. What they are is in `quick_actions.rs`.

use super::*;
use crate::quick_actions::{self, Places, QuickAction, Remind, Then};
use crate::shortcuts::{self, Taken};

/// What a key is typed for (`Record`), when it is the quick action's on the page.
pub(super) const KEY: &str = "quick-action";

/// The quick action on the page, not saved yet.
pub(super) struct Draft {
    pub(super) action: QuickAction,
    /// Its key was typed or taken away here. Else the one it has when it is saved stays: the
    /// command palette can give it another meanwhile.
    key_set: bool,
    new: bool,
    pub(super) name: Entity<TextInput>,
    /// Why the key typed can't be one.
    pub(super) refused: Option<SharedString>,
    /// The folder attachments are saved to is not there now (`look_for_save_folder`).
    save_gone: bool,
    /// The system's folder window did not open, and why.
    save_note: Option<SharedString>,
    _name_events: gpui::Subscription,
}

/// A quick action being dragged to another place in the list.
#[derive(Clone)]
struct DraggedQuick {
    id: String,
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedQuick {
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

/// Names in a sentence: two at most, then how many more.
pub(in crate::app) fn names_line(all: &[SharedString]) -> String {
    match all {
        [] => String::new(),
        [one] => one.to_string(),
        [one, two] => t!("settings-shortcuts-two", one = one, two = two).to_string(),
        [one, two, rest @ ..] => t!(
            "settings-shortcuts-more",
            one = one,
            two = two,
            n = rest.len()
        )
        .to_string(),
    }
}

/// The folders or tags in `names`, and `kept` too when it is not one of them now.
fn with_kept(names: &[(String, String)], kept: Option<&String>) -> Vec<String> {
    let mut all: Vec<String> = names.iter().map(|(name, _)| name.clone()).collect();
    if let Some(kept) = kept.filter(|k| !k.is_empty() && !all.contains(k)) {
        all.insert(0, kept.clone());
    }
    all
}

impl SettingsWindow {
    /// The list, in a card: what they are with New, then one row each. While searching,
    /// only those whose name `found` takes, and none is no card.
    pub(super) fn quick_group(
        &self,
        t: &Theme,
        searching: bool,
        found: impl Fn(&str) -> bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let title = setting!(
            Shortcuts,
            "quick-new",
            "settings-quick-actions",
            "settings-quick-actions-detail",
            keywords = [
                "macro",
                "steps",
                "several",
                "automation",
                "rule",
                "label",
                "folder"
            ]
        );
        let actions = quick_actions::current();
        let count = actions.len();
        let mut rows: Vec<AnyElement> = Vec::new();
        if !searching {
            rows.push(row(
                t,
                &title.label(),
                &title.detail(),
                button(t, ButtonKind::Secondary, &t!("quick-new"), None)
                    .id("quick-new")
                    .a11y_button(t!("quick-new"))
                    .in_row(&title.label(), &title.detail())
                    .stop(self.stops.get("quick-new", cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| this.open_quick(None, cx))),
            ));
        }
        for (i, action) in actions.iter().enumerate() {
            if found(&action.name) {
                rows.push(self.quick_row(t, i, action, count, !searching, cx));
            }
        }
        (!rows.is_empty()).then(|| {
            let rows = rows
                .into_iter()
                .enumerate()
                .map(|(i, row)| {
                    // The first row's own line is the card's edge.
                    divided(t, i > 0, row).into_any_element()
                })
                .collect();
            group_divided(t, searching.then(|| title.label()).as_deref(), rows)
        })
    }

    /// One quick action: its name and steps, its key, Edit, Delete and its grip.
    fn quick_row(
        &self,
        t: &Theme,
        i: usize,
        action: &QuickAction,
        count: usize,
        moves: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name: SharedString = action.name.clone().into();
        let steps = action.steps_line();
        let key = quick_actions::key_of(action);
        let look: crate::glide::Look = {
            let (dark, name, steps) = (t.dark, name.clone(), steps.clone());
            std::rc::Rc::new(move || {
                let t = Theme::of(dark);
                let grip = div().p(dp(6.)).child(icon("grip", 16., t.text3));
                row(&t, &name, &steps, grip)
            })
        };
        let small = |glyph: &str, id: &'static str, cx: &mut Context<Self>| {
            icon_button(t, glyph)
                .size(dp(28.))
                .id((id, i))
                .role(Role::Button)
                .when_speaking(|d| d.aria_description(name.clone()))
                .stop(self.stops.get((id, i), cx), t)
                .press(t)
        };
        let (edit, delete) = (action.id.clone(), action.id.clone());
        let mut control = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(6.))
            .children(key.map(|key| kbd(t, &shortcuts::glyph(&key))))
            .child(
                small("pencil", "quick-edit", cx)
                    .labelled_tip(t.dark, t!("quick-edit"), "")
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.open_quick(Some(edit.clone()), cx)),
                    ),
            )
            .child(
                small("trash", "quick-delete", cx)
                    .labelled_tip(t.dark, t!("quick-delete"), "")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.quick_delete = Some(delete.clone());
                        this.dialog_return = Some(this.stops.handle(("quick-delete", i), cx));
                        this.pending_focus = Some(this.dialog_focus.clone());
                        cx.notify();
                    })),
            );
        if moves && count > 1 {
            let (up, down) = (action.id.clone(), action.id.clone());
            control = control.child(
                div()
                    .id(("quick-grip", i))
                    .role(Role::Button)
                    .aria_description(name.clone())
                    .stop(self.stops.get(("quick-grip", i), cx).round(6.), t)
                    // ↑ and ↓ move it, its grip keeping the focus.
                    .key_context("SettingsGrip")
                    .on_action(cx.listener(move |this, _: &MoveUp, window, cx| {
                        this.move_quick(&up, i.checked_sub(1), window, cx)
                    }))
                    .on_action(cx.listener(move |this, _: &MoveDown, window, cx| {
                        this.move_quick(&down, Some(i + 1).filter(|to| *to < count), window, cx)
                    }))
                    .flex_none()
                    .p(dp(6.))
                    .rounded(dp(6.))
                    .cursor(gpui::CursorStyle::OpenHand)
                    .labelled_tip(t.dark, t!("settings-drag-to-reorder"), "")
                    .child(icon("grip", 16., t.text3)),
            );
        }
        let line = row(t, &name, &steps, control);
        if !moves || count < 2 {
            return line;
        }
        let dragged = DraggedQuick {
            id: action.id.clone(),
            look,
            dark: t.dark,
        };
        let key = crate::glide::key_of(&action.id);
        crate::glide::slot::<DraggedQuick>("quick-actions", key, line)
            .w_full()
            .on_drag(dragged, move |dragged, grab, window, cx| {
                crate::glide::start_in("quick-actions", key, true, dragged, grab, window, cx)
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedQuick, _, cx| {
                crate::glide::landed();
                this.put_quick_at(&dragged.id, i, cx);
            }))
            .into_any_element()
    }

    /// The dialog asking whether to delete a quick action (its row's bin).
    pub(super) fn quick_delete_dialog(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = self.quick_delete.as_ref()?;
        let name = quick_actions::current()
            .into_iter()
            .find(|a| &a.id == id)?
            .name;
        Some(self.question_dialog(
            t,
            Question {
                id: "delete-quick",
                title: t!("quick-delete-question", name = name),
                detail: None,
                warnings: Vec::new(),
                confirm: t!("quick-delete"),
                on_cancel: Self::cancel_delete_quick,
                on_confirm: Self::confirm_delete_quick,
            },
            cx,
        ))
    }

    fn cancel_delete_quick(&mut self, cx: &mut Context<Self>) {
        self.quick_delete = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_delete_quick(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.quick_delete.take() {
            let mut actions = quick_actions::current();
            actions.retain(|a| a.id != id);
            self.keep_quick(actions, cx);
        }
        // Its row is gone, with the button that asked.
        self.dialog_return = Some(self.stops.handle("quick-new", cx));
        self.dialog_closed();
        cx.notify();
    }

    fn move_quick(
        &mut self,
        id: &str,
        to: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(to) = to else { return };
        self.put_quick_at(id, to, cx);
        crate::ui::set_keyboard_focus(true);
        self.stops.reveal();
        window.focus(&self.stops.handle(("quick-grip", to), cx), cx);
    }

    fn put_quick_at(&mut self, id: &str, to: usize, cx: &mut Context<Self>) {
        let mut actions = quick_actions::current();
        if let Some(from) = actions.iter().position(|a| a.id == id) {
            let action = actions.remove(from);
            actions.insert(to.min(actions.len()), action);
            self.keep_quick(actions, cx);
        }
    }

    /// Puts `actions` in effect: kept on this computer, their keys bound.
    pub(super) fn keep_quick(&mut self, actions: Vec<QuickAction>, cx: &mut Context<Self>) {
        quick_actions::set_current(actions);
        cx.background_spawn(async { quick_actions::save() })
            .detach();
        crate::apply_shortcuts(cx);
        self.owner.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    /// NIMBRA_SCREEN=settings-quick-actions-edit: the page of the sample's first one, once
    /// the window shows its section, which closes a page under it.
    pub(super) fn show_quick_sample(&mut self, cx: &mut Context<Self>) {
        let window = cx.weak_entity();
        cx.defer(move |cx| {
            window
                .update(cx, |this, cx| this.open_quick(Some("quick-1".into()), cx))
                .ok();
        });
    }

    // -------------------------------------------------------------- the page

    /// The page of the quick action `id`, or for a new one.
    pub(super) fn open_quick(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        let actions = quick_actions::current();
        let (action, new) = match id {
            Some(id) => match actions.into_iter().find(|a| a.id == id) {
                Some(action) => (action, false),
                None => return,
            },
            None => (
                QuickAction {
                    id: quick_actions::new_id(&actions),
                    ..Default::default()
                },
                true,
            ),
        };
        let t = self.owner.read(cx).theme();
        let text = action.name.clone();
        let name = cx.new(|cx| {
            let mut input =
                TextInput::translated(cx, || t!("quick-name-placeholder"), t.faint, t.violet);
            input.tab_moves_focus();
            input.set_label(t!("quick-name"));
            input.set(text, usize::MAX, cx);
            input
        });
        let events = cx.subscribe(&name, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Enter => this.save_quick(cx),
            InputEvent::Changed => cx.notify(),
            _ => {}
        });
        self.pending_focus = Some(name.read(cx).focus_handle(cx));
        self.quick_delete = None;
        self.quick = Some(Draft {
            key_set: false,
            action,
            new,
            name,
            refused: None,
            save_gone: false,
            save_note: None,
            _name_events: events,
        });
        self.look_for_save_folder(cx);
        cx.notify();
    }

    /// Leaves the page, whatever was not saved with it. False when it was not open.
    pub(super) fn close_quick(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(draft) = self.quick.take() else {
            return false;
        };
        self.end_record(cx);
        let at = quick_actions::current()
            .iter()
            .position(|a| a.id == draft.action.id);
        self.pending_focus = Some(match at {
            Some(at) => self.stops.handle(("quick-edit", at), cx),
            None => self.stops.handle("quick-new", cx),
        });
        cx.notify();
        true
    }

    pub(super) fn quick_title(&self) -> Option<SharedString> {
        self.quick.as_ref().map(|draft| match draft.new {
            true => t!("quick-title-new"),
            false => t!("quick-title-edit"),
        })
    }

    /// The action as the page has it, once there is enough to save.
    fn quick_ready(&self, cx: &App) -> Option<QuickAction> {
        let draft = self.quick.as_ref()?;
        let name = draft.name.read(cx).text().trim().to_string();
        let whole = draft.action.has_steps() && draft.action.then != Then::Move(String::new());
        (!name.is_empty() && whole).then(|| QuickAction {
            name,
            ..draft.action.clone()
        })
    }

    /// Save: its key is taken from whatever has it now, as the page said.
    pub(super) fn save_quick(&mut self, cx: &mut Context<Self>) {
        let Some(mut action) = self.quick_ready(cx) else {
            return;
        };
        let mut actions = quick_actions::current();
        if self.quick.as_ref().is_some_and(|draft| !draft.key_set)
            && let Some(now) = actions.iter().find(|a| a.id == action.id)
        {
            action.key = now.key.clone();
        }
        if let Some(key) = &action.key {
            actions = quick_actions::without_key(actions, key, &action.id);
            let now = shortcuts::current();
            if let Taken::Used(_) = shortcuts::taken_in_mail(&now, key, &crate::fixed_in_mail()) {
                self.apply_shortcuts(shortcuts::give_up(&now, key), cx);
            }
        }
        match actions.iter_mut().find(|a| a.id == action.id) {
            Some(at) => *at = action,
            None => actions.push(action),
        }
        self.keep_quick(actions, cx);
        self.close_quick(cx);
    }

    /// The key typed on the page: put on the action, or refused when it can't be changed.
    pub(super) fn quick_key_typed(&mut self, key: String, cx: &mut Context<Self>) {
        let Some(draft) = &mut self.quick else {
            return;
        };
        draft.refused = None;
        match shortcuts::taken_in_mail(&shortcuts::current(), &key, &crate::fixed_in_mail()) {
            Taken::Fixed(name) => {
                draft.refused = Some(t!(
                    "settings-shortcuts-fixed",
                    key = shortcuts::glyph(&key),
                    name = name
                ))
            }
            _ => {
                draft.action.key = Some(key);
                draft.key_set = true;
            }
        }
        cx.notify();
    }

    fn clear_quick_key(&mut self, cx: &mut Context<Self>) {
        if let Some(draft) = &mut self.quick {
            draft.key_set = true;
        }
        self.change_quick(cx, |action| action.key = None);
    }

    fn change_quick(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut QuickAction)) {
        if let Some(draft) = &mut self.quick {
            change(&mut draft.action);
            cx.notify();
        }
    }

    pub(super) fn quick_page(&self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(draft) = &self.quick else {
            return Vec::new();
        };
        let action = draft.action.clone();
        let choices = self.owner.read(cx).quick_choices();
        let name = row(
            t,
            &t!("quick-name"),
            "",
            div()
                .relative()
                .flex()
                .items_center()
                .w(dp(260.))
                .h(dp(34.))
                .px(dp(12.))
                .rounded(dp(9.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(div().flex_1().min_w(dp(0.)).child(draft.name.clone()))
                .child(
                    self.stops
                        .reveal_for(&draft.name.read(cx).focus_handle(cx), 9., t),
                ),
        );
        let mut steps = vec![
            self.quick_choice(
                t,
                "quick-read",
                &t!("quick-step-read"),
                [
                    t!("quick-as-is"),
                    t!("quick-mark-read"),
                    t!("quick-mark-unread"),
                ],
                action.read,
                cx,
                |action, set| action.read = set,
            ),
            self.quick_choice(
                t,
                "quick-star",
                &t!("quick-step-star"),
                [t!("quick-as-is"), t!("quick-star-on"), t!("quick-star-off")],
                action.star,
                cx,
                |action, set| action.star = set,
            ),
            self.quick_tags(t, true, &action, &choices, cx),
            self.quick_tags(t, false, &action, &choices, cx),
        ];
        steps.push(self.quick_copy(t, &action, &choices, cx));
        steps.push(self.quick_save(t, draft, cx));
        steps.push(self.quick_remind(t, &action, cx));
        steps.extend(self.quick_then(t, &action, &choices, cx));
        let ready = self.quick_ready(cx).is_some();
        let named = !draft.name.read(cx).text().trim().is_empty();
        let needs = match named && action.then == Then::Move(String::new()) {
            true => t!("quick-choose-folder"),
            false => t!("quick-needs"),
        };
        let foot = div()
            .flex()
            .items_center()
            .gap(dp(10.))
            .child(
                button(t, ButtonKind::Primary, &t!("quick-save"), None)
                    .id("quick-save")
                    .a11y_button(t!("quick-save"))
                    .stop(self.stops.get("quick-save", cx), t)
                    .press_soft()
                    .aria_disabled(!ready)
                    .when(!ready, |d| d.opacity(0.5).cursor_default())
                    .on_click(cx.listener(|this, _, _, cx| this.save_quick(cx))),
            )
            .child(
                button(t, ButtonKind::Secondary, &t!("settings-cancel"), None)
                    .id("quick-cancel")
                    .a11y_button(t!("settings-cancel"))
                    .stop(self.stops.get("quick-cancel", cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.close_quick(cx);
                    })),
            )
            // What is still missing, beside a Save that does nothing yet.
            .when(!ready, |d| {
                d.child(
                    div()
                        .id("quick-needs")
                        .role(Role::Label)
                        .aria_label(needs.clone())
                        .flex_1()
                        .min_w(dp(0.))
                        .child(meta(needs, t.text3)),
                )
            });
        vec![
            group(t, None, vec![name, self.quick_key(t, draft, cx)]),
            group(t, Some(&t!("quick-steps")), steps),
            foot.into_any_element(),
        ]
    }

    /// The key, typed as a shortcut's is, and what would lose it.
    fn quick_key(&self, t: &Theme, draft: &Draft, cx: &mut Context<Self>) -> AnyElement {
        let recording = self.record.as_ref().filter(|r| r.id == KEY);
        let key = draft.action.key.as_deref();
        let words = match (recording, key) {
            (Some(record), _) => record
                .first
                .as_deref()
                .map(shortcuts::glyph)
                .unwrap_or_else(|| t!("settings-shortcuts-type").to_string()),
            (None, Some(key)) => shortcuts::glyph(key),
            (None, None) => t!("settings-shortcuts-no-key").to_string(),
        };
        let caps = match recording {
            Some(record) => record.first.is_some(),
            None => key.is_some(),
        };
        let strong = t.border_strong;
        let field = div()
            .id("quick-key")
            .flex()
            .flex_none()
            .items_center()
            .min_h(dp(28.))
            .px(dp(if caps { 6. } else { 10. }))
            .rounded(dp(8.))
            .border_1()
            .border_color(if recording.is_some() {
                t.violet
            } else {
                t.border
            })
            .bg(if recording.is_some() {
                t.selected
            } else {
                t.hover
            })
            .child(match caps {
                true => kbd(t, &words).into_any_element(),
                false => meta(words.clone(), t.text2).into_any_element(),
            })
            .map(|d| match recording {
                Some(_) => d
                    .role(Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(words.clone()),
                None => d
                    .role(Role::Button)
                    .aria_label(t!("quick-key"))
                    .aria_value(words.clone())
                    .stop(self.stops.get(keys_stop(KEY), cx), t)
                    .cursor_pointer()
                    .hover(move |d| d.border_color(strong))
                    .press(t)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.start_record(KEY, window, cx)),
                    ),
            });
        let control = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(6.))
            .child(field)
            .when(key.is_some() && recording.is_none(), |d| {
                d.child(
                    icon_button(t, "x")
                        .size(dp(28.))
                        .id("quick-key-clear")
                        .role(Role::Button)
                        .stop(self.stops.get("quick-key-clear", cx), t)
                        .press(t)
                        .labelled_tip(t.dark, t!("quick-key-clear"), "")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_quick_key(cx);
                            this.pending_focus = Some(this.stops.handle(keys_stop(KEY), cx));
                        })),
                )
            });
        // Its key's other users, which Save takes it from.
        let used = key.filter(|_| recording.is_none()).and_then(|key| {
            let now = shortcuts::current();
            let mut names: Vec<SharedString> =
                match shortcuts::taken_in_mail(&now, key, &crate::fixed_in_mail()) {
                    Taken::Used(ids) => ids
                        .iter()
                        .map(|id| self.owner.read(cx).shortcut_name(id))
                        .collect(),
                    _ => Vec::new(),
                };
            names.extend(
                quick_actions::with_key(key, &draft.action.id)
                    .into_iter()
                    .map(|a| a.name.into()),
            );
            (!names.is_empty()).then(|| {
                t!(
                    "quick-key-used",
                    key = shortcuts::glyph(key),
                    names = names_line(&names)
                )
            })
        });
        let note = draft
            .refused
            .clone()
            .map(|why| (why, t.error))
            .or_else(|| used.map(|why| (why, t.text)));
        div()
            .flex()
            .flex_col()
            .child(row(t, &t!("quick-key"), &t!("quick-key-detail"), control))
            .children(note.map(|(why, color)| {
                div()
                    .id("quick-key-note")
                    .role(Role::Alert)
                    .aria_live(gpui::Live::Assertive)
                    .aria_label(why.clone())
                    .mx(dp(16.))
                    .mb(dp(10.))
                    .child(meta(why, color))
            }))
            .into_any_element()
    }

    /// A step that is left as it is, on or off.
    #[allow(clippy::too_many_arguments)]
    fn quick_choice(
        &self,
        t: &Theme,
        id: &'static str,
        title: &str,
        options: [SharedString; 3],
        now: Option<bool>,
        cx: &mut Context<Self>,
        set: impl Fn(&mut QuickAction, Option<bool>) + Clone + 'static,
    ) -> AnyElement {
        let options: Vec<&str> = options.iter().map(|o| o.as_ref()).collect();
        let selected = match now {
            None => 0,
            Some(true) => 1,
            Some(false) => 2,
        };
        let choice = self.choice_with(t, id, title, &options, selected, cx, move |this, i, cx| {
            let set = set.clone();
            this.change_quick(cx, |action| set(action, [None, Some(true), Some(false)][i]))
        });
        row(t, title, "", choice)
    }

    /// The tags put on (`add`) or taken off: one chip each, and a list of the others.
    fn quick_tags(
        &self,
        t: &Theme,
        add: bool,
        action: &QuickAction,
        choices: &Places,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        fn list(action: &mut QuickAction, add: bool) -> &mut Vec<String> {
            match add {
                true => &mut action.add_tags,
                false => &mut action.remove_tags,
            }
        }
        let (title, id, chip) = match add {
            true => (t!("quick-step-add-tags"), "quick-add", "quick-add-chip"),
            false => (
                t!("quick-step-remove-tags"),
                "quick-remove",
                "quick-remove-chip",
            ),
        };
        let has = match add {
            true => &action.add_tags,
            false => &action.remove_tags,
        };
        let known = |tag: &String| choices.tags.iter().any(|(name, _)| name == tag);
        let missing: Vec<SharedString> = has
            .iter()
            .filter(|tag| !known(tag))
            .map(|tag| tag.clone().into())
            .collect();
        let detail = match missing.as_slice() {
            [] => String::new(),
            missing => t!("quick-missing", names = names_line(missing)).to_string(),
        };
        let free: Vec<String> = choices
            .tags
            .iter()
            .map(|(name, _)| name.clone())
            .filter(|tag| !action.add_tags.contains(tag) && !action.remove_tags.contains(tag))
            .collect();
        let choose = match (free.is_empty(), choices.tags.is_empty()) {
            (_, true) => t!("quick-no-tags"),
            (true, false) => t!("quick-all-tags"),
            _ => t!("quick-choose-tag"),
        };
        let mut options = vec![choose.as_ref()];
        options.extend(free.iter().map(String::as_str));
        let picks = free.clone();
        let picker = self.choice_tree(
            t,
            id,
            &title,
            &detail,
            free.is_empty(),
            &options,
            None,
            0,
            cx,
            move |this, i, cx| {
                if let Some(tag) = i.checked_sub(1).and_then(|i| picks.get(i)).cloned() {
                    this.change_quick(cx, |action| list(action, add).push(tag));
                }
            },
        );
        let chips = has.iter().enumerate().map(|(i, tag)| {
            let gone = !known(tag);
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .pl(dp(9.))
                .pr(dp(4.))
                .h(dp(26.))
                .rounded(dp(8.))
                .bg(t.hover)
                .border_1()
                .border_color(if gone { t.error } else { t.border })
                .child(
                    div()
                        .max_w(dp(200.))
                        .truncate()
                        .text_color(if gone { t.error } else { t.text })
                        .child(tag.clone()),
                )
                .child(
                    div()
                        .id((chip, i))
                        .role(Role::Button)
                        .stop(self.stops.get((chip, i), cx).round(5.), t)
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(dp(18.))
                        .rounded(dp(5.))
                        .cursor_pointer()
                        .press(t)
                        .labelled_tip(t.dark, t!("quick-tag-off", tag = tag.as_str()), "")
                        .child(icon("x", 11., t.text3))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_quick(cx, |action| {
                                let tags = list(action, add);
                                if i < tags.len() {
                                    tags.remove(i);
                                }
                            });
                            this.pending_focus = Some(this.stops.handle(id, cx));
                        })),
                )
        });
        let control = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(dp(6.))
            .max_w(dp(400.))
            .children(chips)
            .child(picker);
        row(t, &title, &detail, control)
    }

    /// The folder attachments are saved to, picked in the system's folder window.
    fn quick_save(&self, t: &Theme, draft: &Draft, cx: &mut Context<Self>) -> AnyElement {
        let title = t!("quick-step-save");
        let folder = draft.action.save_to.as_deref();
        let choose = match folder {
            Some(folder) => crate::saving::folder_name(std::path::Path::new(folder)),
            None => t!("quick-choose-folder").to_string(),
        };
        let choose = short(&choose, 24);
        let off = t!("quick-save-off");
        let detail = match (&draft.save_note, folder) {
            (Some(why), _) => why.to_string(),
            (None, Some(folder)) if draft.save_gone => {
                t!("quick-save-gone", folder = folder).to_string()
            }
            (None, Some(folder)) => folder.to_string(),
            (None, None) => t!("quick-save-detail").to_string(),
        };
        let choice = self.choice_with(
            t,
            "quick-save-to",
            &title,
            &[off.as_ref(), choose.as_ref()],
            usize::from(folder.is_some()),
            cx,
            |this, i, cx| this.pick_quick_save(i == 1, cx),
        );
        row(t, &title, &detail, choice)
    }

    /// Save attachments off, or `on`, to a folder picked now (cancelling keeps what was
    /// there).
    fn pick_quick_save(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(draft) = &mut self.quick else {
            return;
        };
        draft.save_note = None;
        if !on {
            draft.save_gone = false;
            return self.change_quick(cx, |action| action.save_to = None);
        }
        let of = draft.action.id.clone();
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t!("settings-save-choose")),
        });
        cx.spawn(async move |this, cx| {
            let answer = crate::picker::answer(picked.await);
            this.update(cx, |this, cx| {
                // Another page is open by now, or none.
                let Some(draft) = this.quick.as_mut().filter(|d| d.action.id == of) else {
                    return;
                };
                match answer {
                    Ok(folders) => {
                        let folder = folders.and_then(|mut folders| folders.pop());
                        if let Some(folder) = folder.as_deref().and_then(|f| f.to_str()) {
                            draft.action.save_to = Some(folder.to_string());
                            draft.save_gone = false;
                        }
                    }
                    Err(why) => draft.save_note = Some(why),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the page's folder for attachments is there: it may be another computer's
    /// (a backup), or a share that is off. Asked off the main thread, as that can take long.
    fn look_for_save_folder(&mut self, cx: &mut Context<Self>) {
        let Some(folder) = self.quick.as_ref().and_then(|d| d.action.save_to.clone()) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let looked = std::path::PathBuf::from(&folder);
            let there = (cx.background_executor())
                .spawn(async move { looked.is_absolute() && looked.is_dir() })
                .await;
            this.update(cx, |this, cx| {
                if let Some(draft) = &mut this.quick
                    && draft.action.save_to.as_ref() == Some(&folder)
                {
                    draft.save_gone = !there;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// When it comes back, as the snooze menu has it.
    fn quick_remind(&self, t: &Theme, action: &QuickAction, cx: &mut Context<Self>) -> AnyElement {
        let title = t!("quick-step-remind");
        let words: Vec<SharedString> = std::iter::once(t!("quick-no-reminder"))
            .chain(Remind::ALL.iter().map(|remind| remind.label()))
            .collect();
        let options: Vec<&str> = words.iter().map(|w| w.as_ref()).collect();
        let selected = action
            .remind
            .and_then(|remind| Remind::ALL.iter().position(|r| *r == remind))
            .map_or(0, |at| at + 1);
        let pick = move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
            let remind = i.checked_sub(1).map(|i| Remind::ALL[i]);
            this.change_quick(cx, |action| action.remind = remind)
        };
        let picker = self.choice_tree(
            t,
            "quick-remind",
            &title,
            &t!("quick-remind-detail"),
            false,
            &options,
            None,
            selected,
            cx,
            pick,
        );
        row(t, &title, &t!("quick-remind-detail"), picker)
    }

    /// Where the conversation goes, and the folder it moves to.
    fn quick_then(
        &self,
        t: &Theme,
        action: &QuickAction,
        choices: &Places,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let title = t!("quick-step-then");
        let words = [
            t!("quick-then-stay"),
            t!("quick-then-archive"),
            t!("quick-then-move"),
        ];
        let options: Vec<&str> = words.iter().map(|w| w.as_ref()).collect();
        let (selected, folder) = match &action.then {
            Then::Stay => (0, None),
            Then::Archive => (1, None),
            Then::Move(folder) => (2, Some(folder)),
        };
        let pick = move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
            this.change_quick(cx, |action| {
                action.then = match i {
                    0 => Then::Stay,
                    1 => Then::Archive,
                    _ if matches!(action.then, Then::Move(_)) => action.then.clone(),
                    _ => Then::Move(String::new()),
                }
            })
        };
        let choice = self.choice_with(t, "quick-then", &title, &options, selected, cx, pick);
        let mut rows = vec![row(t, &title, "", choice)];
        let Some(folder) = folder else {
            return rows;
        };
        rows.push(self.quick_folder(
            t,
            "quick-folder",
            t!("quick-folder"),
            t!("quick-folder-detail"),
            t!("quick-choose-folder"),
            folder,
            choices,
            cx,
            |action, folder| action.then = Then::Move(folder.unwrap_or_default()),
        ));
        rows
    }

    /// The folder another copy goes to, if any.
    fn quick_copy(
        &self,
        t: &Theme,
        action: &QuickAction,
        choices: &Places,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.quick_folder(
            t,
            "quick-copy",
            t!("quick-step-copy"),
            t!("quick-copy-detail"),
            t!("quick-no-copy"),
            action.copy_to.as_deref().unwrap_or_default(),
            choices,
            cx,
            |action, folder| action.copy_to = folder,
        )
    }

    /// A step that names a folder: `folder` of `choices`, or `none` when it is empty.
    #[allow(clippy::too_many_arguments)]
    fn quick_folder(
        &self,
        t: &Theme,
        id: &'static str,
        title: SharedString,
        detail: SharedString,
        none: SharedString,
        folder: &str,
        choices: &Places,
        cx: &mut Context<Self>,
        set: impl Fn(&mut QuickAction, Option<String>) + Clone + 'static,
    ) -> AnyElement {
        let names = with_kept(&choices.folders, Some(&folder.to_string()));
        // As a tree, as Move to lays the folders out.
        let labels: Vec<mail::Label> = names
            .iter()
            .map(|name| mail::Label::new(name.clone(), name.clone()))
            .collect();
        let picks = super::super::labels::pick_tree(&labels, &t!("app-view-inbox"));
        let at = |item: usize| picks.iter().position(|p| p.item == item).map(|i| i + 1);
        let mut options: Vec<&str> = vec![none.as_ref()];
        let mut tree = vec![OptionTree::default()];
        for pick in &picks {
            options.push(&names[pick.item]);
            tree.push(OptionTree {
                depth: pick.depth,
                own: pick.own.clone(),
                above: pick.above.iter().filter_map(|a| at(*a)).collect(),
                parent: pick.parent,
                heading: false,
            });
        }
        let picked: Vec<String> = picks.iter().map(|p| names[p.item].clone()).collect();
        let selected = picked.iter().position(|n| n == folder).map_or(0, |i| i + 1);
        let gone = !folder.is_empty() && !choices.folders.iter().any(|(name, _)| name == folder);
        let detail = match gone {
            true => t!("quick-missing", names = folder).to_string(),
            false => detail.to_string(),
        };
        let picker = self.choice_tree(
            t,
            id,
            &title,
            &detail,
            false,
            &options,
            Some(tree),
            selected,
            cx,
            move |this, i, cx| {
                let folder = i.checked_sub(1).and_then(|i| picked.get(i)).cloned();
                let set = set.clone();
                this.change_quick(cx, |action| set(action, folder));
            },
        );
        row(t, &title, &detail, picker)
    }
}

impl Nimbra {
    /// Every account's folders and tags a quick action can name, each name once.
    pub(super) fn quick_choices(&self) -> Places {
        if self.is_demo() {
            // The sample's accounts keep none of their own.
            let of = |names: &[&str]| {
                let one = |name: &&str| (name.to_string(), name.to_string());
                names.iter().map(one).collect()
            };
            return Places {
                folders: of(&["Clients", "Clients/Acme", "Newsletters"]),
                tags: of(&["Finance", "Reading", "Travel"]),
            };
        }
        let mut all = Places::default();
        for account in self.settings.on_accounts() {
            let own: Vec<mail::Label> = self
                .labels_of(&account.id)
                .iter()
                .filter(|l| l.shared.is_none())
                .cloned()
                .collect();
            let places = self.places_of(&account.id, &own);
            all.folders.extend(places.folders);
            all.tags.extend(places.tags);
        }
        for list in [&mut all.folders, &mut all.tags] {
            list.sort_by_key(|(name, _)| (name.to_lowercase(), name.clone()));
            list.dedup_by(|a, b| a.0 == b.0);
        }
        all
    }
}

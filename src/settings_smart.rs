//! Settings › Smart mailboxes: the ones the user has, to change or delete, and a new one.
//! Setting one up is in the sheet the sidebar opens too (`smart_mailbox_sheet.rs`), here over
//! this window.

use super::*;
use crate::app::smart_mailbox_sheet::condition_words;
use crate::smart_mailboxes::{self, SmartMailbox};

const NEW: &str = "smart-new";

#[derive(Default)]
pub(super) struct SmartPane {
    /// The one asking to be deleted, in a dialog.
    deleting: Option<SmartMailbox>,
    /// The sheet is open over this window, or was at the last frame.
    sheet: bool,
}

impl SmartPane {
    /// Something is asked, or being set up, over the page.
    pub(super) fn asks(&self) -> bool {
        self.sheet || self.deleting.is_some()
    }
}

/// What it takes, in a line.
fn conditions_line(mailbox: &SmartMailbox) -> SharedString {
    let conditions: Vec<String> = mailbox.conditions.iter().map(condition_words).collect();
    let several = conditions.len() > 1;
    let conditions = conditions.join(" · ");
    match (several, mailbox.any) {
        (false, _) => conditions.into(),
        (true, true) => t!("settings-smart-any", conditions = conditions),
        (true, false) => t!("settings-smart-all", conditions = conditions),
    }
}

impl SettingsWindow {
    pub(super) fn smart_mailboxes(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let new = t!("smart-new");
        let first = row(
            t,
            &setting!(
                SmartMailboxes,
                "smart-new",
                "smart-new",
                "settings-smart-what",
                keywords = [
                    "saved search",
                    "search folder",
                    "virtual",
                    "split",
                    "sidebar"
                ]
            )
            .label(),
            &t!("settings-smart-what"),
            button(t, ButtonKind::Secondary, &new, None)
                .id(NEW)
                .a11y_button(new)
                .stop(self.stops.get(NEW, cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.set_up_smart(None, NEW.into(), cx))),
        );
        let all = smart_mailboxes::all();
        let list = if all.is_empty() {
            vec![note_row(
                t,
                &t!("settings-smart-none"),
                &t!("settings-smart-how"),
            )]
        } else {
            (all.into_iter().enumerate())
                .map(|(i, mailbox)| self.smart_row(t, i, mailbox, cx))
                .collect()
        };
        vec![group(t, None, vec![first]), group(t, None, list)]
    }

    fn smart_row(
        &self,
        t: &Theme,
        i: usize,
        mailbox: SmartMailbox,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name: SharedString = mailbox.name.clone().into();
        let detail = conditions_line(&mailbox);
        let act = |id: &'static str, words: SharedString, cx: &mut App| {
            button(t, ButtonKind::Secondary, &words, None)
                .id((id, i))
                .a11y_button(words)
                .aria_description(name.clone())
                .stop(self.stops.get((id, i), cx), t)
                .press_soft()
        };
        let id = mailbox.id.clone();
        let edit = act("smart-edit", t!("settings-filter-edit-button"), cx).on_click(cx.listener(
            move |this, _, _, cx| {
                this.set_up_smart(Some(id.clone()), ("smart-edit", i).into(), cx);
            },
        ));
        let delete = act("smart-delete", t!("settings-filter-delete"), cx).on_click(cx.listener(
            move |this, _, _, cx| {
                this.smart.deleting = Some(mailbox.clone());
                this.dialog_return = Some(this.stops.handle(("smart-delete", i), cx));
                this.pending_focus = Some(this.dialog_focus.clone());
                cx.notify();
            },
        ));
        let buttons = div().flex().gap(dp(8.)).child(edit).child(delete);
        row(t, &name, &detail, buttons)
    }

    /// The sheet over this window, on the smart mailbox `id` or a new one, asked for with the
    /// control `from`.
    fn set_up_smart(&mut self, id: Option<String>, from: gpui::ElementId, cx: &mut Context<Self>) {
        let name = self
            .owner
            .update(cx, |n, cx| n.open_smart_sheet_in_settings(id, cx));
        self.pending_focus = Some(name);
        self.dialog_return = Some(self.stops.handle(from, cx));
        self.smart.sheet = true;
        cx.notify();
    }

    pub(super) fn smart_sheet_view(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        (self.smart.sheet).then(|| self.owner.update(cx, |n, cx| n.smart_sheet_view(t, cx)))
    }

    /// Closes the sheet, keeping nothing; whether it was open.
    pub(super) fn close_smart_sheet(&mut self, cx: &mut Context<Self>) -> bool {
        if self.smart.sheet {
            self.owner.update(cx, |n, cx| n.close_smart_sheet(cx));
        }
        self.smart.sheet
    }

    /// Before a frame: once the sheet has closed, the control it was opened from has the keys
    /// again.
    pub(super) fn follow_smart_sheet(&mut self, cx: &mut Context<Self>) {
        if self.smart.sheet && !self.owner.read(cx).smart_sheet_in_settings() {
            self.smart.sheet = false;
            self.stops.reveal();
            self.dialog_closed();
        }
    }

    pub(super) fn smart_delete_dialog(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let name = self.smart.deleting.as_ref()?.name.clone();
        Some(self.question_dialog(
            t,
            Question {
                id: "delete-smart-ask",
                title: t!("quick-delete-question", name = name),
                detail: Some(t!("settings-smart-delete-detail")),
                warnings: Vec::new(),
                confirm: t!("settings-filter-delete"),
                on_cancel: |this, cx| {
                    this.smart.deleting = None;
                    this.dialog_closed();
                    cx.notify();
                },
                on_confirm: |this, cx| {
                    if let Some(gone) = this.smart.deleting.take() {
                        this.owner.update(cx, |n, cx| n.delete_smart(&gone.id, cx));
                    }
                    // Its row is gone, with the button that asked.
                    this.dialog_return = Some(this.stops.handle(NEW, cx));
                    this.dialog_closed();
                    cx.notify();
                },
            },
            cx,
        ))
    }
}

#[cfg(test)]
#[path = "settings_smart_tests.rs"]
mod tests;

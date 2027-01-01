//! Settings › Smart mailboxes: the ones the user has, to change or delete, a new one, and
//! Apple Mail's brought over. Setting one up is in the sheet the sidebar opens too
//! (`smart_mailbox_sheet.rs`), here over this window.

use super::*;
use crate::app::smart_mailbox_sheet::condition_words;
use crate::smart_import::{self, Found};
use crate::smart_mailboxes::{self, SmartMailbox};

const NEW: &str = "smart-new";
const IMPORT: &str = "smart-import";

#[derive(Default)]
pub(super) struct SmartPane {
    /// The one asking to be deleted, in a dialog.
    deleting: Option<SmartMailbox>,
    /// The sheet is open over this window, or was at the last frame.
    sheet: bool,
    /// The window Mail's file is chosen in is open.
    choosing: bool,
    imported: Option<Imported>,
}

impl SmartPane {
    /// Something is asked, or being set up, over the page.
    pub(super) fn asks(&self) -> bool {
        self.sheet || self.deleting.is_some()
    }
}

/// What the last import did, said in its row.
#[derive(Default)]
struct Imported {
    said: SharedString,
    /// Those it brought, for Undo.
    added: Vec<SmartMailbox>,
    /// They came from iCloud's copy: Mail's own file can still be chosen.
    copy: bool,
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
        let mut first = vec![row(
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
        )];
        if cfg!(target_os = "macos") {
            first.push(self.smart_import_row(t, cx));
        }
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
        vec![group(t, None, first), group(t, None, list)]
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
        self.smart.imported = None;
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

    /// Import from Apple Mail…, saying what the last one did, with Undo.
    fn smart_import_row(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let import = t!("smart-import");
        let imported = self.smart.imported.as_ref();
        let detail = self.smart_import_detail();
        let undo = imported.is_some_and(|done| !done.added.is_empty());
        let undo = undo.then(|| {
            let undo = t!("actions-menu-undo");
            button(t, ButtonKind::Ghost, &undo, None)
                .id("smart-import-undo")
                .a11y_button(undo)
                .stop(self.stops.get("smart-import-undo", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.undo_smart_import(cx)))
        });
        let file = imported.is_some_and(|done| done.copy).then(|| {
            let file = t!("smart-import-file");
            button(t, ButtonKind::Secondary, &file, None)
                .id("smart-import-file")
                .a11y_button(file)
                .stop(self.stops.get("smart-import-file", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.choose_smart_file(cx)))
        });
        let choose = t!("smart-import-choose");
        let buttons = div()
            .flex()
            .gap(dp(8.))
            .children(undo)
            .children(file)
            .child(
                button(t, ButtonKind::Secondary, &choose, None)
                    .id(IMPORT)
                    .a11y_button(import)
                    .stop(self.stops.get(IMPORT, cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| this.import_smart(cx))),
            );
        row(
            t,
            &setting!(
                SmartMailboxes,
                "smart-import",
                "smart-import",
                "smart-import-what",
                keywords = ["migrate", "move", "macos"],
                available = |_| cfg!(target_os = "macos")
            )
            .label(),
            &detail,
            buttons,
        )
    }

    /// The import row's words: which file to choose while it is asked for, else what the last
    /// import did.
    fn smart_import_detail(&self) -> SharedString {
        if self.smart.choosing {
            return t!("smart-import-which");
        }
        match &self.smart.imported {
            Some(done) => done.said.clone(),
            None => t!("smart-import-what"),
        }
    }

    /// Apple Mail's smart mailboxes, from where Mail keeps them, or from the file the user
    /// chooses when that can't be read.
    fn import_smart(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let here = cx.background_spawn(async { smart_import::found_here() });
            let here = here.await;
            this.update(cx, |this, cx| match here {
                Some((found, copy)) => this.smart_found(found, copy, cx),
                None => this.choose_smart_file(cx),
            })
            .ok();
        })
        .detach();
    }

    /// The same from Mail's file, which the user chooses; the row says which it is.
    fn choose_smart_file(&mut self, cx: &mut Context<Self>) {
        if self.smart.choosing {
            return;
        }
        self.smart.choosing = true;
        cx.notify();
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("smart-import-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let picked = crate::picker::answer(picked.await);
            let found = match picked {
                Ok(paths) => match paths.and_then(|paths| paths.into_iter().next()) {
                    Some(path) => {
                        let read = cx.background_spawn(async move { smart_import::read(&path) });
                        Some(read.await.ok_or_else(|| t!("smart-import-unreadable")))
                    }
                    None => None,
                },
                Err(said) => Some(Err(said)),
            };
            this.update(cx, |this, cx| {
                this.smart.choosing = false;
                match found {
                    Some(Ok(found)) => this.smart_found(found, false, cx),
                    Some(Err(said)) => this.smart_import_failed(said, cx),
                    None => cx.notify(),
                }
            })
            .ok();
        })
        .detach();
    }

    /// Adds those found that are not here yet and says so. Mail's own list takes the place of
    /// what iCloud's `copy` had brought just before.
    fn smart_found(&mut self, found: Found, copy: bool, cx: &mut Context<Self>) {
        let before = self.smart.imported.take().filter(|done| done.copy);
        if before.is_some() && !copy {
            // Choose file… goes, and may have the keys.
            self.pending_focus = Some(self.stops.handle(IMPORT, cx));
        }
        let mut brought = before.map(|done| done.added).unwrap_or_default();
        let first = smart_mailboxes::new_id();
        let mut added = Vec::new();
        smart_mailboxes::change(|list| {
            if !copy {
                list.retain(|kept| !brought.contains(kept));
                brought.clear();
            }
            for (n, mut mailbox) in found.mailboxes.into_iter().enumerate() {
                let here = list.iter().any(|kept| {
                    mailbox.id.clone_from(&kept.id);
                    mailbox == *kept
                });
                if !here {
                    mailbox.id = format!("{first}-{n}");
                    added.push(mailbox.clone());
                    list.push(mailbox);
                }
            }
        });
        self.owner.update(cx, |n, cx| n.smart_changed(cx));
        let mut said = if added.is_empty() {
            t!("smart-import-none")
        } else {
            t!("smart-imported", n = added.len())
        };
        if !found.left_out.is_empty() {
            let names = found.left_out.join(", ");
            said = format!("{said} {}", t!("smart-import-left-out", names = names)).into();
        }
        if copy {
            said = format!("{said} {}", t!("smart-import-copy")).into();
        }
        brought.append(&mut added);
        self.smart.imported = Some(Imported {
            said,
            added: brought,
            copy,
        });
        cx.notify();
    }

    /// Says why nothing came from the file; what an import before it brought can still be
    /// undone.
    fn smart_import_failed(&mut self, said: SharedString, cx: &mut Context<Self>) {
        self.smart.imported.get_or_insert_default().said = said;
        cx.notify();
    }

    fn undo_smart_import(&mut self, cx: &mut Context<Self>) {
        if let Some(Imported { added, .. }) = self.smart.imported.take() {
            smart_mailboxes::change(|list| list.retain(|kept| !added.contains(kept)));
            self.owner.update(cx, |n, cx| n.smart_changed(cx));
        }
        // Its own button is gone.
        self.pending_focus = Some(self.stops.handle(IMPORT, cx));
        cx.notify();
    }
}

#[cfg(test)]
#[path = "settings_smart_tests.rs"]
mod tests;

//! Settings › Composing › Templates: the composer's saved messages (`templates.rs`), by
//! name, to rename or delete. One is made, or changed, from
//! the composer (Save as template, under the same name to replace it).

use super::*;
use gpui::Role;
use nimbra_core::settings::{Template, TemplateError};

/// The template being renamed, and why the last name was refused.
pub(super) struct Renaming {
    pub(super) id: String,
    pub(super) error: Option<SharedString>,
}

impl SettingsWindow {
    /// The templates' rows: each with its name, Rename and Delete; the
    /// one just deleted as a row to bring it back; or, with none, how to make one.
    pub(super) fn template_rows(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let templates = self.owner.read(cx).settings.templates.clone();
        let deleted = self.template_deleted.clone();
        let mut rows: Vec<AnyElement> = Vec::new();
        for (i, template) in templates.iter().enumerate() {
            if let Some((at, gone)) = &deleted
                && *at == i
            {
                rows.push(self.deleted_template_row(t, gone, cx));
            }
            rows.push(self.template_row(t, i, template, cx));
        }
        if let Some((at, gone)) = &deleted
            && *at >= templates.len()
        {
            rows.push(self.deleted_template_row(t, gone, cx));
        }
        if rows.is_empty() {
            rows.push(note_row(
                t,
                &t!("compose-templates-none"),
                &t!("settings-templates-how"),
            ));
        }
        rows
    }

    fn template_row(
        &mut self,
        t: &Theme,
        i: usize,
        template: &Template,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let renaming = self
            .template_renaming
            .as_ref()
            .filter(|r| r.id == template.id)
            .map(|r| r.error.clone());
        let label = match &renaming {
            Some(error) => {
                let focus = self.template_name.read(cx).focus_handle(cx);
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .h(dp(30.))
                            .px(dp(10.))
                            .rounded(dp(8.))
                            .bg(t.hover)
                            .border_1()
                            .border_color(t.border)
                            .child(div().w_full().child(self.template_name.clone()))
                            .child(self.stops.reveal_for(&focus, 8., t)),
                    )
                    .children(error.clone().map(|error| {
                        div()
                            .id("template-rename-error")
                            .role(Role::Status)
                            .aria_label(error.clone())
                            .child(meta(error, t.rose))
                    }))
                    .into_any_element()
            }
            None => div()
                .id(("template", i))
                .role(Role::Label)
                .aria_label(template.name.clone())
                .font_weight(FontWeight::MEDIUM)
                .truncate()
                .child(template.name.clone())
                .into_any_element(),
        };
        let id = template.id.clone();
        let name = template.name.clone();
        let rename = icon_button(t, "pencil")
            .id(("template-rename", i))
            .role(Role::Button)
            .aria_description(template.name.clone())
            .stop(self.stops.get(("template-rename", i), cx), t)
            .press(t)
            .labelled_tip(t.dark, t!("settings-templates-rename"), "")
            .on_click(cx.listener(move |this, _, _, cx| this.start_renaming(&id, &name, cx)));
        let id = template.id.clone();
        let delete = icon_button(t, "trash")
            .id(("template-delete", i))
            .role(Role::Button)
            .aria_description(template.name.clone())
            .stop(self.stops.get(("template-delete", i), cx), t)
            .press(t)
            .labelled_tip(t.dark, t!("settings-templates-delete"), "")
            .on_click(cx.listener(move |this, _, _, cx| this.delete_template(&id, cx)));
        row_with(
            t,
            label,
            "",
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .when(renaming.is_none(), |d| d.child(rename))
                .child(delete),
        )
    }

    /// "“Name” deleted", with Undo, where the template was.
    fn deleted_template_row(
        &mut self,
        t: &Theme,
        gone: &Template,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let error = self.template_undo_error.clone();
        let color = if error.is_some() { t.rose } else { t.text2 };
        let said =
            error.unwrap_or_else(|| t!("settings-templates-deleted", name = gone.name.clone()));
        row_with(
            t,
            div()
                .id("template-deleted")
                .role(Role::Status)
                .aria_live(gpui::Live::Polite)
                .aria_label(said.clone())
                .text_color(color)
                .truncate()
                .child(said)
                .into_any_element(),
            "",
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-templates-undo"),
                None,
            )
            .id("template-undo")
            .a11y_button(t!("settings-templates-undo"))
            .stop(self.stops.get("template-undo", cx), t)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| this.undo_delete_template(cx))),
        )
    }

    fn start_renaming(&mut self, id: &str, name: &str, cx: &mut Context<Self>) {
        self.template_deleted = None;
        self.template_renaming = Some(Renaming {
            id: id.to_string(),
            error: None,
        });
        let name = name.to_string();
        self.template_name.update(cx, |input, cx| {
            input.set(name, usize::MAX, cx);
            input.select_all_text(cx);
        });
        self.pending_focus = Some(self.template_name.read(cx).focus_handle(cx));
        cx.notify();
    }

    /// The name typed is kept (Return, or the field let go); one another template has is
    /// refused, said under the field.
    pub(super) fn finish_renaming(&mut self, keep: bool, cx: &mut Context<Self>) {
        let Some(renaming) = self.template_renaming.as_ref() else {
            return;
        };
        if keep {
            let id = renaming.id.clone();
            let name = self.template_name.read(cx).text();
            let mut result = Ok(());
            self.set(cx, |n| result = n.settings.rename_template(&id, &name));
            if let Err(TemplateError::NameTaken) = result {
                if let Some(renaming) = self.template_renaming.as_mut() {
                    renaming.error = Some(t!("compose-templates-taken"));
                }
                cx.notify();
                return;
            }
        }
        self.template_renaming = None;
        cx.notify();
    }

    fn delete_template(&mut self, id: &str, cx: &mut Context<Self>) {
        self.template_renaming = None;
        let mut gone = None;
        self.set(cx, |n| gone = n.settings.delete_template(id));
        self.template_deleted = gone;
        self.template_undo_error = None;
        self.pending_focus = Some(self.stops.handle("template-undo", cx));
        cx.notify();
    }

    fn undo_delete_template(&mut self, cx: &mut Context<Self>) {
        if let Some((at, template)) = self.template_deleted.clone() {
            let mut result = Ok(());
            self.set(cx, |n| {
                result = n.settings.restore_template(at, template);
            });
            // Kept, to try again once there is room or the name is free.
            self.template_undo_error = result.err().map(crate::app::templates::why_not);
            if self.template_undo_error.is_none() {
                self.template_deleted = None;
            }
        }
        cx.notify();
    }
}

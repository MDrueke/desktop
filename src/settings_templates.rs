//! Settings › Composing › Templates: the composer's saved messages (`templates.rs`), by
//! name, to delete, or to make or change on a page of its own. The composer makes them too
//! (Save as template).

use super::*;
use crate::paste_media::{self, ClipboardMedia, InlineImage, PasteError};
use gpui::Role;
use nimbra_core::settings::{Template, TemplateError, template_name};
use std::path::PathBuf;

/// The template whose page is open. What is typed there is saved as it is typed.
pub(super) struct Editing {
    /// Empty for a new one, until its first text: a template is never without any.
    id: String,
    /// As this page last read or saved it: when the settings have another, the composer
    /// replaced it (Save as template).
    saved: Template,
    /// Its name when the page opened: kept while the one typed is empty or taken.
    name: String,
    name_error: Option<SharedString>,
    /// What is no address in To, Cc and Bcc, said once the field is left.
    pub(super) recipient_errors: [Option<SharedString>; 3],
    /// Why the text last typed, or a picture, was not saved.
    text_error: Option<SharedString>,
}

impl Editing {
    /// About the name, and about the text.
    pub(super) fn errors(&self) -> (Option<SharedString>, Option<SharedString>) {
        (self.name_error.clone(), self.text_error.clone())
    }
}

impl SettingsWindow {
    /// The templates' rows: each with its name, Edit and Delete; the
    /// one just deleted as a row to bring it back; then New template.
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
            rows.push(note_row(t, &t!("compose-templates-none"), ""));
        }
        let new = button(
            t,
            ButtonKind::Secondary,
            &setting!(
                Composing,
                "template-new",
                "settings-templates-new",
                keywords = ["canned responses", "snippets"]
            )
            .label(),
            None,
        )
        .id("template-new")
        .map(|b| setting_button(b, "template-new"))
        .stop(self.stops.get("template-new", cx), t)
        .press_soft()
        .on_click(cx.listener(|this, _, _, cx| this.new_template(cx)));
        rows.push(
            div()
                .flex()
                .px(dp(16.))
                .py(dp(10.))
                .child(new)
                .into_any_element(),
        );
        rows
    }

    fn template_row(
        &mut self,
        t: &Theme,
        i: usize,
        template: &Template,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = div()
            .id(("template", i))
            .role(Role::Label)
            .aria_label(template.name.clone())
            .font_weight(FontWeight::MEDIUM)
            .truncate()
            .child(template.name.clone())
            .into_any_element();
        let id = template.id.clone();
        let edit = icon_button(t, "pencil")
            .id(("template-edit", i))
            .role(Role::Button)
            .aria_description(template.name.clone())
            .stop(self.stops.get(("template-edit", i), cx), t)
            .press(t)
            .labelled_tip(t.dark, t!("settings-templates-edit"), "")
            .on_click(cx.listener(move |this, _, _, cx| this.open_template(&id, cx)));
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
                .child(edit)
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

    /// The template whose page is open, as it is saved (a new one: as it starts).
    pub(super) fn edited_template(&self, cx: &App) -> Option<Template> {
        let editing = self.template_editing.as_ref()?;
        if editing.id.is_empty() {
            return Some(editing.saved.clone());
        }
        self.owner.read(cx).settings.template(&editing.id).cloned()
    }

    fn open_template(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(template) = self.owner.read(cx).settings.template(id).cloned() else {
            return;
        };
        self.show_template(template, cx);
    }

    fn new_template(&mut self, cx: &mut Context<Self>) {
        self.show_template(Template::default(), cx);
    }

    fn show_template(&mut self, template: Template, cx: &mut Context<Self>) {
        self.template_deleted = None;
        self.read_template(template, cx);
        self.pending_focus = Some(self.template_name.read(cx).focus_handle(cx));
        self.stops.scroll.set_offset(gpui::point(px(0.), px(0.)));
        cx.notify();
    }

    /// Shows the template again when the composer replaced it while its page is open: the
    /// next key typed would otherwise save the old text over the new.
    pub(super) fn follow_template(&mut self, cx: &mut Context<Self>) {
        let Some(editing) = self.template_editing.as_ref() else {
            return;
        };
        let stored = self.owner.read(cx).settings.template(&editing.id);
        if let Some(stored) = stored.filter(|stored| **stored != editing.saved).cloned() {
            self.read_template(stored, cx);
        }
    }

    /// The page's own change is no reason to read the template again.
    fn note_saved(&mut self, cx: &App) {
        let stored = self.edited_template(cx);
        if let (Some(editing), Some(stored)) = (self.template_editing.as_mut(), stored) {
            editing.saved = stored;
        }
    }

    fn read_template(&mut self, template: Template, cx: &mut Context<Self>) {
        let saved = template.clone();
        // The editor may still hold this template's earlier text.
        self.sig_loaded = None;
        self.template_name.update(cx, |input, cx| {
            input.set_label(t!("compose-templates-name"));
            input.set(template.name.clone(), usize::MAX, cx);
        });
        self.template_subject.update(cx, |input, cx| {
            input.set_label(t!("compose-subject"));
            input.set(template.subject, usize::MAX, cx);
        });
        for ((input, label), addresses) in self
            .template_recipients
            .iter()
            .zip([t!("compose-to"), t!("compose-cc"), t!("compose-bcc")])
            .zip([template.to, template.cc, template.bcc])
        {
            input.update(cx, |input, cx| {
                input.set_label(label);
                input.set(addresses.join(", "), usize::MAX, cx);
            });
        }
        self.template_editing = Some(Editing {
            id: template.id,
            saved,
            name: template.name,
            name_error: None,
            recipient_errors: Default::default(),
            text_error: None,
        });
    }

    /// Back to the list, at the template. False when no page was open.
    pub(super) fn close_template(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(editing) = self.template_editing.take() else {
            return false;
        };
        let templates = &self.owner.read(cx).settings.templates;
        if let Some(at) = templates.iter().position(|t| t.id == editing.id) {
            self.pending_focus = Some(self.stops.handle(("template-edit", at), cx));
        } else {
            self.pending_focus = Some(self.stops.handle("template-new", cx));
        }
        self.stops.reveal();
        true
    }

    pub(super) fn template_page(
        &mut self,
        t: &Theme,
        template: &Template,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let (name_error, text_error) = self
            .template_editing
            .as_ref()
            .map(Editing::errors)
            .unwrap_or_default();
        let error = |id: &'static str, said: SharedString| {
            div()
                .id(id)
                .role(Role::Alert)
                .aria_live(gpui::Live::Assertive)
                .aria_label(said.clone())
                .child(meta(said, t.error))
        };
        let field = |input: &Entity<TextInput>, said: Option<AnyElement>| {
            let focus = input.read(cx).focus_handle(cx);
            div()
                .flex()
                .flex_col()
                .gap(dp(6.))
                .w_full()
                .child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .h(dp(34.))
                        .px(dp(12.))
                        .rounded(dp(9.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .child(div().w_full().child(input.clone()))
                        .child(self.stops.reveal_for(&focus, 9., t)),
                )
                .children(said)
        };
        let name_error = name_error.map(|e| error("template-name-error", e).into_any_element());
        let name = field(&self.template_name, name_error);
        let subject = field(&self.template_subject, None);
        let recipient_errors = self
            .template_editing
            .as_ref()
            .map(|editing| editing.recipient_errors.clone())
            .unwrap_or_default();
        let recipients: Vec<AnyElement> = [
            ("template-to-error", t!("compose-to")),
            ("template-cc-error", t!("compose-cc")),
            ("template-bcc-error", t!("compose-bcc")),
        ]
        .into_iter()
        .zip(&self.template_recipients)
        .zip(recipient_errors)
        .map(|(((id, label), input), said)| {
            let said = said.map(|said| error(id, said).into_any_element());
            stacked_row(t, &label, "", field(input, said))
        })
        .collect();
        let body = if self.sig_editor_failed {
            self.signature_preview(t, t!("compose-body-a11y"), &template.html)
        } else {
            let area = self.editor_area(
                t,
                t!("compose-body-a11y"),
                SharedString::default(),
                TEMPLATE_EDITOR_HEIGHT,
            );
            div()
                .flex()
                .flex_col()
                .child(self.editor_toolbar(t, true, cx))
                .child(area)
                .into_any_element()
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .p(dp(16.))
            .child(
                div()
                    .rounded(dp(10.))
                    .border_1()
                    .border_color(if self.sig_focused { t.violet } else { t.border })
                    .bg(t.raised)
                    .overflow_hidden()
                    .child(body),
            )
            // Leaving now keeps nothing: said before it happens.
            .when(template.id.is_empty() && text_error.is_none(), |d| {
                let said = t!("compose-templates-empty");
                d.child(spoken_text(
                    "template-unsaved",
                    said.clone(),
                    meta(said, t.text3),
                ))
            })
            .children(text_error.map(|e| error("template-text-error", e)))
            .into_any_element();
        let mut page = vec![group(
            t,
            None,
            std::iter::once(stacked_row(t, &t!("compose-templates-name"), "", name))
                .chain(recipients)
                .chain([stacked_row(t, &t!("compose-subject"), "", subject), body])
                .collect(),
        )];
        page.extend(variable_captions(t));
        page
    }

    /// The name typed is saved. While it is empty or another template has it, the template
    /// keeps the one it had, not the last one typed on the way there.
    pub(super) fn template_name_changed(&mut self, cx: &mut Context<Self>) {
        let Some(editing) = self.template_editing.as_ref() else {
            return;
        };
        let (id, before) = (editing.id.clone(), editing.name.clone());
        let typed = self.template_name.read(cx).text();
        if id.is_empty() {
            let taken = self.owner.read(cx).settings.template_named(&typed);
            let said = taken.map(|_| t!("compose-templates-taken"));
            if let Some(editing) = self.template_editing.as_mut() {
                editing.name_error = said;
            }
            cx.notify();
            return;
        }
        let mut result = Ok(());
        self.set(cx, |n| {
            if !template_name(&typed).is_empty() {
                result = n.settings.rename_template(&id, &typed);
                if result.is_ok() {
                    return;
                }
            }
            if n.settings.rename_template(&id, &before).is_err() {
                eprintln!("nimbra: could not give a template its name back");
            }
        });
        self.note_saved(cx);
        if let Some(editing) = self.template_editing.as_mut() {
            editing.name_error = result.err().map(crate::app::templates::why_not);
        }
        cx.notify();
    }

    pub(super) fn template_subject_changed(&mut self, cx: &mut Context<Self>) {
        let Some(template) = self.edited_template(cx) else {
            return;
        };
        // A new one takes the subject with its first text.
        if template.id.is_empty() {
            return;
        }
        let subject = self.template_subject.read(cx).text();
        // With the text as it is saved: one that was refused does not hold the subject back.
        if let Err(error) = self.save_edited(&template, &subject, &template.html, cx) {
            self.say_template_error(crate::app::templates::why_not(error), cx);
        }
    }

    /// Field `changed` of To, Cc and Bcc: the addresses typed are saved, and what is no
    /// address yet is left out.
    pub(super) fn template_recipients_changed(&mut self, changed: usize, cx: &mut Context<Self>) {
        if let Some(editing) = self.template_editing.as_mut() {
            editing.recipient_errors[changed] = None;
        }
        self.save_recipients(cx);
        cx.notify();
    }

    pub(super) fn check_template_recipients(&mut self, left: usize, cx: &mut Context<Self>) {
        let typed = self.typed_recipients(left, cx);
        if let Some(editing) = self.template_editing.as_mut() {
            editing.recipient_errors[left] = typed
                .iter()
                .find_map(|address| crate::app::outgoing::wrong_address(address));
            cx.notify();
        }
    }

    fn typed_recipients(&self, field: usize, cx: &App) -> Vec<String> {
        self.template_recipients[field]
            .read(cx)
            .text()
            .split([',', ';'])
            .filter(|part| !part.trim().is_empty())
            .map(nimbra_core::mail::address_of)
            .collect()
    }

    fn save_recipients(&mut self, cx: &mut Context<Self>) {
        // A new one takes them with its first text.
        let Some(id) = self.template_editing.as_ref().map(|e| e.id.clone()) else {
            return;
        };
        let typed = [0, 1, 2].map(|field| self.typed_recipients(field, cx));
        let existing = self
            .owner
            .read(cx)
            .settings
            .template(&id)
            .map(|t| [t.to.clone(), t.cc.clone(), t.bcc.clone()]);
        // Keep the last saved addresses for a slot while non-empty text has no valid
        // address yet (mid-edit of a single address), rather than wiping it before blur.
        let [to, cc, bcc] = [0, 1, 2].map(|field| {
            let valid: Vec<String> = typed[field]
                .iter()
                .filter(|a| nimbra_core::mail::is_address(a))
                .cloned()
                .collect();
            if valid.is_empty() && !typed[field].is_empty() {
                existing
                    .as_ref()
                    .map(|saved| saved[field].clone())
                    .unwrap_or_default()
            } else {
                valid
            }
        });
        self.owner.update(cx, |n, cx| {
            if n.settings.set_template_recipients(&id, &to, &cc, &bcc) {
                n.save_settings(cx);
            }
        });
        self.note_saved(cx);
    }

    /// `html` is the text as the editor has it, its pictures by their ids.
    pub(super) fn template_text_changed(&mut self, html: &str, cx: &mut Context<Self>) {
        let Some(mut template) = self.edited_template(cx) else {
            return;
        };
        if template.id.is_empty() {
            template.name = self.free_name(cx);
            template.subject = self.template_subject.read(cx).text();
        }
        let html = paste_media::expand_inline_images(html, &self.sig_images);
        let saved = self.save_edited(&template, &template.subject, &html, cx);
        if let Some(editing) = self.template_editing.as_mut() {
            editing.text_error = saved.err().map(crate::app::templates::why_not);
        }
        cx.notify();
    }

    /// The name for a new template: the one typed, or "Untitled" (then "Untitled 2" and on)
    /// while that is empty or another's, which saving would replace.
    fn free_name(&self, cx: &App) -> String {
        let settings = &self.owner.read(cx).settings;
        let free = |name: &String| settings.template_named(name).is_none();
        let typed = template_name(&self.template_name.read(cx).text());
        if !typed.is_empty() && free(&typed) {
            return typed;
        }
        let untitled = t!("compose-templates-untitled").to_string();
        std::iter::once(untitled.clone())
            .chain((2..).map(|n| format!("{untitled} {n}")))
            .find(free)
            .expect("the numbers never run out")
    }

    fn save_edited(
        &mut self,
        template: &Template,
        subject: &str,
        html: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), TemplateError> {
        let saved = self.owner.update(cx, |n, cx| {
            // Under its own name, so it takes the place of itself.
            let id = n
                .settings
                .save_template(&template.name, &template.name, subject, html)?;
            n.save_settings(cx);
            Ok(id)
        });
        let id = saved?;
        if let Some(editing) = self.template_editing.as_mut().filter(|e| e.id.is_empty()) {
            editing.id = id.clone();
            editing.name = template.name.clone();
            // The editor holds this text already: a load would lose the cursor.
            self.sig_loaded = Some(Edited::Template(id));
            self.save_recipients(cx);
        }
        self.note_saved(cx);
        Ok(())
    }

    fn say_template_error(&mut self, said: SharedString, cx: &mut Context<Self>) {
        if let Some(editing) = self.template_editing.as_mut() {
            editing.text_error = Some(said);
        }
        cx.notify();
    }

    /// A paste with a picture or files: the pictures go in at the cursor. Anything else is
    /// pasted as text.
    pub(super) fn paste_into_template(&mut self, cx: &mut Context<Self>) {
        match paste_media::read_clipboard(cx) {
            Some(ClipboardMedia::Image(bytes)) => self.add_template_pictures(
                move || paste_media::prepare_pasted_image(&bytes, 0).map(|picture| vec![picture]),
                None,
                cx,
            ),
            Some(ClipboardMedia::Files(paths))
                if paths.iter().any(|path| paste_media::is_image_path(path)) =>
            {
                self.drop_on_template(paths, None, cx);
            }
            _ => {
                if let Some(editor) = &self.sig_editor {
                    editor.paste_fallback();
                }
            }
        }
    }

    /// Files dropped (`at`, in the editor's page) or pasted: a template holds pictures only.
    pub(super) fn drop_on_template(
        &mut self,
        paths: Vec<PathBuf>,
        at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        let at = at.and_then(|at| Some(self.sig_editor.as_ref()?.page_point(at)));
        let pictures = paths
            .into_iter()
            .filter(|path| paste_media::is_image_path(path))
            .collect();
        self.add_template_pictures(
            move || paste_media::prepare_pasted_files(pictures, 0).map(|pasted| pasted.images),
            at,
            cx,
        );
    }

    /// Reads the pictures in the background, then puts them in the text if its page is
    /// still open. The editor then reports the new text, which saves it.
    fn add_template_pictures(
        &mut self,
        read: impl FnOnce() -> Result<Vec<InlineImage>, PasteError> + Send + 'static,
        mut at: Option<(f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        let session = self.sig_session;
        cx.spawn(async move |this, cx| {
            let read = cx.background_executor().spawn(async move { read() }).await;
            this.update(cx, |this, cx| {
                if this.sig_session != session || this.template_editing.is_none() {
                    return;
                }
                match (read, &this.sig_editor) {
                    (Ok(pictures), Some(editor)) => {
                        for picture in pictures {
                            editor.insert_image(
                                &picture.id,
                                &picture.data_uri,
                                at.take(),
                                picture.name.as_deref(),
                            );
                            this.sig_images.insert(picture.id.clone(), picture);
                        }
                    }
                    (Err(error), _) => this.say_template_error(error.message(), cx),
                    (Ok(_), None) => {}
                }
            })
            .ok();
        })
        .detach();
    }

    fn delete_template(&mut self, id: &str, cx: &mut Context<Self>) {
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

/// What Nimbra fills in, and variables of one's own: on a template's page.
fn variable_captions(t: &Theme) -> [AnyElement; 2] {
    use crate::app::template_variables::{NAMES, typed};
    [
        caption(
            t,
            "templates-variables",
            t!("template-variables-how", names = typed(NAMES)),
        ),
        caption(
            t,
            "templates-own-variables",
            t!(
                "template-variables-own",
                own = "{{amount}}",
                backup = "{{to_first_name|there}}"
            ),
        ),
    ]
}

/// A line of small text under a group.
fn caption(t: &Theme, id: &'static str, said: SharedString) -> AnyElement {
    div()
        .id(id)
        .role(Role::Label)
        .aria_label(said.clone())
        .px(dp(4.))
        .mt(dp(-4.))
        .child(meta(said, t.text3))
        .into_any_element()
}

//! Templates: messages saved to start others from, as Gmail's. The composer's Templates
//! button lists them (with a search) to put one into the message, saves what is written as
//! one, or opens Settings › Composing, where they are renamed and deleted. They are kept in
//! the settings (`Settings::templates`), every account's, on this computer only.
//!
//! A template is the subject and the message, with its formatting and pictures: never the
//! attachments, signature or quote. Saving one leaves the recipients out, and Settings can
//! give it some, added to the message it is put into. Put into a message, it goes where the
//! cursor was (or fills a message with nothing written), and fills the subject only when
//! that is empty, so a reply keeps its "Re:". Saved under a name one already has, it takes
//! that one's place: that is how a template is changed.

use nimbra_core::settings::{Template, TemplateError};

use super::*;

/// What an item of the Templates menu does.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum TemplateChoice {
    /// Puts the template with this id into the message.
    Insert(String),
    /// Nothing saved yet: says how to make one.
    None,
    /// Save as template…: asks for a name.
    Save,
    /// Settings › Composing, on the templates.
    Manage,
}

/// The composer's "Save as template" question: the name field, and why the last try was
/// refused.
pub(super) struct TemplateAsk {
    pub(super) name: Entity<TextInput>,
    pub(super) error: Option<SharedString>,
    _input: gpui::Subscription,
}

impl Composer {
    /// Something written in the message itself (not its signature, quote or fields): what
    /// Save as template needs.
    pub(super) fn body_written(&self, cx: &App) -> bool {
        if self.rich {
            !self.text.trim().is_empty() || crate::paste_media::has_inline_images(&self.html)
        } else {
            self.lines
                .iter()
                .any(|l| !l.read(cx).text().trim().is_empty())
        }
    }

    /// The variables `template` has and this message does not: put into it, they left their
    /// values here.
    fn variables_lost(&self, template: &Template, cx: &App) -> Vec<String> {
        let mut lost = template_variables::used([template.subject.as_str(), &template.html]);
        if !lost.is_empty() {
            let typed = self.typed(cx);
            let body = if self.rich { &self.html } else { &typed };
            let kept = template_variables::used([self.subject.read(cx).text().as_str(), body]);
            lost.retain(|name| !kept.contains(name));
        }
        lost
    }
}

/// Why a template could not be saved, renamed or put back.
pub(super) fn why_not(error: TemplateError) -> SharedString {
    match error {
        TemplateError::Empty => t!("compose-templates-empty"),
        TemplateError::TooLarge => t!("compose-templates-too-large"),
        TemplateError::NoRoom => t!("compose-templates-no-room"),
        TemplateError::Full => t!(
            "compose-templates-full",
            n = nimbra_core::settings::MAX_TEMPLATES
        ),
        TemplateError::NameTaken => t!("compose-templates-taken"),
    }
}

/// The template a key picks in a menu of templates, from 0: 1 to 9. A French or Belgian
/// keyboard types a digit with Shift only, so there the same keys pick without it.
pub(super) fn picked_by(keystroke: &gpui::Keystroke, cx: &App) -> Option<usize> {
    let held = keystroke.modifiers;
    if held.control || held.alt || held.platform || held.function {
        return None;
    }
    let mut typed = keystroke.key.chars();
    let key = typed.next().filter(|_| typed.next().is_none())?;
    let digit = match key {
        '1'..='9' => key.to_digit(10)?,
        _ if !held.shift && azerty(cx.keyboard_layout().id()) => azerty_digit(key)?,
        _ => return None,
    };
    Some(digit as usize - 1)
}

/// Whether a keyboard layout, by its system's name for it, has its digits under Shift.
fn azerty(layout: &str) -> bool {
    let layout = layout.to_lowercase();
    let named = ["azerty", "belgian"].iter().any(|n| layout.contains(n));
    let french = layout.ends_with(".french") || layout.contains(".french-");
    named || french || matches!(layout.as_str(), "fr" | "be" | "0000040c" | "0000080c")
}

/// The digit on an AZERTY key, by what the key types without Shift (a Mac's and a PC's).
fn azerty_digit(key: char) -> Option<u32> {
    Some(match key {
        '&' => 1,
        'é' => 2,
        '"' => 3,
        '\'' => 4,
        '(' => 5,
        '§' | '-' => 6,
        'è' => 7,
        '!' | '_' => 8,
        'ç' => 9,
        _ => return None,
    })
}

impl Nimbra {
    /// The Templates menu's items, kept in `template_choices`, and the templates as the
    /// picker lists them (searched by name and subject).
    pub(super) fn template_items(
        &mut self,
        menu: Menu,
        t: &Theme,
        cx: &App,
    ) -> (
        Vec<(&'static str, SharedString, Hsla)>,
        Vec<labels::PickLabel>,
    ) {
        let mut choices: Vec<TemplateChoice> = self
            .settings
            .templates
            .iter()
            .map(|template| TemplateChoice::Insert(template.id.clone()))
            .collect();
        if choices.is_empty() {
            choices.push(TemplateChoice::None);
        }
        // Nothing is written yet to save, answering with one.
        if menu == Menu::Templates {
            choices.push(TemplateChoice::Save);
        }
        choices.push(TemplateChoice::Manage);
        let written = self.compose.as_ref().is_some_and(|c| c.body_written(cx));
        let items = choices
            .iter()
            .map(|choice| match choice {
                TemplateChoice::Insert(id) => {
                    let name = self
                        .settings
                        .template(id)
                        .map(|t| t.name.clone())
                        .unwrap_or_default();
                    ("file-text", short(&name, 60), t.text2)
                }
                TemplateChoice::None => ("file-text", t!("compose-templates-none"), t.text3),
                // Greyed with nothing written to save.
                TemplateChoice::Save => (
                    "file-plus",
                    t!("compose-templates-save"),
                    if written { t.text2 } else { t.text3 },
                ),
                TemplateChoice::Manage => ("settings", t!("compose-templates-manage"), t.text2),
            })
            .collect();
        let tree = self
            .settings
            .templates
            .iter()
            .enumerate()
            .map(|(item, template)| labels::PickLabel {
                item,
                depth: 0,
                own: template.name.clone(),
                whole: template.name.clone(),
                above: Vec::new(),
                parent: false,
                inbox: false,
                also: template.subject.clone(),
                note: String::new(),
            })
            .collect();
        self.template_choices = choices;
        (items, tree)
    }

    /// T, in the window `shown_in` when it is not the main one: the templates, to answer
    /// with one. With none, says so there.
    pub(super) fn pick_answer(
        &mut self,
        shown_in: Option<gpui::AnyWindowHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.settings.templates.is_empty() {
            return self.toggle_menu(Menu::ReplyWith, window, cx);
        }
        self.say_in(shown_in, t!("compose-templates-none-yet"));
        cx.notify();
    }

    /// Answers the open conversation with the template at `index` of the menu T opened, in
    /// the window it was opened in. It is written, never sent.
    pub(super) fn reply_with(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(TemplateChoice::Insert(id)) = self.template_choices.get(index).cloned() else {
            return self.template_chosen(index, cx);
        };
        match self.more_from.and_then(|h| h.downcast::<MessageWindow>()) {
            Some(host) => {
                let this = cx.weak_entity();
                cx.defer(move |cx| {
                    host.update(cx, |host, window, cx| {
                        this.update(cx, |this, _| this.answer_with = Some(id)).ok();
                        host.reply(ComposeKind::Reply, window, cx);
                        this.update(cx, |this, _| this.answer_with = None).ok();
                    })
                    .ok();
                })
            }
            None => {
                self.answer_with = Some(id);
                self.open_compose(ComposeKind::Reply, cx);
                self.answer_with = None;
            }
        }
    }

    /// The answer just opened starts with the template it was asked for with, its variables
    /// filled in; one already being written has it put in, as from the composer's menu.
    pub(super) fn start_with_template(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.answer_with.take() else {
            return;
        };
        let written = self.compose.as_ref().is_some_and(|c| c.body_written(cx));
        let Some(template) = self.settings.template(&id).filter(|_| !written) else {
            return self.insert_template(&id, cx);
        };
        if let Some(composer) = self.compose.as_mut() {
            composer.add_recipients([&template.to, &template.cc, &template.bcc], cx);
        }
        let (_, html, missing) = self.filled_template("", &template.html, cx);
        let text = nimbra_core::signature::to_text(&html);
        // The editor may still be starting: it opens with it.
        if let Some(composer) = self.compose.as_mut().filter(|c| c.rich) {
            composer.text = text.clone();
            composer.html = html.clone();
            composer.load = Some(html);
            composer.focus_body = true;
        }
        // In the plain fields too, as a draft's is: the editor may turn out not to start.
        self.replace_plain_lines(&text, cx);
        self.say_missing(missing);
        cx.notify();
    }

    /// Names the variables a template put into the message had nothing to say for.
    fn say_missing(&mut self, missing: Vec<String>) {
        if !missing.is_empty() {
            let names = template_variables::typed(missing);
            self.notice = Some(t!("template-variables-missing", names = names));
        }
    }

    /// The Templates menu, above the composer's button (`at`: the button's top left, in
    /// window points).
    pub(super) fn open_templates_menu(
        &mut self,
        at: (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .compose
            .as_ref()
            .is_none_or(|c| c.template_ask.is_some())
        {
            return;
        }
        self.menu_at = at;
        self.toggle_menu(Menu::Templates, window, cx);
    }

    /// A pick in the Templates menu.
    pub(super) fn template_chosen(&mut self, index: usize, cx: &mut Context<Self>) {
        match self.template_choices.get(index).cloned() {
            Some(TemplateChoice::Insert(id)) => self.insert_template(&id, cx),
            Some(TemplateChoice::Save) => self.ask_template_name(cx),
            Some(TemplateChoice::Manage) => self.open_settings_with(
                Some(settings_window::Tab::Composing),
                None,
                false,
                Some("templates"),
                cx,
            ),
            Some(TemplateChoice::None) | None => {}
        }
    }

    /// Whether Save as template is asking for a name.
    pub(super) fn naming_template(&self) -> bool {
        self.compose
            .as_ref()
            .is_some_and(|c| c.template_ask.is_some())
    }

    /// Puts the template `id` into the message (`editor::insert_template`), and its subject
    /// into an empty subject, their variables filled in (`template_variables.rs`). Its
    /// recipients are added to the message's.
    pub(super) fn insert_template(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(template) = self.settings.template(id) else {
            return;
        };
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        // First: the variables name the first person in To.
        composer.add_recipients([&template.to, &template.cc, &template.bcc], cx);
        let subject_empty = composer.subject.read(cx).text().trim().is_empty();
        let subject = if subject_empty { &template.subject } else { "" };
        let (subject, html, missing) = self.filled_template(subject, &template.html, cx);
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        if !subject.is_empty() {
            composer
                .subject
                .update(cx, |input, cx| input.set(subject, usize::MAX, cx));
        }
        if composer.rich {
            composer.focus_body = true;
            self.pending_focus = Some(self.editor_focus.clone());
            // Its pictures by their ids, as pasted ones: the page would otherwise send them
            // whole with every key typed after.
            let html = crate::paste_media::ingest_data_images(&html, &mut composer.inline_images);
            // One with a table, say, that the app's own editor can't hold: the message goes
            // on in the editor page, which puts it in once it is made.
            #[cfg(target_os = "linux")]
            let page = self.editor.as_ref().is_some_and(|e| e.is_native())
                && !crate::editor::EditorView::wants_native(true, || {
                    crate::rich_editor::html::fits(&html, false)
                });
            #[cfg(not(target_os = "linux"))]
            let page = false;
            if page {
                #[cfg(target_os = "linux")]
                {
                    composer.needs_page = Some(true);
                    composer.template_next = Some(html);
                }
            } else if let Some(editor) = &self.editor {
                for (id, img) in &composer.inline_images {
                    if html.contains(id.as_str()) {
                        editor.put_image(id, &img.data_uri);
                    }
                }
                editor.insert_template(&html);
            }
        } else {
            // The plain composer (no web editor): after what is written, a line apart.
            let text = nimbra_core::signature::to_text(&html);
            let written = composer
                .lines
                .iter()
                .map(|line| line.read(cx).text())
                .collect::<Vec<_>>()
                .join("\n");
            let whole = if written.trim().is_empty() {
                text
            } else {
                format!("{}\n\n{text}", written.trim_end())
            };
            self.replace_plain_lines(&whole, cx);
            self.back_to_message(cx);
        }
        self.composer_changed(cx);
        self.say_missing(missing);
        cx.notify();
    }

    /// What Save as template keeps: the subject and the message as it would be sent
    /// (its pictures in it), without the signature or the quote.
    fn template_of_message(&self, cx: &App) -> Option<(String, String)> {
        let composer = self.compose.as_ref()?;
        let html = if composer.rich {
            crate::paste_media::expand_inline_images(&composer.html, &composer.inline_images)
        } else {
            let text = composer
                .lines
                .iter()
                .map(|line| line.read(cx).text())
                .collect::<Vec<_>>()
                .join("\n");
            crate::editor::text_to_html(&text)
        };
        Some((composer.subject.read(cx).text(), html))
    }

    /// Save as template…: asks for its name, the subject's (or the message's first line)
    /// to start with, all of it picked so typing replaces it.
    pub(super) fn ask_template_name(&mut self, cx: &mut Context<Self>) {
        let written = self.compose.as_ref().is_some_and(|c| c.body_written(cx));
        if !written {
            self.notice = Some(t!("compose-templates-empty"));
            cx.notify();
            return;
        }
        let subject = self
            .compose
            .as_ref()
            .map(|c| c.subject.read(cx).text())
            .unwrap_or_default();
        let first_line = self
            .compose
            .as_ref()
            .and_then(|c| {
                let text = if c.rich {
                    c.text.clone()
                } else {
                    c.lines
                        .iter()
                        .map(|l| l.read(cx).text())
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                text.lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .map(str::to_string)
            })
            .unwrap_or_default();
        let name = nimbra_core::settings::template_name(if subject.trim().is_empty() {
            &first_line
        } else {
            &subject
        });
        let t = self.theme();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(cx, &t!("compose-templates-name"), t.faint, t.violet);
            input.set_label(t!("compose-templates-name"));
            input.set(name, usize::MAX, cx);
            input.select_all_text(cx);
            input
        });
        let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Enter => this.answer_template(true, cx),
            InputEvent::Changed => {
                if let Some(ask) = this.compose.as_mut().and_then(|c| c.template_ask.as_mut()) {
                    ask.error = None;
                }
                cx.notify();
            }
            _ => {}
        });
        self.pending_focus = Some(input.read(cx).focus_handle(cx));
        if let Some(composer) = self.compose.as_mut() {
            composer.template_ask = Some(TemplateAsk {
                name: input,
                error: None,
                _input: subscription,
            });
        }
        cx.notify();
    }

    /// The answer to "Save as template": saved (under the name typed, in place of one so
    /// named) or let go. A refusal stays in the question, said under the name.
    pub(super) fn answer_template(&mut self, save: bool, cx: &mut Context<Self>) {
        let Some(ask) = self.compose.as_ref().and_then(|c| c.template_ask.as_ref()) else {
            return;
        };
        if save {
            let name = ask.name.read(cx).text();
            let Some((subject, html)) = self.template_of_message(cx) else {
                return;
            };
            match self.settings.save_template(
                &name,
                &t!("compose-templates-untitled"),
                &subject,
                &html,
            ) {
                Ok(id) => {
                    self.save_settings(cx);
                    let name = self
                        .settings
                        .template(&id)
                        .map(|t| t.name.clone())
                        .unwrap_or_default();
                    self.notice = Some(t!("compose-templates-saved", name = name));
                }
                Err(error) => {
                    let said = why_not(error);
                    if let Some(ask) = self.compose.as_mut().and_then(|c| c.template_ask.as_mut()) {
                        ask.error = Some(said);
                    }
                    cx.notify();
                    return;
                }
            }
        }
        if let Some(composer) = self.compose.as_mut() {
            composer.template_ask = None;
        }
        self.back_to_message(cx);
        cx.notify();
    }

    /// "Save as template" over the composer, as "Save this draft?" is.
    pub(super) fn template_dialog(
        &self,
        t: &Theme,
        docked: bool,
        full: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let ask = self.compose.as_ref()?.template_ask.as_ref()?;
        let typed = ask.name.read(cx).text();
        // Left empty, it is saved as Untitled, which may be there already.
        let name = if nimbra_core::settings::template_name(&typed).is_empty() {
            t!("compose-templates-untitled").to_string()
        } else {
            typed
        };
        let replaces = self.settings.template_named(&name);
        let lost = match replaces {
            Some(old) => self.compose.as_ref()?.variables_lost(old, cx),
            None => Vec::new(),
        };
        let save_label = if replaces.is_some() {
            t!("compose-templates-replace")
        } else {
            t!("compose-templates-do-save")
        };
        let note = match (&ask.error, &replaces) {
            (Some(error), _) => Some((error.clone(), t.rose)),
            (None, Some(_)) if !lost.is_empty() => {
                let names = template_variables::typed(lost);
                Some((t!("template-variables-lost", names = names), t.amber))
            }
            (None, Some(_)) => Some((t!("compose-templates-replaces"), t.amber)),
            // How to change one, till the warning says it.
            _ => Some((t!("compose-templates-replace-how"), t.text3)),
        };
        Some(
            div()
                .id("template-ask")
                .role(gpui::Role::Dialog)
                .aria_label(t!("compose-templates-save-title"))
                .aria_description(t!("compose-templates-save-detail"))
                // Esc lets it go (back to writing); Return saves, from the name field.
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                    if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                        cx.stop_propagation();
                        this.answer_template(false, cx);
                    }
                }))
                .absolute()
                .top(dp(-1.))
                .left(dp(if docked { 0. } else { -1. }))
                .right(dp(if docked { 0. } else { -1. }))
                .bottom(dp(if docked { 0. } else { -1. }))
                .flex()
                .items_center()
                .justify_center()
                .when(!full && !docked, |d| d.rounded(dp(18.)))
                .px(dp(16.))
                .bg(t.scrim)
                .occlude()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(dp(14.))
                        .w(dp(440.))
                        .max_w_full()
                        .p(dp(22.))
                        .rounded(dp(16.))
                        .bg(t.raised)
                        .border_1()
                        .border_color(t.border)
                        .shadow(vec![shadow(c(0x000000, 0.35), 18., 50., -8.)])
                        .child(title_text(&t!("compose-templates-save-title"), 18., t.text))
                        .child(meta(t!("compose-templates-save-detail"), t.text2))
                        .child(
                            div()
                                .px(dp(12.))
                                .py(dp(8.))
                                .rounded(dp(10.))
                                .bg(t.hover)
                                .border_1()
                                .border_color(t.border)
                                .text_size(dp(14.))
                                .child(ask.name.clone()),
                        )
                        .children(note.map(|(said, color)| {
                            div()
                                .id("template-ask-note")
                                .role(gpui::Role::Status)
                                .aria_live(gpui::Live::Polite)
                                .aria_label(said.clone())
                                .mt(dp(-6.))
                                .child(meta(said, color))
                        }))
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("compose-cancel"),
                                        Some("esc"),
                                    )
                                    .id("template-cancel")
                                    .a11y_button(t!("compose-cancel"))
                                    .aria_keyshortcuts("Esc")
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.answer_template(false, cx)
                                        }),
                                    )
                                    .into_any_element(),
                                    crate::ui::glow(
                                        button(t, ButtonKind::Primary, &save_label, Some("↵"))
                                            .id("template-save")
                                            .a11y_button(save_label.clone())
                                            .aria_keyshortcuts(crate::shortcuts::shown("↵"))
                                            .press_soft()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.answer_template(true, cx)
                                            })),
                                        "template-save",
                                        true,
                                    )
                                    .into_any_element(),
                                ],
                            )
                            .pt(dp(4.)),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod key_tests {
    use super::*;

    #[test]
    fn digits_without_shift_are_known_on_french_keyboards_only() {
        for layout in [
            "com.apple.keylayout.French",
            "com.apple.keylayout.French-PC",
            "com.apple.keylayout.ABC-AZERTY",
            "com.apple.keylayout.Belgian",
            "0000040C",
        ] {
            assert!(azerty(layout), "{layout}");
        }
        for layout in [
            "com.apple.keylayout.US",
            "com.apple.keylayout.CanadianFrench-PC",
            "com.apple.keylayout.SwissFrench",
            "zed.keyboard.example",
            "00000409",
        ] {
            assert!(!azerty(layout), "{layout}");
        }
        let mac: Vec<_> = "&é\"'(§è!ç".chars().filter_map(azerty_digit).collect();
        let pc: Vec<_> = "&é\"'(-è_ç".chars().filter_map(azerty_digit).collect();
        assert_eq!(mac, (1..=9).collect::<Vec<_>>());
        assert_eq!(pc, mac);
    }
}

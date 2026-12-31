//! A conversation's note in the reader and the list (`crate::notes`): a card in the notes'
//! colour under the subject, which a click (or N, or Add note in a ⋯ or row menu) turns
//! into a field to write it in, in place; and its first line under its row's preview.

use super::reader_keys::{AsStop as _, Scope, StopNext, StopPrev, link_stop};
use super::selection::Place;
use super::*;
use crate::notes;

/// The card's padding at its sides, its icon, and the gap after it.
const CARD_PAD: f32 = 14.;
const CARD_ICON: f32 = 16.;
const CARD_GAP: f32 = 10.;
/// The room its buttons need to say their keys too, on one line.
const KEYS_FROM: f32 = 440.;

/// Its buttons' stops for the keyboard (`reader_keys`), after its field.
const BUTTONS: [&str; 3] = ["note-save", "note-cancel", "note-delete"];

/// Whether one of the note's buttons has the keys.
pub(super) fn on_buttons(stops: &Scope, window: &Window) -> bool {
    BUTTONS.iter().any(|id| stops.is_on(id, window))
}

/// A row's note pill: a line of the row's text, and a little room around it.
fn pill_h(text: &RowText) -> f32 {
    text.second + 6.
}

/// The room a note adds under its row (its slot holds this less the gap between slots).
pub(super) fn noted_h(text: &RowText) -> f32 {
    LINE_GAP + pill_h(text) + 3.
}

/// A row's note's fill and edge. On a tinted row (`plain`: the list's own surface) the fill
/// is solid, over that surface: neither the tint nor the row's hover or selected wash shows
/// through it.
fn row_note_colors(t: &Theme, color: Option<u32>, plain: Option<Hsla>) -> (Hsla, Hsla) {
    let (fill, edge) = notes::colors(t, color);
    let fill = plain.map_or(fill, |plain| crate::theme::over(fill, plain));
    (fill, edge)
}

/// A note being written: where (the main window's reader, or a message window), whose, and
/// its field, where ⌘Return saves it. A conversation's note is written in one place at a
/// time, and what was typed stays with the conversation until it is saved or let go of (Esc,
/// Cancel): opening another conversation or closing the window loses nothing.
pub(super) struct NoteEdit {
    place: Place,
    key: ThreadKey,
    /// The conversation's subject, kept with the note.
    subject: String,
    input: Entity<TextInput>,
    /// Something was typed in it.
    changed: bool,
    _heard: gpui::Subscription,
}

#[cfg(test)]
impl NoteEdit {
    pub(super) fn place(&self) -> &Place {
        &self.place
    }
}

impl Nimbra {
    /// The note on `mail`'s conversation, if it has one.
    pub(super) fn note_of(&self, mail: &Mail) -> Option<notes::Note> {
        notes::get(self.account_of(mail), &message_window::key_of(mail))
    }

    /// Whether a search finds `mail` by its note (`notes::Asks`): its note or subject has
    /// the words, and with has:note it has a note at all.
    pub(super) fn note_found(&self, mail: &Mail, asks: &notes::Asks) -> bool {
        asks.words().is_some_and(|words| {
            self.note_of(mail).is_some_and(|note| {
                notes::has_words(&format!("{} {}", note.text, note.subject), words)
            })
        })
    }

    /// The card at the top of the open conversation: its note, or the field it is written
    /// in, in the same place. Nothing for a conversation with neither. In a column `width`
    /// wide: in a narrow one its buttons leave out their keys, and wrap.
    pub(super) fn note_card(
        &self,
        t: &Theme,
        m: &Mail,
        width: f32,
        place: &Place,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (bg, edge) = notes::colors(t, self.look.note_color);
        let card = div()
            .id("note-card")
            .debug_selector(|| "note-card".into())
            .flex()
            .items_start()
            .gap(dp(CARD_GAP))
            .text_color(t.text);
        let glyph = || icon("sticky-note", CARD_ICON, t.text2).flex_none();
        let stops = self.stops_now.borrow().clone();
        if let Some(edit) = self.note_edits.iter().find(|e| e.place == *place) {
            let had = self.note_of(m).is_some();
            let room = width - 2. * CARD_PAD - CARD_ICON - CARD_GAP;
            let (saved, cancelled, deleted) = (place.clone(), place.clone(), place.clone());
            let key = |key: &'static str| (room >= KEYS_FROM).then_some(key);
            // Never wider than the card: alone on its line, its words wrap in it.
            let fits = |b: Div| b.flex_shrink(1.).min_w(dp(0.)).max_w_full().relative();
            let (save, cancel) = (t!("notes-save"), t!("app-cancel"));
            // Its key said too, also where there is no room to show it.
            let save_key = crate::a11y::listening().then(|| crate::shortcuts::shown("⌘↵"));
            let actions = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(dp(8.))
                .child(
                    fits(button(t, ButtonKind::Secondary, &save, key("⌘↵")))
                        .id("note-save")
                        .debug_selector(|| "note-save".into())
                        .a11y_button(save)
                        .when_some(save_key, |d, key| d.aria_keyshortcuts(key))
                        .reader_stop(self.key_stop("note-save", cx), 9., t.violet)
                        .on_click(cx.listener(move |this, _, _, cx| this.save_note(&saved, cx))),
                )
                .child(
                    fits(button(t, ButtonKind::Ghost, &cancel, key("esc")))
                        .id("note-cancel")
                        .debug_selector(|| "note-cancel".into())
                        .a11y_button(cancel)
                        .reader_stop(self.key_stop("note-cancel", cx), 9., t.violet)
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.close_note(&cancelled, cx)),
                        ),
                )
                .when(had, |d| {
                    d.child(
                        fits(crate::ui::icon_button(t, "trash"))
                            .ml_auto()
                            .id("note-delete")
                            .debug_selector(|| "note-delete".into())
                            .press(t)
                            .role(gpui::Role::Button)
                            .labelled_tip(t.dark, t!("notes-delete"), "")
                            .reader_stop(self.key_stop("note-delete", cx), 8., t.violet)
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.delete_note(&deleted, cx)),
                            ),
                    )
                });
            let field = div()
                .relative()
                .child(edit.input.clone())
                // Tab goes on to the buttons, and Shift-Tab back out of the card.
                .children(stops.map(|s| s.field(edit.input.read(cx).focus_handle(cx))))
                .capture_action(|_: &crate::input::Tab, window, cx| {
                    cx.stop_propagation();
                    window.dispatch_action(Box::new(StopNext), cx);
                })
                .capture_action(|_: &crate::input::BackTab, window, cx| {
                    cx.stop_propagation();
                    window.dispatch_action(Box::new(StopPrev), cx);
                });
            return Some(
                card.px(dp(CARD_PAD))
                    .py(dp(10.))
                    .rounded(dp(12.))
                    .bg(bg)
                    .border_1()
                    .border_color(edge)
                    .role(gpui::Role::Group)
                    .aria_label(if had {
                        t!("notes-edit")
                    } else {
                        t!("notes-add")
                    })
                    .child(glyph().mt(dp(2.)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(dp(0.))
                            .gap(dp(10.))
                            .child(field)
                            .child(actions),
                    )
                    .into_any_element(),
            );
        }
        let note = self.note_of(m)?;
        let key = self.thread_key(m);
        let subject = m.shown_subject().to_string();
        let edit = {
            let place = place.clone();
            move |this: &mut Self, cx: &mut Context<Self>| match &place {
                Place::Main(_) => {
                    if let Some(row) = this.row_of(&key.0, &key.1) {
                        this.edit_note(row, cx);
                    }
                }
                Place::Window(_) => {
                    this.write_note_in(place.clone(), key.clone(), subject.clone(), cx);
                }
            }
        };
        let pressed = edit.clone();
        Some(
            // Its text is read as a note; a click anywhere on it changes it, and for the
            // keyboard and a screen reader its icon is the button that does.
            card.role(gpui::Role::Note)
                .aria_label(note.text.clone())
                .cursor_pointer()
                .child(
                    div()
                        .id("note-edit")
                        .a11y_button(t!("notes-edit"))
                        .relative()
                        .flex_none()
                        .mt(dp(2.))
                        .child(glyph())
                        .reader_stop(self.key_stop("note-edit", cx), 4., t.violet)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            pressed(this, cx);
                        })),
                )
                .child(div().relative().flex_1().min_w(dp(0.)).child(linked(
                    t,
                    note.text,
                    self.account_of(m),
                    stops.as_ref(),
                    cx,
                )))
                .tooltip(crate::ui::tip(
                    t.dark,
                    t!("notes-edit"),
                    crate::shortcuts::label("note"),
                ))
                .on_click(cx.listener(move |this, _, _, cx| edit(this, cx)))
                .into_any_element(),
        )
    }

    /// The first line of row `i`'s note, in a pill under its preview (Settings › Appearance
    /// › Notes): as wide as it, at most `most` letters, as the preview's line is. A click
    /// opens the conversation at its note, to change it.
    pub(super) fn row_note(
        &self,
        t: &Theme,
        plain: Option<Hsla>,
        i: usize,
        most: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let line = self
            .note_of(&self.mails[i])
            .map(|n| short(&notes::one_line(&n.text), most))
            .unwrap_or_default();
        let (bg, edge) = row_note_colors(t, self.look.note_color, plain);
        let text = self.row_text();
        div()
            .id(("row-note", i))
            .role(gpui::Role::Button)
            .aria_label(t!("notes-edit"))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(6.))
            .min_w(dp(0.))
            .max_w_full()
            .h(dp(pill_h(&text)))
            .mt(dp(3.))
            .px(dp(8.))
            .rounded(dp(7.))
            .bg(bg)
            .border_1()
            .border_color(edge)
            .text_size(dp(text.size - 0.5))
            .text_color(t.text)
            .child(icon("sticky-note", text.size, t.text2).flex_none())
            .child(div().min_w(dp(0.)).truncate().child(line))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.edit_note(i, cx)
            }))
    }

    /// Opens row `i` in the reader with its note's field (Add note, N, a click on a note).
    pub(super) fn edit_note(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(m) = self.mails.get(i) else {
            return;
        };
        let key = self.thread_key(m);
        let subject = m.shown_subject().to_string();
        // No split: the conversation in the list's place, where its note is.
        if i != self.selected || self.picked.len() >= 2 || self.list_fills() {
            self.picked.clear();
            self.open(i);
            self.show_list(false, cx);
            self.open_selected(cx);
        }
        let focus = self.write_note_in(Place::Main(key.clone()), key, subject, cx);
        self.pending_focus = Some(focus);
    }

    /// Puts the note's field in `place`, with what was typed for it and not saved yet, or
    /// else the note `key` has now, and gives back what takes the keyboard there (a message
    /// window gives it that itself, as it draws).
    pub(super) fn write_note_in(
        &mut self,
        place: Place,
        key: ThreadKey,
        subject: String,
        cx: &mut Context<Self>,
    ) -> FocusHandle {
        cx.notify();
        if let Some(edit) = self
            .note_edits
            .iter_mut()
            .find(|e| e.key == key && e.changed)
        {
            edit.place = place;
            return edit.input.read(cx).focus_handle(cx);
        }
        let text = notes::get(&key.1, &key.0)
            .map(|n| n.text)
            .unwrap_or_default();
        let t = self.theme();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(cx, &t!("notes-placeholder"), t.text3, t.violet);
            input.multiline();
            input.set(text, usize::MAX, cx);
            input
        });
        let _heard = cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
            let Some(edit) = this.note_edits.iter_mut().find(|e| e.input == input) else {
                return;
            };
            match event {
                InputEvent::Changed => edit.changed = true,
                InputEvent::Enter => {
                    let place = edit.place.clone();
                    this.save_note(&place, cx);
                }
                _ => {}
            }
        });
        let focus = input.read(cx).focus_handle(cx);
        self.note_edits.retain(|e| e.key != key);
        self.note_edits.push(NoteEdit {
            place,
            key,
            subject,
            input,
            changed: false,
            _heard,
        });
        focus
    }

    /// What has the keyboard while a note is written in `place`.
    pub(super) fn note_field(&self, place: &Place, cx: &App) -> Option<FocusHandle> {
        let edit = self.note_edits.iter().find(|e| e.place == *place)?;
        Some(edit.input.read(cx).focus_handle(cx))
    }

    /// Whether `focus` is the field of a note being written, here or for a conversation that
    /// is not shown now.
    pub(super) fn owns_note_field(&self, focus: &FocusHandle, cx: &App) -> bool {
        self.note_edits
            .iter()
            .any(|e| e.input.read(cx).focus_handle(cx) == *focus)
    }

    /// Whether the note being written in `place` (whose stops are `stops`) has the keys, in
    /// its field or on one of its buttons: then Esc lets it go.
    pub(super) fn note_has_keys(
        &self,
        place: &Place,
        stops: &Scope,
        window: &Window,
        cx: &App,
    ) -> bool {
        self.note_field(place, cx)
            .is_some_and(|field| field.is_focused(window) || on_buttons(stops, window))
    }

    /// Esc in the main window: lets go of the open conversation's note if it has the keys.
    /// Whether it did.
    pub(super) fn close_note_with_keys(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(m) = self.mails.get(self.selected) else {
            return false;
        };
        let place = Place::Main(self.thread_key(m));
        let has = self.note_has_keys(&place, &self.reader_stops, window, cx);
        if has {
            self.close_note(&place, cx);
        }
        has
    }

    /// Another conversation opens in the main window: a note there with something typed
    /// stays for when its conversation is open again, an untouched one goes.
    pub(super) fn leave_note_edits(&mut self) {
        self.note_edits
            .retain(|e| e.changed || !matches!(e.place, Place::Main(_)));
    }

    /// A message window closes: what was typed in its note goes on in the main window's
    /// reader, an untouched one goes.
    pub(super) fn leave_note_in(&mut self, place: &Place, cx: &mut Context<Self>) {
        self.note_edits.retain(|e| e.changed || e.place != *place);
        if let Some(edit) = self.note_edits.iter_mut().find(|e| e.place == *place) {
            edit.place = Place::Main(edit.key.clone());
        }
        cx.notify();
    }

    /// An account goes: what was typed for its notes goes with it.
    pub(super) fn drop_note_edits(&mut self, account: &str) {
        self.note_edits.retain(|e| e.key.1 != account);
    }

    /// N and Add note: the open conversation's note, to write or change.
    pub(super) fn edit_open_note(&mut self, cx: &mut Context<Self>) {
        if self.picked.len() < 2 && self.mails.get(self.selected).is_some() {
            self.edit_note(self.selected, cx);
        }
    }

    fn save_note(&mut self, place: &Place, cx: &mut Context<Self>) {
        if let Some(edit) = self.note_edits.iter().find(|e| e.place == *place) {
            let text = edit.input.read(cx).text();
            let (key, subject) = (edit.key.clone(), edit.subject.clone());
            self.write_note(key, &text, &subject, cx);
        }
        self.close_note(place, cx);
    }

    fn delete_note(&mut self, place: &Place, cx: &mut Context<Self>) {
        if let Some(edit) = self.note_edits.iter().find(|e| e.place == *place) {
            self.write_note(edit.key.clone(), "", "", cx);
        }
        self.close_note(place, cx);
    }

    /// Writes a conversation's note; one deleted (Delete, or saved blank) says so, with
    /// Undo to bring it back.
    fn write_note(&mut self, key: ThreadKey, text: &str, subject: &str, cx: &mut Context<Self>) {
        let before = notes::get(&key.1, &key.0);
        if notes::set(&key.1, &key.0, text, subject)
            && text.trim().is_empty()
            && let Some(note) = before
        {
            let said = t!("notes-deleted");
            self.notice_action = Some((said.clone(), NoticeAction::RestoreNote(key, note)));
            self.notice = Some(said);
            cx.notify();
        }
    }

    /// Undo on the notice of a deleted note: it is back as it was.
    pub(super) fn restore_note(&mut self, key: ThreadKey, note: notes::Note) {
        notes::set(&key.1, &key.0, &note.text, &note.subject);
    }

    /// Lets the field in `place` go, unsaved (Esc, Cancel), and gives the keyboard back to
    /// the mail (a message window does so itself, as it draws).
    pub(super) fn close_note(&mut self, place: &Place, cx: &mut Context<Self>) {
        self.note_edits.retain(|e| e.place != *place);
        if matches!(place, Place::Main(_)) {
            self.pending_focus = Some(self.focus.clone());
        }
        cx.notify();
    }
}

/// A note's text with its links (`notes::links`): a web address opens in the browser, an
/// email address starts a message to it from `account`, by a click or by the keyboard (each
/// is one of `stops`). A click elsewhere on it reaches the card, to change it.
fn linked(t: &Theme, text: String, account: &str, stops: Option<&Scope>, cx: &App) -> AnyElement {
    let links = notes::links(&text);
    if links.is_empty() {
        return text.into_any_element();
    }
    let style = gpui::HighlightStyle {
        color: Some(t.violet),
        underline: Some(gpui::UnderlineStyle {
            thickness: px(1.),
            color: Some(t.violet.opacity(0.5)),
            wavy: false,
        }),
        ..Default::default()
    };
    let highlights = links.iter().map(|(range, _)| (range.clone(), style));
    let words = text.clone();
    let styled = StyledText::new(text).with_highlights(highlights);
    let layout = styled.layout().clone();
    let link_stops: Vec<AnyElement> = links
        .iter()
        .enumerate()
        .filter_map(|(n, (range, url))| {
            let (url, account) = (url.clone(), account.to_string());
            let label = words.get(range.clone()).unwrap_or(&url).to_string();
            let open = move |window: &mut Window, cx: &mut App| {
                super::reading::open_mail_link(&url, "", None, &account, window, cx)
            };
            Some(
                link_stop(
                    stops?,
                    ("note-link", n).into(),
                    label.into(),
                    range.clone(),
                    layout.clone(),
                    std::rc::Rc::new(open),
                    t.violet,
                    cx,
                )
                .into_any_element(),
            )
        })
        .collect();
    let (ranges, urls): (Vec<_>, Vec<_>) = links.into_iter().unzip();
    let account = account.to_string();
    div()
        .relative()
        .child(gpui::InteractiveText::new("note-links", styled).on_click(
            ranges,
            move |index, window, cx| {
                cx.stop_propagation();
                super::reading::open_mail_link(&urls[index], "", None, &account, window, cx);
            },
        ))
        .children(link_stops)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{signed_in, wait};
    use super::*;
    use nimbra_core::testing::Fake;

    /// However narrow the reader, the note's buttons are inside its card: they wrap, and one
    /// too wide for a line of its own gets narrower.
    #[test]
    fn the_notes_buttons_never_leave_its_card() {
        let fake = Fake::new("notes-narrow@example.com");
        fake.add(Fake::thread(
            "t1",
            &["INBOX"],
            chrono::Utc::now().timestamp_millis(),
        ));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        notes::load();
        nimbra.update(cx, |n, cx| {
            let account = n.account_id.clone();
            assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
        });
        wait(cx, Duration::from_secs(1));
        nimbra.update(cx, |n, cx| {
            let key = n.thread_key(&n.mails[0]);
            // One it has already: Delete note shows too.
            notes::set(&key.1, &key.0, "Call back Friday", "");
            n.edit_note(0, cx);
        });
        let mut narrowest = f32::MAX;
        for (width, list) in [
            (1600., 300.),
            (1100., 300.),
            (900., 300.),
            (900., 420.),
            (760., 300.),
            (760., 380.),
            (760., 440.),
        ] {
            nimbra.update(cx, |n, cx| {
                n.list_width = list;
                cx.notify();
            });
            cx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(900.)));
            cx.run_until_parked();
            let card = cx
                .debug_bounds("note-card")
                .unwrap_or_else(|| panic!("the card, {width} wide, list {list}"));
            narrowest = narrowest.min(f32::from(card.size.width));
            for name in ["note-save", "note-cancel", "note-delete"] {
                let button = cx.debug_bounds(name).expect("a button");
                assert!(
                    button.left() >= card.left()
                        && button.right() <= card.right()
                        && button.bottom() <= card.bottom(),
                    "{width}, list {list}: {name} {button:?} is outside {card:?}"
                );
            }
        }
        // The reader at its narrowest: a sliding pane lays it out as wide as it ends up.
        assert!(narrowest < 240., "tried narrow enough: {narrowest}");
    }
}

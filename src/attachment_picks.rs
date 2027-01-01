//! Several of a message's attachments picked in the reader, to drag out, drop on a draft or
//! save together: the checkbox each card's tile turns into under the pointer, Select all,
//! and Save all saving only those while any is picked.

use super::reader_keys::AsStop as _;
use super::reading;
use super::*;
use std::collections::BTreeSet;
use std::rc::Rc;

/// The attachments picked of one of a conversation's messages. By their place in it, as
/// Gmail gives them new ids each time the message is read.
pub(super) struct PickedAttachments {
    of: MessageFiles,
    at: BTreeSet<usize>,
    /// The last one picked, or taken out: Shift picks on from it.
    from: usize,
}

/// A message's attachments as its cards are drawn, for what is done with several of them.
#[derive(Clone)]
pub(super) struct MessageFiles {
    pub(super) thread: ThreadKey,
    /// The message's row base (`attachment_row`).
    pub(super) base: usize,
    pub(super) account: Option<String>,
    /// All of them, those behind "+N more" too.
    pub(super) files: Rc<[mail::Attachment]>,
}

impl MessageFiles {
    /// The message they are in.
    fn message(&self) -> &str {
        self.files.first().map_or("", |att| &att.message_id)
    }

    /// Picking is for two files or more.
    pub(super) fn many(&self) -> bool {
        self.files.len() > 1
    }
}

impl Nimbra {
    /// Which of a message's attachments are picked, by place.
    pub(super) fn picked_attachments(&self, of: &MessageFiles) -> BTreeSet<usize> {
        self.picked_attachments
            .get(&of.thread)
            .and_then(|all| all.iter().find(|p| p.of.message() == of.message()))
            .map(|picked| picked.at.range(..of.files.len()).copied().collect())
            .unwrap_or_default()
    }

    /// Picks attachment `i` or takes it out; with Shift (`range`), picks every one from the
    /// last picked to it. Those picked in the conversation's other messages stay so.
    pub(super) fn pick_attachment(
        &mut self,
        of: &MessageFiles,
        i: usize,
        range: bool,
        cx: &mut Context<Self>,
    ) {
        let picked = self.picks_of(of);
        if range && !picked.at.is_empty() {
            let (a, b) = (picked.from.min(i), picked.from.max(i));
            picked.at.extend(a..=b);
        } else if !picked.at.remove(&i) {
            picked.at.insert(i);
        }
        picked.from = i;
        self.fetch_picked(of, cx);
        cx.notify();
    }

    /// Picks every attachment of the message, those behind "+N more" shown with the rest.
    pub(super) fn pick_all_attachments(&mut self, of: &MessageFiles, cx: &mut Context<Self>) {
        self.picks_of(of).at = (0..of.files.len()).collect();
        self.all_files.insert((of.thread.clone(), of.base));
        self.fetch_picked(of, cx);
        cx.notify();
    }

    /// Lets go of the attachments picked in a conversation; false when none was.
    pub(super) fn clear_picked_attachments(
        &mut self,
        thread: &ThreadKey,
        cx: &mut Context<Self>,
    ) -> bool {
        let any = self
            .picked_attachments
            .remove(thread)
            .is_some_and(|all| all.iter().any(|picked| !picked.at.is_empty()));
        if any {
            cx.notify();
        }
        any
    }

    /// Esc in the main window: lets go of those picked in the conversation it shows.
    pub(super) fn escape_picked_attachments(&mut self, cx: &mut Context<Self>) -> bool {
        if self.reader_idle || self.list_fills() {
            return false;
        }
        let Some(open) = self.opened.clone() else {
            return false;
        };
        self.clear_picked_attachments(&open, cx)
    }

    /// Takes one, saved, out of those picked.
    pub(super) fn unpick_attachment(&mut self, of: &MessageFiles, i: usize) {
        self.picks_of(of).at.remove(&i);
    }

    /// The message's picks, with its files as they are now.
    fn picks_of(&mut self, of: &MessageFiles) -> &mut PickedAttachments {
        let all = self
            .picked_attachments
            .entry(of.thread.clone())
            .or_default();
        let i = match all.iter().position(|p| p.of.message() == of.message()) {
            Some(i) => i,
            None => {
                all.push(PickedAttachments {
                    of: of.clone(),
                    at: BTreeSet::new(),
                    from: 0,
                });
                all.len() - 1
            }
        };
        all[i].of = of.clone();
        &mut all[i]
    }

    /// Lets go of what is picked of a message of a conversation as it folds: files out of
    /// sight would go along with a drag.
    pub(super) fn unpick_folded(&mut self, thread: &ThreadKey, message: &str) {
        if let Some(all) = self.picked_attachments.get_mut(thread) {
            all.retain(|p| p.of.message() != message);
        }
    }

    /// A window of its own showing `thread` closed: its picks go, unless the main window
    /// shows them too.
    pub(super) fn leave_picks_in(&mut self, thread: &ThreadKey) {
        if self.opened.as_ref() != Some(thread) {
            self.picked_attachments.remove(thread);
        }
    }

    /// Downloads the picked files for a drag ahead of it: the pointer leaving the window
    /// waits only a little (`DRAG_WAIT`), too little for a dozen photos.
    fn fetch_picked(&mut self, of: &MessageFiles, cx: &mut Context<Self>) {
        let files = self
            .picked_attachments(of)
            .into_iter()
            .map(|i| (of.files[i].clone(), of.account.clone()))
            .collect();
        self.download_ahead(files, cx);
    }

    /// The files a drag from attachment `i` takes: when it is picked every picked one of the
    /// conversation, in its messages' order, else its own.
    pub(super) fn attachments_to_drag(
        &self,
        of: &MessageFiles,
        i: usize,
    ) -> Vec<(mail::Attachment, Option<String>)> {
        let file =
            |of: &MessageFiles, i: usize| Some((of.files.get(i)?.clone(), of.account.clone()));
        if !self.picked_attachments(of).contains(&i) {
            return file(of, i).into_iter().collect();
        }
        let all = self.picked_attachments.get(&of.thread);
        let mut all: Vec<_> = all.into_iter().flatten().collect();
        all.sort_by_key(|picked| picked.of.base);
        // A message moved on the server since has another id, and shows none picked.
        let shown = self.mails.iter().find(|m| self.thread_key(m) == of.thread);
        if let Some(m) = shown {
            let here = |p: &PickedAttachments| {
                std::iter::once(&m.header)
                    .chain(m.earlier.iter().map(|e| &e.header))
                    .flat_map(|header| &header.attachments)
                    .any(|att| att.message_id == p.of.message())
            };
            all.retain(|picked| here(picked));
        }
        all.into_iter()
            .flat_map(|picked| picked.at.iter().filter_map(|&i| file(&picked.of, i)))
            .collect()
    }

    /// An attachment's `tile`, which turns into its checkbox under the pointer (on its card,
    /// the group "attachment") and stays one while the file is picked. A click on it picks
    /// the file or takes it out, with Shift every one up to it. On the click, not the press:
    /// a drag of the picked files may start on it.
    pub(super) fn attachment_pick_box(
        &self,
        t: &Theme,
        of: &MessageFiles,
        i: usize,
        picked: bool,
        tile: Div,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = ("attachment-pick", of.base + i);
        let side = 20.;
        let mark = div()
            .flex()
            .items_center()
            .justify_center()
            .size(dp(side))
            .rounded(dp(side * 0.3))
            .map(|d| {
                if picked {
                    d.bg(t.violet)
                        .child(icon("done", side * 0.75, gpui::white()))
                } else {
                    d.border_2().border_color(t.text3)
                }
            });
        let of = of.clone();
        div()
            .id(id)
            .debug_selector(move || format!("attachment-pick-{}", id.1))
            .reader_stop(self.key_stop(id, cx), 8., t.violet)
            .role(gpui::Role::CheckBox)
            .aria_label(of.files[i].name.clone())
            .aria_toggled(if picked {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .relative()
            .flex_none()
            // Out to the card's edges: a press a little off the box is still on it.
            .pl(dp(8.))
            .ml(dp(-8.))
            .py(dp(6.))
            .my(dp(-6.))
            .cursor_pointer()
            .child(tile.map(|d| {
                if picked {
                    d.invisible()
                } else {
                    d.group_hover("attachment", |s| s.invisible())
                }
            }))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .left(dp(8.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(mark)
                    .when(!picked, |d| {
                        d.invisible().group_hover("attachment", |s| s.visible())
                    }),
            )
            .tooltip(tip(
                t.dark,
                if picked {
                    t!("list-deselect")
                } else {
                    t!("list-select")
                },
                "",
            ))
            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                // Kept from the card, which would open the file.
                cx.stop_propagation();
                // Dragged and let go back on it: not a click.
                if !cx.has_active_drag() {
                    this.pick_attachment(&of, i, event.modifiers().shift, cx);
                }
            }))
    }

    /// Select all, after Save all while any attachment is picked; Clear selection once
    /// they all are.
    pub(super) fn pick_all_card(
        &self,
        t: &Theme,
        of: &MessageFiles,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = ("pick-all-files", of.base);
        let all = self.picked_attachments(of).len() == of.files.len();
        let of = of.clone();
        reading::files_button(t)
            .id(id)
            .reader_stop(self.key_stop(id, cx), 8., t.violet)
            .role(gpui::Role::Button)
            .cursor_pointer()
            .press(t)
            .child(if all {
                t!("list-clear-selection")
            } else {
                t!("list-select-all")
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if all {
                    this.picks_of(&of).at.clear();
                    cx.notify();
                } else {
                    this.pick_all_attachments(&of, cx);
                }
            }))
    }
}

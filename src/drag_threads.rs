//! Conversations dragged from the list onto the sidebar: the inbox (one account's, every
//! account's, or an account's row) brings them back (another account's row asks for one of
//! its folders and moves them there, `move_across.rs`), Done archives, Trash and Spam move them
//! there, Starred stars them, Snoozed opens the snooze picker, and a label moves them there
//! (Move to). What they do is what the same keys and buttons do, with the same Undo.

use super::*;
use std::rc::Rc;

/// The list's rows, as `glide::measure` keeps their sizes.
pub(super) const ROWS: &str = "thread-rows";

/// The small card a dragged row turns into over the sidebar: about as big as its rows.
const SMALL: (f32, f32) = (200., 30.);

/// Conversations on their way to the sidebar, and the card that follows the pointer: the
/// row picked up, as it looks, turning into a small card over the sidebar (and back).
#[derive(Clone)]
pub(super) struct DraggedThreads {
    /// Found again by their threads at the drop: rows may have moved meanwhile. Shared by
    /// every picked row's drag (`picked_threads`).
    pub(super) threads: Rc<[ThreadKey]>,
    pub(super) title: String,
    /// The shared mailbox they are in (`labels::shared_group_of`), or `None` for the
    /// account's own mail: a label takes them only in the same one (`accepts`).
    pub(super) shared: Option<String>,
    /// They are in Drafts, which some mailboxes do not take (`takes_drafts`).
    pub(super) drafts: bool,
    pub(super) dark: bool,
    /// The row picked up, drawn again for its card.
    pub(super) look: RowLook,
}

impl DraggedThreads {
    /// The accounts the conversations are in, each once.
    pub(super) fn accounts(&self) -> Vec<String> {
        let mut accounts: Vec<String> = Vec::new();
        for (_, account) in self.threads.iter() {
            if !accounts.contains(account) {
                accounts.push(account.clone());
            }
        }
        accounts
    }

    /// Whether they are all `account`'s: only those does a label of it take.
    pub(super) fn all_of(&self, account: &str) -> bool {
        self.threads.iter().all(|(_, owner)| owner == account)
    }
}

/// What a dragged row's card shows of it: taken as it was picked up.
#[derive(Clone)]
pub(super) struct RowLook {
    face: (super::pictures::Shown, Tone, String),
    sender: SharedString,
    subject: SharedString,
    snippet: SharedString,
    time: SharedString,
    text: super::list::RowText,
    pub(super) tint: Option<crate::color_rules::Tint>,
    size: Option<gpui::Size<gpui::Pixels>>,
}

impl crate::glide::Card for DraggedThreads {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        size: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        use crate::glide::blend;
        let look = &self.look;
        let t = Theme::of(self.dark);
        // In its row's tint.
        let t = look.tint.and_then(|tint| t.tinted(tint)).unwrap_or(t);
        let (m, s, lift) = (pose.morph.clamp(0., 1.), pose.scale, pose.lift);
        let text = look.text;
        let (w, h) = size
            .or(look.size)
            .map(|z| {
                (
                    crate::ui::from_screen(z.width),
                    crate::ui::from_screen(z.height),
                )
            })
            .unwrap_or((360., text.height()));
        let at = |row: f32, small: f32| dp(blend(row, small, m) * s);
        // The row's words go in the first half of the turn, the card's come in the second.
        let row_words = (1. - 2. * m).clamp(0., 1.);
        let card_words = (2. * m - 1.).clamp(0., 1.);
        let count = self.threads.len();
        // Cut by characters, with an ellipsis, as the list's rows are (GPUI adds none to text
        // whose width is not fixed): at the card's width this frame, so the ellipsis moves in
        // as the card narrows. `room` is the text's width at the row's text size.
        let room = blend(w, SMALL.0, m)
            - 2. * blend(ROW_PAD, 8., m)
            - blend(text.avatar, 18., m)
            - blend(ROW_PAD, 8., m);
        let fit = |width: f32, char_w: f32| (width.max(0.) / char_w) as usize;
        let row_chars = fit(room, text.char_w());
        // The time keeps its room (as wide as "Yesterday" in the mono face) and a gap.
        let sender = short(&look.sender, row_chars.saturating_sub(12).max(4));
        let subject = short(&look.subject, row_chars.max(4));
        let snippet_max = row_chars.saturating_sub(subject.chars().count() + 1);
        let snippet = if snippet_max >= 8 {
            short(&look.snippet, snippet_max)
        } else {
            SharedString::default()
        };
        let title = if count > 1 {
            t!("count-conversations", n = count)
        } else {
            short(&self.title, fit(room, 7.4).max(4))
        };
        // Cut with an ellipsis, as the row's own text is.
        let one_line = |d: Div| d.min_w(dp(0.)).truncate();
        let row = div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .justify_center()
            .gap(dp(LINE_GAP * s))
            .opacity(row_words)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(8. * s))
                    .child(
                        one_line(div().flex_1())
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(sender),
                    )
                    .child(mono(look.time.clone(), t.text3)),
            )
            .child(
                // The subject keeps its length while it fits; the start of the email has
                // what it leaves.
                div()
                    .flex()
                    .min_w(dp(0.))
                    .gap(dp(6. * s))
                    .child(
                        one_line(div())
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text2)
                            .child(subject),
                    )
                    .child(one_line(div().flex_1()).text_color(t.text3).child(snippet)),
            );
        let small = div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .opacity(card_words)
            .child(one_line(div()).child(title));
        let (shown, tone, initials) = look.face.clone();
        div()
            .relative()
            .flex()
            .items_center()
            .w(at(w, SMALL.0))
            .h(at(h, SMALL.1))
            .px(at(ROW_PAD, 8.))
            .gap(at(ROW_PAD, 8.))
            .rounded(at(12., 10.))
            .bg(t.raised.opacity(lift))
            .shadow(vec![shadow(
                t.shadow.opacity(lift),
                10. * lift * s,
                28. * lift * s,
                -6. * lift * s,
            )])
            .font_family(crate::theme::SANS)
            .text_size(at(text.size, 13.))
            .line_height(at(text.line, 18.))
            .text_color(t.text)
            .cursor(gpui::CursorStyle::ClosedHand)
            // Settling back into its row, the row shows through as the card goes.
            .opacity(lift.max(0.).sqrt())
            .child(div().flex_none().child(super::pictures::face_of(
                shown,
                tone,
                &initials,
                blend(text.avatar, 18., m) * s,
            )))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h_full()
                    .min_w(dp(0.))
                    .child(row)
                    .child(small),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(at(12., 10.))
                    .border_1()
                    .border_color(t.border_strong.opacity(lift)),
            )
            .into_any_element()
    }

    /// It keeps its size: over the sidebar it turns into a small card instead.
    fn scales(&self) -> bool {
        false
    }

    fn morphs(&self) -> bool {
        true
    }

    /// Where it was picked up; as it turns into the small card it shrinks toward the
    /// pointer, until the pointer holds it by its start (its picture), so it runs into the
    /// window from there rather than off its edge. A card narrower than its row (no split)
    /// is held at most its padding from its end.
    fn anchor(&self, grab: gpui::Point<gpui::Pixels>, morph: f32) -> gpui::Point<gpui::Pixels> {
        let grab = match self.look.size {
            Some(size) => gpui::point(
                grab.x.min(size.width - crate::ui::to_screen(ROW_PAD)),
                grab.y,
            ),
            None => grab,
        };
        let start = gpui::point(
            grab.x.min(crate::ui::to_screen(20.)),
            crate::ui::to_screen(SMALL.1 / 2.),
        );
        grab + (start - grab) * morph.clamp(0., 1.)
    }
}

/// Whether conversations in the shared mailbox `dragged` (`None`: the account's own mail)
/// can be dropped on the sidebar's `view`, a folder of the shared mailbox `onto` when it is
/// one. A label takes only mail of its own mailbox, as Move to offers (`labels::in_scope`).
pub(super) fn accepts(view: View, onto: Option<&str>, dragged: Option<&str>) -> bool {
    match view.base() {
        View::Inbox | View::Done | View::Trash | View::Spam | View::Starred | View::Snoozed => true,
        // Under All inboxes, of its account's own mail only (`DraggedThreads::all_of`).
        View::Label(_) => onto == dragged,
        _ => false,
    }
}

/// Whether drafts can be dropped on `view`: not on Inbox, Done, Snoozed and Spam, which are
/// for mail received.
pub(super) fn takes_drafts(view: View) -> bool {
    !matches!(
        view.base(),
        View::Inbox | View::Done | View::Snoozed | View::Spam
    )
}

impl Nimbra {
    /// `rows` become what the next action applies to, as if picked: several are picked,
    /// one is opened.
    pub(super) fn act_on(&mut self, rows: &[usize], cx: &mut Context<Self>) {
        if rows.len() >= 2 {
            self.picked = rows.iter().copied().collect();
            self.pick_end = rows.last().copied();
        } else if let Some(&row) = rows.first() {
            self.picked.clear();
            if self.selected != row {
                self.selected = row;
                self.load_selected(cx);
            }
        }
    }

    /// What row `i` drags: the picked rows when it is one of them, else itself.
    #[cfg(test)]
    pub(super) fn dragged_threads(&self, i: usize, dark: bool) -> Option<DraggedThreads> {
        let picked = (self.picked.len() >= 2).then(|| self.picked_threads());
        self.dragged_threads_with(i, dark, picked.as_ref())
    }

    /// The picked rows' threads, as a drag of one of them takes them: worked out once for
    /// the whole list (`rows`), not again for each row it draws.
    pub(super) fn picked_threads(&self) -> Rc<[ThreadKey]> {
        self.targets()
            .iter()
            .filter_map(|&r| Some(self.thread_key(self.mails.get(r)?)))
            .collect()
    }

    /// `dragged_threads`, with the picked rows' threads (`picked_threads`) when two or more
    /// are picked.
    pub(super) fn dragged_threads_with(
        &self,
        i: usize,
        dark: bool,
        picked: Option<&Rc<[ThreadKey]>>,
    ) -> Option<DraggedThreads> {
        let mail = self.mails.get(i)?;
        let threads = match picked {
            Some(picked) if self.picked.contains(&i) => picked.clone(),
            _ => Rc::from([self.thread_key(mail)]),
        };
        // Across the window a row is as wide as it: its card is the row
        // as it is beside the reading pane, so it stays a card under the pointer.
        let (text, size) = if self.no_split() || self.below() {
            let text = self.row_text_at(false);
            let size = gpui::size(
                crate::ui::to_screen(self.list_width),
                crate::ui::to_screen(text.height()),
            );
            (text, Some(size))
        } else {
            let key = row_id(mail, self.account_of(mail)) as u64;
            (self.row_text(), crate::glide::size_of(ROWS, key))
        };
        let look = RowLook {
            face: self.sender_face(mail, self.in_drafts()),
            sender: mail.shown_sender(self.in_drafts()),
            subject: mail.shown_subject(),
            snippet: mail.preview().to_string().into(),
            time: mail.time.clone(),
            text,
            tint: self.row_tint(mail),
            size,
        };
        let labels = self.labels_of(self.account_of(mail));
        let shared = super::labels::shared_group_of(labels, &mail.labels).map(str::to_string);
        Some(DraggedThreads {
            threads,
            title: mail.shown_subject().to_string(),
            shared,
            drafts: self.in_drafts(),
            dark,
            look,
        })
    }

    /// Dropped onto the sidebar's `onto` (`account`: onto that account's own row, its inbox).
    pub(super) fn drop_threads(
        &mut self,
        dragged: &DraggedThreads,
        onto: View,
        account: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.in_scheduled() || (self.in_drafts() && !takes_drafts(onto)) {
            return;
        }
        let visible: HashSet<usize> = self.visible().into_iter().collect();
        let rows: Vec<usize> = dragged
            .threads
            .iter()
            .filter_map(|(key, owner)| self.row_of(key, owner))
            .filter(|i| visible.contains(i))
            .collect();
        if rows.is_empty() {
            self.list_changed(cx);
            return;
        }
        // An account's row takes its own conversations back into its inbox. Those of one
        // other account it takes into a folder picked next (`move_across.rs`), where it can.
        if let Some(account) = account
            && rows
                .iter()
                .any(|&i| self.account_of(&self.mails[i]) != account)
        {
            // Asked before anything is picked: one that takes none leaves all as it was.
            self.targets_for = Some(rows.clone());
            let takes = self.takes_across(account);
            self.targets_for = None;
            if takes {
                self.act_on(&rows, cx);
                self.open_palette_into(account, cx);
            } else {
                let accounts: HashSet<&str> = rows
                    .iter()
                    .map(|&i| self.account_of(&self.mails[i]))
                    .collect();
                self.notice = Some(match accounts.len() {
                    0 | 1 => t!("list-drag-other-account"),
                    _ => t!("actions-menu-one-account"),
                });
                cx.notify();
            }
            return;
        }
        self.act_on(&rows, cx);
        let here = self.mailbox.base();
        match onto.base() {
            View::Inbox => {
                if inbox_like(here) {
                    self.notice = Some(t!("list-drag-already-in-inbox"));
                    cx.notify();
                } else {
                    self.move_to_inbox(cx);
                }
            }
            View::Done => {
                if here == View::Done {
                    return;
                }
                self.mark_done(cx);
            }
            View::Trash if here != View::Trash => self.trash(cx),
            View::Spam if here != View::Spam => self.remove_selected(mail::Change::Spam, cx),
            View::Starred => {
                let targets = self.targets();
                self.move_icons(Act::Star, &targets, cx);
                self.gather(cx, |this, cx| {
                    for i in targets {
                        this.set_row_starred(i, true, cx);
                    }
                });
                cx.notify();
            }
            View::Snoozed => {
                self.leave_sidebar(cx);
                self.open_snooze(None, window, cx);
            }
            View::Label(index) => {
                // Only within the mailbox they are in, as Move to offers. Under All inboxes,
                // within the label's account.
                let account = self.account_of(&self.mails[rows[0]]).to_string();
                let id = if onto.is_every() {
                    (self.every_label(index))
                        .filter(|(owner, _)| *owner == account && dragged.all_of(owner))
                        .map(|(_, label)| label.id.clone())
                } else {
                    self.labels.get(index).map(|l| l.id.clone())
                };
                if let Some(id) = id
                    && self.target_labels(&account).iter().any(|l| l.id == id)
                {
                    self.move_selected(MoveTarget::Label(id), cx);
                }
            }
            _ => {}
        }
    }
}

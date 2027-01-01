//! The sidebar: accounts, mailboxes and labels, the window controls above it, folding its
//! sections, and showing, hiding and floating it.

use super::drag_threads::{self, DraggedThreads};
use super::*;

impl Nimbra {
    /// The sidebar's width now (dragged, kept in the settings).
    pub(super) fn side_w(&self) -> f32 {
        self.settings.sidebar_width.clamp(SIDEBAR_MIN, SIDEBAR_MAX)
    }

    fn section_open(&self, key: &str) -> bool {
        !self.settings.collapsed.iter().any(|k| k == key)
    }

    /// A sidebar row inside a section that can fold: shown, hidden, or (while the section
    /// folds or unfolds) growing or shrinking to and from nothing as it fades. The open
    /// mailbox always stays.
    fn fold_row(
        &self,
        key: &'static str,
        keep: bool,
        id: usize,
        row: AnyElement,
    ) -> Option<AnyElement> {
        let open = self.section_open(key);
        let moving = self.fold_moving(key);
        if keep || (open && moving.is_none()) {
            return Some(row);
        }
        Some(folding_row(
            row,
            ("fold-row", moving? * 1000 + id),
            open,
            NAV_ROW,
        ))
    }

    /// Notes the label rows drawn now (the Space shown's, of its every-account mailboxes
    /// or of the account shown): a label that was not there when they were last drawn for
    /// the same Space and account came in since (made here, or on the server) and grows
    /// into its place (`label_arriving`). Not the first list drawn there, nor a Space's
    /// page beside the one shown while it slides, nor with Reduce Motion.
    fn see_labels(&self) {
        if self.sidebar_preview {
            return;
        }
        let every = self.every_mode();
        let scope = format!(
            "{}\n{}",
            self.settings.active_space_id(),
            if every { "" } else { self.account_id.as_str() }
        );
        let rows: HashSet<String> = if every {
            self.every_labels.iter().map(every_label_key).collect()
        } else {
            self.labels.iter().map(|l| l.id.clone()).collect()
        };
        let mut seen = self.labels_seen.borrow_mut();
        let seen = &mut *seen;
        seen.arriving.retain(|_, (at, _)| at.elapsed() < FOLD);
        if seen.scope == scope && !seen.rows.is_empty() && !crate::system::reduces_motion() {
            let now = std::time::Instant::now();
            for key in rows.difference(&seen.rows) {
                seen.count += 1;
                seen.arriving.insert(key.clone(), (now, seen.count));
            }
        }
        seen.scope = scope;
        seen.rows = rows;
    }

    /// The number of a label row's growing in (`see_labels`), by its key (its id, or
    /// `every_label_key` under every account's mailboxes), while it does.
    pub(super) fn label_arriving(&self, key: &str) -> Option<usize> {
        self.labels_seen
            .borrow()
            .arriving
            .get(key)
            .filter(|(at, _)| at.elapsed() < FOLD)
            .map(|(_, n)| *n)
    }

    /// The fold's number while the section `key` folds or unfolds right now.
    pub(super) fn fold_moving(&self, key: &str) -> Option<usize> {
        self.folding
            .get(key)
            .filter(|(at, _)| at.elapsed() < FOLD)
            .map(|(_, n)| *n)
    }

    /// Folds the section `key` away, or back (remembered in the settings), its rows
    /// shrinking or growing as they fade (`folding_row`).
    pub(super) fn toggle_fold(&mut self, key: &'static str, cx: &mut Context<Self>) {
        if self.section_open(key) {
            self.settings.collapsed.push(key.to_string());
        } else {
            self.settings.collapsed.retain(|k| k != key);
        }
        self.fold_gen += 1;
        self.save_settings(cx);
        if crate::system::reduces_motion() {
            cx.notify();
            return;
        }
        self.folding
            .insert(key, (std::time::Instant::now(), self.fold_gen));
        // Once folded, the rows leave the layout.
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(FOLD + Duration::from_millis(20))
                .await;
            this.update(cx, |this, cx| {
                this.folding.retain(|_, (at, _)| at.elapsed() < FOLD);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Folds the labels under a label away, or back (remembered in the settings), as a
    /// section folds.
    fn toggle_label_fold(&mut self, key: &str, cx: &mut Context<Self>) {
        if self.settings.collapsed.iter().any(|k| k == key) {
            self.settings.collapsed.retain(|k| k != key);
        } else {
            self.settings.collapsed.push(key.to_string());
        }
        self.fold_gen += 1;
        self.save_settings(cx);
        if !crate::system::reduces_motion() {
            self.label_folding
                .insert(key.to_string(), (std::time::Instant::now(), self.fold_gen));
            // Once folded, the rows leave the layout.
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(FOLD + Duration::from_millis(20))
                    .await;
                this.update(cx, |this, cx| {
                    this.label_folding.retain(|_, (at, _)| at.elapsed() < FOLD);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// A label's row under a label folding or unfolding right now: growing (`true`) or
    /// shrinking, and the fold's number. Shrinking only when that fold alone hides it, as
    /// one under another folded label was hidden already.
    fn label_moving(&self, row: &keyboard::LabelRow) -> Option<(bool, usize)> {
        let moving = |key: &str| {
            self.label_folding
                .get(key)
                .filter(|(at, _)| at.elapsed() < FOLD)
                .map(|(_, n)| *n)
        };
        if row.kept {
            return None;
        }
        match row.hidden_by.as_slice() {
            [] => row
                .label
                .above
                .iter()
                .find_map(|key| moving(key))
                .map(|n| (true, n)),
            [key] => moving(key).map(|n| (false, n)),
            _ => None,
        }
    }

    /// The "+" after a labels section's title, which makes one there: `open` opens the sheet
    /// for it (in Proton Mail Bridge's Labels, a tag, or where the label sheet starts it).
    fn new_label_button(
        &self,
        t: &Theme,
        id: &'static str,
        tooltip: SharedString,
        open: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.hover;
        // Drawn 22 across, taking the pointer over 24 (`ui::small_target`), in its place.
        let pad = (crate::ui::TARGET - 22.) / 2.;
        crate::ui::small_target(22.)
            .id(id)
            .mt(dp(10. - pad))
            .mr(dp(4. - pad))
            .cursor_pointer()
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, tooltip, "")
            .child(
                crate::ui::small_target_face(22.)
                    .rounded(dp(6.))
                    .text_color(t.text3)
                    .group_hover(crate::ui::TARGET_GROUP, move |s| s.bg(hover))
                    .child("+"),
            )
            .on_click(cx.listener(move |this, _, _, cx| open(this, cx)))
    }

    /// A sidebar section title that folds its section away and back (remembered): with a
    /// click, or Return with the keys on it (`cursor`, ringed as a row is).
    fn section_toggle(
        &self,
        t: &Theme,
        key: &'static str,
        label: SharedString,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.section_toggle_of(t, key, None, label.clone(), label, cursor, cx)
    }

    /// `section_toggle`, its title drawn as `shown` after `face`, an account's picture.
    #[allow(clippy::too_many_arguments)]
    fn section_toggle_of(
        &self,
        t: &Theme,
        key: &'static str,
        face: Option<AnyElement>,
        shown: SharedString,
        label: SharedString,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = self.section_open(key);
        let bright = t.text2;
        let row = div()
            .id(("section", view_key_for_section(key)))
            // For a screen reader, the top of its part of the sidebar's tree: its rows are a
            // level in, and it says whether they show.
            .role(gpui::Role::TreeItem)
            .aria_label(label)
            .aria_level(1)
            .aria_selected(false)
            .aria_expanded(open)
            .group("section")
            .flex()
            .items_center()
            // With the title's own room below: 10 in, 18 over and 8 under it in all.
            .pl(dp(10. - TITLE_PAD.0))
            .pt(dp(18. - TITLE_PAD.1))
            .pb(dp(8. - TITLE_PAD.1))
            .cursor_pointer()
            .child(
                self.cursor_on(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(4.))
                        .px(dp(TITLE_PAD.0))
                        .py(dp(TITLE_PAD.1))
                        .rounded(dp(TITLE_RADIUS))
                        .relative()
                        .child(super::sidebar_docks::note_top(
                            key,
                            self.sidebar_tops.clone(),
                            self.sidebar_scroll.clone(),
                        ))
                        .children(face.map(|face| div().flex_none().mr(dp(2.)).child(face)))
                        .child(
                            overline(shown, t.text3)
                                .group_hover("section", move |s| s.text_color(bright)),
                        )
                        .child(fold_chevron(
                            icon("down", 11., t.text3)
                                .group_hover("section", move |s| s.text_color(bright)),
                            open,
                            self.fold_moving(key).map(|n| ("section-arrow", n)),
                        )),
                    t,
                    cursor,
                    SidebarRow::Section(key),
                    true,
                    TITLE_RADIUS,
                ),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(key, cx)));
        // The keys stop on it as on a row: with them there, it is what a screen reader has
        // in focus.
        let row = self.keyed_row(row, cursor, &SidebarRow::Section(key));
        fold_actions(row, open, cx, move |this, cx| this.toggle_fold(key, cx))
    }

    /// An account's name as the title of its labels under All inboxes: cut with "…" to the
    /// room beside its picture, the arrow and the "+".
    fn account_labels_name(
        &self,
        account: &nimbra_core::settings::AccountRef,
        cx: &App,
    ) -> SharedString {
        let room = self.side_w() - 2. * SIDEBAR_INSET - 10. - TITLE_FACE - 6. - 15. - 34.;
        let width = |s: &str| text_width_in(s, 10., crate::theme::MONO, FontWeight::MEDIUM, cx);
        fit_by(&account.shown_name().to_uppercase(), room, width).into()
    }

    /// The title of the labels of `account` under All inboxes: its picture and its name, and
    /// the "+" that makes one there.
    fn account_labels_title(
        &self,
        t: &Theme,
        account: &nimbra_core::settings::AccountRef,
        section: &'static str,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Div {
        let face = super::menus::ringed_face(
            &crate::data::account_initials(account),
            &account.email,
            self.photos.get(&account.id),
            TITLE_FACE,
            self.account_ring(&account.id),
        );
        let shown = self.account_labels_name(account, cx);
        let account_name = account.shown_name();
        let folders = self.has_folders(&account.id);
        let name = if folders {
            t!("sidebar-account-folders-a11y", account = account_name)
        } else {
            t!("sidebar-account-labels-a11y", account = account_name)
        };
        let toggle = self.section_toggle_of(t, section, Some(face), shown, name, cursor, cx);
        // A nested label dropped on the title goes back to the top.
        let toggle = self.unnest_on(toggle, section, t.hover, cx);
        let connected = self.client_for(Some(&account.id)).is_some();
        let menu_id = account.id.clone();
        let toggle = if connected {
            super::keyboard_menus::on_show_menu(toggle, cx, move |this, _, cx| {
                this.open_new_label_for(menu_id.clone(), cx)
            })
        } else {
            toggle
        };
        let id = account.id.clone();
        div()
            .flex()
            .items_center()
            .child(toggle.flex_1().min_w(dp(0.)))
            .when(connected, |d| {
                let tip = if folders {
                    t!("sidebar-new-folder-in", account = account_name)
                } else {
                    t!("sidebar-new-label-in", account = account_name)
                };
                let open = move |this: &mut Self, cx: &mut Context<Self>| {
                    this.open_new_label_for(id.clone(), cx)
                };
                d.child(self.new_label_button(t, section, tip, open, cx))
            })
    }

    /// The title of the labels' `section`, taking one of them dropped there back to the top.
    pub(super) fn unnest_on(
        &self,
        title: Stateful<Div>,
        section: &'static str,
        hover: Hsla,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let can = self.dragged_label.is_some_and(|view| self.can_unnest(view));
        title
            .rounded(dp(NAV_RADIUS))
            .can_drop(move |value, _, _| {
                can && value
                    .downcast_ref::<DraggedView>()
                    .is_some_and(|d| d.section == section)
            })
            .drag_over::<DraggedView>(move |style, _, _, _| style.bg(hover))
            .on_drop(cx.listener(|this, dragged: &DraggedView, _, cx| {
                if this.nest_label(dragged, None, cx) {
                    crate::glide::landed();
                }
            }))
    }

    /// The sidebar's count of every account's `view`: each account's count of it summed,
    /// the one shown's from `counts` and the others' from the last listing of every
    /// account's mailboxes (their inboxes from `account_unread`, kept up all the time).
    pub(super) fn every_count(&self, view: View) -> Option<String> {
        self.every_sum(view)
            .map(|(sum, _)| sum)
            .filter(|sum| *sum > 0)
            .map(|sum| sum.to_string())
    }

    /// `every_count` as a number, with whether it counts every thread (Drafts) rather than
    /// the unread. None for a mailbox with no count.
    pub(super) fn every_sum(&self, view: View) -> Option<(u32, bool)> {
        let (id, total) = match view.base() {
            base if super::mailbox::in_split(base) && base != View::Inbox => (String::new(), false),
            _ => nimbra_core::listing::count_of(view, None)?,
        };
        let of = |counts: Option<&HashMap<String, (u32, u32)>>| match view.base() {
            base if id.is_empty() => counts
                .and_then(|counts| category_unread(base, counts))
                .unwrap_or(0),
            _ => counts
                .and_then(|counts| counts.get(&id))
                .map_or(0, |(unread, all)| if total { *all } else { *unread }),
        };
        // What waits in the Screener is in the servers' counts, not in the lists.
        let screened = |account: &str| match id.is_empty() {
            true => self.screened_unread(account, view.base()),
            false => 0,
        };
        let sum: u32 = self
            .settings
            .space_accounts()
            .filter(|a| super::mailbox::takes_part(&self.settings, view, a))
            .map(|a| match (a.id == self.account_id, id == "INBOX") {
                (_, true) => self.inbox_unread_of(&a.id),
                (true, false) => of(Some(&self.counts)).saturating_sub(screened(&a.id)),
                (false, false) => {
                    of(self.account_counts.get(&a.id)).saturating_sub(screened(&a.id))
                }
            })
            .sum();
        let sum = if view == View::ALL_INBOXES && self.look.deduplicate_mail {
            sum.saturating_sub(self.duplicate_unread_overlap)
        } else {
            sum
        };
        Some((sum, total))
    }

    /// The footer's second line, under Settings: with Spaces, the Space shown and how many
    /// accounts it has (under every account's mailboxes, or the sample's), else the shown
    /// account's address; without, as before.
    pub(super) fn footer_line(&self, every: bool, shown_email: &str) -> String {
        let demo = self.is_demo();
        if self.spaces_shown() {
            let id = self.settings.active_space_id();
            let space = self
                .settings
                .spaces
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.name.clone())
                .unwrap_or_default();
            let n = self.settings.space_accounts().count();
            if demo || every || n == 0 || shown_email.is_empty() {
                return t!("sidebar-space-accounts", space = space, n = n).to_string();
            }
            return shown_email.to_string();
        }
        match (demo, self.settings.space_accounts().count()) {
            (true, _) => t!("sidebar-demo-accounts").to_string(),
            (false, 0) => t!("sidebar-add-account").to_string(),
            // The one account's address: nothing else here shows it.
            (false, 1) => shown_email.to_string(),
            // Several: the shown account's address, or under All inboxes how many there are.
            (false, n) if every || shown_email.is_empty() => {
                t!("sidebar-accounts", n = n).to_string()
            }
            (false, _) => shown_email.to_string(),
        }
    }

    /// Under All inboxes, or another of every account's mailboxes: the sidebar lists every
    /// account's mailboxes (every account of the Space shown).
    pub(super) fn every_mode(&self) -> bool {
        !self.is_demo() && self.settings.space_accounts().count() >= 2 && self.mailbox.is_every()
    }

    /// The labels here are folders: the shown account's, or under All inboxes every account's
    /// (not when any has labels; `is_folder_view` says so of one). Sample data has labels.
    pub(super) fn shows_folders(&self) -> bool {
        if self.every_mode() {
            self.settings
                .space_accounts()
                .all(|a| self.has_folders(&a.id))
        } else {
            !self.is_demo() && self.has_folders(&self.account_id)
        }
    }

    /// What the sidebar shows now, for the keyboard.
    pub(super) fn sidebar_now(&self) -> keyboard::Sidebar<'_> {
        let every = self.every_mode();
        keyboard::Sidebar {
            // The Space shown's: its rows, and ⌘1 to ⌘9.
            accounts: self
                .settings
                .space_accounts()
                .map(|a| a.id.clone())
                .collect(),
            shown: &self.account_id,
            mailbox: self.mailbox,
            every,
            folders: if every {
                self.settings
                    .space_accounts()
                    .all(|a| a.kind() != AccountKind::Gmail)
            } else {
                self.own_servers()
            },
            split: self.shown_split(),
            demo: self.is_demo(),
            labels: if every {
                self.every_labels.len()
            } else {
                self.labels.len()
            },
            label_ids: if every {
                (self.every_labels.iter())
                    .map(|l| l.ids.first().map(|(_, id)| id.clone()).unwrap_or_default())
                    .collect()
            } else {
                self.labels.iter().map(|l| l.id.clone()).collect()
            },
            label_names: if every {
                self.every_labels.iter().map(|l| l.name.clone()).collect()
            } else {
                self.labels.iter().map(|l| l.name.clone()).collect()
            },
            label_tags: if every {
                (0..self.every_labels.len())
                    .map(|index| self.every_label(index).is_some_and(|(_, l)| l.is_tag()))
                    .collect()
            } else {
                self.labels.iter().map(mail::Label::is_tag).collect()
            },
            by_account: if every {
                (self.settings.space_accounts())
                    .map(|a| keyboard::AccountLabels {
                        section: keyboard::account_section(&a.id),
                        proton: keyboard::on_bridge(self.labels_of(&a.id)),
                    })
                    .collect()
            } else {
                Vec::new()
            },
            label_sections: if every {
                (self.every_labels.iter())
                    .filter_map(|l| l.ids.first())
                    .map(|(account, _)| keyboard::account_section(account))
                    .collect()
            } else {
                Vec::new()
            },
            collapsed: &self.settings.collapsed,
            order: &self.settings.sidebar_order,
            hidden: &self.settings.sidebar_hidden,
            revealing: &self.revealing,
            scheduled: self.waiting_count() > 0,
            screener: self.screened_count() > 0,
            subscriptions: !self.in_empty_space(),
            subscriptions_open: self.subscriptions.is_open(),
            proton: !every && keyboard::on_bridge(&self.labels),
            label_shared: if every {
                Vec::new()
            } else {
                self.labels.iter().map(|l| l.shared.clone()).collect()
            },
            spaces: self.spaces_shown(),
            keeps_tags: !every && self.keeps_tags(&self.account_id),
            archive_labels: self.archive_labels(every),
            smart: (crate::smart_mailboxes::all().into_iter())
                .map(|m| m.id)
                .collect(),
            smart_open: self.smart_shown().map(|m| m.id.clone()),
            later: self.later_shown() || self.later_count() > 0,
            later_open: self.later_shown(),
        }
    }

    /// The labels chosen for Done to file into (`keyboard::Sidebar::archive_labels`), by
    /// index among the labels shown.
    fn archive_labels(&self, every: bool) -> Vec<usize> {
        let archive = |account: &str| {
            let entry = self.settings.accounts.iter().find(|a| a.id == account)?;
            entry.mailboxes.archive.clone()
        };
        if every {
            (self.every_labels.iter().enumerate())
                .filter(|(_, l)| l.ids.iter().any(|(a, id)| archive(a).as_ref() == Some(id)))
                .map(|(index, _)| index)
                .collect()
        } else {
            let id = archive(&self.account_id);
            (self.labels.iter().position(|l| Some(&l.id) == id.as_ref()))
                .into_iter()
                .collect()
        }
    }

    /// A mailbox dragged onto another in the same section takes its place; the section's
    /// whole order is kept, so it stays put when mailboxes come and go.
    pub(super) fn move_in_sidebar(
        &mut self,
        section: &'static str,
        dragged: impl Into<Listed>,
        onto: impl Into<Listed>,
        cx: &mut Context<Self>,
    ) {
        self.arrange_sidebar(section, dragged.into(), onto.into(), None, cx);
    }

    /// Puts the label `dragged` just above `onto`, or just `below` it, among those beside it.
    pub(super) fn place_label(
        &mut self,
        dragged: View,
        onto: View,
        below: bool,
        cx: &mut Context<Self>,
    ) {
        let section = self.sidebar_now().label_list_of(onto);
        self.arrange_sidebar(section, dragged.into(), onto.into(), Some(below), cx);
    }

    /// Moves `dragged` in its section's order: to the place of `onto`, or just above or
    /// `below` it.
    fn arrange_sidebar(
        &mut self,
        section: &'static str,
        dragged: Listed,
        onto: Listed,
        below: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        if dragged == onto {
            return;
        }
        // Proton Mail Bridge's labels are in the order of the account's labels.
        let section = if section == "tags" { "labels" } else { section };
        let bar = self.sidebar_now();
        let key = bar.order_key(section);
        // Every mailbox of the section, hidden ones too, so their places are kept.
        let mut rows = bar.arranged(section);
        let label = |view: View| match (view.is_every(), view.base()) {
            (true, View::Label(index)) => {
                (self.every_labels.get(index)?.ids.first()).map(|(_, id)| id.clone())
            }
            (false, View::Label(index)) => self.labels.get(index).map(|l| l.id.clone()),
            _ => None,
        };
        let name =
            |row: Listed| (row.name().map(str::to_string)).or_else(|| row.view().and_then(label));
        let (Some(from), Some(to)) = (
            rows.iter().position(|r| *r == dragged),
            rows.iter().position(|r| *r == onto),
        ) else {
            return;
        };
        let row = rows.remove(from);
        let to = match below {
            None => to,
            // Where `onto` is with the dragged one gone.
            Some(below) => to - usize::from(from < to) + usize::from(below),
        };
        rows.insert(to, row);
        let mut order: Vec<String> = rows.into_iter().filter_map(name).collect();
        // All inboxes lists the categories without the inbox: it keeps its place among each
        // account's own (first, unless it was moved).
        if section == "split" && self.every_mode() {
            let inbox = self
                .settings
                .sidebar_order
                .get(&key)
                .and_then(|order| order.iter().position(|name| name == "inbox"))
                .unwrap_or(0)
                .min(order.len());
            order.insert(inbox, "inbox".to_string());
        }
        self.settings.sidebar_order.insert(key, order);
        self.save_settings(cx);
        cx.notify();
    }

    /// Something is dragged over the window: near the top or bottom edge of the sidebar's
    /// rows, they start to scroll. `own` says it is one of those rows, which scroll under it.
    pub(super) fn drag_over_sidebar<T>(
        &mut self,
        event: &gpui::DragMoveEvent<T>,
        own: bool,
        cx: &mut Context<Self>,
    ) {
        let pointer = event.event.position;
        let (scroll, zoom) = (&self.sidebar_scroll, crate::ui::zoom());
        let scrolls = event.bounds.contains(&pointer)
            && crate::edge_scroll::scrolls(scroll, self.undocked_view(), pointer.y, zoom);
        if !scrolls {
            self.sidebar_edge = None;
        } else if self.sidebar_edge.is_none() {
            self.sidebar_edge = Some(EdgeScroll {
                at: std::time::Instant::now(),
                own,
            });
            self.notify_sidebar(cx);
        }
    }

    /// How far in from the top and bottom of the sidebar's scroll the keys keep the row
    /// they are on (and its ring), in design points: clear of the fade at each end
    /// (`SIDEBAR_FADE` screen points, which don't zoom; at the bottom only over the Space
    /// switcher), and never nearer than its first item (the search field) and last row rest
    /// with the sidebar at its ends. Within a fade of an end it goes all the way there
    /// (`side_scroll::revealed_clear`), where that fade is gone. Clear of the section titles
    /// that may dock there with `row` in view, too (`docked_around`).
    pub(super) fn sidebar_margins(&self, row: &SidebarRow) -> (f32, f32) {
        let fade = SIDEBAR_FADE / crate::ui::zoom();
        let (above, below) = self.docked_around(row);
        let bottom = if self.band_shown() || below > 0. {
            below + fade
        } else {
            0.
        };
        ((above + fade).max(search_clear()), bottom.max(SIDEBAR_END))
    }

    /// As the sidebar is drawn: a step of its scroll, while something is held near its edge
    /// (`drag_over_sidebar`), and the next frame for the one after.
    pub(super) fn scroll_sidebar_at_edge(&mut self, window: &mut Window, cx: &App) {
        let Some(edge) = self.sidebar_edge.take().filter(|_| cx.has_active_drag()) else {
            return;
        };
        let (now, pointer) = (std::time::Instant::now(), window.mouse_position());
        let zoom = crate::ui::zoom();
        let (scroll, view) = (&self.sidebar_scroll, self.undocked_view());
        let moved = crate::edge_scroll::step(scroll, view, pointer.y, zoom, now - edge.at);
        if edge.own {
            crate::glide::scrolled(moved, pointer);
        }
        // At the list's end it is over, until the pointer moves again.
        if crate::edge_scroll::scrolls(scroll, self.undocked_view(), pointer.y, zoom) {
            self.sidebar_edge = Some(EdgeScroll { at: now, ..edge });
            self.sidebar_frame(window);
        }
    }

    /// What a row of a section says.
    pub(super) fn listed_title(&self, row: Listed) -> SharedString {
        match row {
            Listed::Mailbox(view) => self.title(view),
            Listed::Subscriptions => t!("subscriptions-title"),
        }
    }

    /// Hides a mailbox from the sidebar, or shows it again.
    pub(super) fn set_hidden(
        &mut self,
        row: impl Into<Listed>,
        hidden: bool,
        cx: &mut Context<Self>,
    ) {
        self.mark_hidden(row, hidden);
        self.save_settings(cx);
        cx.notify();
    }

    /// `set_hidden` without saving (Settings saves once it is done). The inbox only while
    /// it can be (`keyboard::Sidebar::can_hide`).
    pub(super) fn mark_hidden(&mut self, row: impl Into<Listed>, hidden: bool) {
        let row = row.into();
        if !self.sidebar_now().can_hide(row) {
            return;
        }
        // Every account's is hidden with each account's own.
        let Some(name) = row.name() else {
            return;
        };
        self.settings.sidebar_hidden.retain(|h| h != name);
        if hidden {
            self.settings.sidebar_hidden.push(name.to_string());
        }
    }

    /// Shows every hidden mailbox of a section again (a right-click on its "4 hidden").
    pub(super) fn show_hidden_in(&mut self, section: &'static str, cx: &mut Context<Self>) {
        for row in self.sidebar_now().hidden_rows(section) {
            self.mark_hidden(row, false);
        }
        self.revealing.retain(|s| *s != section);
        self.save_settings(cx);
        cx.notify();
    }

    /// The desktop's own sidebar preferences, changed: saved, and drawn.
    pub(super) fn set_sidebar_prefs(
        &mut self,
        prefs: crate::sidebar_prefs::SidebarPrefs,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_prefs = prefs;
        crate::sidebar_prefs::save(prefs);
        cx.notify();
    }

    /// Puts a section back in its default order (and shows what it hid).
    pub(super) fn reset_sidebar_section(&mut self, section: &'static str, cx: &mut Context<Self>) {
        let bar = self.sidebar_now();
        let key = bar.order_key(section);
        let all: Vec<&'static str> = (bar.arranged(section).into_iter())
            .filter_map(Listed::name)
            .collect();
        self.settings.sidebar_order.remove(&key);
        self.settings
            .sidebar_hidden
            .retain(|h| !all.contains(&h.as_str()));
        self.revealing.retain(|s| *s != section);
        self.save_settings(cx);
        cx.notify();
    }

    /// ←: the keys go to the sidebar, its cursor on what is open. A hidden sidebar (or
    /// full view) comes in for as long as the keys are there.
    pub(super) fn focus_sidebar(&mut self, cx: &mut Context<Self>) {
        // In the Space switcher: the Space before.
        if self.space_band_cursor().is_some() {
            self.step_band(-1, cx);
            return;
        }
        if self.pane == Pane::Sidebar
            || self.window_covered()
            || matches!(self.status, Status::SignedOut | Status::SigningIn)
        {
            return;
        }
        if self.focus_restore.is_some() {
            self.toggle_full_view(cx);
        }
        if !self.sidebar_open {
            self.slide_sidebar(cx);
            self.sidebar_for_keys = true;
        }
        let sidebar = self.sidebar_now();
        let here = sidebar.here();
        self.sidebar_cursor = sidebar.rows().iter().position(|r| *r == here).unwrap_or(0);
        self.pane = Pane::Sidebar;
        self.reveal_cursor.set(true);
        cx.notify();
    }

    /// The keys back on the list; a sidebar that came in for them goes again.
    pub(super) fn leave_sidebar(&mut self, cx: &mut Context<Self>) {
        if self.pane != Pane::Sidebar {
            return;
        }
        self.pane = Pane::List;
        if std::mem::take(&mut self.sidebar_for_keys) && self.sidebar_open {
            self.slide_sidebar(cx);
        }
        cx.notify();
    }

    /// → or Return in the sidebar: what the row under the cursor stands for, as a click.
    pub(super) fn open_sidebar_row(&mut self, cx: &mut Context<Self>) {
        let rows = self.sidebar_now().rows();
        let Some(row) = rows.get(self.sidebar_cursor.min(rows.len().saturating_sub(1))) else {
            return;
        };
        let row = row.clone();
        // A section's title folds it, the keys staying on it.
        if let SidebarRow::Section(key) = row {
            self.toggle_fold(key, cx);
            self.reveal_cursor.set(true);
            return;
        }
        self.leave_sidebar(cx);
        self.go_to_row(row, cx);
    }

    pub(super) fn go_to_row(&mut self, row: SidebarRow, cx: &mut Context<Self>) {
        match row {
            SidebarRow::Search => self.focus_search(cx),
            SidebarRow::AllInboxes => self.select_mailbox(View::ALL_INBOXES, cx),
            SidebarRow::Mailbox(view) => self.select_mailbox(view, cx),
            SidebarRow::Subscriptions => self.show_subscriptions(cx),
            SidebarRow::Smart(id) => self.open_smart(&id, cx),
            SidebarRow::ReplyLater => self.open_later(cx),
            SidebarRow::Account(id) => self.show_account(id, cx),
            SidebarRow::Spaces => self.open_band_item(cx),
            SidebarRow::Settings => self.open_shown_account_settings(cx),
            SidebarRow::Section(key) => self.toggle_fold(key, cx),
        }
    }

    /// ⌘B, the toggle and the menu: the choice is kept for the next launch. Full view hides
    /// the sidebar only for as long as it lasts, so it calls `slide_sidebar` instead.
    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.slide_sidebar(cx);
        self.sidebar_for_keys = false;
        self.sidebar_narrowed = false;
        if !self.sidebar_open {
            self.pane = Pane::List;
        }
        self.settings.sidebar_auto_hide = !self.sidebar_open;
        self.save_settings(cx);
    }

    pub(super) fn slide_sidebar(&mut self, cx: &mut Context<Self>) {
        // Opened while it floats: it docks from where it is. Shut: away until the edge is
        // reached again, though the pointer is still on it.
        self.docked_from = self
            .sidebar_place(0.)
            .filter(|place| !self.sidebar_open && place.inset > 0.)
            .map(|place| place.x);
        self.peek.reset();
        self.sidebar_open = !self.sidebar_open;
        self.sidebar_toggled = (!crate::system::reduces_motion()).then(std::time::Instant::now);
        if self.sidebar_open {
            self.focus_restore = None;
        }
        cx.notify();
    }

    pub(super) fn sidebar_sliding(&self) -> bool {
        self.sidebar_toggled
            .is_some_and(|at| at.elapsed().as_secs_f32() < PANEL_SLIDE_SECONDS)
    }

    /// Where the sidebar is drawn `ahead` seconds from now: docked, sliding, floating over
    /// the content, or (`None`) nowhere.
    pub(super) fn sidebar_place(&self, ahead: f32) -> Option<SidebarPlace> {
        let sliding = self.sidebar_sliding();
        if self.sidebar_open || sliding {
            if sliding
                && self.sidebar_open
                && let (Some(from), Some(at)) = (self.docked_from, self.sidebar_toggled)
            {
                let left =
                    1. - panel_ease((at.elapsed().as_secs_f32() + ahead) / PANEL_SLIDE_SECONDS);
                return Some(SidebarPlace {
                    x: from * left,
                    inset: FLOAT_INSET * left,
                });
            }
            let width = self.sidebar_width(ahead);
            return (width > 0.).then_some(SidebarPlace {
                x: width - self.side_w(),
                inset: 0.,
            });
        }
        let shown = self.peek.progress(ahead);
        (shown > 0.).then_some(SidebarPlace {
            x: FLOAT_INSET - (self.side_w() + 2. * FLOAT_INSET) * (1. - shown),
            inset: FLOAT_INSET,
        })
    }

    /// Whether the sidebar floats over the content (or is on its way to docking), rather
    /// than docked beside it.
    pub(super) fn sidebar_floats(&self) -> bool {
        self.sidebar_place(0.).is_some_and(|place| place.inset > 0.)
    }

    /// The room the panes leave for the sidebar, following its slide.
    pub(super) fn sidebar_width(&self, ahead: f32) -> f32 {
        let to = if self.sidebar_open { 1. } else { 0. };
        match self
            .sidebar_toggled
            .map(|at| at.elapsed().as_secs_f32() + ahead)
        {
            Some(elapsed) if elapsed < PANEL_SLIDE_SECONDS => {
                let from = 1. - to;
                self.side_w() * (from + (to - from) * panel_ease(elapsed / PANEL_SLIDE_SECONDS))
            }
            _ => self.side_w() * to,
        }
    }

    /// Something is drawn over the whole window, so the hidden sidebar stays away.
    pub(super) fn window_covered(&self) -> bool {
        self.palette
            || self.finder_open
            || self.new_label.is_some()
            || self.space_sheet_here()
            || self.rule_sheet_here()
            || self.smart_sheet_here()
            || self.space_menu.is_some()
            || self.home_menu.is_some()
            || self.account_sheet_over_main()
            || self.confirm.is_some()
            || (self.compose.is_some() && self.compose_host.is_none())
    }

    /// While the sidebar is hidden, follows the pointer to bring it in and send it away.
    pub(super) fn watch_edge(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.sidebar_open || self.watching_edge {
            return;
        }
        self.watching_edge = true;
        cx.spawn_in(window, async move |this, cx| {
            let mut wait = Duration::from_millis(16);
            loop {
                cx.background_executor().timer(wait).await;
                // Through this window, never `this.update_in`: that hands over the window that
                // last drew with this view, which is Settings while it is open (it reads the
                // app as it draws), and the pointer would be followed there instead.
                let Ok(Ok(next)) = cx
                    .update(|window, cx| this.update(cx, |this, cx| this.look_at_edge(window, cx)))
                else {
                    break;
                };
                match next {
                    Some(next) => wait = next,
                    None => break,
                }
            }
        })
        .detach();
    }

    /// One look at the pointer. Returns when to take the next, or `None` when done.
    fn look_at_edge(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<Duration> {
        if self.sidebar_open {
            self.watching_edge = false;
            return None;
        }
        // An open menu is a window of its own, which takes the focus from this one.
        // So does dragging its edge: the pointer is past it while it widens.
        let hold = self.menu_open() || self.sidebar_grab.is_some();
        let right = FLOAT_INSET + self.side_w();
        let pointer = if self.sidebar_sliding() || self.window_covered() {
            None
        } else {
            crate::autohide::pointer(window, right)
        };
        // Linux desktops can give a window the focus as the pointer comes onto it.
        if cfg!(target_os = "linux") && !window.is_window_hovered() {
            self.peek.outside();
        }
        if self
            .peek
            .look(pointer, right, hold && !self.window_covered())
        {
            if crate::system::reduces_motion() {
                self.peek.settle();
            }
            cx.notify();
        }
        if window.is_window_active() {
            return Some(Duration::from_secs_f32(
                self.peek.next_look(pointer) / 1000.,
            ));
        }
        // Inactive, nothing can happen but becoming active, which draws the window again and
        // so starts the looks again (`watch_edge`, from `render_main`): none until then. On
        // Linux the pointer resting over the window is followed until it leaves, so that a
        // desktop giving the focus as it comes back counts it from outside (`Peek::outside`,
        // marked above) and one where it never left does not.
        let over = cfg!(target_os = "linux") && window.is_window_hovered();
        if self.peek.away() && !over {
            self.watching_edge = false;
            return None;
        }
        // Still out (a menu took the focus), or over the window on Linux: less often.
        Some(Duration::from_millis(250))
    }

    /// Sidebar toggle, back and forward, sitting beside the traffic lights on a Mac and at
    /// the sidebar's left elsewhere (reload is at the sidebar's other end,
    /// `reload_control`). Drawn above the panes.
    pub(super) fn window_controls(
        &self,
        t: &Theme,
        x: f32,
        inset: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hover = t.hover;
        let control = |name: &str, enabled: bool| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(28.))
                .rounded(dp(7.))
                .when(enabled, |d| d.cursor_pointer().hover(move |s| s.bg(hover)))
                .child(icon(name, 17., if enabled { t.text2 } else { t.faint }))
        };
        div()
            .absolute()
            // On a Mac, beside the traffic lights, which keep their size and place whatever
            // the zoom: centred on their line (y = 25) and clear of them (84 from the
            // sidebar's edge). Elsewhere the window has no traffic lights: they start where
            // the sidebar's content does, 12 in, as reload ends 12 in on the other side.
            .top(dp(controls_top(inset)))
            .left(dp(x + if cfg!(target_os = "macos") {
                84. / crate::ui::zoom()
            } else {
                12.
            }))
            .flex()
            .items_center()
            .gap(dp(4.))
            .child(
                control("sidebar", true)
                    .id("toggle-sidebar")
                    .press(t)
                    // Highlighted while the sidebar is hidden, like the list button.
                    .when(!self.sidebar_open, |d| d.bg(t.selected))
                    .role(gpui::Role::Button)
                    .accessibility_id("toggle-sidebar")
                    .aria_expanded(self.sidebar_open)
                    .labelled_tip(
                        t.dark,
                        t!("sidebar-toggle"),
                        crate::shortcuts::label("toggle-sidebar"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
            )
            .child(div().w(dp(6.)))
            .child(
                control("back", self.can_go_back())
                    .id("go-back")
                    .press(t)
                    .role(gpui::Role::Button)
                    .aria_disabled(!self.can_go_back())
                    .accessibility_id("go-back")
                    .labelled_tip(t.dark, t!("sidebar-back"), crate::shortcuts::label("back"))
                    .on_click(cx.listener(|this, _, _, cx| this.go_back(cx))),
            )
            .child(
                control("next", self.can_go_forward())
                    .id("go-forward")
                    .press(t)
                    .role(gpui::Role::Button)
                    .aria_disabled(!self.can_go_forward())
                    .accessibility_id("go-forward")
                    .labelled_tip(
                        t.dark,
                        t!("sidebar-forward"),
                        crate::shortcuts::label("forward"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.go_forward(cx))),
            )
    }

    /// Check for mail, in the top bar's row but on its own: its right edge is the search
    /// field's, so it moves with the sidebar (`x` is the sidebar's left edge).
    pub(super) fn reload_control(
        &self,
        t: &Theme,
        x: f32,
        inset: f32,
        list_shown: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hover = t.hover;
        div()
            .absolute()
            .top(dp(controls_top(inset)))
            // The sidebar's content is 12 in from its right border (1).
            .left(dp(x + self.side_w() - 1. - 12. - 28.))
            .child(
                div()
                    .id("reload")
                    .role(gpui::Role::Button)
                    .accessibility_id("reload")
                    .labelled_tip(
                        t.dark,
                        if self.offline {
                            self.offline_label().into()
                        } else {
                            t!("sidebar-check-mail")
                        },
                        crate::shortcuts::label("reload"),
                    )
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(28.))
                    .rounded(dp(7.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|this, _, _, cx| this.reload(cx)))
                    .child(if self.shows_checking() || self.searching_here() {
                        // Keeps turning for as long as a mailbox request is in flight.
                        crate::ui::spinning(
                            icon("reload", 17., t.violet),
                            Duration::from_millis(900),
                        )
                        .into_any_element()
                    } else if self.reload_gen == 0 {
                        icon("reload", 17., t.text2).into_any_element()
                    } else {
                        // One full turn each time mail is checked.
                        icon("reload", 17., t.text2)
                            .with_animation(
                                ("reload-spin", self.reload_gen),
                                Animation::new(Duration::from_millis(700))
                                    .with_easing(ease_out_quint()),
                                |svg, delta| {
                                    svg.with_transformation(Transformation::rotate(percentage(
                                        delta,
                                    )))
                                },
                            )
                            .into_any_element()
                    })
                    // The list's header has the Offline pill; without a list, a dot here.
                    .when(self.offline && !list_shown, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(dp(3.))
                                .right(dp(3.))
                                .size(dp(6.))
                                .rounded_full()
                                .bg(t.amber),
                        )
                    }),
            )
    }

    /// Why something waits, of the account shown and the others with changes waiting:
    /// offline when any of them is, else a server slow to answer. None when no try has said
    /// yet, or the server answers but not to what waits.
    pub(super) fn why_waiting(&self) -> Option<&Unreached> {
        let away = self
            .away_queue
            .iter()
            .filter(|(account, waiting)| **account != self.account_id && waiting.changes > 0)
            .map(|(account, _)| account);
        let heard: Vec<&Unreached> = self
            .offline
            .then_some(&self.account_id)
            .into_iter()
            .chain(away)
            .filter_map(|account| self.unreached.get(account))
            .collect();
        heard
            .iter()
            .find(|why| ***why == Unreached::Offline)
            .or(heard.first())
            .copied()
    }

    /// Why (`why_waiting`), and how much is waiting to go out: the shown account's changes
    /// and messages, and the changes of every other account.
    pub(super) fn offline_label(&self) -> String {
        let waiting = super::queue::still_waiting(&self.outbox.changes).len()
            + self.mail_to_go()
            + self.drafts_to_go()
            + self.away_changes();
        match (self.why_waiting(), waiting) {
            (Some(Unreached::Slow(name)), 0) => {
                t!("sidebar-slow", name = name.as_str()).to_string()
            }
            (Some(Unreached::Slow(name)), n) => format!(
                "{} · {}",
                t!("sidebar-slow", name = name.as_str()),
                t!("sidebar-waiting", n = n)
            ),
            (_, 0) => t!("sidebar-offline").to_string(),
            (Some(Unreached::Offline), n) => t!("sidebar-offline-waiting", n = n).to_string(),
            (None, n) => t!("sidebar-waiting", n = n).to_string(),
        }
    }

    /// Folds what is under a label (or the inbox's labels, `key`) away and back, after its
    /// name as after a section's title (remembered).
    fn fold_arrow(
        &self,
        t: &Theme,
        id: (&'static str, usize),
        key: &str,
        folded: bool,
        say_folder: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let bright = t.text2;
        let toggled = key.to_string();
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_expanded(!folded)
            .flex()
            .items_center()
            .h(dp(NAV_ROW))
            .cursor_pointer()
            .child(fold_chevron(
                icon("down", FOLD_ARROW, t.text3).hover(move |s| s.text_color(bright)),
                !folded,
                self.label_folding
                    .get(key)
                    .filter(|(at, _)| at.elapsed() < FOLD)
                    .map(|(_, n)| ("label-arrow", *n)),
            ))
            .labelled_tip(
                t.dark,
                match (folded, say_folder) {
                    (true, true) => t!("sidebar-show-folders-inside"),
                    (true, false) => t!("sidebar-show-labels-inside"),
                    (false, true) => t!("sidebar-hide-folders-inside"),
                    (false, false) => t!("sidebar-hide-labels-inside"),
                },
                "",
            )
            // Not a press on the row (which opens it, or drags it).
            .own_press()
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_label_fold(&toggled, cx);
            }))
            .into_any_element()
    }

    /// A label's count in the sidebar, from the server's counts: its unread threads, or
    /// every thread for a shared mailbox's Drafts (`mail::Label::counts_total`), as the
    /// account's own Drafts.
    fn label_count(&self, label: &mail::Label) -> Option<String> {
        self.counts
            .get(&label.id)
            .map(|(unread, all)| if label.counts_total() { *all } else { *unread })
            .filter(|n| *n > 0)
            .map(|n| n.to_string())
    }

    /// Under All inboxes, the unread of every account's label at `index` (`every_labels`).
    fn every_label_unread(&self, index: usize) -> Option<String> {
        let named = self.every_labels.get(index)?;
        let sum = every_label_unread(named, &self.account_id, &self.counts, &self.account_counts);
        (sum > 0).then(|| sum.to_string())
    }

    /// The sidebar's labels to draw of `rows` (`label_rows`, or a shared mailbox's):
    /// those that show, and those folding or unfolding now, each with how it moves, its
    /// index, and its id (none under All inboxes, where it is one of `every_labels`).
    fn label_lines(&self, rows: Vec<keyboard::LabelRow>) -> Vec<LabelLine> {
        rows.into_iter()
            .filter_map(|row| {
                let moving = self.label_moving(&row);
                if !row.hidden_by.is_empty() && moving.is_none() {
                    return None;
                }
                let view = row.label.view;
                match view.base() {
                    View::Label(index) if view.is_every() => self
                        .every_labels
                        .get(index)
                        .map(|_| (row, moving, index, None)),
                    View::Label(index) => self
                        .labels
                        .get(index)
                        .map(|l| (row, moving, index, Some(l.id.clone()))),
                    _ => None,
                }
            })
            .collect()
    }

    /// A shared mailbox's row in the Shared section (`keyboard::Sidebar::shared_groups`):
    /// its name, and the arrow that folds its folders away and back, as the inbox's row
    /// over its labels does. A folded section keeps it while one of its folders is open.
    fn shared_head(
        &self,
        t: &Theme,
        at: usize,
        group: &keyboard::SharedGroup,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let key = group.fold_key.clone();
        let arrow = self.fold_arrow(
            t,
            ("shared-fold", at),
            &group.fold_key,
            group.folded,
            true,
            cx,
        );
        let row = nav_in(t, "users", &group.name, None, false, None, 0., Some(arrow))
            .id(("shared-mailbox", at))
            // Under the Shared section's title, its folders a level further in.
            .map(|d| tree_item(d, group.name.clone(), 2, false, None))
            .aria_expanded(!group.folded)
            .press(t)
            .on_click(cx.listener({
                let key = key.clone();
                move |this, _, _, cx| this.toggle_label_fold(&key, cx)
            }));
        let row = fold_actions(row, !group.folded, cx, move |this, cx| {
            this.toggle_label_fold(&key, cx)
        })
        .into_any_element();
        self.fold_row("shared", group.kept, 960 + at, row)
    }

    /// A label's row (`label_line`), made only while it shows in the sidebar
    /// (`ui::row_in_view`). At once where it matters out of view too: with the keyboard's
    /// cursor on it, which scrolls to it, and while the rows move (`labels_move`).
    #[allow(clippy::too_many_arguments)]
    fn label_in_view(
        &self,
        t: &Theme,
        line: LabelLine,
        flat: bool,
        say_folder: bool,
        cursor: &Option<SidebarRow>,
        section: &'static str,
        level: usize,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let (row, moving, ..) = &line;
        let view = row.label.view;
        let list = label_list(section);
        // A row read as folding is drawn so, though the fold has ended since: at its full
        // height, it would push down those below for a frame.
        if moving.is_some()
            || self.labels_move(cx)
            || cursor.as_ref() == Some(&SidebarRow::Mailbox(view))
            || !crate::glide::at_rest(list, view_key(view) as u64)
        {
            return self.label_line(t, line, flat, say_folder, cursor, section, level, cx);
        }
        // A folded section keeps only the open label, and those it is under (`fold_row`).
        if !row.kept && !self.section_open(section) {
            return None;
        }
        let (t, nimbra) = (*t, cx.entity());
        Some(crate::ui::row_in_view(NAV_ROW, move |_, cx| {
            nimbra.update(cx, |this, cx| {
                this.label_line(&t, line, flat, say_folder, &None, section, level, cx)
            })
        }))
    }

    /// Whether the labels' rows move or are looked at out of view too, or are drawn from
    /// what is only there while the page is made: something is dragged (a row takes a drop
    /// once scrolled to), rows fold, unfold or come in, or the Spaces' pages move, one of
    /// them drawn from another Space's labels (`space_swipe::page_of`).
    fn labels_move(&self, cx: &App) -> bool {
        let folds = |at: &std::time::Instant| at.elapsed() < FOLD;
        self.sidebar_preview
            || self.space_pager.moving()
            || cx.has_active_drag()
            || self.folding.values().any(|(at, _)| folds(at))
            || self.label_folding.values().any(|(at, _)| folds(at))
            || self
                .labels_seen
                .borrow()
                .arriving
                .values()
                .any(|(at, _)| folds(at))
    }

    /// A label's row in the sidebar (`label_lines`): in from the label it is under, in the
    /// colour of the top of its branch, with the arrow that folds those under it. In the
    /// section `section`: the Labels, the one whose Inbox row it is under, or Shared. A
    /// shared mailbox's folder with a role is drawn as the account's own mailbox of that
    /// kind, and has no menu.
    #[allow(clippy::too_many_arguments)]
    fn label_line(
        &self,
        t: &Theme,
        (row, moving, index, id): LabelLine,
        flat: bool,
        say_folder: bool,
        cursor: &Option<SidebarRow>,
        section: &'static str,
        level: usize,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let kept = row.kept;
        let label = row.label;
        let view = label.view;
        let own = id.is_some();
        let count = if own {
            self.labels.get(index).and_then(|l| self.label_count(l))
        } else {
            self.every_label_unread(index)
        };
        let role = label.role;
        let icon_name = match role {
            Some(role) => super::palette::view_icon(keyboard::role_view(role)),
            None if say_folder => "folder",
            None => "tag",
        };
        let name = match role {
            Some(_) => self
                .labels
                .get(index)
                .and_then(|l| self.shared_folder_name(l))
                .map_or(label.name.clone(), |name| name.to_string()),
            // One at the top, not a user's own inside another label or a shared mailbox.
            None if label.above.len() == usize::from(label.inbox) => {
                keyboard::label_said(&label.name).into_owned()
            }
            None => label.name.clone(),
        };
        let selected = self.mailbox == view;
        // Bold while it holds unread mail, as Gmail's; not a Drafts' total, nor Sent,
        // Spam or Trash.
        let unread = count.is_some()
            && !(own && self.labels.get(index).is_some_and(|l| l.counts_total()))
            && !matches!(
                role.map(keyboard::role_view),
                Some(View::Sent | View::Spam | View::Trash)
            );
        // Cut with "…" to the room the row has at the sidebar's width now, so a
        // long name shows more as the sidebar is dragged wider, and less as it
        // is dragged narrower. The open one is drawn in medium, a little wider.
        let weight = if unread {
            FontWeight::SEMIBOLD
        } else if selected {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        };
        // A shared mailbox's folders sit a step in, under its row (`shared_head`).
        let under = if section == "shared" { 1. } else { 0. };
        let indent = LABEL_INDENT * (label.depth as f32 + under);
        let arrow = if label.parent { FOLD_ARROW + 4. } else { 0. };
        // Its new mail never notifies: a bell struck through after its name.
        let muted = match &id {
            Some(id) => self.settings.is_label_muted(&self.account_id, id),
            None => self
                .every_labels
                .get(index)
                .is_some_and(|l| self.label_muted(&l.ids)),
        };
        let bell = if muted { MUTED_BELL + 4. } else { 0. };
        let shown = fit_by(
            &name,
            label_room(self.side_w(), count.as_deref(), cx) - indent - arrow - bell,
            |s| text_width_in(s, 13., crate::theme::SANS, weight, cx),
        );
        // A nested label is in the colour of the one at the top of its branch.
        let top = match label.top.base() {
            View::Label(top) => top,
            _ => index,
        };
        // After a parent's name, as after a section's title: folds the labels
        // under it away and back (remembered).
        let fold = label.parent.then(|| {
            self.fold_arrow(
                t,
                ("label-fold", view_key(view)),
                &label.fold_key,
                label.folded,
                say_folder,
                cx,
            )
        });
        // A shared mailbox's Inbox, Sent and the like are drawn as the account's own are.
        let tint = role.is_none().then(|| {
            if own {
                self.label_tint(t, &self.account_id, top)
            } else {
                self.every_label_tint(t, top)
            }
        });
        let look: crate::glide::Look = {
            let (dark, shown, count) = (t.dark, shown.clone(), count.clone());
            let open = label.parent.then_some(!label.folded);
            std::rc::Rc::new(move || {
                let t = Theme::of(dark);
                let arrow = open.map(|open| {
                    div()
                        .flex()
                        .items_center()
                        .h(dp(NAV_ROW))
                        .child(fold_chevron(icon("down", FOLD_ARROW, t.text3), open, None))
                        .into_any_element()
                });
                nav_in(
                    &t,
                    icon_name,
                    &shown,
                    count.clone(),
                    selected,
                    tint,
                    indent,
                    muted_after(&t, arrow, muted),
                )
                .when(unread, bold)
                .into_any_element()
            })
        };
        // Among labels, another can be dropped beside it or in it (`drag_labels`). IMAP tags,
        // Proton Mail Bridge's labels, and shared mailboxes' folders do not nest.
        let nests = !matches!(section, "tags" | "shared") && !label.tag;
        let (open, place) = (
            label.parent && !label.folded,
            std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::default())),
        );
        let mut said = count_said(count.as_deref(), unread);
        if muted {
            let quiet = t!("settings-notify-muted");
            said = Some(crate::a11y::spoken_join(said.into_iter().chain([quiet])).into());
        }
        let after = muted_after(t, fold, muted);
        let row = nav_in(t, icon_name, &shown, count, selected, tint, indent, after)
            .when(unread, bold)
            .id(("mailbox", view_key(view)))
            .debug_selector(move || format!("sidebar-label-{}", view_key(view)))
            // Its whole name, as deep in the tree as it is drawn in (`level` at the top of its
            // section), and whether those under it show.
            .map(|d| {
                tree_item(
                    d,
                    name.clone(),
                    level + label.depth + under as usize,
                    selected,
                    said,
                )
            })
            .map(|d| self.keyed_row(d, cursor, &SidebarRow::Mailbox(view)))
            .when(label.parent, |d| {
                let key = label.fold_key.clone();
                fold_actions(
                    d.aria_expanded(!label.folded),
                    !label.folded,
                    cx,
                    move |this, cx| this.toggle_label_fold(&key, cx),
                )
            })
            .on_click(cx.listener(move |this, _, _, cx| this.select_mailbox(view, cx)))
            // Right-click (or Shift+F10 on it): rename, move or delete the label; under All
            // inboxes, delete it from the accounts picked. Not one the server keeps
            // (`Label::fixed`), nor a shared mailbox's own Inbox or Sent.
            .map(|d| self.menu_row(d, view, cursor, cx))
            .press(t);
        // Under All inboxes, whose label it is: it takes that account's conversations.
        let account = (self.every_labels.get(index).filter(|_| !own))
            .and_then(|l| Some(l.ids.first()?.0.clone()));
        let row = draggable(
            row,
            DraggedView {
                section: label_list(section),
                row: view.into(),
                name: self.label_name_of(view).map(str::to_string),
                look,
                dark: t.dark,
            },
            flat,
            nests.then(|| (open, place.clone())),
            self.labels
                .get(index)
                .filter(|_| own)
                .and_then(|l| l.shared.as_ref())
                .map(|shared| shared.group.clone()),
            account,
            t.hover,
            cx,
        )
        .when(nests, |d| d.child(self.drop_mark(t, view, open, place, cx)));
        let row = self
            .cursor_on(
                row,
                t,
                cursor,
                SidebarRow::Mailbox(view),
                self.mailbox == view,
                NAV_RADIUS,
            )
            .into_any_element();
        let key = match &id {
            Some(id) => Some(id.clone()),
            None => self.every_labels.get(index).map(every_label_key),
        };
        let arriving = key.and_then(|key| self.label_arriving(&key));
        let row = match (moving, arriving) {
            (Some((open, n)), _) => folding_row(
                row,
                ("label-fold-row", n * 1000 + view_key(view)),
                open,
                NAV_ROW,
            ),
            // Came in after the list was drawn: it grows into its place, the rows below
            // gliding down, as a folded label's do.
            (None, Some(n)) => folding_row(row, ("label-arrive-row", n), true, NAV_ROW),
            (None, None) => row,
        };
        // A folded section keeps the open label, and those it is under.
        self.fold_row(section, kept, view_key(view), row)
    }

    /// The sidebar's colours for what it shows: one account shown, what is selected takes
    /// its colour, if it has one. All inboxes keeps the app's own.
    fn sidebar_tinted(&self, t: &Theme) -> Theme {
        let tinted = if self.mailbox.is_every() {
            *t
        } else {
            t.with_account_color(
                self.settings
                    .accounts
                    .iter()
                    .find(|a| a.id == self.account_id)
                    .and_then(|a| a.color.as_deref()),
            )
        };
        tinted.in_sidebar()
    }

    /// The keyboard's cursor is in the sidebar (←), and nothing over the window claims it
    /// (`panes_claim_a11y_focus`): the row it is on is what a screen reader is told has the focus
    /// (`aria_active_descendant`), the window's focus staying where it is.
    pub(super) fn sidebar_claims_focus(&self) -> bool {
        self.pane == Pane::Sidebar && self.panes_claim_a11y_focus()
    }

    /// `el`, the sidebar's `row`, claiming the screen reader's focus while the keyboard's
    /// cursor is on it (`sidebar_claims_focus`).
    fn keyed_row<E: StatefulInteractiveElement>(
        &self,
        el: E,
        cursor: &Option<SidebarRow>,
        row: &SidebarRow,
    ) -> E {
        if cursor.as_ref() == Some(row) && self.sidebar_claims_focus() {
            el.aria_active_descendant()
        } else {
            el
        }
    }

    /// A mailbox's or label's row with its menu (`Nimbra::sidebar_menu`): a right-click
    /// opens it at the pointer, a screen reader's Show Menu and Shift+F10 at the row, whose
    /// place is noted while the keys are on it.
    fn menu_row(
        &self,
        row: Stateful<Div>,
        of: impl Into<Listed>,
        cursor: &Option<SidebarRow>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let of = of.into();
        let keyed = cursor.as_ref() == Some(&of.row());
        row.when(keyed, |d| {
            d.child(super::keyboard_menus::keyed_place(
                super::keyboard_menus::Keyed::Sidebar(of),
            ))
        })
        .when(self.sidebar_menu(of).is_some(), |d| {
            d.on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    this.open_sidebar_menu(of, event.position, window, cx);
                }),
            )
            .map(|d| {
                super::keyboard_menus::on_show_menu(d, cx, move |this, window, cx| {
                    this.open_sidebar_menu_by_keys(of, window, cx)
                })
            })
        })
    }

    /// An account's row with its menu (`Menu::Account`), opened as a mailbox's (`menu_row`).
    fn account_menu_row(
        &self,
        row: Stateful<Div>,
        id: &str,
        cursor: &Option<SidebarRow>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let keyed = matches!(cursor, Some(SidebarRow::Account(on)) if on == id);
        let (clicked, shown) = (id.to_string(), id.to_string());
        row.when(keyed, |d| {
            d.relative().child(super::keyboard_menus::keyed_place(
                super::keyboard_menus::Keyed::Account(crate::glide::key_of(id)),
            ))
        })
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                this.open_account_menu(clicked.clone(), event.position, window, cx);
            }),
        )
        .map(|d| {
            super::keyboard_menus::on_show_menu(d, cx, move |this, window, cx| {
                this.open_account_menu_by_keys(shown.clone(), window, cx)
            })
        })
    }

    /// The sidebar's search field, at the top of its rows (an empty Space's too): click or
    /// / to search, ✕ to end a search.
    pub(super) fn search_field(
        &self,
        t: &Theme,
        cursor: Option<&SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // As Settings' search: violet while the keyboard's cursor is on it (as on every other
        // row: `cursor_on`), mint while a search is on and you are elsewhere. Neither while
        // the finder is open over it: that shows where you are.
        let shown = !self.finder_open;
        // A smart mailbox's search is its own, as Reply later's: the field stays free for another.
        let searching = !self.query.is_empty() && !self.named_list();
        let on = shown && self.mailbox.base() == View::Search && searching;
        let focused = shown && cursor == Some(&SidebarRow::Search);
        let key = crate::shortcuts::label("focus-search");
        crate::ui::search_frame(t, on, focused)
            .cursor_pointer()
            .id("jump")
            .debug_selector(|| "sidebar-search".into())
            // A button that opens the search, saying the search that is on.
            .role(gpui::Role::Button)
            .aria_label(t!("sidebar-search"))
            .accessibility_id("sidebar-search")
            .when(!key.is_empty(), |d| {
                d.aria_keyshortcuts(crate::shortcuts::shown(&key))
            })
            .when(searching, |d| d.aria_value(self.typed_query()))
            .when_some(cursor.filter(|_| self.sidebar_claims_focus()), |d, row| {
                d.when(*row == SidebarRow::Search, |d| d.aria_active_descendant())
            })
            .cursor(gpui::CursorStyle::IBeam)
            .on_click(cx.listener(|this, _, _, cx| this.focus_search(cx)))
            .when(cursor == Some(&SidebarRow::Search), |d| {
                // Out over the field's 1 pt border, inside which it would be laid out.
                d.relative().child(
                    reveal(
                        self.sidebar_scroll.clone(),
                        self.reveal_cursor.clone(),
                        self.sidebar_margins(&SidebarRow::Search),
                    )
                    .top(px(-1.))
                    .bottom(px(-1.)),
                )
            })
            .child(icon("search", 16., t.text3))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_color(if !searching { t.text3 } else { t.text })
                    .child(if !searching {
                        t!("sidebar-search")
                    } else {
                        short(&self.typed_query(), 24)
                    }),
            )
            // A search is on: ✕ ends it (back to where it started), in place of /.
            .child(if !searching {
                div()
                    .when(!key.is_empty(), |d| d.child(kbd(t, &key)))
                    .into_any_element()
            } else {
                crate::ui::search_end(t)
                    .id("search-clear")
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("sidebar-clear-search"), "Esc")
                    .own_press()
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.clear_search(cx);
                    }))
                    .into_any_element()
            })
    }

    /// The sidebar's rows, under its top and over the Space switcher: search, the accounts,
    /// the mailboxes and labels (or an empty Space's message), scrolling, with their fade
    /// and scroll bar. Also where the keyboard's cursor is, for the footer. Drawn for the
    /// Space shown, and for the Spaces beside it while a swipe moves them (`space_swipe.rs`).
    pub(super) fn sidebar_page(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Option<SidebarRow>) {
        let tinted = self.sidebar_tinted(t);
        let t = &tinted;
        self.see_labels();
        // Once a draw: it copies every label's id and name.
        let bar = self.sidebar_now();
        let cursor = (self.pane == Pane::Sidebar)
            .then(|| {
                let rows = bar.rows();
                rows.get(self.sidebar_cursor.min(rows.len().saturating_sub(1)))
                    .cloned()
            })
            .flatten();
        // The other mailboxes are not connected yet, so their counts only show in the demo.
        let demo = self.is_demo();
        let fake = |n: &str| demo.then(|| n.to_string());
        // The server's counts: unread in the inbox for the inbox and its tabs, unread
        // wherever they are for labels and folders, total for Drafts.
        let unread_in = |id: &str| {
            // The inbox as the Dock counts it (see `inbox_unread`).
            let unread = if id == "INBOX" {
                Some(self.inbox_unread())
            } else {
                self.counts.get(id).map(|(unread, _)| *unread)
            };
            unread.filter(|n| *n > 0).map(|n| n.to_string())
        };
        let drafts = self
            .counts
            .get("DRAFT")
            .map(|(_, total)| *total)
            .filter(|n| *n > 0)
            .map(|n| n.to_string());
        let split_toggle =
            self.section_toggle(t, "split", t!("sidebar-section-split"), &cursor, cx);
        // Not titled for an account without inbox categories, whose inbox heads MAILBOX, nor
        // under All inboxes when no account has them (`keyboard::Sidebar::titled`).
        let split_titled = bar.titled("split");
        // How deep a section's rows are in the sidebar's tree, for a screen reader: a level
        // in from its title, or at the top where it has none (Split Inbox's, at times).
        let level = |section: &str| {
            if section == "split" && !split_titled {
                1
            } else {
                2
            }
        };
        // Several accounts in the Space shown: All inboxes, and each account on its own.
        // The sample has them only with its Spaces (`NIMBRA_SPACES`).
        let many = (!demo || self.sample_spaces) && self.settings.space_accounts().count() >= 2;
        let all_unread: u32 = self
            .settings
            .space_accounts()
            .map(|a| self.inbox_unread_of(&a.id))
            .sum();
        // An account's row: its inbox, and with Badge counts: All folders its own folders
        // too, as the Dock counts them, so mail filed away in another account shows (the
        // Spaces' dots count the same, `space_unread`).
        let row_unread = |id: &str| self.account_row_unread(id);
        let accounts_toggle = many.then(|| {
            self.section_toggle(t, "accounts", t!("sidebar-section-accounts"), &cursor, cx)
        });
        // A smart mailbox is marked itself, not the accounts it looks in.
        let smart = self.named_list();
        let every_shown = self.mailbox.is_every() && !smart;
        let account_rows: Vec<AnyElement> = if many {
            self.settings
                .space_accounts()
                .enumerate()
                .filter_map(|(i, account)| {
                    // Not under every account's mailboxes: All inboxes is the one highlighted then.
                    let shown = account.id == self.account_id && !self.mailbox.is_every() && !smart;
                    let id = account.id.clone();
                    // Its nickname, if it has one, else its address.
                    let shown_name = account.shown_name().to_string();
                    let initial = crate::data::account_initials(account);
                    let count = Some(row_unread(&account.id))
                        .filter(|n| *n > 0)
                        .map(|n| n.to_string());
                    // Bold while its inbox holds unread mail, as a mailbox's row.
                    let weight = if count.is_some() {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    };
                    let hover = t.hover;
                    let ring = self.account_ring(&account.id);
                    let said = count_said(count.as_deref(), true);
                    let row = div()
                        .id(("account-row", i))
                        // Under the Accounts title: its whole name, its unread, and whether
                        // it is the one shown.
                        .map(|d| tree_item(d, shown_name.clone(), 2, shown, said))
                        .map(|d| {
                            self.keyed_row(d, &cursor, &SidebarRow::Account(account.id.clone()))
                        })
                        .font_weight(weight)
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(dp(10.))
                        .px(dp(10.))
                        .h(dp(30.))
                        .rounded(dp(NAV_RADIUS))
                        .cursor_pointer()
                        .when(shown, |d| d.relative().child(active_pill(t)))
                        .when(!shown, |d| d.hover(move |s| s.bg(hover)))
                        .press(t)
                        .child(super::menus::ringed_face(
                            &initial,
                            &account.email,
                            self.photos.get(&account.id),
                            18.,
                            ring,
                        ))
                        // Cut to fit with "…": GPUI's own truncation measures the text
                        // before the row has its width, and crops it instead.
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(if shown { t.text } else { t.text2 })
                                .child(fit_by(
                                    &shown_name,
                                    label_room(self.side_w(), count.as_deref(), cx),
                                    |s| text_width_in(s, 13., crate::theme::SANS, weight, cx),
                                )),
                        )
                        // As every other row's count (All inboxes, the mailboxes): the
                        // number alone, ending where theirs do.
                        .children(
                            count
                                .clone()
                                .map(|n| mono(n, if shown { t.accent_text } else { t.text3 })),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.show_account(id.clone(), cx);
                        }));
                    let row = self.account_menu_row(row, &account.id, &cursor, cx);
                    // Dragged onto another account, it takes that one's place (as in
                    // Settings › Accounts: the same order).
                    let look: crate::glide::Look = {
                        let (dark, email, photo) = (
                            t.dark,
                            account.email.clone(),
                            self.photos.get(&account.id).cloned(),
                        );
                        let (initial, count, name) =
                            (initial.clone(), count.clone(), shown_name.clone());
                        let color = account.color.clone();
                        std::rc::Rc::new(move || {
                            let t = Theme::of(dark).with_account_color(color.as_deref());
                            let counted = if shown { t.accent_text } else { t.text3 };
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(dp(10.))
                                .px(dp(10.))
                                .h(dp(30.))
                                .rounded(dp(NAV_RADIUS))
                                .when(shown, |d| d.relative().child(active_pill(&t)))
                                .child(super::menus::ringed_face(
                                    &initial,
                                    &email,
                                    photo.as_ref(),
                                    18.,
                                    ring,
                                ))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(dp(0.))
                                        .truncate()
                                        .text_color(if shown { t.text } else { t.text2 })
                                        .child(name.clone()),
                                )
                                .children(count.clone().map(|n| mono(n, counted)))
                                .into_any_element()
                        })
                    };
                    let onto = account.id.clone();
                    let dragged = DraggedAccountRow {
                        id: account.id.clone(),
                        look,
                        dark: t.dark,
                    };
                    // The other accounts make room for it as it is dragged past them.
                    let key = crate::glide::key_of(&account.id);
                    let row = crate::glide::slot::<DraggedAccountRow>("sidebar-accounts", key, row)
                        .rounded(dp(NAV_RADIUS))
                        .on_drag(dragged, move |dragged, grab, window, cx| {
                            crate::glide::start_in(
                                "sidebar-accounts",
                                key,
                                true,
                                dragged,
                                grab,
                                window,
                                cx,
                            )
                        })
                        .on_drop(
                            cx.listener(move |this, dragged: &DraggedAccountRow, _, cx| {
                                crate::glide::landed();
                                let id = dragged.id.clone();
                                // The place of the account dropped on, among them all (the
                                // rows are only the Space shown's, and on).
                                if let Some(to) =
                                    this.settings.accounts.iter().position(|a| a.id == onto)
                                {
                                    this.move_account(&id, to, cx);
                                }
                            }),
                        )
                        // Its own conversations dropped here go back to its inbox.
                        .drag_over::<DraggedThreads>(move |style, dragged, _, _| {
                            if dragged.drafts {
                                style
                            } else {
                                style.bg(hover)
                            }
                        })
                        .on_drop(cx.listener({
                            let account = account.id.clone();
                            move |this, dragged: &DraggedThreads, window, cx| {
                                crate::glide::landed();
                                this.drop_threads(dragged, View::Inbox, Some(&account), window, cx);
                            }
                        }));
                    let row = self
                        .cursor_on(
                            row,
                            t,
                            &cursor,
                            SidebarRow::Account(account.id.clone()),
                            shown,
                            NAV_RADIUS,
                        )
                        .into_any_element();
                    self.fold_row("accounts", shown, 950 + i, row)
                })
                .collect()
        } else {
            Vec::new()
        };
        let mailbox_toggle =
            self.section_toggle(t, "mailbox", t!("sidebar-section-mailbox"), &cursor, cx);
        let smart_toggle =
            self.section_toggle(t, "smart", t!("sidebar-section-smart"), &cursor, cx);
        let new_smart = |id: &'static str, cx: &mut Context<Self>| {
            let open = |this: &mut Self, cx: &mut Context<Self>| this.open_smart_sheet(None, cx);
            self.new_label_button(t, id, t!("smart-new"), open, cx)
        };
        let smart_rows: Vec<AnyElement> = (crate::smart_mailboxes::all().into_iter().enumerate())
            .filter_map(|(at, mailbox)| {
                let open = bar.smart_open.as_ref() == Some(&mailbox.id);
                let unread = self.smart_counts.get(&mailbox.id).copied().unwrap_or(0);
                let count = (unread > 0).then(|| unread.to_string());
                let said = count_said(count.as_deref(), true);
                let of = SidebarRow::Smart(mailbox.id.clone());
                let name: SharedString = mailbox.name.into();
                let id = mailbox.id;
                let row = nav(t, "funnel", &name, count, open, None)
                    .when(unread > 0, bold)
                    .id(("sidebar-smart", at))
                    .map(|d| tree_item(d, name, 2, open, said))
                    .map(|d| self.keyed_row(d, &cursor, &of))
                    .press(t)
                    .when(cursor.as_ref() == Some(&of), |d| {
                        d.relative().child(super::keyboard_menus::keyed_place(
                            super::keyboard_menus::Keyed::Smart(at),
                        ))
                    })
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                            this.open_smart_menu(at, event.position, window, cx);
                        }),
                    )
                    .map(|d| {
                        super::keyboard_menus::on_show_menu(d, cx, move |this, window, cx| {
                            this.open_smart_menu_by_keys(at, window, cx)
                        })
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.open_smart(&id, cx)));
                let row = self.cursor_on(row, t, &cursor, of, open, NAV_RADIUS);
                self.fold_row("smart", open, 2000 + at, row.into_any_element())
            })
            .collect();
        let say_folder = self.shows_folders();
        let labels_toggle = self.section_toggle(
            t,
            "labels",
            if say_folder {
                t!("sidebar-section-folders")
            } else {
                t!("sidebar-section-labels")
            },
            &cursor,
            cx,
        );
        // Labels kept inside the inbox ("INBOX/Work"): under the Inbox row of this section,
        // or (with no Inbox row) first in the Labels, under a row of the inbox's own.
        let holds = if demo { None } else { bar.inbox_holds() };
        let inbox_key = bar.inbox_fold_key("labels");
        let inbox_folded = bar.inbox_folded("labels");
        let (inbox_lines, label_lines): (Vec<LabelLine>, Vec<LabelLine>) = if demo {
            Default::default()
        } else {
            self.label_lines(bar.label_rows())
                .into_iter()
                .partition(|(row, ..)| holds.is_some() && row.label.inbox)
        };
        // A nested label dropped on the title goes back to the top.
        let labels_toggle = labels_toggle.when(!demo, |d| self.unnest_on(d, "labels", t.hover, cx));
        // Proton Mail Bridge's labels, in a Labels section of their own under its folders;
        // an IMAP account's tags (its keywords), in a Tags section.
        let proton = !demo && bar.proton();
        let (label_lines, tag_lines): (Vec<LabelLine>, Vec<LabelLine>) = label_lines
            .into_iter()
            // Under All inboxes, they stay with their account's folders.
            .partition(|(row, ..)| bar.every || !row.label.tag);
        // An IMAP account that keeps tags has the section with none yet, to make the first
        // (`keyboard::Sidebar::titled`).
        let tags_toggle = bar.titled("tags").then(|| {
            let title = if proton {
                t!("sidebar-section-labels")
            } else {
                t!("sidebar-section-tags")
            };
            self.section_toggle(t, "tags", title, &cursor, cx)
        });
        // The shared mailboxes the account can open, in a Shared section of their own after
        // its labels: each under a row of its own that folds its folders away.
        let shared = if demo {
            Vec::new()
        } else {
            bar.shared_groups()
        };
        let shared_toggle = bar
            .titled("shared")
            .then(|| self.section_toggle(t, "shared", t!("sidebar-section-shared"), &cursor, cx));
        // An open label inside the inbox keeps the Inbox row with it in a folded section.
        let inbox_kept = inbox_lines.iter().any(|(row, ..)| row.kept);
        let inbox_head = |at: usize,
                          section: &'static str,
                          lines: &[LabelLine],
                          say_folder: bool,
                          cx: &mut Context<Self>|
         -> Option<AnyElement> {
            if demo || holds.is_some() || !bar.inbox_has_labels(section) {
                return None;
            }
            let (key, inbox_folded) = (bar.inbox_fold_key(section), bar.inbox_folded(section));
            let kept = lines.iter().any(|(row, ..)| row.label.inbox && row.kept);
            let row = nav_in(
                t,
                "inbox",
                &self.title(View::Inbox),
                None,
                false,
                None,
                0.,
                Some(self.fold_arrow(
                    t,
                    ("inbox-fold", 2 + at),
                    &key,
                    inbox_folded,
                    say_folder,
                    cx,
                )),
            )
            .id(("inbox-labels", at))
            // The labels inside the inbox are a level in from it.
            .map(|d| tree_item(d, self.title(View::Inbox), 2, false, None))
            .aria_expanded(!inbox_folded)
            .press(t)
            .on_click(cx.listener({
                let key = key.clone();
                move |this, _, _, cx| this.toggle_label_fold(&key, cx)
            }));
            let row = fold_actions(row, !inbox_folded, cx, move |this, cx| {
                this.toggle_label_fold(&key, cx)
            })
            .into_any_element();
            self.fold_row(section, kept, 3000 + at, row)
        };
        // Under All inboxes, each account's labels in a section of their own, under its name.
        let (every_lines, label_lines) = if bar.every {
            (label_lines, Vec::new())
        } else {
            (Vec::new(), label_lines)
        };
        let of_accounts: Vec<AnyElement> = if bar.every {
            let accounts: Vec<nimbra_core::settings::AccountRef> =
                self.settings.space_accounts().cloned().collect();
            (accounts.iter().enumerate())
                .map(|(at, account)| {
                    let section = keyboard::account_section(&account.id);
                    let lines: Vec<LabelLine> = (every_lines.iter())
                        .filter(|(row, ..)| bar.label_list_of(row.label.view) == section)
                        .cloned()
                        .collect();
                    let folders = self.has_folders(&account.id);
                    let head = inbox_head(at, section, &lines, folders, cx);
                    let title = self.account_labels_title(t, account, section, &cursor, cx);
                    let rows: Vec<AnyElement> = (lines.into_iter())
                        .filter_map(|line| {
                            let folder = folders && !line.0.label.tag;
                            self.label_in_view(t, line, false, folder, &cursor, section, 2, cx)
                        })
                        .collect();
                    // Conversations of another account are dragged: none of it takes them.
                    let refuses = cx.has_active_drag()
                        && (self.dragged_from.as_ref())
                            .is_some_and(|from| from.iter().any(|a| *a != account.id));
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .when(refuses, |d| d.opacity(REFUSES))
                        .child(title)
                        .children(head)
                        .children(rows)
                        .into_any_element()
                })
                .collect()
        } else {
            Vec::new()
        };
        let own_head = (!bar.every)
            .then(|| inbox_head(0, "labels", &label_lines, say_folder, cx))
            .flatten();
        let mailbox = |view: View, icon_name: &'static str, count: Option<String>| {
            // A folded section still shows the mailbox that is open.
            let section: &'static str = match view.base() {
                View::Inbox if !demo && bar.split.is_empty() => "mailbox",
                view if super::mailbox::in_split(view) => "split",
                View::Label(_) => "labels",
                _ => "mailbox",
            };
            let hidden = bar.is_hidden(view);
            let hover = t.hover;
            let title = self.title(view);
            // The Subscriptions page is over it: that one's row is lit.
            let selected = self.mailbox == view && !bar.subscriptions_open;
            // Its count is its unread (not Drafts' or Scheduled's total). Spam keeps
            // its count but not the bold: unread there is almost always junk.
            let unread = count.is_some() && super::mailbox::in_split(view.base());
            let look: crate::glide::Look = {
                let (dark, title, count) = (t.dark, title.to_string(), count.clone());
                std::rc::Rc::new(move || {
                    nav(
                        &Theme::of(dark),
                        icon_name,
                        &title,
                        count.clone(),
                        selected,
                        None,
                    )
                    .when(unread, bold)
                    .into_any_element()
                })
            };
            // The inbox holding labels: the arrow that folds them, as a label's.
            let holding = view == View::Inbox && holds == Some(section);
            let arrow = holding.then(|| {
                self.fold_arrow(
                    t,
                    ("inbox-fold", 1),
                    &inbox_key,
                    inbox_folded,
                    say_folder,
                    cx,
                )
            });
            let said = count_said(count.as_deref(), unread);
            let row = nav_in(t, icon_name, &title, count, selected, None, 0., arrow)
                .when(unread, bold)
                .id(("mailbox", view_key(view)))
                .map(|d| tree_item(d, title.clone(), level(section), selected, said))
                .map(|d| self.keyed_row(d, &cursor, &SidebarRow::Mailbox(view)))
                // The inbox holding labels says whether they show.
                .when(holding, |d| {
                    let key = inbox_key.clone();
                    fold_actions(
                        d.aria_expanded(!inbox_folded),
                        !inbox_folded,
                        cx,
                        move |this, cx| this.toggle_label_fold(&key, cx),
                    )
                })
                .press(t)
                // Shown only while its section shows what it hides.
                .when(hidden, |d| d.opacity(0.5))
                .on_click(cx.listener(move |this, _, _, cx| this.select_mailbox(view, cx)))
                // Right-click (or Shift+F10 on it): hide it, move it, or put the section back
                // as it was.
                .map(|d| self.menu_row(d, view, &cursor, cx));
            let row = draggable(
                row,
                DraggedView {
                    section,
                    row: view.into(),
                    name: None,
                    look,
                    dark: t.dark,
                },
                // As in a tree of labels: the inbox moves with those under it, which a gap
                // of one row would not show.
                holds != Some(section),
                None,
                None,
                None,
                hover,
                cx,
            );
            let row = self
                .cursor_on(
                    row,
                    t,
                    &cursor,
                    SidebarRow::Mailbox(view),
                    selected,
                    NAV_RADIUS,
                )
                .into_any_element();
            let keep = self.mailbox == view || (holding && inbox_kept);
            self.fold_row(section, keep, view_key(view), row)
        };
        // What each mailbox shows beside its name.
        let look_own = |view: View| -> (&'static str, Option<String>) {
            match view {
                View::Inbox if demo => {
                    let unread = (self.mailbox == View::Inbox).then(|| self.unread_listed());
                    ("inbox", unread.filter(|n| *n > 0).map(|n| n.to_string()))
                }
                View::Inbox => ("inbox", unread_in("INBOX")),
                View::Primary | View::Updates | View::Promotions | View::Priority | View::Other => {
                    (
                        category_icon(view),
                        category_unread(view, &self.counts)
                            .map(|n| n.saturating_sub(self.screened_unread(&self.account_id, view)))
                            .filter(|n| *n > 0)
                            .map(|n| n.to_string()),
                    )
                }
                View::Starred => (crate::flags::icon("star"), None),
                View::Important => ("pulse", None),
                View::Snoozed => ("clock", fake("3")),
                View::Reminders => ("bell", fake("2")),
                View::Scheduled => (
                    "clock-arrow-up",
                    crate::scheduled_box::count(self.waiting(false).len()),
                ),
                View::Drafts => ("draft", if demo { fake("1") } else { drafts.clone() }),
                View::Sent => ("send", None),
                // Done is done: nothing there waits for you, so no count.
                View::Done => ("done", None),
                View::Files => ("clip", None),
                View::AllMail => ("archive", None),
                // Its unread: a real message caught there is seen.
                View::Spam => ("ban", unread_in("SPAM")),
                View::Trash => ("trash", None),
                _ => ("inbox", None),
            }
        };
        let look = |view: View| -> (&'static str, Option<String>) {
            // Every account's: summed over the accounts (Done has none).
            if view.base() == View::Screener {
                let waiting = self.new_sender_count();
                return ("hat-glasses", (waiting > 0).then(|| waiting.to_string()));
            }
            if view.base() == View::Scheduled {
                return (
                    "clock-arrow-up",
                    crate::scheduled_box::count(self.waiting_listed(view.is_every()).len()),
                );
            }
            if view.is_every() && !matches!(view.base(), View::Done | View::Files) {
                let (icon_name, _) = look_own(view.base());
                return (icon_name, self.every_count(view));
            }
            look_own(view.base())
        };
        // The Subscriptions page's, among the mailboxes.
        let subscriptions_row = || {
            let (title, open) = (t!("subscriptions-title"), bar.subscriptions_open);
            let look: crate::glide::Look = {
                let (dark, title) = (t.dark, title.clone());
                std::rc::Rc::new(move || {
                    nav(&Theme::of(dark), "news", &title, None, open, None).into_any_element()
                })
            };
            let row = nav(t, "news", &title, None, open, None)
                .id("sidebar-subscriptions")
                .debug_selector(|| "sidebar-subscriptions".into())
                .map(|d| tree_item(d, title, level("mailbox"), open, None))
                .map(|d| self.keyed_row(d, &cursor, &SidebarRow::Subscriptions))
                .press(t)
                .when(bar.is_hidden(Listed::Subscriptions), |d| d.opacity(0.5))
                .on_click(cx.listener(|this, _, _, cx| this.show_subscriptions(cx)))
                .map(|d| self.menu_row(d, Listed::Subscriptions, &cursor, cx));
            let row = draggable(
                row,
                DraggedView {
                    section: "mailbox",
                    row: Listed::Subscriptions,
                    name: None,
                    look,
                    dark: t.dark,
                },
                // As the mailboxes around it.
                holds != Some("mailbox"),
                None,
                None,
                None,
                t.hover,
                cx,
            );
            let row = self
                .cursor_on(row, t, &cursor, SidebarRow::Subscriptions, open, NAV_RADIUS)
                .into_any_element();
            // A number of its own among the folding rows: `row_key`'s is too large to add to.
            self.fold_row("mailbox", open, 931, row)
        };
        let section_rows = |key: &'static str| -> Vec<AnyElement> {
            let mut rows = Vec::new();
            for row in bar.listed(key) {
                let Listed::Mailbox(view) = row else {
                    rows.extend(subscriptions_row());
                    continue;
                };
                let (icon_name, count) = look(view);
                rows.extend(mailbox(view, icon_name, count));
                // The labels inside the inbox, under it.
                if view == View::Inbox && holds == Some(key) {
                    rows.extend(inbox_lines.iter().cloned().filter_map(|line| {
                        self.label_in_view(t, line, false, say_folder, &cursor, key, level(key), cx)
                    }));
                }
            }
            rows
        };
        // "2 hidden": shows the section's hidden mailboxes for now, or hides them again.
        let hidden_row = |key: &'static str, cx: &Context<Self>| -> Option<AnyElement> {
            let count = bar.hidden_rows(key).len();
            // Settings › Appearance › Sidebar can leave it out.
            if count == 0 || !self.section_open(key) || !self.sidebar_prefs.hidden_row {
                return None;
            }
            let showing = self.revealing.contains(&key);
            Some(
                // Drawn as a mailbox row is, so it is the same size as those around it.
                nav(
                    t,
                    "eye",
                    &if showing {
                        t!("sidebar-hide-again").to_string()
                    } else {
                        t!("sidebar-hidden", n = count).to_string()
                    },
                    None,
                    false,
                    Some(if showing { t.text3 } else { t.text2 }),
                )
                .id(("sidebar-hidden", view_key_for_section(key)))
                // Its words, and whether the hidden mailboxes show for now.
                .role(gpui::Role::Button)
                .aria_label(if showing {
                    t!("sidebar-hide-again")
                } else {
                    t!("sidebar-hidden", n = count)
                })
                .aria_expanded(showing)
                // Right-click: show one of them again, or them all, or Settings.
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                        this.menu_at =
                            (from_screen(event.position.x), from_screen(event.position.y));
                        this.menu_dismissed = None;
                        this.toggle_menu(Menu::Hidden(key), window, cx);
                    }),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.revealing.contains(&key) {
                        this.revealing.retain(|s| *s != key);
                    } else {
                        this.revealing.push(key);
                    }
                    cx.notify();
                }))
                .into_any_element(),
            )
        };
        let split_rows = section_rows("split");
        // Reply later, first among the mailboxes while anything is on the pile.
        let later_row = bar.later.then(|| {
            let (title, open) = (t!("reply-later-title"), bar.later_open);
            let waiting = self.later_count();
            let count = (waiting > 0).then(|| waiting.to_string());
            let said = count_said(count.as_deref(), false);
            let row = nav(t, "reply", &title, count, open, None)
                .id("sidebar-reply-later")
                .debug_selector(|| "sidebar-reply-later".into())
                .map(|d| tree_item(d, title, level("mailbox"), open, said))
                .map(|d| self.keyed_row(d, &cursor, &SidebarRow::ReplyLater))
                .press(t)
                .on_click(cx.listener(|this, _, _, cx| this.open_later(cx)));
            let row = self
                .cursor_on(row, t, &cursor, SidebarRow::ReplyLater, open, NAV_RADIUS)
                .into_any_element();
            self.fold_row("mailbox", open, 932, row)
        });
        let mailbox_rows: Vec<AnyElement> = (later_row.flatten().into_iter())
            .chain(section_rows("mailbox"))
            .collect();
        let split_hidden = hidden_row("split", cx);
        let mailbox_hidden = hidden_row("mailbox", cx);

        // The sample mail's own rows (screenshots), as a mailbox's are drawn and named.
        let demo_row = |id: usize,
                        section: &'static str,
                        glyph: &str,
                        name: SharedString,
                        count: Option<String>,
                        tint: Option<Hsla>| {
            let said = count_said(count.as_deref(), true);
            let row = nav(t, glyph, &name, count, false, tint)
                .id(("demo-row", id))
                .map(|d| tree_item(d, name.clone(), level(section), false, said));
            self.fold_row(section, false, id, row.into_any_element())
        };

        // For a screen reader, the rows under the search field are a tree: each section's
        // title at the top, folding its rows (a level in) away, labels nested in theirs.
        let tree = div()
            .id("sidebar-tree")
            .role(gpui::Role::Tree)
            .aria_label(t!("sidebar-tree-a11y"))
            .accessibility_id("sidebar-tree")
            .flex()
            .flex_col()
            .flex_none()
            .when(many, |d| {
                d.child(
                    nav(
                        t,
                        "inbox",
                        &t!("sidebar-all-inboxes"),
                        Some(all_unread).filter(|n| *n > 0).map(|n| n.to_string()),
                        every_shown,
                        None,
                    )
                    .when(all_unread > 0, bold)
                    .mt(dp(SEARCH_GAP))
                    .id("all-inboxes")
                    .map(|d| {
                        let said = (all_unread > 0)
                            .then(|| t!("system-taskbar-unread", n = all_unread as u64));
                        tree_item(d, t!("sidebar-all-inboxes"), 1, every_shown, said)
                    })
                    .map(|d| self.keyed_row(d, &cursor, &SidebarRow::AllInboxes))
                    .press(t)
                    // Conversations dropped here go back to their inboxes.
                    .drag_over::<DraggedThreads>({
                        let hover = t.hover;
                        move |style, dragged, _, _| {
                            if dragged.drafts {
                                style
                            } else {
                                style.bg(hover)
                            }
                        }
                    })
                    .on_drop(cx.listener(|this, dragged: &DraggedThreads, window, cx| {
                        crate::glide::landed();
                        this.drop_threads(dragged, View::ALL_INBOXES, None, window, cx);
                    }))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.select_mailbox(View::ALL_INBOXES, cx)),
                    )
                    .map(|row| {
                        self.cursor_on(
                            row,
                            t,
                            &cursor,
                            SidebarRow::AllInboxes,
                            every_shown,
                            NAV_RADIUS,
                        )
                    }),
                )
                .children(accounts_toggle)
                .children(account_rows)
            })
            .when(split_titled, |d| d.child(split_toggle))
            .children(split_rows)
            .when(demo, |d| {
                d.children(demo_row(
                    910,
                    "split",
                    "users",
                    t!("sidebar-demo-team"),
                    fake("4"),
                    None,
                ))
                .children(demo_row(
                    911,
                    "split",
                    "calendar",
                    t!("sidebar-demo-calendar"),
                    fake("2"),
                    None,
                ))
                .children(demo_row(
                    912,
                    "split",
                    "mails",
                    t!("sidebar-demo-newsletters"),
                    fake("31"),
                    None,
                ))
                .children(demo_row(
                    913,
                    "split",
                    "zap",
                    t!("sidebar-demo-other"),
                    fake("23"),
                    None,
                ))
            })
            .children(split_hidden)
            // The first smart mailbox is made here; then they have a section, with its own +.
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(mailbox_toggle.flex_1())
                    .when(bar.smart.is_empty(), |d| {
                        d.child(new_smart("new-smart-first", cx))
                    }),
            )
            .children(mailbox_rows)
            .children(mailbox_hidden)
            .when(!bar.smart.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .child(smart_toggle.flex_1())
                        .child(new_smart("new-smart-sidebar", cx)),
                )
            })
            .children(smart_rows)
            .children(of_accounts)
            .when(!bar.every, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .child(labels_toggle.flex_1())
                        .when(!demo && self.connection.is_some(), |d| {
                            d.child(self.new_label_button(
                                t,
                                "new-label-sidebar",
                                if say_folder {
                                    t!("sidebar-new-folder")
                                } else {
                                    t!("sidebar-new-label")
                                },
                                |this, cx| {
                                    this.open_label_sheet(LabelSheet::New { apply: false }, cx)
                                },
                                cx,
                            ))
                        }),
                )
            })
            .when(demo, |d| {
                d.children(demo_row(
                    920,
                    "labels",
                    "tag",
                    t!("sidebar-demo-product"),
                    None,
                    Some(t.tints[0]),
                ))
                .children(demo_row(
                    921,
                    "labels",
                    "tag",
                    t!("sidebar-demo-design"),
                    None,
                    Some(t.tints[1]),
                ))
                .children(demo_row(
                    922,
                    "labels",
                    "tag",
                    t!("sidebar-demo-finance"),
                    None,
                    Some(t.tints[2]),
                ))
                .children(demo_row(
                    923,
                    "labels",
                    "tag",
                    t!("sidebar-demo-travel"),
                    None,
                    Some(t.tints[3]),
                ))
            })
            .when(!demo, |d| {
                // In the order dragged (each account its own).
                // As a tree: nested labels under theirs, in their colour, folding away.
                // Those inside the inbox are under the Inbox row; with none to be under,
                // they come first, under a row of the inbox's own that folds them.
                // One dragged past them can go inside them too, so they do not make room for it:
                // a line, or the row lit, says where it goes (`drag_labels`).
                d.children(own_head)
                    .children(label_lines.into_iter().filter_map(|line| {
                        self.label_in_view(t, line, false, say_folder, &cursor, "labels", 2, cx)
                    }))
            })
            // Proton Mail Bridge's labels: a section of their own, under its folders.
            .when_some(tags_toggle, |d, toggle| {
                let flat = tag_lines.iter().all(|(row, ..)| row.label.depth == 0);
                d.child(div().flex().items_center().child(toggle.flex_1()).when(
                    self.connection.is_some(),
                    |d| {
                        d.child(if proton {
                            self.new_label_button(
                                t,
                                "new-proton-label-sidebar",
                                t!("sidebar-new-label"),
                                |this, cx| {
                                    let labels = keyboard::Proton::Labels.holder().to_string();
                                    this.open_label_sheet_in(
                                        LabelSheet::New { apply: false },
                                        Some(labels),
                                        cx,
                                    )
                                },
                                cx,
                            )
                        } else {
                            self.new_label_button(
                                t,
                                "new-tag-sidebar",
                                t!("sidebar-new-tag"),
                                Self::open_new_tag,
                                cx,
                            )
                        })
                    },
                ))
                .children(tag_lines.into_iter().filter_map(|line| {
                    self.label_in_view(t, line, flat, false, &cursor, "tags", 2, cx)
                }))
            })
            // The shared mailboxes: each one's row, then its folders.
            .when_some(shared_toggle, |d, toggle| {
                d.child(toggle)
                    .children(shared.into_iter().enumerate().flat_map(|(at, group)| {
                        let head = self.shared_head(t, at, &group, cx);
                        let folders = self.label_lines(group.rows).into_iter().filter_map(|line| {
                            self.label_in_view(t, line, false, true, &cursor, "shared", 2, cx)
                        });
                        head.into_iter().chain(folders).collect::<Vec<_>>()
                    }))
            });

        let scrolled = div()
            .id("sidebar")
            .track_scroll(&self.sidebar_scroll)
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            // With several accounts it can be taller than the window: it scrolls.
            .overflow_y_scroll()
            .px(dp(SIDEBAR_INSET))
            .pb(dp(SIDEBAR_END))
            .child(
                div()
                    .h(dp(search_clear()))
                    .flex_none()
                    .on_mouse_down(MouseButton::Left, drag_or_zoom),
            )
            .child(self.search_field(t, cursor.as_ref(), cx))
            .child(tree)
            .child(div().flex_1());

        let titles = bar
            .titles()
            .into_iter()
            .map(|key| {
                let title = match key {
                    "accounts" => t!("sidebar-section-accounts"),
                    "split" => t!("sidebar-section-split"),
                    "labels" if say_folder => t!("sidebar-section-folders"),
                    "tags" if !proton => t!("sidebar-section-tags"),
                    "labels" | "tags" => t!("sidebar-section-labels"),
                    "shared" => t!("sidebar-section-shared"),
                    "smart" => t!("sidebar-section-smart"),
                    _ => (self.settings.space_accounts())
                        .find(|a| keyboard::account_section(&a.id) == key)
                        .map_or(t!("sidebar-section-mailbox"), |account| {
                            self.account_labels_name(account, cx)
                        }),
                };
                (key, title)
            })
            .collect();
        let page = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            // An empty Space: what to do instead of another Space's mailboxes.
            .map(|d| {
                if self.in_empty_space() {
                    d.child(self.empty_space_view(t))
                } else {
                    d.child(self.docked(t, scrolled, titles, cx))
                }
            })
            .child(crate::scrollbars::bar(t, &self.sidebar_scroll))
            .into_any_element();
        (page, cursor)
    }

    /// The sidebar: its top (room for the window's controls), its rows (`sidebar_page`, with
    /// the Spaces' pages beside them while a swipe moves them), the Space switcher and the
    /// footer.
    pub(super) fn sidebar(
        &self,
        t: &Theme,
        floating: bool,
        pager: Option<space_swipe::PagerFrame>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (page, cursor) = self.sidebar_page(t, cx);
        // By its Space, so it keeps its state when a swipe starts or ends around it.
        let shown = if self.spaces_shown() {
            space_swipe::page_id(self.settings.active_space_id())
        } else {
            0
        };
        let page = div()
            .id(("space-page", shown))
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .child(page)
            .into_any_element();
        let page = match pager {
            Some(frame) => frame.compose(page, self.side_w()),
            None => page,
        };
        // With Spaces: a swipe across the rows pages them, heard before they scroll.
        let swipes = self.spaces_shown().then(|| {
            let nimbra = cx.entity().downgrade();
            gpui::canvas(
                |bounds, _, _| bounds,
                move |_, bounds, window, _| {
                    let nimbra = nimbra.clone();
                    window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, _, cx| {
                        if phase != gpui::DispatchPhase::Capture
                            || !bounds.contains(&event.position)
                        {
                            return;
                        }
                        let taken = nimbra
                            .update(cx, |this, cx| this.space_scroll(event, cx))
                            .unwrap_or(false);
                        if taken {
                            cx.stop_propagation();
                        }
                    });
                },
            )
            .absolute()
            .size_full()
        });
        let page = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .child(page)
            .children(swipes);
        let tinted = self.sidebar_tinted(t);
        let t = &tinted;
        let demo = self.is_demo();

        // A new version, downloaded and checked: one click restarts into it. On Linux, one
        // the system can install: one click installs it.
        let ready = self.update_ready.is_some();
        let update = self
            .update_ready
            .clone()
            .or_else(|| self.update_available.clone())
            .map(|version| {
                let hover = t.selected;
                let action = if ready {
                    t!("sidebar-update-restart")
                } else {
                    t!("sidebar-update-install")
                };
                let message = if ready {
                    t!("sidebar-update-ready", version = &version).to_string()
                } else {
                    t!("sidebar-update-available", version = &version).to_string()
                };
                // The sidebar less the footer's and the card's padding and border, the dot,
                // the gaps and the action.
                let room = self.side_w()
                    - 2. * 12.
                    - 2.
                    - 2. * 10.
                    - 7.
                    - 2. * 8.
                    - text_width_in(&action, 12.5, crate::theme::SANS, FontWeight::SEMIBOLD, cx)
                    - 1.;
                div()
                    .id("update-ready")
                    // Its button's word, and the version it is about.
                    .role(gpui::Role::Button)
                    .aria_label(action.clone())
                    .aria_description(message.clone())
                    .flex()
                    .items_center()
                    .gap(dp(8.))
                    .mb(dp(6.))
                    .px(dp(10.))
                    .py(dp(7.))
                    .rounded(dp(10.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .tooltip(tip(
                        t.dark,
                        if ready {
                            t!("sidebar-update-restart-detail")
                        } else {
                            t!("sidebar-update-install-detail")
                        },
                        "",
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if ready {
                            this.restart_to_update(cx)
                        } else {
                            this.install_update(cx)
                        }
                    }))
                    .child(div().size(dp(7.)).rounded_full().bg(t.mint))
                    .child(
                        div().flex_1().min_w(dp(0.)).child(
                            // Said when it comes, and when it turns from available to ready.
                            one_line(meta(fit_at(&message, room, 12., cx), t.text2))
                                .id("update-status")
                                .role(gpui::Role::Status)
                                .aria_label(message.clone())
                                .aria_live(gpui::Live::Polite),
                        ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(dp(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text)
                            .child(action),
                    )
            });
        // Mail coming down in the background (`downloading`): how far, and one click opens
        // Settings › Privacy & Security, on the account's page when it is one account's. Not
        // beside the card of a new account's first download.
        // Once done it says so a moment, then folds away.
        let downloading = match self.downloading() {
            Some(d) => Some((
                d.fraction.map(|f| self.bar(None, f)),
                d.only,
                false,
                d.conversations,
            )),
            // Done since the last tick too, so the note never blinks out before it says so.
            None if self.downloaded.is_some() || self.fills_just_done() => {
                Some((Some((1., 1.)), None, true, 0))
            }
            None => None,
        }
        .filter(|_| self.first_sync.is_none())
        .map(|(bar, only, done, conversations)| {
            let hover = t.hover;
            // Why it waits, and when it goes on, under the bar.
            let paused = self.fills_paused().filter(|_| !done);
            let waits = paused.is_some();
            let note = div()
                .id("downloading-mail")
                // What it is doing, and how far (the bar says it too) or why it waits.
                .role(gpui::Role::Button)
                .aria_label(if done {
                    t!("sidebar-downloaded")
                } else if bar.is_none() {
                    t!("sidebar-counting")
                } else {
                    t!("sidebar-downloading")
                })
                .when_some(paused.clone(), |d, paused| d.aria_description(paused))
                .flex()
                .flex_col()
                .justify_center()
                .gap(dp(5.))
                .map(|d| match paused {
                    Some(_) => d.py(dp(8.)),
                    None => d.h(dp(DOWNLOADING_H)),
                })
                .px(dp(10.))
                .rounded(dp(10.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .tooltip(tip(t.dark, t!("sidebar-downloading-tip"), ""))
                // One account's: its page in Accounts; several: Privacy, for all of them.
                .on_click(cx.listener(move |this, _, _, cx| match only.clone() {
                    Some(account) => this.open_account_page(account, cx),
                    None => this.open_settings_on(Some(settings_window::Tab::Privacy), None, cx),
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(dp(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .flex()
                                .items_center()
                                .gap(dp(6.))
                                .child(download_icon(t, done, paused.is_some(), 13.))
                                .child({
                                    let said = if done {
                                        t!("sidebar-downloaded")
                                    } else if bar.is_none() {
                                        // Its conversations still being listed: no total yet.
                                        t!("sidebar-counting")
                                    } else {
                                        t!("sidebar-downloading")
                                    };
                                    // Said as it changes (counting, downloading, done).
                                    one_line(meta(said.clone(), t.text2))
                                        .id("downloading-status")
                                        .role(gpui::Role::Status)
                                        .aria_label(said)
                                        .aria_live(gpui::Live::Polite)
                                }),
                        )
                        .when(!done, |d| {
                            // How far, once there is a total; before, while the
                            // conversations are still being listed (which can take long
                            // under a rate limit), how many are kept so far, so it moves: the
                            // number alone, which fits beside the title.
                            let said = match bar {
                                Some((_, to)) => Some(
                                    t!("sidebar-downloading-percent", percent = (to * 100.) as u32)
                                        .to_string(),
                                ),
                                None if conversations > 0 => {
                                    Some(crate::i18n::number(conversations).to_string())
                                }
                                None => None,
                            };
                            d.child(
                                div()
                                    .flex_none()
                                    .children(said.map(|said| one_line(meta(said, t.text3)))),
                            )
                        }),
                )
                // With no total yet the bar goes back and forth, and there is none while that
                // would be wrong (it waits) or unwanted (Reduce motion): an empty track
                // looks stuck.
                .children(match bar {
                    Some(bar) => Some(crate::ui::progress_bar(t, "downloading-bar", bar, 3.)),
                    None if waits || crate::system::reduces_motion() => None,
                    None => Some(crate::ui::busy_bar(t, "counting-bar", 3.)),
                })
                .children(paused.map(|paused| meta(paused, t.text3)));
            let shown = div().pb(dp(6.)).child(note).into_any_element();
            match self.downloaded {
                Some(true) if done => {
                    folding_row(shown, ("downloaded", 0), false, DOWNLOADING_H + 6.)
                }
                _ => shown,
            }
        });
        // The first run after an update: one click reads what is new, or the X dismisses it.
        let updated = self.just_updated.clone().map(|version| {
            let (hover, close_hover) = (t.selected, t.hover);
            // The sidebar less the footer's and the card's padding and border, the dot, the
            // gaps and the X.
            let room = self.side_w() - 2. * 12. - 2. - 10. - 9. - 7. - 2. * 8. - 22. - 1.;
            let changelog = fit_by(&t!("sidebar-read-changelog"), room, |s| {
                text_width_in(s, 12.5, crate::theme::SANS, FontWeight::SEMIBOLD, cx)
            });
            div()
                .id("just-updated")
                .role(gpui::Role::Button)
                .aria_label(t!("sidebar-read-changelog"))
                .aria_description(t!("sidebar-just-updated", version = &version))
                .flex()
                .items_center()
                .gap(dp(8.))
                .mb(dp(6.))
                .pl(dp(10.))
                // The X lines up with the Settings row's gear below (centred 21pt in).
                .pr(dp(9.))
                .py(dp(7.))
                .rounded(dp(10.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .tooltip(tip(t.dark, t!("sidebar-open-release-notes"), ""))
                .on_click(cx.listener(|this, _, _, cx| this.read_release_notes(cx)))
                .child(div().flex_none().size(dp(7.)).rounded_full().bg(t.violet))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .child(one_line(meta(
                            fit_at(
                                &t!("sidebar-just-updated", version = &version),
                                room,
                                12.,
                                cx,
                            ),
                            t.text2,
                        )))
                        .child(one_line(
                            div()
                                .text_size(dp(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text)
                                .child(changelog),
                        )),
                )
                .child(
                    div()
                        .id("just-updated-dismiss")
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(dp(22.))
                        .rounded(dp(6.))
                        .hover(move |s| s.bg(close_hover))
                        .press(t)
                        .child(icon("x", 13., t.text3))
                        .role(gpui::Role::Button)
                        .labelled_tip(t.dark, t!("sidebar-dismiss"), "")
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.dismiss_release_notes(cx);
                        })),
                )
        });
        // Settings stays at the bottom, whatever is scrolled above it.
        // Under All inboxes (or another of every account's mailboxes) the row stands for
        // them all: the app's icon, and how many.
        let every = self.every_mode();
        // No account yet: the app's icon, and Add account under Settings.
        let none = !demo && self.settings.accounts.is_empty();
        // The shown account's address from the accounts, so the row changes as soon as
        // another account is picked (its saved mail, with the address, comes a moment later).
        let shown = self
            .settings
            .accounts
            .iter()
            .find(|a| a.id == self.account_id);
        let shown_email: String = shown
            .map(|a| a.email.clone())
            .unwrap_or_else(|| self.account.to_string());
        let shown_initial: String = shown
            .map(crate::data::account_initials)
            .unwrap_or_else(|| self.me_initials.to_string());
        // Room for the address: the sidebar, less the footer's and the row's padding (12 and
        // 6 a side), the avatar (28), the two gaps (10) and the gear (30).
        let text_w = (self.side_w() - 2. * SIDEBAR_INSET - 2. * 6. - 28. - 2. * 10. - 30.).max(24.);
        let footer = div()
            .relative()
            .flex_none()
            .px(dp(SIDEBAR_INSET))
            .py(dp(8.))
            .border_t_1()
            .border_color(t.border_strong)
            .children(update)
            .children(updated)
            .children(downloading)
            // The whole row opens Settings: the profile, its name and the gear. Light and
            // dark live in Settings › Appearance (and ⌘⇧L), not here.
            .child({
                let hover = t.hover;
                self.cursor_on(
                    div().id("account"),
                    t,
                    &cursor,
                    SidebarRow::Settings,
                    false,
                    10.,
                )
                .flex()
                .items_center()
                .gap(dp(10.))
                .p(dp(6.))
                .rounded(dp(10.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .press(t)
                // Settings, and its second line: the account shown, or how many.
                .role(gpui::Role::Button)
                .accessibility_id("settings")
                .aria_description(self.footer_line(every, &shown_email))
                .map(|d| self.keyed_row(d, &cursor, &SidebarRow::Settings))
                .labelled_tip(
                    t.dark,
                    t!("sidebar-settings"),
                    crate::shortcuts::label("settings"),
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_shown_account_settings(cx)))
                // The footer's height for a docked reply's footer to meet it in one line
                // (`compose_view`): this row's, the footer's padding (8 a side) and the 1 pt
                // line on top. Never an update notice above it, which comes and goes: the
                // reply's footer keeps its own height.
                .relative()
                .child({
                    let foot = self.sidebar_foot.clone();
                    gpui::canvas(
                        move |bounds, _, _| {
                            foot.set(crate::ui::from_screen(bounds.size.height) + 2. * 8. + 1.)
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full()
                })
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w(dp(0.))
                        .items_center()
                        .gap(dp(10.))
                        .child({
                            // The account the sidebar shows; under every account's mailboxes, a
                            // mark for them all (and with no account yet, the app's).
                            if every || none {
                                // In the round frame the profile pictures have.
                                me_avatar(
                                    Some(if t.dark {
                                        &*EVERY_ICON_DARK
                                    } else {
                                        &*EVERY_ICON
                                    }),
                                    "",
                                    28.,
                                )
                            } else {
                                // As the account's row draws it: its picture, else its initial.
                                match self.photos.get(&self.account_id) {
                                    None if shown_email.is_empty() => {
                                        me_avatar(None, &shown_initial, 28.)
                                    }
                                    photo => super::menus::account_face(
                                        &shown_initial,
                                        &shown_email,
                                        photo,
                                        28.,
                                    ),
                                }
                            }
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .child(t!("sidebar-settings")),
                                )
                                // One line: an address too long for the sidebar ends in "…",
                                // measured as the update row's text is.
                                .child(one_line(meta(
                                    fit_at(&self.footer_line(every, &shown_email), text_w, 12., cx),
                                    t.text3,
                                ))),
                        ),
                )
                .child(
                    // Where the theme button was, the same size, so nothing moves.
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(dp(30.))
                        .child(icon("settings", 16., t.text3)),
                )
            });

        // On Windows the app draws the desktop picture itself, over the sidebar's colour.
        #[cfg(target_os = "windows")]
        let glass = {
            let inset = self.sidebar_place(0.).map_or(0., |place| place.inset);
            crate::wallpaper_windows::sidebar(inset, FLOAT_RADIUS * inset / FLOAT_INSET)
        };
        #[cfg(not(target_os = "windows"))]
        let glass = None::<gpui::Div>;

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(dp(self.side_w()))
            .h_full()
            // Floating, the panel around it has the colour and the outline. The border keeps
            // its 1pt, so that docking moves nothing inside.
            .border_r_1()
            .border_color(if floating {
                gpui::transparent_black()
            } else {
                t.border
            })
            .when(!floating, |d| d.bg(t.sidebar))
            .children(glass)
            // Its own text colour (custom colours can give the sidebar one).
            .text_color(t.text)
            // Space for the native traffic lights; dragging here moves the window.
            .child(
                div()
                    .h(dp(SIDEBAR_TOP))
                    .flex_none()
                    .on_mouse_down(MouseButton::Left, drag_or_zoom),
            )
            .child(page)
            // The switcher, between the rows and the footer: with Spaces, and
            // before there are any unless hidden (Home and +).
            .children(self.space_switcher(t, cx))
            .child(footer)
    }
}

/// The app's icon for the Settings row under All inboxes, flat, light or dark with the
/// theme: 56 pixels, for 28 pt on a Retina screen, shrunk smoothly ahead of time
/// (`sips -Z 56`) from the full-size flat icons. GPUI scales an image down without
/// smoothing, so a large icon drawn this small comes out jagged.
static EVERY_ICON: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon-56.png")));
static EVERY_ICON_DARK: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon-dark-56.png")));

/// `text` on one line that ends in an ellipsis when it doesn't fit. GPUI cuts text short
/// at its box's width only for a flex item that may shrink (`min_w(0)`): in a plain box,
/// or a flex column, the text is laid out whole and clipped with no ellipsis.
fn one_line(text: Div) -> Div {
    div()
        .flex()
        .min_w(dp(0.))
        .child(text.flex_1().min_w(dp(0.)).truncate())
}

/// How narrow and how wide the sidebar can be dragged. No narrower than its usual width:
/// the window controls beside the traffic lights end 8pt before that edge (the reload
/// button), and a narrower sidebar would cut them off.
pub(super) const SIDEBAR_MIN: f32 = 236.;
pub(super) const SIDEBAR_MAX: f32 = 380.;

pub(super) const NAV_RADIUS: f32 = 8.;

/// The sidebar's content's inset from its sides, docked or floating: the search field's
/// edges, the footer's, and the Space switcher's (its first item at rest, and its +).
pub(super) const SIDEBAR_INSET: f32 = 12.;

/// Between the search field and the first row under it.
pub(super) const SEARCH_GAP: f32 = 10.;

/// The top of the sidebar's row of window controls (points), with the sidebar `inset` from
/// the window's edges as it floats. On a Mac the row is centred on the traffic lights'
/// line (y = 25), which keeps its place whatever the zoom and the float. Elsewhere there
/// are no traffic lights, and it moves down with the floating panel: left where the
/// docked sidebar has it, the buttons sat on the panel's top edge and the sidebar
/// button's highlight showed past its round corner.
fn controls_top(inset: f32) -> f32 {
    let top = 25. / crate::ui::zoom() - 14.;
    if cfg!(target_os = "macos") {
        top
    } else {
        top + inset
    }
}

/// The sidebar's row of window controls. Nothing scrolls into it, so nothing shows through
/// the buttons or outside the floating panel's round corners.
pub(super) const SIDEBAR_TOP: f32 = 40.;

/// The room past the first (or last) thing scrolled within which the sidebar's fades go.
pub(super) const SIDEBAR_CLEAR: f32 = 12.;

/// The room around a section's title inside its keyboard ring (across, up and down).
const TITLE_PAD: (f32, f32) = (6., 3.);

/// The ring's corners around a section's title.
const TITLE_RADIUS: f32 = 6.;

/// The room under the sidebar's last row with the sidebar scrolled to its end.
pub(super) const SIDEBAR_END: f32 = 10.;

/// The room from `SIDEBAR_TOP` to the search field: its top edge is on the line under the
/// toolbars to its right (whose height does not zoom, while the sidebar does).
pub(super) fn search_clear() -> f32 {
    (crate::ui::top_bar() - 1. / crate::ui::zoom() - SIDEBAR_TOP).max(0.)
}

/// Below that row, where what scrolls up fades out.
pub(super) const SIDEBAR_FADE: f32 = 28.;

/// The gap around the sidebar while it floats over the content.
pub(super) const FLOAT_INSET: f32 = 6.;

/// Its corners then.
pub(super) const FLOAT_RADIUS: f32 = 18.;

/// Where the sidebar is drawn: its left edge, and its gap from the window's top and bottom
/// (none when docked).
#[derive(Clone, Copy)]
pub(super) struct SidebarPlace {
    pub(super) x: f32,
    pub(super) inset: f32,
}

/// How long the sidebar and the message list take to slide open or shut.
pub(super) const PANEL_SLIDE_SECONDS: f32 = 0.3;

/// The curve of those slides: a symmetric ease-in-out (cubic). It starts gently, so the
/// first frame after a click is not already halfway, and settles softly.
pub(super) fn panel_ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}

/// The label rows the sidebar last drew (`Nimbra::see_labels`): by their keys (a label's
/// id, or its name under every account's mailboxes), for the Space and account shown
/// (`scope`), and those that came in since, with when and their animation's number.
#[derive(Default)]
pub(super) struct LabelsSeen {
    scope: String,
    rows: HashSet<String>,
    arriving: HashMap<String, (std::time::Instant, usize)>,
    count: usize,
}

impl LabelsSeen {
    /// Labels are renamed, and may have new ids: none of the rows drawn next has come in.
    pub(super) fn renamed(&mut self) {
        self.rows.clear();
    }
}

/// The height of a sidebar row (folding animates rows to and from it).
pub(super) const NAV_ROW: f32 = 30.;

/// How long a sidebar section, or a label's labels, take to fold or unfold: as long as a
/// message in a thread (`reading::FOLD_TIME`), so every fold moves alike.
pub(super) const FOLD: Duration = Duration::from_millis((super::reading::FOLD_TIME * 1000.) as u64);

/// The sidebar scrolling under something held near its top or bottom edge.
#[derive(Clone, Copy)]
pub(super) struct EdgeScroll {
    /// When it last moved.
    at: std::time::Instant,
    /// Whether what is held is one of the sidebar's own rows.
    own: bool,
}

/// An account being dragged to another place in the sidebar's Accounts.
#[derive(Clone)]
pub(super) struct DraggedAccountRow {
    id: String,
    /// Its row, which its card is (`glide::lifted`).
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedAccountRow {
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

/// A label the sidebar draws (`Nimbra::label_lines`): its row, how it moves while it
/// folds or unfolds, its index, and its id (none under All inboxes).
type LabelLine = (LabelRow, Option<(bool, usize)>, usize, Option<String>);

/// A sidebar mailbox being dragged to another place in its section, and what follows the
/// pointer meanwhile: the row itself.
#[derive(Clone)]
pub(super) struct DraggedView {
    pub(super) section: &'static str,
    pub(super) row: Listed,
    /// A label's whole name as the drag began: a refresh in between can put another label
    /// at its place in the list, and a drop renames by place (`drag_labels`).
    pub(super) name: Option<String>,
    /// Its row, which its card is (`glide::lifted`).
    pub(super) look: crate::glide::Look,
    pub(super) dark: bool,
}

impl crate::glide::Card for DraggedView {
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

/// A sidebar row lifted off the sidebar, in the sidebar's type.
fn lifted_row(
    look: &crate::glide::Look,
    size: Option<gpui::Size<gpui::Pixels>>,
    lift: f32,
    dark: bool,
) -> AnyElement {
    let t = Theme::of(dark);
    let row = div()
        .font_family(crate::theme::SANS)
        .text_size(dp(13.))
        .text_color(t.text2)
        .child(look());
    crate::glide::lifted(row.into_any_element(), size, NAV_RADIUS, lift, &t)
}

/// An account's picture in the title of its labels under All inboxes.
const TITLE_FACE: f32 = 14.;

/// How the labels of an account look while conversations they do not take are dragged.
const REFUSES: f32 = 0.35;

/// What tells one of `every_labels` from the others: its account, and its id there.
pub(super) fn every_label_key(label: &nimbra_core::listing::NamedLabel) -> String {
    (label.ids.first()).map_or_else(String::new, |(account, id)| format!("{account}\n{id}"))
}

/// Whether `label` is the one kept as `key` (`every_label_key`), or by its name alone, as
/// kept before each account's were listed apart.
pub(super) fn is_every_label(label: &nimbra_core::listing::NamedLabel, key: &str) -> bool {
    every_label_key(label) == key || label.name.eq_ignore_ascii_case(key)
}

/// The list a label drawn in `section` moves in (`glide::slot`): Proton Mail Bridge's labels
/// move among themselves, the rest among theirs. A shared mailbox's folders keep its order.
fn label_list(section: &'static str) -> &'static str {
    match section {
        "tags" | "shared" => section,
        // An account's under All inboxes: among its own.
        _ if keyboard::lists_labels(section) => section,
        _ => "labels",
    }
}

/// A sidebar row that can be dragged onto another of its section to take its place (a
/// click still opens it: a drag starts only once the pointer moves). With `slides`, the
/// section's rows make room for it as it is dragged past them (`glide::slot`). A shared
/// mailbox's folders (section "shared") keep its order: they are not dragged, only dropped
/// on, by conversations of that mailbox (`shared`, `drag_threads::accepts`). With `nests`, a
/// label, where another goes depends on where it is let go on the row (`drag_labels`):
/// whether its own labels show under it, and where the row is. A label under All inboxes
/// (`account`, whose it is) takes conversations of its own account only.
#[allow(clippy::too_many_arguments)]
fn draggable(
    row: Stateful<Div>,
    dragged: DraggedView,
    slides: bool,
    nests: Option<(
        bool,
        std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,
    )>,
    shared: Option<String>,
    account: Option<String>,
    hover: Hsla,
    cx: &Context<Nimbra>,
) -> Stateful<Div> {
    let (section, onto) = (dragged.section, dragged.row);
    let key = row_key(onto) as u64;
    let row = crate::glide::slot::<DraggedView>(section, key, row).rounded(dp(NAV_RADIUS));
    let row = if section == "shared" {
        row
    } else {
        row.on_drag(dragged, move |dragged, grab, window, cx| {
            crate::glide::start_in(section, key, slides, dragged, grab, window, cx)
        })
    };
    row.can_drop(move |value, _, _| {
        value
            .downcast_ref::<DraggedView>()
            .is_some_and(|d| d.section == section)
            || (value.downcast_ref::<DraggedThreads>())
                .zip(onto.view())
                .is_some_and(|(d, onto)| {
                    drag_threads::accepts(onto, shared.as_deref(), d.shared.as_deref())
                        && account.as_deref().is_none_or(|account| d.all_of(account))
                        && (!d.drafts || drag_threads::takes_drafts(onto))
                })
    })
    // Without room made for it, the row it would take the place of shows.
    .when(!slides && nests.is_none(), |d| {
        d.drag_over::<DraggedView>(move |style, _, _, _| style.bg(hover))
    })
    .drag_over::<DraggedThreads>(move |style, _, _, _| style.bg(hover))
    .on_drop(cx.listener(move |this, dragged: &DraggedView, window, cx| {
        let (Some((open, place)), Some(onto)) = (&nests, onto.view()) else {
            crate::glide::landed();
            this.move_in_sidebar(section, dragged.row, onto, cx);
            return;
        };
        let at = (window.mouse_position().y, place.get());
        if this.drop_label(dragged, onto, *open, at, cx) {
            crate::glide::landed();
        }
    }))
    .on_drop(
        cx.listener(move |this, dragged: &DraggedThreads, window, cx| {
            let Some(onto) = onto.view() else {
                return;
            };
            crate::glide::landed();
            this.drop_threads(dragged, onto, None, window, cx);
        }),
    )
}

/// A stable number per row, for its ids: a mailbox's own (`view_key`), or the Subscriptions
/// page's, which no mailbox or label can have.
fn row_key(row: Listed) -> usize {
    row.view().map_or(usize::MAX, view_key)
}

pub(super) fn view_key_for_section(key: &str) -> usize {
    match key {
        "split" => 0,
        "mailbox" => 1,
        "labels" => 2,
        // Proton Mail Bridge's labels, under its folders.
        "tags" => 4,
        // The shared mailboxes, after both.
        "shared" => 5,
        "smart" => 6,
        // Its own: shared with Labels, a click on either title went astray.
        "accounts" => 3,
        // An account's labels, under All inboxes.
        _ => crate::glide::key_of(key) as usize,
    }
}

pub(super) fn nav(
    t: &Theme,
    name: &str,
    label: &str,
    count: Option<String>,
    selected: bool,
    tint: Option<Hsla>,
) -> Div {
    nav_in(t, name, label, count, selected, tint, 0., None)
}

/// A row `height` tall folding away (`open` false) or back: growing to or shrinking from
/// nothing as it fades.
pub(super) fn folding_row(
    row: AnyElement,
    id: (&'static str, usize),
    open: bool,
    height: f32,
) -> AnyElement {
    div()
        .flex_none()
        .overflow_hidden()
        .child(row)
        .with_animation(id, Animation::new(FOLD), move |d, delta| {
            // Eased as a message folds in a thread: the same both ways.
            let eased = super::reading::ease_in_out(delta);
            let shown = if open { eased } else { 1. - eased };
            // The text fades well before the row gets thin, so no slivers show.
            d.h(dp(height * shown)).opacity(shown.powi(3))
        })
        .into_any_element()
}

/// The ground behind a folding section's heading, fading as its rows do (`folding_row`)
/// while they fold (`moving`, the fold's id).
pub(super) fn folding_ground(
    ground: Div,
    moving: Option<(&'static str, usize)>,
    open: bool,
) -> AnyElement {
    match moving {
        Some(id) => ground
            .with_animation(id, Animation::new(FOLD), move |d, delta| {
                let eased = super::reading::ease_in_out(delta);
                let shown = if open { eased } else { 1. - eased };
                d.opacity(shown.powi(3))
            })
            .into_any_element(),
        None => ground.into_any_element(),
    }
}

/// The arrow after a section's title or a label with labels inside: down when open,
/// pointing at the name when folded, turning between the two while its rows fold (`moving`,
/// the fold's id), as a message's arrow turns in a thread.
pub(super) fn fold_chevron(
    arrow: gpui::Svg,
    open: bool,
    moving: Option<(&'static str, usize)>,
) -> AnyElement {
    // A quarter turn back from down is right.
    let turned = |shown: f32| {
        gpui::Transformation::rotate(gpui::radians(-(1. - shown) * std::f32::consts::FRAC_PI_2))
    };
    match moving {
        Some(id) => arrow
            .with_animation(id, Animation::new(FOLD), move |arrow, delta| {
                let eased = super::reading::ease_in_out(delta);
                arrow.with_transformation(turned(if open { eased } else { 1. - eased }))
            })
            .into_any_element(),
        None => arrow
            .with_transformation(turned(if open { 1. } else { 0. }))
            .into_any_element(),
    }
}

/// The download note's height above the footer (`downloading`).
const DOWNLOADING_H: f32 = 40.;

/// The download's icon, in the sidebar and in Settings: turning while it downloads, paused
/// while it waits (`fills_paused`), a check once done.
pub(super) fn download_icon(t: &Theme, done: bool, paused: bool, size: f32) -> AnyElement {
    if done {
        icon("circle-check", size, t.violet).into_any_element()
    } else if paused {
        icon("circle-pause", size, t.text3).into_any_element()
    } else {
        crate::ui::spinning(
            icon("loader-circle", size, t.violet),
            Duration::from_millis(900),
        )
        .into_any_element()
    }
}

/// How far in a nested label's row starts, for each label it is under.
pub(super) const LABEL_INDENT: f32 = 16.;
/// The arrow after a label with labels under it, as after a section's title.
pub(super) const FOLD_ARROW: f32 = 11.;

/// As `nav`, `indent` further in (a nested label), with `after` just after its words (the
/// arrow that folds the labels under it).
#[allow(clippy::too_many_arguments)]
pub(super) fn nav_in(
    t: &Theme,
    name: &str,
    label: &str,
    count: Option<String>,
    selected: bool,
    tint: Option<Hsla>,
    indent: f32,
    after: Option<AnyElement>,
) -> Div {
    let hover = t.hover;
    div()
        .flex()
        .items_center()
        .gap(dp(10.))
        .pl(dp(10. + indent))
        .pr(dp(10.))
        .h(dp(NAV_ROW))
        .flex_none()
        .rounded(dp(NAV_RADIUS))
        .cursor_pointer()
        .when(selected, |d| {
            d.relative()
                .font_weight(FontWeight::MEDIUM)
                .child(active_pill(t))
        })
        .when(!selected, |d| d.hover(move |s| s.bg(hover)))
        .child(icon(
            name,
            16.,
            tint.unwrap_or(if selected { t.violet } else { t.text2 }),
        ))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .flex()
                .items_center()
                .gap(dp(4.))
                .text_color(if selected { t.text } else { t.text2 })
                // A long name (some languages' "All inboxes") ends in … within the row.
                .child(
                    div()
                        .min_w(dp(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(label.to_string()),
                )
                .children(after),
        )
        // The open one's icon and count in the accent, on its tint (the Figma kit's NavItem).
        .children(count.map(|n| mono(n, if selected { t.accent_text } else { t.text3 })))
}

/// The bell-off icon's size after a muted label's name (`muted_after`).
const MUTED_BELL: f32 = 13.;

/// What follows a label's name: its fold arrow (`after`), then a bell struck through while
/// its new mail never notifies (`Settings::muted_labels`).
fn muted_after(t: &Theme, after: Option<AnyElement>, muted: bool) -> Option<AnyElement> {
    if !muted {
        return after;
    }
    Some(
        div()
            .flex()
            .items_center()
            .gap(dp(4.))
            .children(after)
            .child(icon("bell-off", MUTED_BELL, t.text3))
            .into_any_element(),
    )
}

/// A sidebar row as a screen reader has it: an item of the sidebar's tree, named `name`
/// (whole, not cut to fit), `level` deep (1 for a section's title), selected while it is
/// open, and its count after it (`count_said`).
fn tree_item(
    row: Stateful<Div>,
    name: impl Into<SharedString>,
    level: usize,
    selected: bool,
    said: Option<SharedString>,
) -> Stateful<Div> {
    row.role(gpui::Role::TreeItem)
        .aria_label(name)
        .aria_level(level)
        .aria_selected(selected)
        .when_some(said, |d, said| d.aria_description(said))
}

/// What a row's count says to a screen reader: "3 unread" for unread mail, else the number
/// as it shows (Drafts' total, the messages waiting to be sent).
fn count_said(count: Option<&str>, unread: bool) -> Option<SharedString> {
    let count = count?;
    Some(match count.parse::<u64>() {
        Ok(n) if unread => t!("system-taskbar-unread", n = n),
        _ => SharedString::from(count.to_string()),
    })
}

/// A row that folds what is under it away and back (a section's title, a label with labels
/// inside): a screen reader's Expand or Collapse does it, as a click on its arrow does.
fn fold_actions<E: StatefulInteractiveElement>(
    el: E,
    open: bool,
    cx: &Context<Nimbra>,
    toggle: impl Fn(&mut Nimbra, &mut Context<Nimbra>) + 'static,
) -> E {
    let nimbra = cx.entity().downgrade();
    let action = if open {
        gpui::AccessibleAction::Collapse
    } else {
        gpui::AccessibleAction::Expand
    };
    el.on_a11y_action(action, move |_, _, cx| {
        nimbra.update(cx, |this, cx| toggle(this, cx)).ok();
    })
}

/// A row holding unread mail: its name in semibold, its count as it is.
fn bold(row: Div) -> Div {
    row.font_weight(FontWeight::SEMIBOLD)
}

/// Laid over a row: once `armed`, scrolls `handle` the least that shows the row whole,
/// `margins` (design points, top and bottom: `Nimbra::sidebar_margins`) in from its edges
/// where it can be, and all the way to an end rather than a sliver short of it
/// (`side_scroll::revealed_clear`).
pub(super) fn reveal(
    handle: gpui::ScrollHandle,
    armed: std::rc::Rc<std::cell::Cell<bool>>,
    margins: (f32, f32),
) -> gpui::Canvas<()> {
    gpui::canvas(
        move |bounds, window, _| {
            if !armed.replace(false) {
                return;
            }
            use crate::ui::{from_screen, to_screen};
            let (view, offset) = (handle.bounds(), handle.offset());
            // Where the row is laid out, as if not scrolled.
            let y = crate::side_scroll::revealed_clear(
                from_screen(offset.y),
                (from_screen(view.top()), from_screen(view.bottom())),
                (
                    from_screen(bounds.top() - offset.y),
                    from_screen(bounds.bottom() - offset.y),
                ),
                from_screen(handle.max_offset().y),
                margins,
            );
            let y = to_screen(y);
            if y != offset.y {
                handle.set_offset(gpui::point(offset.x, y));
                // This frame's rows are already placed: draw the next one at once. A
                // refresh is dropped while drawing, so the row would show where it was
                // until something else redrew the window.
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// What is behind the sidebar's open row.
pub(super) fn active_pill(t: &Theme) -> impl IntoElement {
    // The accent's tint (Figma's `surface/selected`) at the sidebar's own see-through, so
    // the desktop's blur still shows behind it.
    crate::erase::glass(NAV_RADIUS, t.sidebar, t.selected, t.sidebar.a)
}

/// An account row's unread count, on a small pill.
/// The room an account row has for its address, or a label row for its name: the
/// sidebar, less its padding, the avatar (a label's icon is 2pt narrower), the gaps and
/// the count.
fn label_room(sidebar: f32, count: Option<&str>, cx: &App) -> f32 {
    let count = count.map_or(0., |n| text_width(n, 11., crate::theme::MONO, cx) + 10.);
    sidebar - 2. * 12. - 2. * 10. - 18. - 10. - count
}

/// `text` on one line in `room` points at `size`: whole when it fits, else cut at a
/// character and ended with "…". The cut is found by halving, so a long preview is
/// measured a few times rather than once per character.
pub(super) fn fit_at(text: &str, room: f32, size: f32, cx: &App) -> String {
    fit_by(text, room, |s| text_width(s, size, crate::theme::SANS, cx))
}

/// As `fit_at`, with `width` measuring the text.
pub(super) fn fit_by(text: &str, room: f32, width: impl Fn(&str) -> f32) -> String {
    if width(text) <= room {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let shown = |n: usize| format!("{}…", chars[..n].iter().collect::<String>().trim_end());
    // The most characters that still fit with the ellipsis: `lo` fits, `hi` does not.
    let (mut lo, mut hi) = (0, chars.len());
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if width(&shown(mid)) <= room {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if lo == 0 && width(&shown(0)) > room {
        return "…".to_string();
    }
    shown(lo)
}

/// A label's unread under All inboxes: each account's label by its name summed, the shown
/// account's from `counts` and the others' from `others` (`account_counts`).
fn every_label_unread(
    named: &nimbra_core::listing::NamedLabel,
    shown: &str,
    counts: &crate::tally::Counts,
    others: &HashMap<String, crate::tally::Counts>,
) -> u32 {
    named
        .ids
        .iter()
        .map(|(account, id)| {
            let counts = if account == shown {
                Some(counts)
            } else {
                others.get(account)
            };
            counts
                .and_then(|counts| counts.get(id))
                .map_or(0, |(unread, _)| *unread)
        })
        .sum()
}

/// An inbox category's icon (`View::Primary` and the rest of `SPLIT_TABS`).
pub(super) fn category_icon(view: View) -> &'static str {
    match view.base() {
        View::Primary => "users",
        View::Updates => "bell",
        View::Promotions => "mails",
        View::Priority => "zap",
        _ => "circle-ellipsis",
    }
}

/// The unread of an inbox category: its labels' together (Notifications is Gmail's
/// Updates, Forums and Social; Important, People and Updates). `None` when none of them
/// is counted, or for another mailbox.
pub(super) fn category_unread(view: View, counts: &HashMap<String, (u32, u32)>) -> Option<u32> {
    let labels: &[&str] = match view.base() {
        View::Primary => &["CATEGORY_PERSONAL"],
        View::Updates => &["CATEGORY_UPDATES", "CATEGORY_FORUMS", "CATEGORY_SOCIAL"],
        View::Promotions => &["CATEGORY_PROMOTIONS"],
        View::Priority => &["CATEGORY_PERSONAL", "CATEGORY_UPDATES"],
        View::Other => &["CATEGORY_FORUMS", "CATEGORY_PROMOTIONS", "CATEGORY_SOCIAL"],
        _ => return None,
    };
    let found: Vec<u32> = labels
        .iter()
        .filter_map(|id| counts.get(*id))
        .map(|(unread, _)| *unread)
        .collect();
    (!found.is_empty()).then(|| found.iter().sum())
}

#[cfg(test)]
#[path = "sidebar_tests.rs"]
mod window_tests;

#[cfg(test)]
mod tests {
    use super::{every_label_unread, fit_by};
    use nimbra_core::listing::NamedLabel;
    use std::collections::HashMap;

    #[test]
    fn under_all_inboxes_a_folder_counts_the_unread_of_each_account_by_its_name() {
        let named = NamedLabel {
            name: "Social".into(),
            ids: vec![
                ("gmail".into(), "Label_7".into()),
                ("mailru".into(), "Social".into()),
            ],
        };
        let counts = HashMap::from([("Label_7".to_string(), (2, 9))]);
        let others = HashMap::from([(
            "mailru".to_string(),
            HashMap::from([
                ("Social".to_string(), (21, 40)),
                ("Receipts".to_string(), (1, 3)),
            ]),
        )]);
        // The shown account's from its own counts, the other's from what was kept of it.
        assert_eq!(every_label_unread(&named, "gmail", &counts, &others), 23);
        // Shown the other way round, only the shown account's counts are its own.
        let mailru_shown = HashMap::from([("Social".to_string(), (21, 40))]);
        let gmail_kept = HashMap::from([("gmail".to_string(), counts.clone())]);
        assert_eq!(
            every_label_unread(&named, "mailru", &mailru_shown, &gmail_kept),
            23
        );
        // An account with nothing counted yet adds nothing.
        assert_eq!(
            every_label_unread(&named, "gmail", &counts, &HashMap::new()),
            2
        );
    }

    /// Every character 1pt wide, the ellipsis too.
    fn width(s: &str) -> f32 {
        s.chars().count() as f32
    }

    #[test]
    fn a_name_shows_more_as_its_room_grows() {
        let name = "Health + Fitness/Grangers Gym";
        assert_eq!(fit_by(name, 10., width), "Health +…");
        assert_eq!(fit_by(name, 20., width), "Health + Fitness/Gr…");
        assert_eq!(fit_by(name, 40., width), name);
    }
}

#[cfg(test)]
#[path = "sidebar_a11y_tests.rs"]
mod a11y_tests;

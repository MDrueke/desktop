//! Settings › Notifications › Notify about › Except: the labels and folders whose new
//! mail never notifies (`Settings::muted_labels`), as chips that unmute with their ×, and
//! an Add chip that mutes another from the label and folder picker. A label's right-click
//! menu in the sidebar mutes and unmutes them too.

use super::*;

/// One chip: the muted labels by one name, in every account that has one muted.
struct Chip {
    name: String,
    /// (account, label id) of each.
    ids: Vec<(String, String)>,
    /// Their accounts' addresses, for its tooltip.
    emails: Vec<String>,
    /// Each a folder (an account whose mail is in one folder, not a tag): filed mail, which
    /// notifies only with Notify about: All folders.
    folder: bool,
    tint: Hsla,
}

impl Chip {
    /// Filed mail does not notify with Notify about: Inbox, muted or not.
    fn idle(&self, about: NotifyAbout) -> bool {
        self.folder && about == NotifyAbout::Inbox
    }
}

impl Nimbra {
    /// Whether a muted label or folder is still in its account, so that Except lists it.
    fn mutes_listed(&self) -> bool {
        self.settings.muted_labels.iter().any(|(account, muted)| {
            let mut labels = self.labels_of(account).iter();
            labels.any(|label| muted.contains(&label.id))
        })
    }
}

impl SettingsWindow {
    /// The muted labels by name, in the order of the accounts, then of their labels. One
    /// gone from its account is left out.
    fn muted_chips(&self, t: &Theme, cx: &App) -> Vec<Chip> {
        let n = self.owner.read(cx);
        let inbox = t!("app-view-inbox");
        let mut chips: Vec<Chip> = Vec::new();
        for account in &n.settings.accounts {
            let muted = n.settings.muted_labels_of(&account.id);
            if muted.is_empty() {
                continue;
            }
            let labels = n.labels_of(&account.id);
            for pick in super::labels::pick_tree(labels, &inbox) {
                let label = &labels[pick.item];
                if !muted.contains(&label.id) {
                    continue;
                }
                let name = n.label_shown(&account.id, &label.name).to_string();
                let folder = n.has_folders(&account.id) && !crate::keyboard::is_tag(label);
                let id = (account.id.clone(), label.id.clone());
                if let Some(chip) = chips.iter_mut().find(|c| c.name == name) {
                    chip.ids.push(id);
                    chip.emails.push(account.email.clone());
                    chip.folder &= folder;
                    continue;
                }
                // In the colour of the top of its branch, as in the sidebar.
                let top = pick.above.first().copied().unwrap_or(pick.item);
                chips.push(Chip {
                    name,
                    ids: vec![id],
                    emails: vec![account.email.clone()],
                    folder,
                    tint: n.label_tint(t, &account.id, top),
                });
            }
        }
        chips
    }

    /// Except, under Notify about: its line, then a chip for each muted label or folder and
    /// one to add another. None while none is muted. With notifications off, dimmed and
    /// inert, as Notify about is.
    pub(super) fn notify_except(
        &self,
        t: &Theme,
        on: bool,
        about: NotifyAbout,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let chips = self.muted_chips(t, cx);
        if chips.is_empty() {
            return None;
        }
        let except = setting!(
            Notifications,
            "notify-except",
            "settings-notify-except",
            keywords = ["mute", "silence", "labels", "folders"],
            target_id = |_| "mute-label-add".into(),
            available = |n| n.mutes_listed()
        );
        // A label can be on mail that stays in the inbox; a folder holds it alone.
        let detail = if chips.iter().any(|chip| !chip.folder) {
            t!("settings-notify-except-detail-inbox")
        } else {
            t!("settings-notify-except-detail")
        };
        drew_title(&except.label());
        let idle = chips.iter().find(|chip| chip.idle(about));
        let idle = idle.map(|c| t!("settings-notify-except-idle", name = c.name.clone()));
        let several = self.owner.read(cx).settings.accounts.len() > 1;
        let mut row = div().flex().flex_wrap().items_center().gap(dp(6.));
        for (i, chip) in chips.into_iter().enumerate() {
            let idle = chip.idle(about);
            row = row.child(self.muted_chip(t, i, chip, on, idle, several, cx));
        }
        row = row.child(self.add_chip(t, on, cx));
        Some(
            div()
                .id("notify-except")
                .role(Role::Group)
                .aria_label(except.label())
                .aria_description(detail.clone())
                .mx(dp(16.))
                .pt(dp(10.))
                .pb(dp(12.))
                .border_t_1()
                .border_color(t.border)
                .flex()
                .flex_col()
                .gap(dp(8.))
                .when(!on, |d| d.opacity(0.45))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_baseline()
                        .gap_x(dp(6.))
                        .child(
                            div()
                                .text_size(dp(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(except.label()),
                        )
                        .child(meta(detail, t.text3)),
                )
                .child(row)
                .children(idle.map(|words| meta(words, t.text3)))
                .into_any_element(),
        )
    }

    /// A muted label's chip: its icon in its colour, its name, and the × that unmutes it in
    /// every account. Its tooltip names its accounts (with several), or says why it does
    /// nothing now (`idle`, then dimmed).
    #[allow(clippy::too_many_arguments)]
    fn muted_chip(
        &self,
        t: &Theme,
        i: usize,
        chip: Chip,
        on: bool,
        idle: bool,
        several: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let glyph = if chip.folder { "folder" } else { "tag" };
        let why = idle.then(|| t!("settings-notify-except-idle", name = chip.name.clone()));
        let tip = why.clone().or_else(|| {
            several.then(|| format!("{}: {}", chip.name, chip.emails.join(", ")).into())
        });
        let last = self.muted_chips(t, cx).len() == 1;
        let bright = t.border;
        let key = ("mute-label", i);
        let ids = chip.ids;
        let unmute = crate::ui::small_target(16.)
            .id(key)
            .role(Role::Button)
            .aria_label(t!("settings-notify-unmute", name = chip.name.clone()))
            .when_some(why, |d, why| d.aria_description(why))
            .aria_disabled(!on)
            .debug_selector(move || format!("mute-label-{i}"))
            .stop(self.stops.get(key, cx).pill(), t)
            .rounded_full()
            .when(on, |d| {
                d.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let ids = ids.clone();
                        // The list goes with its last one: the keys go to the row over it.
                        if last {
                            this.pending_focus = Some(this.stops.handle("notify-about", cx));
                        }
                        this.set_badge(cx, move |n| {
                            for (account, label) in &ids {
                                n.settings.mute_label(account, label, false);
                            }
                        })
                    }))
            })
            .child(
                crate::ui::small_target_face(16.)
                    .rounded_full()
                    .when(on, |d| {
                        d.group_hover(crate::ui::TARGET_GROUP, move |s| s.bg(bright))
                    })
                    .child(icon("x", 10., t.text3)),
            );
        let body = div()
            .id(("muted-chip", i))
            .flex()
            .items_center()
            .gap(dp(6.))
            .h(dp(24.))
            .pl(dp(9.))
            .pr(dp(4.))
            .rounded_full()
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .text_size(dp(12.5))
            .when(idle, |d| d.text_color(t.text3))
            .child(icon(glyph, 13., if idle { t.text3 } else { chip.tint }))
            .child(chip.name);
        match tip {
            Some(tip) => body.labelled_tip(t.dark, tip, ""),
            None => body,
        }
        .child(unmute)
        .into_any_element()
    }

    /// The chip that opens the label and folder picker to mute another. With several
    /// accounts, each account's are under its address, a heading that opens and folds them; one muted
    /// already says so, and picks nothing either.
    fn add_chip(&self, t: &Theme, on: bool, cx: &mut Context<Self>) -> AnyElement {
        const ID: &str = "mute-label-add";
        let anchor = self
            .choice_anchors
            .borrow_mut()
            .entry(ID)
            .or_default()
            .clone();
        let place = anchor.clone();
        let words = t!("settings-notify-except-add");
        div()
            .id(ID)
            .role(Role::Button)
            .aria_label(words.clone())
            .aria_disabled(!on)
            .stop(self.stops.get(ID, cx).pill(), t)
            .flex()
            .items_center()
            .gap(dp(4.))
            .h(dp(24.))
            .px(dp(9.))
            .rounded_full()
            .border_1()
            .border_dashed()
            .border_color(t.border_strong)
            .text_size(dp(12.5))
            .text_color(t.text2)
            .child(icon("plus", 12., t.text2))
            .child(words)
            .child(
                gpui::canvas(
                    move |bounds, _, _| {
                        place.set((
                            from_screen(bounds.origin.x),
                            from_screen(bounds.origin.y + bounds.size.height),
                            from_screen(bounds.size.width),
                            from_screen(bounds.size.height),
                        ));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .when(on, |d| {
                d.cursor_pointer()
                    .hover(|s| s.border_color(t.text3))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let (options, tree, ids) = this.mute_choices(cx);
                        let pick: OptionPick = std::rc::Rc::new(move |this, i, cx| {
                            if let Some(Some((account, label))) = ids.get(i).cloned() {
                                this.set_badge(cx, move |n| {
                                    n.settings.mute_label(&account, &label, true);
                                });
                            }
                        });
                        this.list_tree = Some(tree);
                        this.list_from = Some(ID);
                        let options = options.into_iter().map(|o| (o, false)).collect();
                        this.open_list(
                            ListPick::Option(pick),
                            Vec::new(),
                            options,
                            anchor.get(),
                            window,
                            cx,
                        );
                    }))
            })
            .into_any_element()
    }

    /// The picker's labels and folders, every account's (under its address, with
    /// several), as the filters' picker shows them; what each picks: (account, label id),
    /// or nothing for an address or one muted already.
    #[allow(clippy::type_complexity)]
    pub(super) fn mute_choices(
        &self,
        cx: &App,
    ) -> (Vec<String>, Vec<OptionTree>, Vec<Option<(String, String)>>) {
        let n = self.owner.read(cx);
        let inbox = t!("app-view-inbox");
        let muted = t!("settings-notify-muted");
        let several = n.settings.accounts.len() > 1;
        let (mut options, mut tree, mut ids) = (Vec::new(), Vec::new(), Vec::new());
        for account in &n.settings.accounts {
            let labels = n.labels_of(&account.id);
            let picks = super::labels::pick_tree(labels, &inbox);
            if picks.is_empty() {
                continue;
            }
            let root = several.then(|| {
                options.push(account.email.clone());
                tree.push(OptionTree {
                    depth: 0,
                    own: account.email.clone(),
                    above: Vec::new(),
                    parent: true,
                    heading: true,
                });
                ids.push(None);
                options.len() - 1
            });
            let base = options.len();
            let at = |item: usize| picks.iter().position(|p| p.item == item).map(|i| base + i);
            for pick in &picks {
                let label = &labels[pick.item];
                let done = n.settings.is_label_muted(&account.id, &label.id);
                let own = if pick.inbox { &pick.whole } else { &pick.own };
                let own = if done {
                    format!("{own} · {muted}")
                } else {
                    own.clone()
                };
                options.push(pick.whole.clone());
                tree.push(OptionTree {
                    depth: pick.depth + usize::from(several),
                    own,
                    above: root
                        .into_iter()
                        .chain(pick.above.iter().filter_map(|a| at(*a)))
                        .collect(),
                    parent: pick.parent,
                    heading: done,
                });
                ids.push((!done).then(|| (account.id.clone(), label.id.clone())));
            }
        }
        (options, tree, ids)
    }
}

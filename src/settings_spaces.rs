//! Settings › Spaces: what Spaces are, a card for each Space in the switcher's order (its
//! chip, name and accounts; dragged by its header to reorder, accounts dragged between
//! cards), New Space, and a page for editing one (name, icon, colour, muting). Each
//! account's own page has the Space it is in too.

use super::super::spaces::{DraggedSpace, space_chip};
use super::*;
use gpui::Role;

/// An account being dragged: within its Space's card to another place, or onto another
/// Space's card.
#[derive(Clone)]
pub(super) struct DraggedSpaceAccount {
    id: String,
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedSpaceAccount {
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

/// The list the Space cards reorder in.
pub(super) const CARDS: &str = "settings-spaces";
/// Where every account row's size is kept (`glide::measure`), whichever card it is in: the
/// place opened for it in another card is as tall.
pub(super) const ACCOUNTS: &str = "settings-space-accounts";

/// The list a Space's accounts reorder in, one per card: dragged within its card, an
/// account's siblings slide aside (`glide::slot`), and the other cards' rows stay.
pub(super) fn accounts_list(space: &str) -> &'static str {
    thread_local! {
        static LISTS: std::cell::RefCell<std::collections::HashMap<String, &'static str>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    LISTS.with(|lists| {
        *lists
            .borrow_mut()
            .entry(space.to_string())
            .or_insert_with(|| Box::leak(format!("{ACCOUNTS}/{space}").into_boxed_str()))
    })
}

/// The line between a card's rows.
const LINE: f32 = 1.;
/// A row's height before it was first drawn, and the "Drag accounts here." line's.
const ROW_H: f32 = 56.;
const EMPTY_H: f32 = 46.;

/// How long a card takes to open the place an account will land in, to close the one it
/// left, or to turn its "Drag accounts here." into that place and back.
const SLOT_TIME: std::time::Duration = std::time::Duration::from_millis(180);

/// A height (or an opacity) on its way to where it is going, over `SLOT_TIME`. Every part
/// of a card that opens or closes is one, so a card's height is their sum and never jumps:
/// one going another way starts from where it is, not from either end.
#[derive(Clone, Copy, Debug)]
struct Ease {
    from: f32,
    to: f32,
    at: std::time::Instant,
}

impl Ease {
    fn still(at: f32, now: std::time::Instant) -> Self {
        Self {
            from: at,
            to: at,
            at: now,
        }
    }

    fn progress(&self, now: std::time::Instant) -> f32 {
        (now.saturating_duration_since(self.at).as_secs_f32() / SLOT_TIME.as_secs_f32())
            .clamp(0., 1.)
    }

    fn value(&self, now: std::time::Instant) -> f32 {
        self.from + (self.to - self.from) * super::super::sidebar::panel_ease(self.progress(now))
    }

    fn done(&self, now: std::time::Instant) -> bool {
        self.from == self.to || self.progress(now) >= 1.
    }
}

thread_local! {
    /// Each card part's `Ease`, by card and part (`part`).
    static EASES: std::cell::RefCell<std::collections::HashMap<String, Ease>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// Where in its card each card's place is (`place`): it closes where it was open.
    static PLACE_AT: std::cell::RefCell<std::collections::HashMap<String, usize>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// The account whose place the page keeps (`SPARE`).
    static SPARE_FOR: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
    /// Where the open drop slot is (its card, its top left), for the drop to land there.
    static SLOT_AT: std::cell::RefCell<Option<(String, gpui::Point<gpui::Pixels>)>> =
        const { std::cell::RefCell::new(None) };
}

/// The page's room kept below everything while an account's place closes (`spaces`).
const SPARE: &str = "settings-spaces/spare";
/// The gap between the page's parts (`SettingsWindow::render`).
const PAGE_GAP: f32 = 18.;

/// The name of a card part's `Ease`.
fn part(space: &str, what: &str) -> String {
    format!("{space}/{what}")
}

/// Where the part `key` is now, on its way to `target`: a new target starts from where it is.
/// The first time it is drawn, and with Reduce motion, it is there at once; so is a part
/// that only changed size while open (`snap`, a row measured), not opening or closing.
fn eased(key: &str, target: f32, snap: bool, now: std::time::Instant) -> f32 {
    let still = crate::system::reduces_motion();
    EASES.with(|eases| {
        let mut eases = eases.borrow_mut();
        let e = eases
            .entry(key.to_string())
            .or_insert_with(|| Ease::still(target, now));
        if still || (snap && e.done(now) && e.to > 0. && target > 0.) {
            *e = Ease::still(target, now);
        } else if (e.to - target).abs() > 0.01 {
            *e = Ease {
                from: e.value(now),
                to: target,
                at: now,
            };
        }
        if !e.done(now) {
            crate::glide::keep_moving();
        }
        e.value(now)
    })
}

/// Where the part `key` is now (`None`: never drawn).
fn eased_now(key: &str, now: std::time::Instant) -> Option<f32> {
    EASES.with(|eases| eases.borrow().get(key).map(|e| e.value(now)))
}

/// Puts the part `key` at `at` now, from where it eases to its next target.
fn ease_from(key: &str, at: f32, now: std::time::Instant) {
    EASES.with(|eases| {
        eases
            .borrow_mut()
            .insert(key.to_string(), Ease::still(at, now));
    });
}

/// The height of a card's part `what` (`space-card-…` parts), as last drawn.
#[cfg(test)]
pub(super) fn part_height(space: &str, what: &str) -> Option<f32> {
    EASES.with(|eases| eases.borrow().get(&part(space, what)).map(|e| e.to))
}

/// A card's place: where an account dragged onto it lands (the slot, `surface/selected`,
/// as tall as its row with the line above it), and its "Drag accounts here." while it has
/// none. One part of the card, one height: in an empty card the line turns into the slot
/// (it fades as the slot shows and the place grows to the row's height) and back, and a
/// card whose last account leaves turns into the line the same way.
fn place(
    t: &Theme,
    space: &str,
    i: usize,
    height: f32,
    slot: f32,
    empty: f32,
    open: bool,
) -> AnyElement {
    let key = crate::glide::key_of(space);
    let at = open.then(|| {
        let space = space.to_string();
        gpui::canvas(
            move |bounds, _, _| SLOT_AT.with(|s| *s.borrow_mut() = Some((space, bounds.origin))),
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    });
    div()
        .relative()
        .flex_none()
        .overflow_hidden()
        .h(px(height))
        .debug_selector(move || format!("space-place-{i}"))
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(t.selected)
                .opacity(slot)
                .debug_selector(|| "space-drop-slot".into()),
        )
        .children(at)
        // With the line above it, as the row it stands for has (`divided`).
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(LINE))
                .bg(t.border),
        )
        .child(
            div()
                .absolute()
                .top(px(LINE))
                .left_0()
                .right_0()
                .opacity(empty)
                .child(crate::glide::measure(ACCOUNTS, key))
                // Read only while it shows (its card has no account).
                .child(empty_line(t).id("space-empty").when(empty > 0.5, |d| {
                    d.role(Role::Label).aria_label(t!("settings-spaces-empty"))
                })),
        )
        .into_any_element()
}

/// An account's row's height in a card, with the line above it.
fn row_height(account: &str) -> f32 {
    crate::glide::size_of(ACCOUNTS, crate::glide::key_of(account))
        .map_or(ROW_H, |s| f32::from(s.height))
        + LINE
}

/// Whether `at` is still by the card at `bounds`, within `by` above or below it: a card the
/// pointer is taken off only by the card's own height changing (another card's place
/// closing above it moves it up) stays where the account goes, so the cards don't take
/// turns opening as the pointer rests between them.
fn near(bounds: gpui::Bounds<gpui::Pixels>, at: gpui::Point<gpui::Pixels>, by: f32) -> bool {
    at.x >= bounds.left()
        && at.x < bounds.right()
        && at.y >= bounds.top() - px(by)
        && at.y < bounds.bottom() + px(by)
}

/// A part of a card `height` tall, on its way to `full`: clipped only while it is.
fn part_of(height: f32, full: f32, content: impl IntoElement) -> AnyElement {
    div()
        .flex_none()
        .when((height - full).abs() > 0.25, |d| {
            d.h(px(height)).overflow_hidden()
        })
        .child(content)
        .into_any_element()
}

/// The look of an account's row in a Space card: grip, picture, address and provider.
fn account_face(
    dark: bool,
    account: &crate::settings::AccountRef,
    photo: Option<&Arc<gpui::Image>>,
) -> impl Fn() -> Div + Clone + 'static {
    let (_, provider) = provider_of(account);
    let (email, name, photo) = (
        account.email.clone(),
        account.shown_name().to_string(),
        photo.cloned(),
    );
    move || {
        let t = Theme::of(dark);
        let initial = super::super::spaces::space_letter(&email);
        div()
            .flex()
            .items_center()
            .gap(dp(12.))
            // The grip's dots start at the Space chip's left edge: the header's grip
            // (12 + 16) and gap (12), less where the dots start in the 16 glyph (7 of 24).
            .pl(dp(40. - 16. * 7. / 24.))
            .pr(dp(18.))
            .py(dp(10.))
            .child(grip(&t))
            .child(match &photo {
                Some(photo) => me_avatar(Some(photo), &initial, 24.),
                None => {
                    avatar(crate::data::tone_of(&email, &email), &initial, 24.).into_any_element()
                }
            })
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .flex()
                    .flex_col()
                    .child(div().truncate().text_color(t.text).child(name.clone()))
                    .child(meta(provider.clone(), t.text2)),
            )
    }
}

/// A Space card with no accounts: where to drag them.
fn empty_line(t: &Theme) -> Div {
    div()
        .py(dp(15.))
        .pl(dp(68.))
        .pr(dp(15.))
        .child(meta(t!("settings-spaces-empty"), t.text3))
}

impl SettingsWindow {
    pub(super) fn spaces(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Asked for at launch (the `settings-space` screenshot): Edit Space on that Space.
        if let Some(id) = self.owner.read(cx).settings_space.clone() {
            let owner = self.owner.clone();
            cx.defer(move |cx| owner.update(cx, |n, _| n.settings_space = None));
            self.open_space_sheet_here(Some(id), cx);
        }
        // A drag that ended (dropped, let go elsewhere, Esc) is over every card.
        if !cx.has_active_drag() {
            self.space_drop = None;
        }
        let spaces = self.owner.read(cx).settings.spaces.clone();
        // The content's width: a card row's room with its padding and border.
        let width = self.room + 2. * 16. + 2. * 1.;
        let layout = super::settings_spaces_intro::IntroLayout::at(width);
        let with_spaces = spaces.len() >= 2;
        let mut out = Vec::new();
        if with_spaces {
            out.push(self.spaces_intro_row(t, cx));
            let cards: Vec<AnyElement> = spaces
                .iter()
                .enumerate()
                .map(|(i, space)| self.space_card(t, i, space, cx))
                .collect();
            // Let go between cards, by the one it was last over (`near`): it goes there.
            out.push(
                div()
                    .id("space-cards")
                    // The Spaces, a list of cards, each headed by its Space's name.
                    .role(Role::List)
                    .aria_label(t!("settings-tab-spaces"))
                    .flex()
                    .flex_col()
                    .gap(dp(PAGE_GAP))
                    .children(cards)
                    .on_drop(cx.listener(|this, dragged: &DraggedSpaceAccount, _, cx| {
                        match this.space_drop.clone().filter(|(to, _)| !to.is_empty()) {
                            Some((to, _)) => this.account_dropped(&dragged.id, &to, None, cx),
                            None => {
                                this.space_drop = None;
                                cx.notify();
                            }
                        }
                    }))
                    .into_any_element(),
            );
        } else {
            out.push(
                meta(t!("settings-spaces-lede"), t.text2)
                    .id("spaces-lede")
                    .role(Role::Paragraph)
                    .aria_label(t!("settings-spaces-lede"))
                    .into_any_element(),
            );
            out.push(super::settings_spaces_intro::illustration(t, width));
            out.push(super::settings_spaces_intro::points(t, width));
        }
        let kind = if with_spaces {
            ButtonKind::Secondary
        } else {
            ButtonKind::Primary
        };
        let new_space = button(
            t,
            kind,
            &setting!(
                Spaces,
                "space-new",
                "spaces-new",
                keywords = ["create", "add", "manage", "reorder"]
            )
            .label(),
            None,
        )
        .id("space-new")
        .a11y_button(t!("spaces-new"))
        .debug_selector(|| "settings-space-new".into())
        .stop(self.stops.get("space-new", cx), t)
        .on_click(cx.listener(|this, _, _, cx| this.open_space_sheet_here(None, cx)));
        out.push(if with_spaces {
            div().flex().child(new_space).into_any_element()
        } else {
            let note = meta(t!("settings-spaces-new-note"), t.text3)
                .id("spaces-new-note")
                .role(Role::Label)
                .aria_label(t!("settings-spaces-new-note"));
            let actions = div()
                .id("spaces-actions")
                .debug_selector(|| "spaces-actions".into())
                .flex()
                .child(new_space);
            if layout.wide {
                actions
                    .items_center()
                    .gap(dp(14.))
                    .child(note.min_w(dp(0.)))
            } else {
                actions.flex_col().items_start().gap(dp(8.)).child(note)
            }
            .into_any_element()
        });
        let shown = self.owner.read(cx).sidebar_prefs.show_space_switcher;
        // With Spaces the switcher always shows: the setting is for when there are none.
        let switcher = setting!(
            Spaces,
            "space-switcher-shown",
            "settings-spaces-switcher",
            "settings-spaces-switcher-detail"
        );
        let detail = if with_spaces {
            t!("settings-spaces-switcher-detail-on")
        } else {
            switcher.detail()
        };
        out.push(
            div()
                .debug_selector(|| "spaces-switcher-setting".into())
                .child(group(
                    t,
                    None,
                    vec![row(
                        t,
                        &switcher.label(),
                        &detail,
                        self.toggle_control(t, switcher.id, shown, cx, |n| {
                            let on = !n.sidebar_prefs.show_space_switcher;
                            let mut prefs = n.sidebar_prefs;
                            prefs.show_space_switcher = on;
                            n.sidebar_prefs = prefs;
                            crate::sidebar_prefs::save(prefs);
                        }),
                    )],
                ))
                .into_any_element(),
        );
        // While an account's place closes in its card, the page keeps its height below
        // everything: scrolled to its end, it would otherwise scroll back as it got shorter,
        // moving every card under the pointer. It goes once the account has landed.
        let now = cx.background_executor().now();
        let spare = {
            let n = self.owner.read(cx);
            let closing = self
                .space_drop
                .as_ref()
                .filter(|(to, account)| !to.is_empty() && n.settings.space_of(account) != to)
                .map(|(_, account)| account.clone());
            match closing {
                Some(account) => {
                    SPARE_FOR.with(|s| s.set(Some(crate::glide::key_of(&account))));
                    row_height(&account)
                }
                None if SPARE_FOR
                    .with(|s| s.get())
                    .is_some_and(crate::glide::flying) =>
                {
                    EASES.with(|e| e.borrow().get(SPARE).map_or(0., |e| e.to))
                }
                None => {
                    SPARE_FOR.with(|s| s.set(None));
                    0.
                }
            }
        };
        let spare = eased(SPARE, spare, false, now);
        if spare > 0.01 {
            out.push(
                div()
                    .flex_none()
                    .mt(dp(-PAGE_GAP))
                    .h(px(spare))
                    .into_any_element(),
            );
        }
        out
    }

    /// A Space's card: its header (grip, chip, name and how many accounts, Edit and ×),
    /// then its accounts, or where to drag them. Dragged (anywhere but an account), it
    /// lifts whole and the cards between slide aside, as Settings › Accounts' rows do; an
    /// account dragged onto another card opens its place there and closes it here.
    fn space_card(
        &mut self,
        t: &Theme,
        i: usize,
        space: &crate::settings::Space,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let n = self.owner.read(cx);
        let accounts: Vec<crate::settings::AccountRef> = n
            .settings
            .accounts
            .iter()
            .filter(|a| n.settings.space_of(&a.id) == space.id)
            .cloned()
            .collect();
        let photos = n.photos.clone();
        let n_spaces = n.settings.spaces.len();
        let muted = n.settings.muted_spaces.contains(&space.id);
        let mut detail = t!("settings-spaces-count", n = accounts.len()).to_string();
        if muted {
            detail = format!("{detail} · {}", t!("settings-spaces-muted"));
        } else if n.settings.unbadged_spaces.contains(&space.id) {
            // Muted says it already: a muted Space is off the badge too.
            detail = format!("{detail} · {}", t!("settings-spaces-off-badge"));
        }
        let header_look = {
            let (space, detail, dark) = (space.clone(), detail.clone(), t.dark);
            move || {
                let t = Theme::of(dark);
                div()
                    .flex()
                    .items_center()
                    .gap(dp(12.))
                    .pl(dp(12.))
                    .pr(dp(18.))
                    .py(dp(14.))
                    .child(grip(&t))
                    .child(space_chip(&t, &space, 32., 16., 9.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text)
                                    .truncate()
                                    .child(space.name.clone()),
                            )
                            .child(meta(detail.clone(), t.text2)),
                    )
            }
        };
        // The header's buttons: drawn again, still, in the card's look.
        let buttons = |t: &Theme, edit: Option<Stateful<Div>>, delete: Option<Stateful<Div>>| {
            let still = |name: &str| crate::ui::icon_button(t, name).id(name.to_string());
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .pr(dp(14.))
                .child(edit.unwrap_or_else(|| still("pencil")))
                .child(delete.unwrap_or_else(|| still("x")))
        };
        let edit = {
            let id = space.id.clone();
            let stop = ("space-edit", i);
            crate::ui::icon_button(t, "pencil")
                .id(stop)
                .stop(self.stops.get(stop, cx), t)
                .role(gpui::Role::Button)
                .aria_label(
                    setting!(
                        Spaces,
                        "space-edit",
                        "spaces-edit-title",
                        keywords = ["rename", "color", "mute", "move", "reorder"],
                        target_id = |_| ("space-edit", 0usize).into(),
                        available = |n| n.settings.spaces_on()
                    )
                    .label(),
                )
                .aria_description(space.name.clone())
                .tooltip(tip(t.dark, t!("spaces-edit-title"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_space_sheet_here(Some(id.clone()), cx)
                }))
        };
        let delete = {
            let id = space.id.clone();
            let stop = ("space-delete", i);
            crate::ui::icon_button(t, "x")
                .id(stop)
                .stop(self.stops.get(stop, cx), t)
                .role(gpui::Role::Button)
                .aria_label(
                    setting!(
                        Spaces,
                        "space-delete",
                        "spaces-menu-delete",
                        target_id = |_| ("space-delete", 0usize).into(),
                        available = |n| n.settings.spaces_on()
                    )
                    .label(),
                )
                .aria_description(space.name.clone())
                .tooltip(tip(t.dark, t!("spaces-menu-delete"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.confirm_space_delete = Some(id.clone());
                    cx.notify();
                }))
        };
        // The whole card as it shows, for its card while it is dragged (`glide::lifted`).
        let faces: Vec<_> = accounts
            .iter()
            .map(|a| account_face(t.dark, a, photos.get(&a.id)))
            .collect();
        let look: crate::glide::Look = {
            let (header_look, dark) = (header_look.clone(), t.dark);
            std::rc::Rc::new(move || {
                let t = Theme::of(dark);
                let header = div()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w(dp(0.)).child(header_look()))
                    .child(buttons(&t, None, None));
                let mut rows = vec![header.into_any_element()];
                if faces.is_empty() {
                    rows.push(empty_line(&t).into_any_element());
                }
                rows.extend(faces.iter().map(|face| face().into_any_element()));
                let card = div()
                    .font_family(crate::theme::SANS)
                    .text_size(dp(13.))
                    .line_height(dp(18.))
                    .text_color(t.text)
                    .child(group(&t, None, rows));
                card.into_any_element()
            })
        };
        let dragged = DraggedSpace {
            id: space.id.clone(),
            look,
            dark: t.dark,
            radius: 14.,
        };
        let key = crate::glide::key_of(&space.id);
        let header = div()
            .id(("space-header", i))
            // The card's heading: its Space's name, how many accounts (and muted, or off
            // the badge) as its description.
            .role(Role::Heading)
            .aria_level(3)
            .aria_label(space.name.clone())
            .aria_description(detail.clone())
            .flex()
            .items_center()
            .child(div().flex_1().min_w(dp(0.)).child(header_look()))
            .child(buttons(t, Some(edit), Some(delete)));
        let mut rows = vec![header.into_any_element()];
        let now = cx.background_executor().now();
        let sid = space.id.clone();
        // An account of another Space dragged over this card: the place it lands in, in
        // its place among this card's (accounts keep their own order), as tall as its row.
        let incoming = self
            .space_drop
            .as_ref()
            .filter(|(to, account)| *to == space.id && !accounts.iter().any(|a| &a.id == account))
            .map(|(_, account)| account.clone());
        let slot_at = incoming.as_ref().map(|account| {
            let n = self.owner.read(cx);
            let place = |id: &str| n.settings.accounts.iter().position(|a| a.id == id);
            let mine = place(account);
            accounts.iter().filter(|a| place(&a.id) < mine).count()
        });
        let empty_h =
            crate::glide::size_of(ACCOUNTS, key).map_or(EMPTY_H, |s| f32::from(s.height)) + LINE;
        // The account dragged, while it is over another Space's card: its place here closes.
        let away = self
            .space_drop
            .as_ref()
            .filter(|(to, _)| !to.is_empty() && *to != space.id)
            .map(|(_, account)| account.clone());
        let heights: Vec<(f32, f32)> = accounts
            .iter()
            .map(|a| {
                let full = row_height(&a.id);
                let gone = away.as_deref() == Some(a.id.as_str())
                    && crate::glide::flying(crate::glide::key_of(&a.id));
                let target = if gone { 0. } else { full };
                (
                    full,
                    eased(&part(&sid, &format!("row/{}", a.id)), target, true, now),
                )
            })
            .collect();
        let staying = accounts
            .iter()
            .filter(|a| away.as_deref() != Some(a.id.as_str()))
            .count();
        // The card's place: the slot while an account is over it, its "Drag accounts here."
        // while none is left in it, nothing else; one height either way.
        let empty = staying == 0 && incoming.is_none();
        let target = incoming.as_deref().map_or(0., row_height) + if empty { empty_h } else { 0. };
        let place_h = eased(&part(&sid, "place"), target, false, now);
        let slot = eased(
            &part(&sid, "slot"),
            f32::from(u8::from(incoming.is_some())),
            false,
            now,
        );
        let line = eased(&part(&sid, "empty"), f32::from(u8::from(empty)), false, now);
        // Where it is: at the slot's place, at the end as the line, and where it was as it
        // closes.
        let place_at = PLACE_AT.with(|p| {
            let mut p = p.borrow_mut();
            match (slot_at, empty) {
                (Some(k), _) => {
                    p.insert(sid.clone(), k);
                }
                (None, true) => {
                    p.insert(sid.clone(), accounts.len());
                }
                _ => {}
            }
            p.get(&sid)
                .copied()
                .unwrap_or(accounts.len())
                .min(accounts.len())
        });
        let mut place_row = (place_h > 0.01 || incoming.is_some())
            .then(|| place(t, &sid, i, place_h, slot, line, incoming.is_some()));
        for (k, account) in accounts.iter().enumerate() {
            if k == place_at {
                rows.extend(place_row.take());
            }
            let face = account_face(t.dark, account, photos.get(&account.id));
            let (full, h) = heights[k];
            let row = self.space_account_row(t, i, k, &sid, account, face, cx);
            rows.push(part_of(h, full, row));
        }
        rows.extend(place_row.take());
        let violet = t.violet;
        let target_here = self
            .space_drop
            .as_ref()
            .is_some_and(|(to, _)| *to == space.id);
        let over = space.id.clone();
        let moved_to = space.id.clone();
        // Each row draws the line above it, so a place opening or closing brings its line
        // and takes it away (`group_divided`).
        let card = group_divided(t, None, rows);
        // Its ring as a drop target sits just outside it, there all along but clear: the
        // card moves nothing as it lights up or goes out.
        let ring = 1.5;
        let card = div()
            .id(("space-card-body", i))
            .role(Role::ListItem)
            .aria_label(space.name.clone())
            .aria_position_in_set(i + 1)
            .aria_size_of_set(n_spaces)
            .m(dp(-ring))
            .rounded(dp(14. + ring))
            .border(dp(ring))
            .border_color(if target_here {
                violet
            } else {
                gpui::transparent_black()
            })
            .child(card)
            .on_drag_move::<DraggedSpaceAccount>(cx.listener(
                move |this, event: &gpui::DragMoveEvent<DraggedSpaceAccount>, _, cx| {
                    let account = event.drag(cx).id.clone();
                    let (bounds, at) = (event.bounds, event.event.position);
                    let target = (over.clone(), account);
                    let mine = this.space_drop.as_ref() == Some(&target);
                    if bounds.contains(&at) {
                        if !mine {
                            this.space_drop = Some(target);
                            cx.notify();
                        }
                    } else if mine && !near(bounds, at, row_height(&target.1)) {
                        // Off it: over no card, its slot closes and its own place opens back.
                        this.space_drop = Some((String::new(), target.1));
                        cx.notify();
                    }
                },
            ));
        // Dragged, the cards between slide aside to open its place.
        crate::glide::slot::<DraggedSpace>(CARDS, key, card)
            .debug_selector(move || format!("space-card-{i}"))
            .on_drag(dragged, move |dragged, grab, window, cx| {
                crate::glide::start_in(CARDS, key, true, dragged, grab, window, cx)
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedSpace, _, cx| {
                crate::glide::landed();
                let id = dragged.id.clone();
                this.owner.update(cx, |n, cx| n.move_space(&id, i, cx));
                cx.notify();
            }))
            .on_drop(
                cx.listener(move |this, dragged: &DraggedSpaceAccount, _, cx| {
                    this.account_dropped(&dragged.id, &moved_to, None, cx)
                }),
            )
            .into_any_element()
    }

    /// An account dropped on the card of the Space `card` (on its row `onto`, if on one).
    /// Within its own card it takes that row's place (`move_account`: among every account,
    /// so the other Spaces' keep theirs). On another card it joins that Space, its card
    /// settling into the place opened for it; its row there starts at that place's height,
    /// and what is left of its row in its old card goes to that card's place, so neither
    /// card's height jumps.
    fn account_dropped(
        &mut self,
        account: &str,
        card: &str,
        onto: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let now = cx.background_executor().now();
        let target = self.space_drop.take();
        let n = self.owner.read(cx);
        let from = n.settings.space_of(account).to_string();
        if from == card {
            crate::glide::landed();
            let to = onto.and_then(|onto| n.settings.accounts.iter().position(|a| a.id == onto));
            if let Some(to) = to {
                let id = account.to_string();
                self.owner.update(cx, |n, cx| n.move_account(&id, to, cx));
            }
            cx.notify();
            return;
        }
        let index = n
            .settings
            .accounts
            .iter()
            .filter(|a| n.settings.space_of(&a.id) == from)
            .position(|a| a.id == account);
        let slot = SLOT_AT.with(|s| s.borrow_mut().take());
        if target.is_some_and(|(to, _)| to == card)
            && let Some((_, at)) = slot.filter(|(space, _)| space == card)
        {
            crate::glide::land_at(at);
        }
        let row = part(&from, &format!("row/{account}"));
        let left = eased_now(&row, now).unwrap_or(0.);
        EASES.with(|e| e.borrow_mut().remove(&row));
        let old = part(&from, "place");
        ease_from(&old, eased_now(&old, now).unwrap_or(0.) + left, now);
        if let Some(index) = index {
            PLACE_AT.with(|p| p.borrow_mut().insert(from.clone(), index));
        }
        let new = part(card, "place");
        let opened = eased_now(&new, now).unwrap_or(0.);
        ease_from(&part(card, &format!("row/{account}")), opened, now);
        for what in ["place", "slot", "empty"] {
            ease_from(&part(card, what), 0., now);
        }
        let (account, space) = (account.to_string(), card.to_string());
        self.owner
            .update(cx, |n, cx| n.set_account_space(&account, &space, cx));
        cx.notify();
    }

    /// An account in a Space's card (`account_face`). Dragged within its card, the others
    /// slide aside to open its place (`glide::slot`, a list per card); dragged onto another
    /// Space's card, it moves there. While it is dragged its card stands in for it, and
    /// until that card has settled where it went.
    #[allow(clippy::too_many_arguments)]
    fn space_account_row(
        &self,
        t: &Theme,
        i: usize,
        k: usize,
        space: &str,
        account: &crate::settings::AccountRef,
        face: impl Fn() -> Div + Clone + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let look: crate::glide::Look = {
            let face = face.clone();
            std::rc::Rc::new(move || face().into_any_element())
        };
        let dragged = DraggedSpaceAccount {
            id: account.id.clone(),
            look,
            dark: t.dark,
        };
        let key = crate::glide::key_of(&account.id);
        let list = accounts_list(space);
        let row = div()
            .id(("space-account", i * 1000 + k))
            // An account in the card: its name, its address after it. Dragged with the
            // pointer only; a screen reader moves it with the account's Space field.
            .role(Role::Label)
            .aria_label(account.shown_name().to_string())
            .aria_description(account.email.clone())
            .debug_selector(move || format!("space-account-{i}-{k}"))
            .relative()
            .flex_none()
            .child(crate::glide::measure(ACCOUNTS, key))
            .child(face())
            .when(crate::glide::flying(key), |d| d.opacity(0.));
        let (card, onto) = (space.to_string(), account.id.clone());
        crate::glide::slot::<DraggedSpaceAccount>(list, key, divided(t, true, row).flex_none())
            .on_drag(dragged, move |dragged, grab, window, cx| {
                crate::glide::start_in(list, key, true, dragged, grab, window, cx)
            })
            .on_drop(
                cx.listener(move |this, dragged: &DraggedSpaceAccount, _, cx| {
                    this.account_dropped(&dragged.id, &card, Some(&onto), cx)
                }),
            )
            .into_any_element()
    }

    /// Opens New Space (`None`) or Edit Space in this window, the name field focused.
    fn open_space_sheet_here(&mut self, editing: Option<String>, cx: &mut Context<Self>) {
        let focus = self
            .owner
            .update(cx, |n, cx| n.open_space_sheet_in(editing, true, cx));
        if let Some(focus) = focus {
            self.pending_focus = Some(focus);
        }
        cx.notify();
    }

    /// New Space or Edit Space, while it is open in this window (`space_sheet.rs`).
    pub(super) fn space_sheet_view(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self
            .owner
            .read(cx)
            .space_sheet
            .as_ref()
            .is_some_and(|s| s.in_settings);
        open.then(|| self.owner.update(cx, |n, cx| n.space_sheet_view(t, cx)))
    }

    /// The dialog asking whether to delete a Space (its card's ×).
    pub(super) fn space_delete_dialog(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = self.confirm_space_delete.as_ref()?;
        let n = self.owner.read(cx);
        let name = n.settings.spaces.iter().find(|s| &s.id == id)?.name.clone();
        let first = n
            .settings
            .spaces
            .iter()
            .find(|s| &s.id != id)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let danger = div()
            .id("confirm-delete-space")
            .a11y_button(t!("spaces-delete-confirm"))
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(t!("spaces-delete-confirm"))
            .on_click(cx.listener(|this, _, _, cx| this.confirm_delete_space(cx)));
        Some(
            div()
                .id("delete-space-scrim")
                // It has the keyboard while it is up: the dialog a screen reader hears.
                .role(Role::AlertDialog)
                .aria_label(t!("spaces-delete-title", name = name.clone()))
                .aria_description(t!("spaces-delete-detail", first = first.clone()))
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.scrim)
                .occlude()
                .track_focus(&self.dialog_focus)
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_delete_space(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_delete_space(cx)
                        }
                        "enter" => this.confirm_delete_space(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_delete_space(cx)),
                )
                .child(
                    div()
                        .id("delete-space")
                        .w(dp(400.))
                        .max_w(gpui::relative(0.9))
                        .flex()
                        .flex_col()
                        .gap(dp(10.))
                        .p(dp(24.))
                        .rounded(dp(16.))
                        .bg(t.raised)
                        .border_1()
                        .border_color(t.border_strong)
                        .shadow(vec![shadow(
                            c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                            24.,
                            60.,
                            -10.,
                        )])
                        .own_press()
                        .child(
                            div()
                                .text_size(dp(15.))
                                .line_height(dp(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t!("spaces-delete-title", name = name)),
                        )
                        .child(
                            div()
                                .text_color(t.text2)
                                .child(t!("spaces-delete-detail", first = first)),
                        )
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    (button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("settings-cancel"),
                                        None,
                                    )
                                    .id("cancel-delete-space")
                                    .a11y_button(t!("settings-cancel"))
                                    .map(|b| self.dialog_button(b, 0, t))
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.cancel_delete_space(cx)),
                                    ))
                                    .into_any_element(),
                                    (self.dialog_button(danger, 1, t)).into_any_element(),
                                ],
                            )
                            .pt(dp(10.)),
                        ),
                )
                .into_any_element(),
        )
    }

    fn cancel_delete_space(&mut self, cx: &mut Context<Self>) {
        self.confirm_space_delete = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_delete_space(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.confirm_space_delete.take() {
            self.owner.update(cx, |n, cx| n.delete_space(&id, cx));
        }
        self.dialog_closed();
        cx.notify();
    }

    /// With Spaces, the page's intro: the switcher in a capsule (the user's Spaces, the one
    /// shown active with the live unread dots, then +; a click switches, + opens New Space)
    /// beside one line on what Spaces do.
    fn spaces_intro_row(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let n = self.owner.read(cx);
        let active = n.settings.active_space_id().to_string();
        let current = n.settings.spaces.iter().find(|s| s.id == active);
        let bg = t.space_sidebar(current.and_then(|s| s.color.as_deref()));
        let items: Vec<IntroItem> = n
            .settings
            .spaces
            .iter()
            .map(|s| (s.clone(), s.id == active, n.space_dot(t, s)))
            .collect();
        let hover = t.hover;
        let items = items
            .into_iter()
            .enumerate()
            .map(|(i, (space, shown, dot))| {
                let color = super::super::spaces::space_color(t, &space);
                let ink = if shown {
                    super::super::spaces::space_ink(t, &space, bg)
                } else {
                    t.text3
                };
                let label = dot.as_ref().map_or_else(
                    || SharedString::from(space.name.clone()),
                    |(_, l)| l.clone(),
                );
                let id = space.id.clone();
                div()
                    .id(("spaces-intro-item", i))
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(24.))
                    .rounded(dp(7.))
                    .cursor_pointer()
                    .when(shown, |d| {
                        d.bg(color.opacity(super::super::spaces::CHIP_FILL))
                    })
                    .when(!shown, |d| d.hover(move |s| s.bg(hover)))
                    .child(super::super::spaces::space_glyph(&space, 16., ink))
                    .when_some(dot.map(|(c, _)| c), |d, dot| {
                        d.child(
                            div()
                                .absolute()
                                .left(dp(17. - 1.5))
                                .top(dp(1. - 1.5))
                                .size(dp(6. + 3.))
                                .rounded_full()
                                .border(dp(1.5))
                                .border_color(bg)
                                .bg(dot),
                        )
                    })
                    .role(gpui::Role::Tab)
                    .aria_label(label)
                    .aria_selected(shown)
                    .tooltip(tip(
                        t.dark,
                        space.name.clone(),
                        super::super::spaces::space_key_label(i),
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let id = id.clone();
                        this.owner.update(cx, |n, cx| n.switch_space(&id, cx));
                        cx.notify();
                    }))
            });
        let text2 = t.text2;
        let add = div()
            .id("spaces-intro-new")
            .group("spaces-intro-new")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(24.))
            .rounded(dp(7.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .child(
                icon("plus", 16., t.text3)
                    .group_hover("spaces-intro-new", move |s| s.text_color(text2)),
            )
            .role(gpui::Role::Button)
            .aria_label(t!("spaces-new"))
            .tooltip(tip(t.dark, t!("spaces-new"), ""))
            .on_click(cx.listener(|this, _, _, cx| this.open_space_sheet_here(None, cx)));
        let capsule = div()
            .id("spaces-intro-switcher")
            .debug_selector(|| "spaces-intro-switcher".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(4.))
            .p(dp(6.))
            .rounded(dp(10.))
            .bg(bg)
            .border_1()
            .border_color(t.border)
            .role(gpui::Role::TabList)
            .aria_label(t!("settings-tab-spaces"))
            .children(items)
            .child(add);
        let (first, last) = (
            super::super::spaces::space_key_text(0),
            super::super::spaces::space_key_text(8),
        );
        let intro = t!("settings-spaces-intro-short", first = first, last = last);
        div()
            .id("spaces-intro")
            .flex()
            .items_center()
            .gap(dp(14.))
            .child(capsule)
            .child(
                meta(intro.clone(), t.text2)
                    .id("spaces-intro-text")
                    .role(Role::Label)
                    .aria_label(intro)
                    .flex_1()
                    .min_w(dp(0.)),
            )
            .into_any_element()
    }

    /// An account's page: the Space it is in, a field with its chip and name that opens the
    /// list of Spaces. Only with Spaces.
    pub(super) fn account_space_row(
        &mut self,
        t: &Theme,
        account: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let n = self.owner.read(cx);
        if !n.settings.spaces_on() {
            return None;
        }
        let spaces = n.settings.spaces.clone();
        let now = n.settings.space_of(account).to_string();
        let selected = spaces.iter().position(|s| s.id == now).unwrap_or(0);
        let current = spaces.get(selected)?.clone();
        let id = "account-space";
        let anchor = self
            .choice_anchors
            .borrow_mut()
            .entry(id)
            .or_default()
            .clone();
        let place = anchor.clone();
        let account = account.to_string();
        let field = div()
            .id(id)
            // A pop-up list of the Spaces, the one the account is in as its value.
            .role(Role::ComboBox)
            .aria_label(t!("settings-account-space"))
            .aria_description(t!("settings-account-space-detail"))
            .aria_value(current.name.clone())
            .stop(self.stops.get(id, cx), t)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(8.))
            .w(dp(270.))
            .h(dp(34.))
            .px(dp(12.))
            .rounded(dp(9.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .cursor_pointer()
            .hover(|s| s.border_color(t.border_strong))
            .child(space_chip(t, &current, 20., 14., 6.))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .text_color(t.text)
                    .child(current.name.clone()),
            )
            .child(icon("down", 16., t.text3))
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
            .on_click(cx.listener(move |this, _, window, cx| {
                let ids: Vec<String> = spaces.iter().map(|s| s.id.clone()).collect();
                let account = account.clone();
                let pick: OptionPick = std::rc::Rc::new(move |this, i, cx| {
                    if let Some(space) = ids.get(i).cloned() {
                        let account = account.clone();
                        this.owner
                            .update(cx, |n, cx| n.set_account_space(&account, &space, cx));
                        cx.notify();
                    }
                });
                let options = spaces
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s.name.clone(), i == selected))
                    .collect();
                this.list_chips = spaces.clone();
                this.open_list(
                    ListPick::Option(pick),
                    Vec::new(),
                    options,
                    anchor.get(),
                    window,
                    cx,
                );
            }));
        Some(row(
            t,
            &setting!(
                Accounts,
                "account-space",
                "settings-account-space",
                "settings-account-space-detail",
                keywords = ["move", "assign"],
                target_id = edit_account_target,
                available = |n| n.settings.spaces_on() && has_account(n)
            )
            .label(),
            &t!("settings-account-space-detail"),
            field,
        ))
    }
}

/// A Space in the page's capsule: it, whether it is shown, and its unread dot
/// (`Nimbra::space_dot`).
type IntroItem = (crate::settings::Space, bool, Option<(Hsla, SharedString)>);

/// A row's grip, named for screen readers.
fn grip(t: &Theme) -> Stateful<Div> {
    div()
        .id("grip")
        .role(gpui::Role::Image)
        .aria_label(t!("spaces-reorder"))
        .child(icon("grip", 16., t.faint))
}

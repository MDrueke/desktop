//! Labels and folders dragged among the sidebar's: onto the middle of another, one goes
//! inside it (a rename on the server, with Undo); onto the edge of one beside it, it takes
//! a place above or below (the sidebar's order, kept here); onto their section's title, it
//! goes back to the top. Where it would go shows as it is dragged (`Nimbra::drop_mark`).

use super::*;
use gpui::{Bounds, Pixels, px};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How much of a row, at its top and at its bottom, puts what is dropped there beside it.
const EDGE: f32 = 1. / 3.;

/// How long a label is held over the middle of another before it would go inside: a quick
/// drag and drop only reorders, so a near miss never renames anything on the server.
pub(super) const HOLD: Duration = Duration::from_millis(400);

/// Longer than a frame apart: the pointer has left the row since, and its hold starts over.
const HOLD_GAP: Duration = Duration::from_millis(150);

/// The row a label is being held over the middle of: since when, and when last seen there.
pub(super) type Holding = Rc<Cell<Option<(View, Instant, Instant)>>>;

/// Whether the label has been held over `onto`'s middle long enough to go inside it.
fn held(holding: &Holding, onto: View, now: Instant) -> bool {
    holding
        .get()
        .is_some_and(|(row, since, _)| row == onto && now.duration_since(since) >= HOLD)
}

/// Where a label dropped on another's row goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    Above,
    Below,
    Inside,
}

/// Where one label can go on another's row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Onto {
    /// Above and below it: they are side by side, whose order the sidebar keeps.
    beside: bool,
    /// Inside it.
    inside: bool,
    /// The labels inside it show under it, where "below" would look like inside.
    open: bool,
}

impl Onto {
    /// The same row, not taking the label inside: above or below it only.
    fn not_inside(self) -> Self {
        Self {
            inside: false,
            ..self
        }
    }

    /// Where a label let go at `y` on the row at `row` goes, if anywhere.
    fn place(self, y: Pixels, row: Bounds<Pixels>) -> Option<Place> {
        let height = f32::from(row.size.height);
        if height <= 0. {
            return None;
        }
        let at = f32::from(y - row.top()) / height;
        if !(0. ..=1.).contains(&at) {
            return None;
        }
        let edge = if self.inside { EDGE } else { 0.5 };
        if self.beside && at < edge {
            Some(Place::Above)
        } else if self.beside && !self.open && at >= 1. - edge {
            Some(Place::Below)
        } else {
            self.inside.then_some(Place::Inside)
        }
    }
}

/// What Undo takes back after a label was dropped in another (`Nimbra::undo_nested`): its
/// name now, the one it had, and the accounts it was renamed in.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Nested {
    pub(super) accounts: Vec<String>,
    pub(super) now: String,
    pub(super) was: String,
}

/// The whole name `old` gets inside `parent` (at the top with none), keeping its own name.
/// None where it cannot go: it is there already, in itself, where another has that name,
/// or where Proton Mail Bridge (`proton`) does not take it. Where the labels are kept inside
/// the inbox (`holder`, "INBOX"), the top is inside it.
fn name_inside(
    names: &[&str],
    old: &str,
    parent: Option<&str>,
    proton: bool,
    holder: Option<&str>,
) -> Option<String> {
    let own = old.rsplit('/').next().filter(|own| !own.is_empty())?;
    if let Some(parent) = parent {
        let itself = labels::renamed_path(parent, old, "").is_some();
        if itself || (proton && !labels::bridge_nest_ok(parent, Some(old))) {
            return None;
        }
    }
    let new = match parent {
        Some(parent) => format!("{parent}/{own}"),
        // The top, on Proton Mail Bridge, is its Folders or its Labels.
        None if proton => format!("{}/{own}", labels::in_proton(old)?.0.holder()),
        None => match holder {
            Some(holder) => format!("{holder}/{own}"),
            None => own.to_string(),
        },
    };
    let taken = names.iter().any(|name| name.eq_ignore_ascii_case(&new));
    (!taken).then_some(new)
}

impl Nimbra {
    /// The whole name of the label `view`: the shown account's, or one under All inboxes.
    pub(super) fn label_name_of(&self, view: View) -> Option<&str> {
        let View::Label(index) = view.base() else {
            return None;
        };
        if view.is_every() {
            self.every_labels.get(index).map(|l| l.name.as_str())
        } else {
            self.labels.get(index).map(|l| l.name.as_str())
        }
    }

    /// The labels kept inside the inbox ("INBOX/Work") have it as their top, as the label
    /// sheet has (`labels::with_holders`).
    fn inbox_holder(&self, view: View) -> Option<&str> {
        keyboard::inbox_holder(self.names_beside(view))
    }

    /// The names of the labels beside `view`'s: its account's own, keeping tags apart from
    /// folders.
    pub(super) fn names_beside(&self, view: View) -> Vec<&str> {
        let is_tag = self.is_tag_view(view);
        let own = self.labels_of(self.label_account_of(view)).iter();
        own.filter(|l| l.shared.is_none() && keyboard::is_tag(l) == is_tag)
            .map(|l| l.name.as_str())
            .collect()
    }

    /// The account the label `view` is in: the one shown, or under All inboxes its own.
    fn label_account_of(&self, view: View) -> &str {
        match view.base() {
            View::Label(index) if view.is_every() => (self.every_labels.get(index))
                .and_then(|l| l.ids.first())
                .map_or("", |(account, _)| account),
            _ => &self.account_id,
        }
    }

    /// The account of the label `view` is on Proton Mail Bridge.
    fn beside_on_proton(&self, view: View) -> bool {
        keyboard::on_bridge(self.labels_of(self.label_account_of(view)))
    }

    /// The name the label `dragged` gets inside `parent`, or at the top (`name_inside`).
    fn nested_name(&self, dragged: View, parent: Option<View>) -> Option<String> {
        if self.is_tag_view(dragged) || parent.is_some_and(|p| self.is_tag_view(p)) {
            return None;
        }
        let old = self.label_name_of(dragged)?;
        let parent = match parent {
            Some(parent) => Some(self.label_name_of(parent)?),
            None => None,
        };
        let proton = self.beside_on_proton(dragged);
        let holder = self.inbox_holder(dragged);
        name_inside(&self.names_beside(dragged), old, parent, proton, holder)
    }

    /// Where the label `dragged` can go on the row of `onto`, whose labels show when `open`.
    fn label_onto(&self, dragged: View, onto: View, open: bool) -> Onto {
        let (Some(from), Some(to)) = (self.label_name_of(dragged), self.label_name_of(onto)) else {
            return Onto::default();
        };
        // Nor on another account's, or across folders and tags, under All inboxes.
        if dragged == onto
            || self.label_account_of(dragged) != self.label_account_of(onto)
            || self.is_tag_view(dragged) != self.is_tag_view(onto)
        {
            return Onto::default();
        }
        let proton = self.beside_on_proton(dragged);
        let names = labels::with_holders(self.names_beside(dragged), proton);
        Onto {
            beside: labels::parent_of(from, &names).0 == labels::parent_of(to, &names).0,
            inside: self.nested_name(dragged, Some(onto)).is_some(),
            open,
        }
    }

    /// Laid over the row of `onto`, kept in `at`: while a label is held over it, what would
    /// become of it there. A line above or below, or the row lit to go inside.
    pub(super) fn drop_mark(
        &self,
        t: &Theme,
        onto: View,
        open: bool,
        at: Rc<Cell<Bounds<Pixels>>>,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let can = self
            .dragged_label
            .filter(|_| cx.has_active_drag())
            .map(|dragged| self.label_onto(dragged, onto, open));
        let (line, lit) = (t.violet, t.violet.opacity(0.14));
        let holding = self.nest_holding.clone();
        gpui::canvas(
            move |bounds, _, _| at.set(bounds),
            move |bounds, _, window, _| {
                let pointer = window.mouse_position();
                // Not over a row scrolled out of sight.
                let seen = bounds.intersect(&window.content_mask().bounds);
                let Some(mut place) = can
                    .filter(|_| seen.contains(&pointer))
                    .and_then(|can| can.place(pointer.y, bounds))
                else {
                    return;
                };
                // Inside only once held there (`HOLD`); until then, above or below. Drawn
                // again each frame meanwhile, so it lights when the time is up.
                if place == Place::Inside {
                    let now = Instant::now();
                    let since = match holding.get() {
                        Some((row, since, seen)) if row == onto && now - seen < HOLD_GAP => since,
                        _ => now,
                    };
                    holding.set(Some((onto, since, now)));
                    window.request_animation_frame();
                    if !held(&holding, onto, now) {
                        match can.and_then(|can| can.not_inside().place(pointer.y, bounds)) {
                            Some(beside) => place = beside,
                            None => return,
                        }
                    }
                }
                let zoom = crate::ui::zoom();
                let thick = px(2. * zoom);
                let edge = |y: Pixels| {
                    let left = gpui::point(bounds.left(), y - thick / 2.);
                    gpui::fill(
                        Bounds::new(left, gpui::size(bounds.size.width, thick)),
                        line,
                    )
                };
                window.paint_quad(match place {
                    Place::Above => edge(bounds.top() + thick / 2.),
                    Place::Below => edge(bounds.bottom() - thick / 2.),
                    Place::Inside => {
                        gpui::fill(bounds, lit).corner_radii(px(sidebar::NAV_RADIUS * zoom))
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }

    /// The label `dragged` let go at `y` on the row of `onto`, at `row`: whether it goes
    /// anywhere from there. Inside only if it was held there long enough (`HOLD`).
    pub(super) fn drop_label(
        &mut self,
        dragged: &sidebar::DraggedView,
        onto: View,
        open: bool,
        (y, row): (Pixels, Bounds<Pixels>),
        cx: &mut Context<Self>,
    ) -> bool {
        let held = held(&self.nest_holding, onto, Instant::now());
        self.nest_holding.set(None);
        let Some(label) = self.still_dragged(dragged) else {
            return false;
        };
        let can = self.label_onto(label, onto, open);
        let can = if held { can } else { can.not_inside() };
        match can.place(y, row) {
            Some(Place::Inside) => self.nest_label(dragged, Some(onto), cx),
            Some(place) => {
                self.place_label(label, onto, place == Place::Below, cx);
                true
            }
            None => false,
        }
    }

    /// The label at `dragged`'s place, if it is still the one that was picked up.
    fn still_dragged(&self, dragged: &sidebar::DraggedView) -> Option<View> {
        let (label, name) = (dragged.row.view()?, dragged.name.as_deref()?);
        (self.label_name_of(label) == Some(name)).then_some(label)
    }

    /// Puts the label `dragged` inside `parent`, or back at the top, on the server: it and
    /// the labels inside it are renamed, as the label sheet's "Nest under" does, and Undo
    /// takes it back. False where it cannot go.
    pub(super) fn nest_label(
        &mut self,
        dragged: &sidebar::DraggedView,
        parent: Option<View>,
        cx: &mut Context<Self>,
    ) -> bool {
        (self.still_dragged(dragged)).is_some_and(|label| self.nest_view(label, parent, cx))
    }

    /// Puts the label `dragged` inside `parent`, or back at the top (`nest_label`, and ⌥→
    /// and ⌥← in the sidebar). False where it cannot go.
    pub(super) fn nest_view(
        &mut self,
        dragged: View,
        parent: Option<View>,
        cx: &mut Context<Self>,
    ) -> bool {
        let (Some(name), Some(old)) = (
            self.nested_name(dragged, parent),
            self.label_name_of(dragged).map(str::to_string),
        ) else {
            return false;
        };
        let View::Label(index) = dragged.base() else {
            return false;
        };
        let labels = if dragged.is_every() {
            self.every_labels[index].ids.clone()
        } else {
            vec![(self.account_id.clone(), self.labels[index].id.clone())]
        };
        self.edit_label(labels, old, name, None, true, cx);
        true
    }

    /// Whether the label being dragged can go to the top, from its section's title.
    pub(super) fn can_unnest(&self, dragged: View) -> bool {
        self.nested_name(dragged, None).is_some()
    }

    /// Whether the label `view` can go inside `parent` (the top for none).
    pub(super) fn can_nest(&self, view: View, parent: Option<View>) -> bool {
        self.nested_name(view, parent).is_some()
    }

    /// The labels beside the label `view`, it too, in the sidebar's order: those under the
    /// same label as it, in its section (an IMAP account's tags apart from its folders).
    pub(super) fn labels_beside(&self, view: View) -> Vec<View> {
        let Some(name) = self.label_name_of(view) else {
            return Vec::new();
        };
        let proton = self.beside_on_proton(view);
        let names = labels::with_holders(self.names_beside(view), proton);
        let parent = labels::parent_of(name, &names).0;
        let tag = |v: View| match v.base() {
            View::Label(index) if v.is_every() => {
                self.every_label(index).is_some_and(|(_, l)| l.is_tag())
            }
            View::Label(index) => self.labels.get(index).is_some_and(mail::Label::is_tag),
            _ => false,
        };
        let bar = self.sidebar_now();
        bar.section(bar.label_list_of(view))
            .into_iter()
            .filter(|v| v.is_every() == view.is_every() && tag(*v) == tag(view))
            .filter(|v| {
                self.label_name_of(*v)
                    .is_some_and(|n| labels::parent_of(n, &names).0 == parent)
            })
            .collect()
    }

    /// The label the label `view` is in, as a row of the sidebar: None at the top, or in
    /// what only holds labels (the inbox, Proton Mail Bridge's Folders or Labels).
    pub(super) fn label_parent_view(&self, view: View) -> Option<View> {
        let name = self.label_name_of(view)?;
        let proton = self.beside_on_proton(view);
        let names = labels::with_holders(self.names_beside(view), proton);
        let parent = labels::parent_of(name, &names).0?;
        let bar = self.sidebar_now();
        bar.section(bar.label_list_of(view))
            .into_iter()
            .find(|v| v.is_every() == view.is_every() && self.label_name_of(*v) == Some(&parent))
    }

    /// Undo for a label dropped in another: back where it was, in each account it moved in.
    pub(super) fn undo_nest(&mut self, nested: Nested, cx: &mut Context<Self>) {
        // By name: an IMAP folder's id is its name, and changed with it.
        let labels = nested
            .accounts
            .iter()
            .filter_map(|account| {
                let label = self
                    .labels_of(account)
                    .iter()
                    .find(|l| l.name == nested.now)?;
                Some((account.clone(), label.id.clone()))
            })
            .collect();
        self.edit_label(labels, nested.now, nested.was, None, false, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 6] = [
        "Clients",
        "Clients/Acme",
        "Tech",
        "Tech/Charts",
        "Charts",
        "[Gmail]/Trash/Old",
    ];

    fn inside(old: &str, parent: Option<&str>) -> Option<String> {
        name_inside(&NAMES, old, parent, false, None)
    }

    #[test]
    fn a_label_keeps_its_own_name_where_it_goes() {
        assert_eq!(
            inside("Clients", Some("Tech")).as_deref(),
            Some("Tech/Clients")
        );
        assert_eq!(
            inside("Clients/Acme", Some("Tech")).as_deref(),
            Some("Tech/Acme")
        );
        assert_eq!(inside("Clients/Acme", None).as_deref(), Some("Acme"));
        // One whose parents are not listed leaves them behind.
        assert_eq!(
            inside("[Gmail]/Trash/Old", Some("Tech")).as_deref(),
            Some("Tech/Old")
        );
    }

    #[test]
    fn a_label_does_not_go_where_it_cannot() {
        // In itself, or a label inside it.
        assert_eq!(inside("Clients", Some("Clients")), None);
        assert_eq!(inside("Clients", Some("Clients/Acme")), None);
        // Where it is already.
        assert_eq!(inside("Clients/Acme", Some("Clients")), None);
        assert_eq!(inside("Clients", None), None);
        // Where another has its name.
        assert_eq!(inside("Charts", Some("Tech")), None);
        assert_eq!(inside("Tech/Charts", None), None);
    }

    #[test]
    fn on_proton_a_folder_stays_a_folder() {
        let names = ["Folders/A", "Folders/A/B", "Folders/C", "Labels/Todo"];
        let inside = |old, parent| name_inside(&names, old, parent, true, None);
        assert_eq!(
            inside("Folders/C", Some("Folders/A")).as_deref(),
            Some("Folders/A/C")
        );
        assert_eq!(inside("Folders/A/B", None).as_deref(), Some("Folders/B"));
        assert_eq!(inside("Folders/C", Some("Labels/Todo")), None);
        assert_eq!(inside("Labels/Todo", Some("Folders/A")), None);
        assert_eq!(inside("Labels/Todo", None), None);
    }

    #[test]
    fn where_folders_are_kept_in_the_inbox_the_top_is_inside_it() {
        let names = ["INBOX/Work", "INBOX/Work/Old", "INBOX/Home"];
        let inside = |old, parent| name_inside(&names, old, parent, false, Some("INBOX"));
        // Back to the top stays in the inbox, never out of it.
        assert_eq!(inside("INBOX/Work/Old", None).as_deref(), Some("INBOX/Old"));
        assert_eq!(inside("INBOX/Home", None), None, "it is at the top already");
        assert_eq!(
            inside("INBOX/Home", Some("INBOX/Work")).as_deref(),
            Some("INBOX/Work/Home")
        );
    }

    #[test]
    fn a_label_goes_inside_only_once_held_there() {
        let holding: Holding = Default::default();
        let (onto, other) = (View::Label(1), View::Label(2));
        let now = Instant::now();
        assert!(!held(&holding, onto, now), "nothing held yet");
        holding.set(Some((onto, now, now)));
        assert!(!held(&holding, onto, now + HOLD / 2), "not long enough");
        assert!(held(&holding, onto, now + HOLD), "held long enough");
        assert!(!held(&holding, other, now + HOLD), "held over another row");
        // Not held: a row that would take it inside is above or below only.
        let can = Onto {
            beside: true,
            inside: true,
            open: false,
        };
        let row = Bounds::new(gpui::point(px(0.), px(100.)), gpui::size(px(200.), px(30.)));
        assert_eq!(can.place(px(115.), row), Some(Place::Inside));
        assert_eq!(can.not_inside().place(px(112.), row), Some(Place::Above));
        assert_eq!(can.not_inside().place(px(118.), row), Some(Place::Below));
    }

    #[test]
    fn the_middle_of_a_row_is_inside_and_its_edges_beside() {
        let row = Bounds::new(gpui::point(px(0.), px(100.)), gpui::size(px(200.), px(40.)));
        let can = |beside, inside, open| Onto {
            beside,
            inside,
            open,
        };
        let at = |can: Onto, y: f32| can.place(px(y), row);
        let both = can(true, true, false);
        assert_eq!(at(both, 104.), Some(Place::Above));
        assert_eq!(at(both, 120.), Some(Place::Inside));
        assert_eq!(at(both, 136.), Some(Place::Below));
        assert_eq!(at(both, 141.), None);
        // Not beside it: the whole row is inside.
        assert_eq!(at(can(false, true, false), 104.), Some(Place::Inside));
        // Not inside: above or below, whichever is nearer.
        assert_eq!(at(can(true, false, false), 115.), Some(Place::Above));
        assert_eq!(at(can(true, false, false), 125.), Some(Place::Below));
        // Its labels show under it: its lower edge is inside too.
        assert_eq!(at(can(true, true, true), 136.), Some(Place::Inside));
        assert_eq!(at(Onto::default(), 120.), None);
    }
}

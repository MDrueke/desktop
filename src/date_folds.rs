//! The list's date groups (Today, Last week, October) folded away under their heading, with a
//! click on it. Each list has its own, until the day changes or Nimbra quits: kept longer,
//! tomorrow's mail would come in under a Today folded yesterday.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use gpui::Context;

use super::list::{Section, Slot, slot_top};
use super::sidebar::FOLD;
use super::{Nimbra, View};
use crate::ui::to_screen;
use crate::when::Age;

/// The list a group is folded in: a mailbox (or label) of an account, a search, or the
/// conversations of a sender's open group.
#[derive(Clone, PartialEq, Eq)]
struct ListKey {
    account: String,
    mailbox: View,
    search: Option<String>,
    group: Option<String>,
}

#[derive(Default)]
pub(super) struct DateFolds {
    folded: Vec<(ListKey, Age)>,
    /// The list and group folding or unfolding, since when, and the fold's number.
    moving: Option<(ListKey, Age, Instant, usize)>,
}

/// What folding leaves of the rows listed.
#[derive(Clone, Default)]
pub(super) struct FoldedDates {
    /// The groups folded away, newest first: each has its heading, and no row.
    pub ages: Vec<Age>,
    /// The open conversation, when it is in one of them: it has no row either.
    pub open: Option<usize>,
    /// The list, as far as it is loaded, ends with one of them.
    pub at_end: bool,
}

impl Nimbra {
    fn list_key(&self) -> ListKey {
        let searched = self.mailbox.base() == View::Search;
        let account = if self.mailbox.is_every() {
            self.settings.active_space_id().to_string()
        } else {
            self.account_id.clone()
        };
        ListKey {
            account,
            mailbox: self.mailbox,
            search: searched.then(|| self.query.clone()),
            group: self.open_entry().map(str::to_string),
        }
    }

    /// Whether a group is folded in any list: until then nothing is asked of each row.
    pub(super) fn folds_dates(&self) -> bool {
        !self.date_folds.folded.is_empty()
    }

    /// The list ends with a date folded away, and what is older comes from the server: it
    /// loads once the group is opened. Read from the mail kept here, it costs next to nothing.
    pub(super) fn ends_folded(&self) -> bool {
        !self.pages_here && self.folded_dates().at_end
    }

    pub(super) fn date_folded(&self, age: Age) -> bool {
        if !self.folds_dates() {
            return false;
        }
        let list = self.list_key();
        self.date_folds
            .folded
            .iter()
            .any(|(of, folded)| *folded == age && *of == list)
    }

    fn date_moving_in(&self, list: &ListKey) -> Option<(Age, usize)> {
        let (of, age, at, n) = self.date_folds.moving.as_ref()?;
        (at.elapsed() < FOLD && of == list).then_some((*age, *n))
    }

    /// The group folding or unfolding right now, and the fold's number.
    pub(super) fn date_moving(&self) -> Option<(Age, usize)> {
        self.date_folds.moving.as_ref()?;
        self.date_moving_in(&self.list_key())
    }

    /// Takes the rows of the groups folded away out of `rows`, all those listed. The open
    /// conversation stays, as in a folded section: the reader and the keys go on from it.
    pub(super) fn fold_dates(&self, rows: &mut Vec<usize>) -> FoldedDates {
        if !self.folds_dates() {
            return FoldedDates::default();
        }
        let list = self.list_key();
        let moving = self.date_moving_in(&list).map(|(age, _)| age);
        let away: Vec<Age> = self
            .date_folds
            .folded
            .iter()
            .filter(|(of, age)| *of == list && Some(*age) != moving)
            .map(|(_, age)| *age)
            .collect();
        if away.is_empty() {
            return FoldedDates::default();
        }
        // A sender's conversations are all listed where the newest is.
        let groups = self.sender_groups_in(rows);
        let newest: HashMap<usize, usize> = groups
            .iter()
            .flat_map(|g| g.rows.iter().map(|&i| (i, g.rows[0])))
            .collect();
        let of_group: Option<HashSet<usize>> = self
            .open_entry()
            .map(|entry| self.rows_of(entry, rows).into_iter().collect());
        let mut folded = FoldedDates::default();
        let mut last_open = None;
        rows.retain(|&i| {
            // Read beyond the list, or beside an open group: it has no row to fold.
            let unlisted = match &of_group {
                Some(group) => !group.contains(&i),
                None => self.mails[i].beyond && !newest.contains_key(&i),
            };
            if unlisted || self.section_at(i) == Section::Starred {
                return true;
            }
            let age = self.mails[newest.get(&i).copied().unwrap_or(i)].age;
            if !away.contains(&age) {
                last_open = last_open.max(Some(age.rank()));
                return true;
            }
            if !folded.ages.contains(&age) {
                folded.ages.push(age);
            }
            if i == self.selected {
                folded.open = Some(i);
            }
            i == self.selected
        });
        folded.ages.sort_by_key(|age| age.rank());
        folded.at_end = folded
            .ages
            .last()
            .is_some_and(|age| Some(age.rank()) > last_open);
        folded
    }

    /// Folds a date's group away, or back. An open conversation folded away stays open; one
    /// picked no longer is, so that nothing acts on what is out of view.
    pub(super) fn toggle_date(&mut self, age: Age, cx: &mut Context<Self>) {
        let list = self.list_key();
        let folded = &mut self.date_folds.folded;
        let was = folded.len();
        folded.retain(|(of, a)| !(*a == age && *of == list));
        let folds = folded.len() == was;
        // Its heading is pinned at the top, over its rows: it stays there, and the next group
        // comes up under it at once.
        let pinned = folds
            .then(|| self.heading_top(age))
            .flatten()
            .filter(|top| -self.list_scroll.offset().y > to_screen(*top));
        if folds {
            self.date_folds.folded.push((list.clone(), age));
        }
        self.date_folds.moving = None;
        if folds {
            self.drop_folded_picks();
        }
        if let Some(top) = pinned {
            self.list_scroll
                .set_offset(gpui::point(gpui::px(0.), -to_screen(top)));
        } else if !crate::system::reduces_motion() {
            self.move_date(list, age, cx);
        }
        cx.notify();
    }

    /// Where a date's heading starts in what the list scrolls.
    fn heading_top(&self, age: Age) -> Option<f32> {
        let slots = self.list_slots(&self.shown_rows());
        let k = slots.iter().position(|s| *s == Slot::Header(age))?;
        Some(self.list_lead() + slot_top(&slots, k, self.row_height()))
    }

    /// Its rows shrink or grow as they fade, then once folded leave the list.
    fn move_date(&mut self, of: ListKey, age: Age, cx: &mut Context<Self>) {
        self.fold_gen += 1;
        self.date_folds.moving = Some((of, age, Instant::now(), self.fold_gen));
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(FOLD + Duration::from_millis(20))
                .await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    fn drop_folded_picks(&mut self) {
        if self.picked.is_empty() {
            return;
        }
        let listed = self.all_listed();
        let mut left = listed.clone();
        let open = self.fold_dates(&mut left).open;
        let left: HashSet<usize> = left.into_iter().filter(|i| open != Some(*i)).collect();
        for i in listed {
            if !left.contains(&i) {
                self.picked.remove(&i);
            }
        }
        if self.pick_end.is_some_and(|end| !self.picked.contains(&end)) {
            self.pick_end = None;
        }
    }

    /// Another day: what was Today is Yesterday, and every group is shown again.
    pub(super) fn unfold_dates(&mut self) {
        self.date_folds = DateFolds::default();
    }
}

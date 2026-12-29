//! The tint each of the list's rows has by the colour rules (`crate::color_rules`), worked
//! out once and remembered until something it was worked out from changes.

use std::collections::HashMap;

use chrono::NaiveDate;
use gpui::SharedString;
use nimbra_core::mail::View;

use super::Nimbra;
use super::list::row_id;
use crate::color_rules::{About, Ready, Tint};
use crate::color_rules_kept;
use crate::data::{Mail, Row, Shared};
use crate::i18n::Language;
use crate::theme::Theme;

/// The most rows remembered. Past it they are forgotten, and worked out again as drawn.
const MOST: usize = 2000;

/// The rows' tints, and what they were worked out from.
#[derive(Default)]
pub(super) struct RowTints {
    /// The rules' revision, and the language their searches were read in.
    rules: Option<(u64, Language)>,
    /// The rules, read once. None when there are none.
    ready: Option<Ready>,
    /// The day, and the mailbox and account shown: another list starts afresh, so what its
    /// rows held is let go of.
    list: Option<(NaiveDate, View, String)>,
    accounts: HashMap<String, Account>,
    /// How many rows were worked out.
    #[cfg(test)]
    pub(super) worked_out: usize,
}

/// An account's rows, by `row_id`, and what of the account they were worked out from.
#[derive(Default)]
struct Account {
    own: Vec<String>,
    /// The labels' names and ids; none when no rule reads labels.
    labels: Vec<(String, String)>,
    /// Each tint with the row it is of. Holding the row makes a change to it a new copy at
    /// another address, so the same address is the same row, unchanged.
    rows: HashMap<usize, (Shared<Row>, Option<Tint>)>,
}

impl RowTints {
    /// Lets go of everything remembered, the rows' mail with it.
    pub(super) fn forget(&mut self) {
        self.rules = None;
        self.ready = None;
        self.list = None;
        self.accounts.clear();
    }

    /// The rules as they are now, read again only once they or the language change. None
    /// when none is on.
    fn ready(&mut self) -> Option<&Ready> {
        let rules = (color_rules_kept::revision(), crate::i18n::language());
        if self.rules != Some(rules) {
            self.forget();
            self.rules = Some(rules);
            self.ready =
                color_rules_kept::read(|rules| Ready::new(rules, &crate::when::date_words()))
                    .filter(|ready| !ready.is_empty());
        }
        self.ready.as_ref()
    }
}

impl Nimbra {
    /// Whether any colour rule is on, so rows may be tinted. Never in a Windows contrast
    /// theme, which has no tints.
    pub(super) fn color_rules_on(&self) -> bool {
        self.row_tints.borrow_mut().ready().is_some()
            && crate::integration::display_options()
                .forced_colors
                .is_none()
    }

    /// The tint a row has: the colour rules', but none on mail warned about as a scam, which
    /// a colour could pass off as someone known.
    pub(super) fn row_tint(&self, mail: &Mail) -> Option<Tint> {
        // Not remembered with the tint: the warning also turns on what is known of senders.
        self.rules_tint(mail).filter(|_| !self.scam_warned(mail))
    }

    /// The tint the colour rules give a row.
    fn rules_tint(&self, mail: &Mail) -> Option<Tint> {
        let mut tints = self.row_tints.borrow_mut();
        let tints = &mut *tints;
        tints.ready()?;
        let ready = tints.ready.as_ref()?;

        let (day, mailbox) = (today(), self.mailbox);
        if !tints
            .list
            .as_ref()
            .is_some_and(|(d, m, a)| (*d, *m) == (day, mailbox) && *a == self.account_id)
        {
            tints.accounts.clear();
            tints.list = Some((day, mailbox, self.account_id.clone()));
        }

        let id = self.account_of(mail);
        let own = self.own_addresses(id);
        let labels = if ready.uses_labels() {
            self.labels_of(id)
        } else {
            &[]
        };
        let same = tints.accounts.get(id).is_some_and(|account| {
            account.own == own
                && account
                    .labels
                    .iter()
                    .map(|(name, id)| (name, id))
                    .eq(labels.iter().map(|label| (&label.name, &label.id)))
        });
        if !same {
            let labels = labels.iter().map(|l| (l.name.clone(), l.id.clone()));
            let account = Account {
                own,
                labels: labels.collect(),
                rows: HashMap::new(),
            };
            tints.accounts.insert(id.to_string(), account);
        }

        let key = row_id(mail, id);
        let kept = tints.accounts.get(id).and_then(|a| a.rows.get(&key));
        if let Some((row, tint)) = kept
            && std::ptr::eq(row.as_ptr(), mail.row.as_ptr())
        {
            return *tint;
        }
        let tint = self.with_about(mail, |about| ready.tint(mail, about));
        #[cfg(test)]
        {
            tints.worked_out += 1;
        }
        if tints.accounts.values().map(|a| a.rows.len()).sum::<usize>() >= MOST {
            for account in tints.accounts.values_mut() {
                account.rows.clear();
            }
        }
        if let Some(account) = tints.accounts.get_mut(id) {
            account.rows.insert(key, (mail.row.clone(), tint));
        }
        tint
    }

    /// The tint a row is drawn in, with the theme for it: none in a Windows contrast theme.
    pub(super) fn tinted_row(&self, t: &Theme, mail: &Mail) -> Option<(Tint, Theme)> {
        let tint = self.row_tint(mail)?;
        Some((tint, t.tinted(tint)?))
    }

    /// Runs `f` with what the colour rules judge a row by: its own account's addresses and
    /// labels.
    pub(super) fn with_about<T>(&self, mail: &Mail, f: impl FnOnce(&About) -> T) -> T {
        let account = self.account_of(mail);
        let own = self.own_addresses(account);
        let label = |name: &str| {
            let name = name.to_lowercase();
            self.labels_of(account)
                .iter()
                .find(|label| label.name.to_lowercase() == name)
                .map(|label| label.id.clone())
        };
        f(&About {
            own: &own,
            lists_recipients: self.lists_recipients(),
            today: today(),
            label: &label,
        })
    }
}

/// A tint's name in the language shown ("red").
pub(super) fn tint_name(tint: Tint) -> SharedString {
    match tint {
        Tint::Red => t!("color-rules-red"),
        Tint::Orange => t!("color-rules-orange"),
        Tint::Yellow => t!("color-rules-yellow"),
        Tint::Green => t!("color-rules-green"),
        Tint::Teal => t!("color-rules-teal"),
        Tint::Blue => t!("color-rules-blue"),
        Tint::Purple => t!("color-rules-purple"),
        Tint::Pink => t!("color-rules-pink"),
    }
}

#[cfg(test)]
thread_local! {
    /// The day a test says it is.
    pub(super) static DAY: std::cell::Cell<Option<NaiveDate>> = const { std::cell::Cell::new(None) };
}

fn today() -> NaiveDate {
    #[cfg(test)]
    if let Some(day) = DAY.get() {
        return day;
    }
    crate::when::now_local().date_naive()
}

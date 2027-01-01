//! How the message list is laid out (Settings › Appearance): beside the reading pane or
//! across the window (no split), how tall its rows are, what sets them apart, and whether
//! the inbox lists its starred threads first. Kept next to the settings.

use gpui::SharedString;
use nimbra_core::mail::View;
use serde::{Deserialize, Serialize};

/// How tall a list row is: Default has the sender above the subject. Comfortable and
/// Compact bring them closer beside the reading pane, and put a row on one line with no
/// split (`RowText::with_density`). The open conversation's head and its messages' lines
/// follow it too (`Density::space`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    #[default]
    Default,
    Comfortable,
    Compact,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Default, Density::Comfortable, Density::Compact];

    /// What a space between lines, `default` points at the default density, is at this one.
    pub fn space(self, default: f32) -> f32 {
        match self {
            Density::Default => default,
            Density::Comfortable => (default * 0.75).round(),
            Density::Compact => (default * 0.5).round(),
        }
    }
}

/// What sets a message apart from the one above it: only the gap, a line in the gap, or a
/// faint background behind every other one. None of them moves a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Separation {
    #[default]
    None,
    Lines,
    Stripes,
}

impl Separation {
    pub const ALL: [Separation; 3] = [Separation::None, Separation::Lines, Separation::Stripes];
}

/// Where a row past the bottom of the list lands when the keys step to it: at the bottom, the
/// list moving by a row at each step, or at its middle or top, so what comes next shows too
/// and the list is still for the rows after it (`list::reveal_scroll`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Landing {
    Top,
    Middle,
    #[default]
    Bottom,
}

impl Landing {
    pub const ALL: [Landing; 3] = [Landing::Top, Landing::Middle, Landing::Bottom];
}

/// What Inbox zero shows over its horizon: the sun or the moon where the clock puts it, or
/// the Classic "Inbox zero." headline in the serif, with the line of the day in its italic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ZeroLook {
    #[default]
    Daylight,
    Classic,
}

/// A look a later version added reads as the sun and the moon, so the rest of the layout
/// kept beside it stays as it was.
impl<'de> Deserialize<'de> for ZeroLook {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(from)?.as_str() {
            "classic" => ZeroLook::Classic,
            _ => ZeroLook::Daylight,
        })
    }
}

/// What the mailboxes every account has are called: Nimbra's names, or those another mail
/// app gave them. Nothing moves on the server.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MailboxNames {
    #[default]
    Nimbra,
    AppleMail,
    Outlook,
}

impl MailboxNames {
    pub const ALL: [MailboxNames; 3] = [
        MailboxNames::Nimbra,
        MailboxNames::AppleMail,
        MailboxNames::Outlook,
    ];

    /// What `view` is called in the app these names come from, where it is not as Nimbra
    /// calls it.
    pub fn called(self, view: View) -> Option<SharedString> {
        use MailboxNames::{AppleMail, Nimbra, Outlook};
        Some(match (self, view) {
            (Nimbra, _) => return None,
            (AppleMail | Outlook, View::Done) => t!("app-view-archive"),
            (AppleMail, View::Spam) => t!("app-view-junk"),
            (Outlook, View::Spam) => t!("app-view-junk-email"),
            (Outlook, View::Sent) => t!("app-view-sent-items"),
            (Outlook, View::Trash) => t!("app-view-deleted-items"),
            _ => return None,
        })
    }
}

/// The mark on an email to come back to: Nimbra's star, or a flag as in Apple Mail and
/// Outlook (`flags`). Mail servers have one mark for both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    #[default]
    Star,
    Flag,
}

impl Mark {
    pub const ALL: [Mark; 2] = [Mark::Star, Mark::Flag];
}

impl ZeroLook {
    pub const ALL: [ZeroLook; 2] = [ZeroLook::Daylight, ZeroLook::Classic];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListLook {
    /// The list across the window; an opened conversation takes its place until Esc.
    pub no_split: bool,
    /// The reading pane under the list rather than on its right. No split wins over it.
    pub below: bool,
    /// How tall the list was dragged over the reading pane, in points; None until it is.
    pub list_height: Option<f32>,
    pub density: Density,
    pub separation: Separation,
    /// Inbox type: the inbox's starred threads in a section of their own, above the rest.
    pub starred_first: bool,
    /// In a list of several accounts, each row marked with its account's colour.
    pub account_colors: bool,
    /// Unread mail bolder, read mail quieter and the unread dot larger.
    pub unread_stand_out: bool,
    /// Under Unread, a conversation read there stays listed until the list is come back to.
    pub keep_read: bool,
    /// With the subject on its own line, the start of the email on two lines under it, in
    /// the height one took (`RowText::with_two_line_preview`).
    pub two_line_preview: bool,
    /// What Inbox zero shows: the list's empty inbox, in every account and All inboxes.
    pub zero: ZeroLook,
    /// Conversations' notes only in the reader, not under their rows (`notes`).
    pub hide_row_notes: bool,
    /// Attached files with their icon in their cards, not their picture (`file_pictures`).
    pub no_file_pictures: bool,
    /// The notes' colour, as `0xrrggbb` from the labels' colours; None for yellow.
    pub note_color: Option<u32>,
    /// In every account's inboxes, the same email in several accounts is one row
    /// (`dedup::deduplicate`), and what is done to it is done to each copy. Off unless
    /// turned on.
    pub deduplicate_mail: bool,
    /// The conversations with one person or service share a row (`grouped_list`). Off
    /// unless turned on.
    pub group_by_sender: bool,
    /// Where a row stepped to past the bottom lands.
    pub landing: Landing,
    /// The reading toolbar's buttons with their words, and Reply, Reply all and Forward
    /// among them, where there is room.
    pub worded_buttons: bool,
    /// Over rows of one line, what each column is.
    pub column_titles: bool,
    /// Each row's checkbox in its picture's place, not only under the pointer.
    pub checkboxes: bool,
    pub names: MailboxNames,
    pub mark: Mark,
}

impl ListLook {
    /// Rows as wide as the window: with no split, and over the reading pane.
    pub fn across(&self) -> bool {
        self.no_split || self.below
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("list.json")
}

pub fn load() -> ListLook {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Blocking: call it off the main thread.
pub fn save(look: ListLook) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    let written = serde_json::to_vec(&look)
        .map_err(std::io::Error::other)
        .and_then(|json| crate::folders::write_whole(&path, &json));
    if written.is_err() {
        eprintln!("nimbra: could not save the list's layout");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_older_file_reads_as_the_split_list() {
        let none: ListLook = serde_json::from_str("{}").unwrap();
        assert_eq!(none, ListLook::default());
        assert!(!none.no_split);
        let kept: ListLook =
            serde_json::from_str(r#"{"no_split":true,"density":"compact"}"#).unwrap();
        assert!(kept.no_split && !kept.below);
        assert_eq!(kept.density, Density::Compact);
        let kept: ListLook = serde_json::from_str(r#"{"below":true,"list_height":280.0}"#).unwrap();
        assert!(kept.below && kept.across());
        assert_eq!(kept.list_height, Some(280.));
        assert!(!kept.starred_first);
        assert_eq!(kept.separation, Separation::None);
        let kept: ListLook = serde_json::from_str(r#"{"separation":"stripes"}"#).unwrap();
        assert_eq!(kept.separation, Separation::Stripes);
        assert_eq!(none.landing, Landing::Bottom);
        let kept: ListLook = serde_json::from_str(r#"{"landing":"middle"}"#).unwrap();
        assert_eq!(kept.landing, Landing::Middle);
        // The calm list stays the default; each emphasis is its own choice.
        assert!(!none.two_line_preview && !none.account_colors);
        let kept: ListLook = serde_json::from_str(r#"{"two_line_preview":true}"#).unwrap();
        assert!(kept.two_line_preview && !kept.account_colors);
        let kept: ListLook = serde_json::from_str(r#"{"account_colors":true}"#).unwrap();
        assert!(kept.account_colors && !kept.two_line_preview);
        assert!(!none.unread_stand_out);
        let kept: ListLook =
            serde_json::from_str(r#"{"unread_stand_out":true,"account_colors":true}"#).unwrap();
        assert!(kept.account_colors && kept.unread_stand_out && !kept.two_line_preview);
    }

    #[test]
    fn inbox_zero_keeps_the_sun_and_moon_unless_classic_was_picked() {
        let none: ListLook = serde_json::from_str("{}").unwrap();
        assert_eq!(none.zero, ZeroLook::Daylight);
        let kept: ListLook = serde_json::from_str(r#"{"zero":"classic"}"#).unwrap();
        assert_eq!(kept.zero, ZeroLook::Classic);
        let again: ListLook = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        assert_eq!(again.zero, ZeroLook::Classic);
        // A look this version doesn't know leaves the rest of the layout as it was kept.
        let unknown: ListLook =
            serde_json::from_str(r#"{"zero":"aurora","no_split":true}"#).unwrap();
        assert_eq!(unknown.zero, ZeroLook::Daylight);
        assert!(unknown.no_split);
    }

    #[test]
    fn combining_duplicates_is_off_until_turned_on_and_is_kept() {
        let none: ListLook = serde_json::from_str("{}").unwrap();
        assert!(!none.deduplicate_mail);
        assert_eq!(none, ListLook::default());
        let on = ListLook {
            deduplicate_mail: true,
            ..ListLook::default()
        };
        let json = serde_json::to_string(&on).unwrap();
        assert_eq!(serde_json::from_str::<ListLook>(&json).unwrap(), on);
    }

    #[test]
    fn density_space_scales_and_rounds_for_each_density() {
        for (default, comfortable, compact) in [
            (40., 30., 20.),
            (22., 17., 11.),
            (16., 12., 8.),
            (14., 11., 7.),
            (12., 9., 6.),
            (10., 8., 5.),
        ] {
            assert_eq!(Density::Default.space(default), default);
            assert_eq!(Density::Comfortable.space(default), comfortable);
            assert_eq!(Density::Compact.space(default), compact);
        }
    }
}

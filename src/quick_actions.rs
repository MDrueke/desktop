//! Quick actions: several steps (read, star, tags, a move) on the open or picked
//! conversations with one key, made in Settings › Shortcuts. Here is what they are, how they
//! are kept on this computer and what a run would do to a conversation (`plan`); running
//! them is in `quick_run.rs`.
//!
//! Folders and tags are kept by the name they are shown with and looked up in each
//! conversation's own account, so one action serves every account that has them.

use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, RwLock};

use chrono::{DateTime, Datelike, Local};
use gpui::KeyBinding;
use nimbra_core::snooze::{self, MenuTime};
use serde::{Deserialize, Serialize};

/// Runs the quick action with this id: what its key does.
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = nimbra, no_json)]
pub struct RunQuickAction(pub String);

/// The longest name kept, and the most actions.
pub const LONGEST_NAME: usize = 60;
const MOST: usize = 100;
/// The most tags one puts on or takes off, and the longest name of a tag or folder: far
/// past any real one, for a file from elsewhere (a settings backup).
const MOST_TAGS: usize = 50;
const LONGEST_PLACE: usize = 500;

/// One quick action. Each step is a state to set, never a toggle, so running it again
/// changes nothing more.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QuickAction {
    pub id: String,
    pub name: String,
    /// Its key as `shortcuts::normalize` writes it. One a shortcut has now is kept here but
    /// not in effect (`key_of`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Marked read (true) or unread (false).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<bool>,
    /// Starred (true) or not (false).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub star: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remove_tags: Vec<String>,
    /// Also put into the folder (or Gmail label) of this name, wherever it goes itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_to: Option<String>,
    /// Its attachments are saved to this folder of the computer (or its network) before
    /// anything else is done. Kept as it is, though it may not be there (a backup from
    /// another computer): without the step, the mail would be put away with nothing saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save_to: Option<String>,
    /// Snoozed, or reminded of when nobody replies: out of the inbox, and back then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind: Option<Remind>,
    #[serde(default)]
    pub then: Then,
}

/// When a conversation comes back: the snooze menu's times (`snooze::menu_times`), worked
/// out when the action runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Remind {
    /// At 18:00, or in three hours once it is too late for that.
    LaterToday,
    TomorrowMorning,
    /// The next Saturday to come.
    Weekend,
    NextWeek,
    NoReplyInThreeDays,
    NoReplyInAWeek,
}

impl Remind {
    pub const ALL: [Remind; 6] = [
        Remind::LaterToday,
        Remind::TomorrowMorning,
        Remind::Weekend,
        Remind::NextWeek,
        Remind::NoReplyInThreeDays,
        Remind::NoReplyInAWeek,
    ];

    /// As the snooze menu calls it.
    pub fn label(self) -> gpui::SharedString {
        match self {
            Remind::LaterToday => t!("actions-snooze-later-today"),
            Remind::TomorrowMorning => t!("actions-snooze-tomorrow-morning"),
            Remind::Weekend => t!("actions-snooze-this-weekend"),
            Remind::NextWeek => t!("actions-snooze-next-week"),
            Remind::NoReplyInThreeDays => t!("actions-snooze-no-reply-three-days"),
            Remind::NoReplyInAWeek => t!("actions-snooze-no-reply-week"),
        }
    }

    /// It comes back only if nobody replied.
    pub fn no_reply(self) -> bool {
        matches!(self, Remind::NoReplyInThreeDays | Remind::NoReplyInAWeek)
    }

    /// When that is, from `now`.
    pub fn when(self, now: DateTime<Local>) -> DateTime<Local> {
        let is = |kind: MenuTime| match self {
            Remind::LaterToday => matches!(kind, MenuTime::LaterToday | MenuTime::InThreeHours),
            Remind::TomorrowMorning => kind == MenuTime::TomorrowMorning,
            Remind::Weekend => kind == MenuTime::ThisWeekend,
            Remind::NextWeek => kind == MenuTime::NextWeek,
            Remind::NoReplyInThreeDays => kind == MenuTime::NoReplyInThreeDays,
            Remind::NoReplyInAWeek => kind == MenuTime::NoReplyInAWeek,
        };
        let offered = snooze::menu_times(now).into_iter().find(|(k, _)| is(*k));
        // From Friday on the menu has no weekend: the Saturday after today.
        let saturday = || {
            let to_saturday = 5 - i64::from(now.weekday().num_days_from_monday());
            let days = if to_saturday > 0 {
                to_saturday
            } else {
                to_saturday + 7
            };
            let day = now.date_naive() + chrono::Duration::days(days);
            snooze::day_time(day, (9, 0), now)
        };
        offered
            .map(|(_, when)| when)
            .or_else(saturday)
            .unwrap_or(now + chrono::Duration::days(1))
    }
}

/// Where the conversation goes, after everything else.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Then {
    #[default]
    Stay,
    Archive,
    /// Into the folder (or Gmail label) of this name.
    Move(String),
}

impl QuickAction {
    /// It does something.
    pub fn has_steps(&self) -> bool {
        self.read.is_some()
            || self.star.is_some()
            || !self.add_tags.is_empty()
            || !self.remove_tags.is_empty()
            || self.copy_to.is_some()
            || self.save_to.is_some()
            || self.remind.is_some()
            || self.then != Then::Stay
    }

    /// Its steps in a line, in the order they are done: "Mark read · Add Todo · Move to
    /// GitHub".
    pub fn steps_line(&self) -> String {
        let mut steps: Vec<gpui::SharedString> = Vec::new();
        steps.extend(self.save_to.as_ref().map(|folder| {
            let folder = crate::saving::folder_name(std::path::Path::new(folder));
            t!("quick-sum-save", folder = folder)
        }));
        steps.extend(self.read.map(|read| match read {
            true => t!("quick-mark-read"),
            false => t!("quick-mark-unread"),
        }));
        steps.extend(self.star.map(|star| match star {
            true => t!("quick-star-on"),
            false => t!("quick-star-off"),
        }));
        let tags = |tags: &[String]| tags.join(", ");
        if !self.add_tags.is_empty() {
            steps.push(t!("quick-sum-add", tags = tags(&self.add_tags)));
        }
        if !self.remove_tags.is_empty() {
            steps.push(t!("quick-sum-remove", tags = tags(&self.remove_tags)));
        }
        if let Some(folder) = &self.copy_to {
            steps.push(t!("quick-sum-copy", folder = folder.as_str()));
        }
        steps.extend(self.remind.map(|remind| match remind.no_reply() {
            true => remind.label(),
            false => t!("quick-sum-snooze", when = remind.label()),
        }));
        match &self.then {
            Then::Stay => {}
            Then::Archive => steps.push(t!("quick-then-archive")),
            Then::Move(folder) => steps.push(t!("quick-sum-move", folder = folder.as_str())),
        }
        steps.join(" · ")
    }

    /// It goes by a folder or tag of the account.
    pub fn names_places(&self) -> bool {
        let moves = matches!(self.then, Then::Move(_));
        moves || self.copy_to.is_some() || !self.add_tags.is_empty() || !self.remove_tags.is_empty()
    }

    /// As it is kept: names trimmed, no empty or repeated tag, none both added and removed.
    fn tidied(mut self) -> Option<QuickAction> {
        fn tags(list: Vec<String>, but: &[String]) -> Vec<String> {
            let mut kept: Vec<String> = Vec::new();
            for tag in list {
                if kept.len() == MOST_TAGS {
                    break;
                }
                let tag = tag.trim().to_string();
                if !tag.is_empty()
                    && tag.len() <= LONGEST_PLACE
                    && !kept.contains(&tag)
                    && !but.contains(&tag)
                {
                    kept.push(tag);
                }
            }
            kept
        }
        self.save_to = self.save_to.filter(|folder| !folder.trim().is_empty());
        self.name = self.name.trim().chars().take(LONGEST_NAME).collect();
        self.key = self.key.as_deref().and_then(crate::shortcuts::normalize);
        self.add_tags = tags(self.add_tags, &[]);
        self.remove_tags = tags(self.remove_tags, &self.add_tags);
        if let Then::Move(folder) = &mut self.then {
            *folder = folder.trim().to_string();
            if folder.is_empty() || folder.len() > LONGEST_PLACE {
                self.then = Then::Stay;
            }
        }
        // Where it moves to, it is already.
        self.copy_to = self
            .copy_to
            .map(|folder| folder.trim().to_string())
            .filter(|folder| !folder.is_empty() && folder.len() <= LONGEST_PLACE)
            .filter(|folder| self.then != Then::Move(folder.clone()));
        (!self.id.is_empty() && !self.name.is_empty()).then_some(self)
    }
}

// ------------------------------------------------------------------ kept

static CURRENT: LazyLock<RwLock<Vec<QuickAction>>> = LazyLock::new(Default::default);

/// Every quick action, in the order Settings lists them.
pub fn current() -> Vec<QuickAction> {
    CURRENT.read().map(|a| a.clone()).unwrap_or_default()
}

pub fn set_current(actions: Vec<QuickAction>) {
    if let Ok(mut current) = CURRENT.write() {
        *current = tidy(actions);
    }
}

/// Whether there is one, asked at every draw.
pub fn any() -> bool {
    CURRENT.read().is_ok_and(|a| !a.is_empty())
}

pub fn find(id: &str) -> Option<QuickAction> {
    CURRENT.read().ok()?.iter().find(|a| a.id == id).cloned()
}

/// An id no other action has.
pub fn new_id(actions: &[QuickAction]) -> String {
    (1..)
        .map(|n| format!("quick-{n}"))
        .find(|id| !actions.iter().any(|a| a.id == *id))
        .unwrap_or_default()
}

/// Those that can be kept: each with a name, an id and a key of its own (the first with a
/// key has it).
fn tidy(actions: Vec<QuickAction>) -> Vec<QuickAction> {
    let mut kept: Vec<QuickAction> = Vec::new();
    for mut action in actions.into_iter().filter_map(QuickAction::tidied) {
        if kept.len() == MOST || kept.iter().any(|a| a.id == action.id) {
            continue;
        }
        if let Some(key) = &action.key
            && kept
                .iter()
                .filter_map(|a| a.key.as_deref())
                .any(|k| crate::shortcuts::clashes(k, key))
        {
            action.key = None;
        }
        kept.push(action);
    }
    kept
}

/// The actions in a file's bytes. One that is not what it should be is left out; `None`
/// for a file that is no list.
pub fn parse(bytes: &[u8]) -> Option<Vec<QuickAction>> {
    let raw: Vec<serde_json::Value> = serde_json::from_slice(bytes).ok()?;
    let read = raw
        .into_iter()
        .filter_map(|value| serde_json::from_value(value).ok());
    Some(tidy(read.collect()))
}

fn path() -> Option<PathBuf> {
    crate::folders::data_file("quick-actions.json")
}

/// The actions saved on this computer. Missing or unreadable: none.
pub fn load() -> Vec<QuickAction> {
    if !crate::window_frame::kept() {
        let screen = std::env::var("NIMBRA_SCREEN").unwrap_or_default();
        return if screen.contains("quick-actions") {
            sample()
        } else {
            Vec::new()
        };
    }
    let Some(bytes) = path().and_then(|path| std::fs::read(path).ok()) else {
        return Vec::new();
    };
    parse(&bytes).unwrap_or_else(|| {
        eprintln!("nimbra: the quick actions file could not be read");
        Vec::new()
    })
}

/// The screenshots' (`NIMBRA_SCREEN=quick-actions` and the like), on the folders and tags
/// the sample offers (`Nimbra::quick_choices`).
fn sample() -> Vec<QuickAction> {
    vec![
        QuickAction {
            id: "quick-1".into(),
            name: "Newsletters".into(),
            key: Some("q n".into()),
            read: Some(true),
            add_tags: vec!["Reading".into(), "Travel".into()],
            then: Then::Move("Newsletters".into()),
            ..Default::default()
        },
        QuickAction {
            id: "quick-2".into(),
            name: "Waiting for a reply".into(),
            key: Some("q w".into()),
            star: Some(true),
            remind: Some(Remind::NoReplyInThreeDays),
            ..Default::default()
        },
        QuickAction {
            id: "quick-3".into(),
            name: "Read later".into(),
            read: Some(false),
            then: Then::Archive,
            ..Default::default()
        },
    ]
}

/// One save at a time, so the last change is the one on disk.
static SAVING: Mutex<()> = Mutex::new(());

/// Saves the actions there are now. Blocking: call it off the main thread.
pub fn save() {
    if !crate::window_frame::kept() {
        return;
    }
    let Some(path) = path() else {
        return;
    };
    let _one = SAVING.lock();
    let written = serde_json::to_vec_pretty(&current())
        .map_err(std::io::Error::other)
        .and_then(|json| crate::folders::write_whole(&path, &json));
    if written.is_err() {
        eprintln!("nimbra: could not save the quick actions");
    }
}

// ------------------------------------------------------------------ keys

/// The key that runs `action` now: none while a shortcut has it (a preset's, one brought
/// by a backup, or a fixed key), which wins.
pub fn key_of(action: &QuickAction) -> Option<String> {
    let key = action.key.as_ref()?;
    let taken =
        crate::shortcuts::taken_in_mail(&crate::shortcuts::current(), key, &crate::fixed_in_mail());
    (taken == crate::shortcuts::Taken::Free).then(|| key.clone())
}

/// The other actions with a key that clashes with `key`.
pub fn with_key(key: &str, but: &str) -> Vec<QuickAction> {
    let has = |a: &QuickAction| {
        a.key
            .as_deref()
            .is_some_and(|k| crate::shortcuts::clashes(k, key))
    };
    current()
        .into_iter()
        .filter(|a| a.id != but && has(a))
        .collect()
}

/// `actions` with `key`, and any that clashes with it, taken from all but the action `but`.
pub fn without_key(mut actions: Vec<QuickAction>, key: &str, but: &str) -> Vec<QuickAction> {
    for action in actions.iter_mut().filter(|a| a.id != but) {
        if action
            .key
            .as_deref()
            .is_some_and(|k| crate::shortcuts::clashes(k, key))
        {
            action.key = None;
        }
    }
    actions
}

/// The keys of the quick actions, in the mail view only and never while typing.
pub fn bindings() -> Vec<KeyBinding> {
    current()
        .iter()
        .filter_map(|action| {
            let key = key_of(action)?;
            let run = Box::new(RunQuickAction(action.id.clone()));
            crate::shortcuts::binding(&key, run, Some(crate::shortcuts::MAIL))
        })
        .collect()
}

// ------------------------------------------------------------------ plan

/// An account's folders and tags a conversation can go to, each by its name as shown and
/// its id. Gmail's labels are both.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places {
    pub folders: Vec<(String, String)>,
    pub tags: Vec<(String, String)>,
}

impl Places {
    fn id(list: &[(String, String)], name: &str) -> Option<String> {
        list.iter()
            .find(|(shown, _)| shown == name)
            .map(|(_, id)| id.clone())
    }
}

/// A conversation as a run finds it.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    pub unread: bool,
    pub starred: bool,
    pub labels: &'a [String],
    /// It is in its inbox.
    pub in_inbox: bool,
    /// Its row is in an inbox's list, which a move takes it out of. Elsewhere a move adds
    /// the folder, as Move to does.
    pub from_inbox: bool,
}

/// What a run changes in one conversation: only what is not so already.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Its new unread state.
    pub unread: Option<bool>,
    pub starred: Option<bool>,
    /// Tags put on and taken off, by id.
    pub add: Vec<String>,
    pub remove: Vec<String>,
    /// The folder a copy goes to, by id.
    pub copy: Option<String>,
    /// It is snoozed, or its snooze is set anew.
    pub remind: bool,
    /// The folder it goes to, by id.
    pub folder: Option<String>,
    /// It leaves its inbox.
    pub archive: bool,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        *self == Plan::default()
    }
}

/// Why a conversation is left as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Left {
    NoFolder(String),
    NoTag(String),
    /// Its account is not connected.
    NotConnected,
    /// Its folders and tags were never listed here: it was not opened yet.
    NotListed,
    /// It is a draft, or in Spam or Trash, listed elsewhere.
    PutAway,
    /// There is nowhere to keep a snooze: it would never come back.
    NoReminders,
    /// Its server keeps each email in one folder: a copy would move it.
    OneFolder,
    /// Its attachments were to be saved to this folder, which can't be reached.
    NoSaveFolder(String),
    /// This file of it could not be saved, and why.
    NotSaved(String, String),
    /// It could not be read for its attachments, and why.
    NotRead(String),
    /// It is encrypted and can't be opened, so what is attached is not known.
    Locked,
}

/// What `action` would do to a conversation whose account has `places`. A folder or tag the
/// account does not have leaves the whole conversation as it is.
pub fn plan(action: &QuickAction, places: &Places, now: Now) -> Result<Plan, Left> {
    let tags = |names: &[String]| -> Result<Vec<String>, Left> {
        names
            .iter()
            .map(|name| Places::id(&places.tags, name).ok_or_else(|| Left::NoTag(name.clone())))
            .collect()
    };
    let place = |name: &String| {
        Places::id(&places.folders, name).ok_or_else(|| Left::NoFolder(name.clone()))
    };
    let folder = match &action.then {
        Then::Move(name) => Some(place(name)?),
        _ => None,
    };
    let copy = action.copy_to.as_ref().map(place).transpose()?;
    let (mut add, mut remove) = (tags(&action.add_tags)?, tags(&action.remove_tags)?);
    let on = |id: &String| now.labels.contains(id);
    add.retain(|id| !on(id));
    // On Gmail a tag is a label as a folder is: the one it moves to stays on.
    let into = [&folder, &copy];
    remove.retain(|id| on(id) && !into.iter().any(|place| place.as_ref() == Some(id)));
    Ok(Plan {
        unread: action
            .read
            .map(|read| !read)
            .filter(|unread| *unread != now.unread),
        starred: action.star.filter(|star| *star != now.starred),
        add,
        remove,
        copy: copy.filter(|id| folder.as_ref() != Some(id) && !on(id)),
        remind: action.remind.is_some(),
        archive: match &action.then {
            _ if action.remind.is_some() => now.in_inbox,
            Then::Stay => false,
            Then::Archive => now.in_inbox,
            Then::Move(_) => now.from_inbox,
        },
        // Already there: only out of the inbox, if it was listed there.
        folder: folder.filter(|id| now.from_inbox || !on(id)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(name: &str) -> QuickAction {
        QuickAction {
            id: format!("id-{name}"),
            name: name.into(),
            ..Default::default()
        }
    }

    /// An action with every step.
    fn whole() -> QuickAction {
        QuickAction {
            key: Some("q g".into()),
            read: Some(true),
            star: Some(true),
            add_tags: vec!["Todo".into(), "Work".into()],
            remove_tags: vec!["Later".into()],
            copy_to: Some("Clients/Acme".into()),
            save_to: Some("//nas/Mail".into()),
            remind: Some(Remind::NextWeek),
            then: Then::Move("GitHub".into()),
            ..action("GitHub")
        }
    }

    fn places() -> Places {
        let of = |names: &[&str]| {
            let one = |n: &&str| (n.to_string(), n.to_lowercase());
            names.iter().map(one).collect()
        };
        Places {
            folders: of(&["GitHub", "Clients/Acme"]),
            tags: of(&["Todo", "Work", "Later"]),
        }
    }

    fn now(labels: &[String]) -> Now<'_> {
        Now {
            unread: true,
            starred: false,
            labels,
            in_inbox: true,
            from_inbox: true,
        }
    }

    #[test]
    fn what_is_saved_reads_back() {
        let all = vec![
            whole(),
            QuickAction {
                then: Then::Archive,
                read: Some(false),
                star: Some(false),
                ..action("Done")
            },
            action("Nothing yet"),
        ];
        let json = serde_json::to_vec(&all).unwrap();
        assert_eq!(parse(&json), Some(all));
    }

    #[test]
    fn a_damaged_action_is_left_out_and_the_rest_still_read() {
        let json = br#"[
            {"id": "a", "name": " Read ", "read": true, "then": "archive", "later": 1},
            {"id": "b", "name": ""},
            {"id": "c", "name": "Odd", "then": "teleport"},
            {"id": "a", "name": "Same id"},
            7,
            {"id": "d", "name": "Tags", "add_tags": ["x", "x", " "], "remove_tags": ["x", "y"],
             "then": {"move": " "}, "key": "not a key at all"}
        ]"#;
        let read = parse(json).unwrap();
        let names: Vec<&str> = read.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Read", "Tags"]);
        assert_eq!((read[0].read, &read[0].then), (Some(true), &Then::Archive));
        assert_eq!(read[1].add_tags, ["x"]);
        assert_eq!(read[1].remove_tags, ["y"]);
        assert_eq!((&read[1].then, &read[1].key), (&Then::Stay, &None));
        assert_eq!(parse(b"{}"), None);
        assert_eq!(parse(b"not json"), None);
    }

    /// A file from elsewhere can hold anything: no more is kept than anyone would make.
    #[test]
    fn a_file_with_too_much_in_it_is_cut_short() {
        let many: Vec<String> = (0..20_000).map(|n| format!("tag {n}")).collect();
        let long = "x".repeat(LONGEST_PLACE + 1);
        let odd = QuickAction {
            add_tags: [vec![long.clone()], many].concat(),
            then: Then::Move(long),
            ..action("Odd")
        };
        let read = parse(&serde_json::to_vec(&[odd]).unwrap()).unwrap();
        assert_eq!(read[0].add_tags.len(), MOST_TAGS);
        assert_eq!(read[0].add_tags[0], "tag 0");
        assert_eq!(read[0].then, Then::Stay);
    }

    #[test]
    fn two_actions_never_share_a_key() {
        let with = |name: &str, key: &str| QuickAction {
            key: Some(key.into()),
            ..action(name)
        };
        let kept = tidy(vec![with("a", "q g"), with("b", "q"), with("c", "q h")]);
        let keys: Vec<Option<&str>> = kept.iter().map(|a| a.key.as_deref()).collect();
        assert_eq!(keys, [Some("q g"), None, Some("q h")]);
        let left = without_key(kept, "q", "id-c");
        assert_eq!((&left[0].key, left[2].key.as_deref()), (&None, Some("q h")));
    }

    #[test]
    fn every_step_is_planned_by_the_accounts_own_ids() {
        let labels = ["INBOX".to_string(), "later".into()];
        assert_eq!(
            plan(&whole(), &places(), now(&labels)),
            Ok(Plan {
                unread: Some(false),
                starred: Some(true),
                add: vec!["todo".into(), "work".into()],
                remove: vec!["later".into()],
                copy: Some("clients/acme".into()),
                remind: true,
                folder: Some("github".into()),
                archive: true,
            })
        );
    }

    #[test]
    fn what_is_so_already_is_left_alone() {
        let labels = ["todo", "work", "github", "clients/acme"].map(String::from);
        let now = Now {
            unread: false,
            starred: true,
            in_inbox: false,
            from_inbox: false,
            ..now(&labels)
        };
        let action = QuickAction {
            remind: None,
            ..whole()
        };
        let planned = plan(&action, &places(), now).unwrap();
        assert!(planned.is_empty(), "{planned:?}");
    }

    #[test]
    fn the_opposite_steps_are_planned_too() {
        let undo = QuickAction {
            read: Some(false),
            star: Some(false),
            ..action("Again")
        };
        let now = Now {
            unread: false,
            starred: true,
            ..now(&[])
        };
        let planned = plan(&undo, &places(), now).unwrap();
        assert_eq!((planned.unread, planned.starred), (Some(true), Some(false)));
        assert!(!planned.archive && planned.folder.is_none());
    }

    #[test]
    fn archive_is_only_for_mail_in_the_inbox() {
        let done = QuickAction {
            then: Then::Archive,
            ..action("Done")
        };
        assert!(plan(&done, &places(), now(&[])).unwrap().archive);
        let elsewhere = Now {
            in_inbox: false,
            from_inbox: false,
            ..now(&[])
        };
        assert!(plan(&done, &places(), elsewhere).unwrap().is_empty());
    }

    #[test]
    fn a_missing_folder_or_tag_leaves_the_conversation_as_it_is() {
        let none = Places {
            folders: Vec::new(),
            ..places()
        };
        assert_eq!(
            plan(&whole(), &none, now(&[])),
            Err(Left::NoFolder("GitHub".into()))
        );
        let untagged = Places {
            tags: Vec::new(),
            ..places()
        };
        assert_eq!(
            plan(&whole(), &untagged, now(&[])),
            Err(Left::NoTag("Todo".into()))
        );
    }

    #[test]
    fn a_copy_goes_to_another_folder_than_the_mail() {
        let twice = QuickAction {
            copy_to: Some(" GitHub ".into()),
            then: Then::Move("GitHub".into()),
            ..action("Twice")
        };
        let kept = tidy(vec![twice.clone()]);
        assert_eq!(kept[0].copy_to, None);
        let copy = QuickAction {
            then: Then::Archive,
            ..twice
        };
        assert_eq!(
            tidy(vec![copy])[0].copy_to.as_deref(),
            Some("GitHub"),
            "the name is trimmed"
        );
        let gone = QuickAction {
            copy_to: Some("Gone".into()),
            ..action("Gone")
        };
        assert!(gone.has_steps() && gone.names_places());
        assert_eq!(
            plan(&gone, &places(), now(&[])),
            Err(Left::NoFolder("Gone".into()))
        );
    }

    #[test]
    fn a_label_it_moves_to_is_never_taken_off() {
        // Gmail: one label is a folder and a tag.
        let both = vec![("GitHub".to_string(), "l1".to_string())];
        let gmail = Places {
            folders: both.clone(),
            tags: both,
        };
        let odd = QuickAction {
            remove_tags: vec!["GitHub".into()],
            then: Then::Move("GitHub".into()),
            ..action("Odd")
        };
        let labels = ["l1".to_string()];
        let planned = plan(&odd, &gmail, now(&labels)).unwrap();
        assert!(planned.remove.is_empty());
        assert_eq!(planned.folder.as_deref(), Some("l1"));
    }

    #[test]
    fn a_reminder_takes_it_out_of_the_inbox_only_when_it_is_there() {
        let later = QuickAction {
            remind: Some(Remind::LaterToday),
            ..action("Later")
        };
        let planned = plan(&later, &places(), now(&[])).unwrap();
        assert!(planned.remind && planned.archive);
        let elsewhere = Now {
            in_inbox: false,
            from_inbox: false,
            ..now(&[])
        };
        let planned = plan(&later, &places(), elsewhere).unwrap();
        assert!(planned.remind && !planned.archive);
    }

    #[test]
    fn a_reminder_always_has_a_time_to_come() {
        use chrono::{TimeZone, Timelike, Weekday};
        // From Monday, December 21, a week at every other hour.
        for hours in (0..24 * 7).step_by(2) {
            let start = Local.with_ymd_and_hms(2026, 12, 21, 0, 30, 0).unwrap();
            let now = start + chrono::Duration::hours(hours);
            for remind in Remind::ALL {
                let when = remind.when(now);
                assert!(when > now, "{remind:?} from {now}");
            }
            let weekend = Remind::Weekend.when(now);
            assert_eq!((weekend.weekday(), weekend.hour()), (Weekday::Sat, 9));
            assert!(weekend - now < chrono::Duration::days(8));
        }
    }

    #[test]
    fn a_new_action_has_an_id_of_its_own() {
        let mut one = action("a");
        one.id = "quick-1".into();
        assert_eq!(new_id(&[]), "quick-1");
        assert_eq!(new_id(&[one]), "quick-2");
    }
}

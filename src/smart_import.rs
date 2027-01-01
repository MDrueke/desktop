//! Apple Mail's smart mailboxes, made into Nimbra's. Mail keeps them all in one property
//! list; one with a condition Nimbra has no equal for is left out, and said, rather than
//! brought over meaning something else.

use serde_json::Value;
use std::path::{Path, PathBuf};

use crate::smart_mailboxes::{Condition, Field, How, SmartMailbox};

const FILE: &str = "SyncedSmartMailboxes.plist";

/// Far more than hundreds of them take.
const MOST_BYTES: u64 = 16 * 1024 * 1024;

/// Sent, among the special mailboxes Mail can leave out.
const SENT: i64 = 3;

/// What a file of Mail's held.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    /// Without ids yet: they get one when they are added.
    pub mailboxes: Vec<SmartMailbox>,
    /// The names of those with a condition Nimbra doesn't have.
    pub left_out: Vec<String>,
}

/// Mail's own list where it can be read, else the one iCloud keeps in step between Macs, and
/// whether it is that copy, which can be behind. Blocking (disk).
pub fn found_here() -> Option<(Found, bool)> {
    // Never the Mail of whoever runs the tests.
    if cfg!(test) {
        return None;
    }
    let library = PathBuf::from(std::env::var_os("HOME")?).join("Library");
    files(&library)
        .into_iter()
        .find_map(|(file, copy)| Some((read(&file)?, copy)))
}

/// Where the list can be, first the one to prefer, and whether each is iCloud's copy. The
/// copy is in `MailData` as Mail's own is, or straight in the version's folder.
fn files(library: &Path) -> Vec<(PathBuf, bool)> {
    let own = newest_version(&library.join("Mail"));
    let synced = newest_version(&library.join("Mobile Documents/com~apple~mail/Data"));
    let own = own.map(|dir| (dir.join("MailData").join(FILE), false));
    let synced = synced
        .into_iter()
        .flat_map(|dir| [dir.join("MailData").join(FILE), dir.join(FILE)])
        .map(|file| (file, true));
    own.into_iter().chain(synced).collect()
}

/// Mail starts a folder at each change of its format (`V10`): the latest one.
fn newest_version(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let version: u32 = entry
                .file_name()
                .to_str()?
                .strip_prefix('V')?
                .parse()
                .ok()?;
            Some((version, entry.path()))
        })
        .max()
        .map(|(_, path)| path)
}

/// The smart mailboxes in the file at `path`; None where it is not such a file. Blocking.
pub fn read(path: &Path) -> Option<Found> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(MOST_BYTES).read_to_end(&mut bytes).ok()?;
    found_in(&property_list(&bytes)?)
}

fn found_in(list: &Value) -> Option<Found> {
    let mut found = Found::default();
    let list = list.as_array()?;
    // Some other property list, whose entries are not mailboxes.
    if list.iter().any(|entry| entry.get("MailboxName").is_none()) {
        return None;
    }
    add(list, &mut found);
    Some(found)
}

fn add(list: &[Value], found: &mut Found) {
    for entry in list {
        let name = entry["MailboxName"].as_str().unwrap_or_default().trim();
        let inside = entry["MailboxChildren"].as_array();
        let inside = inside.map_or(&[][..], Vec::as_slice);
        match mailbox(name, entry) {
            Some(mailbox) => found.mailboxes.push(mailbox),
            // A folder of smart mailboxes is only what is in it.
            None if !inside.is_empty() || name.is_empty() => {}
            None => found.left_out.push(name.to_string()),
        }
        add(inside, found);
    }
}

/// None when a condition of its has no equal here.
fn mailbox(name: &str, entry: &Value) -> Option<SmartMailbox> {
    let (mut trash, mut sent) = (true, true);
    let mut own = Vec::new();
    for criterion in entry["MailboxCriteria"].as_array()? {
        match criterion["Header"].as_str()? {
            "NotInTrashMailbox" => trash = false,
            "NotInASpecialMailbox" if criterion["SpecialMailboxType"].as_i64() == Some(SENT) => {
                sent = false
            }
            // Spam is in none of Nimbra's.
            "NotInJunkMailbox" => {}
            _ => own.push(criterion),
        }
    }
    // The user's own are in a group of theirs, with its own all or any.
    let (all, conditions) = match own.as_slice() {
        [group] if group["Header"] == "Compound" => (
            &group["AllCriteriaMustBeSatisfied"],
            group["Criteria"].as_array()?.iter().collect(),
        ),
        _ => (&entry["MailboxAllCriteriaMustBeSatisfied"], own),
    };
    let mailbox = SmartMailbox {
        id: String::new(),
        name: name.to_string(),
        any: !all.as_bool()?,
        conditions: conditions
            .into_iter()
            .map(condition)
            .collect::<Option<_>>()?,
        trash,
        sent,
    };
    mailbox.ready().then_some(mailbox)
}

fn condition(criterion: &Value) -> Option<Condition> {
    let field = match criterion["Header"].as_str()?.to_ascii_lowercase().as_str() {
        "from" => Field::From,
        "subject" => Field::Subject,
        "anyrecipient" => Field::Recipient,
        _ => return None,
    };
    let how = match criterion.get("Qualifier") {
        None => How::Contains,
        Some(how) => match how.as_str()? {
            "Contains" => How::Contains,
            "DoesNotContain" => How::ContainsNot,
            "BeginsWith" => How::Begins,
            "EndsWith" => How::Ends,
            "IsEqualTo" => How::Is,
            _ => return None,
        },
    };
    let value = criterion["Expression"].as_str()?.trim().to_string();
    Some(Condition { field, how, value })
}

/// A property list, text or binary, as the system reads it.
#[cfg(target_os = "macos")]
fn property_list(bytes: &[u8]) -> Option<Value> {
    use objc2_foundation::{NSData, NSPropertyListMutabilityOptions, NSPropertyListSerialization};

    let data = NSData::with_bytes(bytes);
    // SAFETY: the format is not asked for, which null says.
    let list = unsafe {
        NSPropertyListSerialization::propertyListWithData_options_format_error(
            &data,
            NSPropertyListMutabilityOptions::empty(),
            std::ptr::null_mut(),
        )
    };
    list.ok().map(|list| value(&list))
}

/// Null for what no condition is made of (a date, data).
#[cfg(target_os = "macos")]
fn value(object: &objc2::runtime::AnyObject) -> Value {
    use objc2::Encoding;
    use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};

    if let Some(text) = object.downcast_ref::<NSString>() {
        text.to_string().into()
    } else if let Some(number) = object.downcast_ref::<NSNumber>() {
        // Yes and no are numbers too, told apart by how they are kept.
        match number.encoding() {
            Encoding::Char | Encoding::Bool => number.as_bool().into(),
            _ => number.as_i64().into(),
        }
    } else if let Some(array) = object.downcast_ref::<NSArray>() {
        array.iter().map(|item| value(&item)).collect()
    } else if let Some(dictionary) = object.downcast_ref::<NSDictionary>() {
        let (keys, values) = dictionary.to_vecs();
        let entries = keys.iter().zip(&values).filter_map(|(key, item)| {
            Some((key.downcast_ref::<NSString>()?.to_string(), value(item)))
        });
        Value::Object(entries.collect())
    } else {
        Value::Null
    }
}

#[cfg(not(target_os = "macos"))]
fn property_list(_: &[u8]) -> Option<Value> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// One as Mail writes it: what it leaves out, around the user's own conditions.
    fn mails(name: &str, all: bool, criteria: Value) -> Value {
        json!({
            "MailboxName": name,
            "MailboxAllCriteriaMustBeSatisfied": true,
            "MailboxChildren": [],
            "MailboxCriteria": [
                { "Header": "NotInTrashMailbox", "Name": "omit trash" },
                { "Header": "NotInASpecialMailbox", "Name": "omit sent", "SpecialMailboxType": 3 },
                {
                    "Header": "Compound",
                    "Name": "user criteria",
                    "AllCriteriaMustBeSatisfied": all,
                    "Criteria": criteria,
                },
                { "Header": "NotInJunkMailbox", "Name": "omit junk" },
            ],
        })
    }

    fn found(list: Value) -> Found {
        found_in(&list).expect("a list of mailboxes")
    }

    #[test]
    fn its_conditions_mean_the_same_here() {
        let found = found(json!([mails(
            "Work",
            false,
            json!([
                { "Header": "from", "Expression": "dana@example.com" },
                { "Header": "subject", "Expression": "[build]", "Qualifier": "BeginsWith" },
                { "Header": "AnyRecipient", "Expression": "@example.com", "Qualifier": "EndsWith" },
            ])
        )]));
        let condition = |field, how, value: &str| Condition {
            field,
            how,
            value: value.into(),
        };
        assert_eq!(
            found.mailboxes,
            [SmartMailbox {
                id: String::new(),
                name: "Work".into(),
                any: true,
                conditions: vec![
                    condition(Field::From, How::Contains, "dana@example.com"),
                    condition(Field::Subject, How::Begins, "[build]"),
                    condition(Field::Recipient, How::Ends, "@example.com"),
                ],
                trash: false,
                sent: false,
            }]
        );
        assert!(found.left_out.is_empty());
    }

    #[test]
    fn trash_and_sent_are_in_unless_mail_left_them_out() {
        let mut with = mails(
            "All",
            true,
            json!([{ "Header": "from", "Expression": "d" }]),
        );
        let criteria = with["MailboxCriteria"].as_array_mut().unwrap();
        criteria.retain(|c| c["Header"] == "Compound");
        let found = found(json!([with]));
        assert!(found.mailboxes[0].trash && found.mailboxes[0].sent);
        assert!(!found.mailboxes[0].any);
    }

    #[test]
    fn one_that_would_mean_something_else_is_left_out_whole() {
        let from = json!({ "Header": "from", "Expression": "dana" });
        let found = found(json!([
            mails(
                "Viewed",
                true,
                json!([from, { "Header": "DateLastViewed", "Expression": "1" }])
            ),
            mails(
                "Odd",
                true,
                json!([{ "Header": "from", "Expression": "d", "Qualifier": "New" }])
            ),
            mails(
                "Nested",
                true,
                json!([from, { "Header": "Compound", "Criteria": [from] }])
            ),
            mails(
                "Blank",
                true,
                json!([{ "Header": "from", "Expression": " " }])
            ),
            mails("Kept", true, json!([from])),
        ]));
        assert_eq!(found.left_out, ["Viewed", "Odd", "Nested", "Blank"]);
        assert_eq!(found.mailboxes.len(), 1);
    }

    #[test]
    fn those_in_a_folder_come_too() {
        let one = mails(
            "One",
            true,
            json!([{ "Header": "from", "Expression": "d" }]),
        );
        let folder = json!({ "MailboxName": "Folder", "MailboxChildren": [one] });
        let found = found(json!([folder]));
        assert_eq!(found.mailboxes[0].name, "One");
        assert!(found.left_out.is_empty());
    }

    #[test]
    fn it_is_looked_for_in_mails_folder_then_in_both_places_of_the_copy() {
        let library =
            std::env::temp_dir().join(format!("nimbra-smart-import-{}", std::process::id()));
        let synced = library.join("Mobile Documents/com~apple~mail/Data");
        std::fs::create_dir_all(synced.join("V4")).unwrap();
        let copies = [
            (synced.join("V4/MailData").join(FILE), true),
            (synced.join("V4").join(FILE), true),
        ];
        assert_eq!(files(&library), copies);
        // The latest version, by number.
        for version in ["V9", "V10", "MailData"] {
            std::fs::create_dir_all(library.join("Mail").join(version)).unwrap();
        }
        let own = (library.join("Mail/V10/MailData").join(FILE), false);
        let all = files(&library);
        std::fs::remove_dir_all(&library).unwrap();
        assert_eq!(all[0], own);
        assert_eq!(all[1..], copies);
    }

    #[test]
    fn another_file_is_not_taken_for_it() {
        assert_eq!(found_in(&json!({ "a": 1 })), None);
        assert_eq!(found_in(&json!([{ "RuleName": "a" }])), None);
        assert_eq!(read(Path::new("/nowhere/at/all")), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_system_reads_mails_file() {
        let list = property_list(
            br#"<?xml version="1.0" encoding="UTF-8"?>
            <plist version="1.0"><array><dict>
                <key>MailboxName</key><string>Caf&#233;</string>
                <key>MailboxAllCriteriaMustBeSatisfied</key><true/>
                <key>MailboxType</key><integer>7</integer>
                <key>MailboxCriteria</key><array/>
            </dict></array></plist>"#,
        );
        assert_eq!(
            list,
            Some(json!([{
                "MailboxName": "Caf\u{e9}",
                "MailboxAllCriteriaMustBeSatisfied": true,
                "MailboxType": 7,
                "MailboxCriteria": [],
            }]))
        );
        assert_eq!(property_list(b"not one"), None);
    }
}

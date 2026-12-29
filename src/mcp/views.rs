//! The views Nimbra shows in the conversation itself, in assistants' apps that take them (MCP
//! Apps, `ui://`): emails and a draft. Each is one page with nothing from the network,
//! made of its own part and of what they share (`view.css`, `view.js`). A view has no rights
//! of its own: it calls the same tools as the assistant, at the same levels.

use std::sync::LazyLock;

use gpui::SharedString;
use rmcp::model::{
    ListResourcesResult, MetaObject, ReadResourceResult, Resource, ResourceContents,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer};
use serde_json::{Value, json};

use crate::i18n;

/// The type that tells an assistant's app a page is a view.
const TYPE: &str = "text/html;profile=mcp-app";

pub(super) const MAIL: &str = "ui://nimbra/mail.html";
pub(super) const DRAFT: &str = "ui://nimbra/draft.html";

/// The pages but for their words, which follow the language picked in Settings (`page`).
static MAIL_PAGE: LazyLock<String> = LazyLock::new(|| whole(include_str!("mail.html")));
static DRAFT_PAGE: LazyLock<String> = LazyLock::new(|| whole(include_str!("draft.html")));

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Nimbra's icon, in the page itself: a view loads nothing.
fn logo() -> String {
    let icon = base64(include_bytes!("../../assets/app-icon-96.png"));
    format!("data:image/png;base64,{icon}")
}

/// Nimbra's font, the same way: its Latin, Greek and Cyrillic letters, as entries of
/// `view.js`'s list. (`pyftsubset` made them from the files in assets/fonts.)
fn fonts() -> String {
    macro_rules! font {
        ($family:literal, $weight:literal, $file:literal) => {
            (
                $family,
                $weight,
                &include_bytes!(concat!("../../assets/fonts/view/", $file, ".woff2"))[..],
            )
        };
    }
    [
        font!("Geist", 400, "Geist-Regular"),
        font!("Geist", 500, "Geist-Medium"),
        font!("Geist", 600, "Geist-SemiBold"),
        font!("Geist Mono", 500, "GeistMono-Medium"),
    ]
    .map(|(family, weight, file)| format!("['{family}', '{weight}', '{}']", base64(file)))
    .join(", ")
}

/// A view's page with what the views share put in.
fn whole(page: &str) -> String {
    page.replace("/*VIEW.CSS*/", include_str!("view.css"))
        .replace("/*VIEW.JS*/", include_str!("view.js"))
        .replace("/*LOGO*/", &logo())
        .replace("/*FONTS*/", &fonts())
}

/// Where the page fills something in, the first thing or the second: `view.js` puts it there
/// as text.
fn mark(at: usize) -> String {
    format!("\u{1}{at}\u{1}")
}

/// A message with a count, as it reads for each of 0 to 199: the page counts by itself, and
/// past that a count reads as the one with its last two digits does.
fn counted(message: impl Fn(u64) -> SharedString) -> Vec<String> {
    (0..200)
        .map(|n| message(n).replace(&n.to_string(), &mark(0)))
        .collect()
}

/// Words, by the names a page uses.
fn said<const N: usize>(words: [(&str, SharedString); N]) -> Value {
    let words = words.map(|(name, words)| (name.to_string(), words.to_string().into()));
    Value::Object(words.into_iter().collect())
}

/// What both views say.
fn shared_words() -> Value {
    json!({
        "locale": i18n::language().id(),
        "opening": t!("mcp-view-opening").to_string(),
        "failed": t!("mcp-view-failed").to_string(),
    })
}

/// What `mail.html` says, by the names it uses.
fn mail_words() -> Value {
    let mut words = said([
        ("loading", t!("mcp-view-loading")),
        ("reply", t!("menu-message-reply")),
        ("later", t!("list-snooze")),
        ("archive", t!("system-notification-archive")),
        ("undo", t!("menu-message-undo")),
        ("all", t!("mcp-view-archive-all")),
        ("open", t!("system-notification-open")),
        ("openFile", t!("mcp-view-open-file", file = mark(0))),
        ("every", t!("list-filter-all")),
        ("boxes", t!("mcp-view-mailboxes")),
        ("isNew", t!("list-row-unread-a11y")),
        ("fresh", t!("mcp-view-new-senders")),
        ("accept", t!("screener-yes")),
        ("block", t!("screener-no")),
        ("accepted", t!("screener-let-in", name = mark(0))),
        ("blocked", t!("mcp-view-blocked", name = mark(0))),
        ("nimbra", t!("tray-open")),
        ("leave", t!("reading-unsubscribe")),
        ("left", t!("reading-unsubscribed")),
        ("leftList", t!("mcp-view-left-list", name = mark(0))),
        ("asking", t!("mcp-view-answer-there")),
        ("refused", t!("mcp-view-nothing-changed")),
        ("empty", t!("mcp-view-mailbox-empty")),
        ("done", t!("mcp-view-all-done")),
        ("nothing", t!("mcp-view-nothing-left")),
        ("archived", t!("mcp-view-archived", subject = mark(0))),
        (
            "snoozed",
            t!("mcp-view-snoozed", name = mark(0), when = mark(1)),
        ),
        ("notAll", t!("mcp-view-not-all")),
        ("opened", t!("mcp-view-file-opened", file = mark(0))),
        ("ask", t!("mcp-view-ask-reply")),
        ("noMessage", t!("mcp-view-ask-yourself")),
        ("cut", t!("mcp-view-cut")),
    ]);
    words["rest"] = counted(|n| t!("mcp-view-others", n = n)).into();
    words["more"] = counted(|n| t!("mcp-view-more-emails", n = n)).into();
    words["returns"] = counted(|n| t!("mcp-view-come-back", n = n)).into();
    words["archivedAll"] = counted(|n| t!("mcp-view-archived-all", n = n)).into();
    words["times"] = said([
        ("later_today", t!("snooze-menu-later-today")),
        ("in_three_hours", t!("snooze-menu-in-three-hours")),
        ("tomorrow_morning", t!("snooze-menu-tomorrow")),
        ("this_weekend", t!("snooze-menu-this-weekend")),
        ("next_week", t!("snooze-menu-next-week")),
    ]);
    words
}

/// What `draft.html` says, by the names it uses.
fn draft_words() -> Value {
    said([
        ("writing", t!("mcp-view-writing")),
        ("noSubject", t!("mcp-view-no-subject")),
        ("text", t!("mcp-view-draft-text")),
        ("subject", t!("compose-subject")),
        ("to", t!("compose-to")),
        ("cc", t!("compose-cc")),
        ("bcc", t!("compose-bcc")),
        ("from", t!("mcp-view-from", address = mark(0))),
        ("remove", t!("mcp-view-remove", name = mark(0))),
        ("nobody", t!("sending-no-recipient")),
        ("wrong", t!("sending-wrong-address", address = mark(0))),
        ("openIn", t!("mcp-view-open-in-nimbra")),
        ("opened", t!("mcp-view-opened-in-nimbra")),
        ("back", t!("mcp-view-edit-here")),
        ("signedQuoted", t!("mcp-view-signed-quoted")),
        ("signed", t!("mcp-view-signed")),
        ("quoted", t!("mcp-view-quoted")),
        ("made", t!("mcp-view-made")),
        ("kept", t!("mcp-view-send-from-nimbra")),
        ("onPhone", t!("mcp-view-send-from-computer")),
        ("edits", t!("mcp-view-edits")),
        ("edited", t!("mcp-view-edited")),
        ("send", t!("compose-send")),
        ("drop", t!("compose-discard-draft")),
        ("asking", t!("mcp-view-confirm-there")),
        ("queued", t!("mcp-view-queued")),
        ("sent", t!("mcp-view-sent")),
        ("declined", t!("mcp-view-not-sent")),
        ("deleted", t!("mcp-view-deleted")),
        ("gone", t!("mcp-view-gone")),
        ("scheduled", t!("mcp-view-scheduled")),
        ("changed", t!("mcp-view-changed")),
        ("theirs", t!("mcp-view-see-theirs")),
        ("mine", t!("mcp-view-keep-mine")),
    ])
}

/// JSON to put in a page's script: no `<`, so nothing in it can end the script.
fn embedded(value: &Value) -> String {
    value.to_string().replace('<', "\\u003c")
}

/// A view's page, in the language shown now. `can`: what this computer can do for it, the
/// small window that asks (`send_window`) and Quick Look, which only a Mac has.
fn page(uri: &str) -> Option<String> {
    let (page, words) = match uri {
        MAIL => (&*MAIL_PAGE, mail_words()),
        DRAFT => (&*DRAFT_PAGE, draft_words()),
        _ => return None,
    };
    let can = json!({
        "ask": crate::app::send_window::ON,
        "openFile": cfg!(target_os = "macos"),
    });
    Some(
        page.replace("/*SHARED_WORDS*/", &embedded(&shared_words()))
            .replace("/*WORDS*/", &embedded(&words))
            .replace("/*CAN*/", &embedded(&can)),
    )
}

/// Why something a card asked for couldn't be done, as the card says it: in the user's
/// language, where the tools' and the app's reasons are English and written for assistants.
pub(super) fn for_card(why: &str) -> String {
    let has = |part: &str| why.contains(part);
    let said = if has("doesn't allow this") || has("that assistants may use") {
        t!("mcp-view-error-level")
    } else if has("too many requests") {
        t!("mcp-view-error-too-many")
    } else if has("Nimbra is busy") {
        t!("mcp-view-error-busy")
    } else if has("Nimbra is asking") {
        t!("mcp-view-error-asking")
    } else if has("something else open") || has("can't open it") || has("wants to edit it") {
        t!("mcp-view-error-open")
    } else if has("has this draft open") || has("opened the message in") {
        t!("mcp-view-opened-in-nimbra")
    } else if has("it is on its way") {
        t!("mcp-view-queued")
    } else if has("user has scheduled") {
        t!("mcp-view-scheduled")
    } else if has("has changed since") {
        t!("mcp-view-changed")
    } else if has("isn't one this assistant wrote")
        || has("opened or scheduled this draft")
        || has("the draft is gone")
    {
        t!("mcp-view-gone")
    } else if has("nobody waits") {
        t!("mcp-view-error-answered")
    } else {
        t!("mcp-view-failed")
    };
    said.to_string()
}

/// What a view's own tool answers: its card gets its reason in the user's language, and an
/// assistant that called it anyway the tool's own.
pub(super) fn answered<T>(
    context: &RequestContext<RoleServer>,
    result: Result<T, String>,
) -> Result<T, String> {
    result.map_err(|why| match shown_by(context) {
        true => for_card(&why),
        false => why,
    })
}

/// The `_meta` that ties a tool to its view.
pub(super) fn meta(uri: &str) -> MetaObject {
    let mut meta = MetaObject::default();
    meta.0.insert("ui".into(), json!({ "resourceUri": uri }));
    // Its first name, which some apps still read.
    meta.0.insert("ui/resourceUri".into(), json!(uri));
    meta
}

/// The `_meta` of a tool for the views alone: apps that show them keep it from the assistant.
pub(super) fn for_views() -> MetaObject {
    let mut meta = MetaObject::default();
    meta.0.insert("ui".into(), json!({ "visibility": ["app"] }));
    meta
}

pub(super) fn list() -> ListResourcesResult {
    let views = [(MAIL, "Nimbra mail"), (DRAFT, "Nimbra draft")];
    ListResourcesResult::with_all_items(
        views
            .map(|(uri, name)| {
                let mut view = Resource::new(uri, name);
                view.mime_type = Some(TYPE.into());
                view
            })
            .into(),
    )
}

pub(super) fn read(uri: &str) -> Result<ReadResourceResult, ErrorData> {
    let page = page(uri).ok_or_else(|| ErrorData::resource_not_found("no such view", None))?;
    let mut meta = MetaObject::default();
    meta.0.insert("ui".into(), json!({ "prefersBorder": true }));
    Ok(ReadResourceResult::new(vec![
        ResourceContents::TextResourceContents {
            uri: uri.into(),
            mime_type: Some(TYPE.into()),
            text: page,
            meta: Some(meta),
        },
    ]))
}

/// Whether a tool is for the views alone (`for_views`).
pub(super) fn is_for_views(tool: &rmcp::model::Tool) -> bool {
    let ui = tool.meta.as_ref().and_then(|meta| meta.0.get("ui"));
    ui.is_some_and(|ui| ui["visibility"] == json!(["app"]))
}

/// Whether the assistant's app says it shows views.
pub(super) fn shown_by(context: &RequestContext<RoleServer>) -> bool {
    context
        .client_capabilities()
        .and_then(|c| c.extensions)
        .is_some_and(|e| e.contains_key("io.modelcontextprotocol/ui"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_take_nothing_from_the_network() {
        for uri in [MAIL, DRAFT] {
            let page = page(uri).unwrap();
            let left = page.match_indices("/*").map(|(at, _)| &page[at + 2..]);
            let left: Vec<&str> = left
                .filter_map(|rest| rest.split_once("*/"))
                .map(|(name, _)| name)
                .filter(|name| {
                    name.chars()
                        .all(|c| c.is_ascii_uppercase() || "._".contains(c))
                })
                .collect();
            assert!(left.is_empty(), "{uri} is whole: {left:?}");
            for outside in ["http://", "https://", "src=\"", "@import", "url("] {
                assert!(!page.contains(outside), "{outside} in {uri}");
            }
        }
        assert!(read("ui://nimbra/other.html").is_err());
        assert_eq!(list().resources.len(), 2);
    }

    /// The names a page's script takes from its words: `W.name`.
    fn used(script: &str) -> Vec<&str> {
        let starts = script.match_indices("W.").filter(|(at, _)| {
            let before = script[..*at].chars().next_back();
            !before.is_some_and(|c| c.is_alphanumeric() || "_.".contains(c))
        });
        starts
            .map(|(at, _)| {
                let rest = &script[at + 2..];
                let end = rest.find(|c: char| !c.is_ascii_alphanumeric());
                &rest[..end.unwrap_or(rest.len())]
            })
            .collect()
    }

    #[test]
    fn every_word_a_view_uses_is_a_message_of_nimbras() {
        for (script, words) in [
            (include_str!("mail.html"), mail_words()),
            (include_str!("draft.html"), draft_words()),
        ] {
            let shared = shared_words();
            let names = used(script);
            assert!(names.len() > 20);
            for name in names.into_iter().chain(used(include_str!("view.js"))) {
                let word = words.get(name).or_else(|| shared.get(name));
                assert!(word.is_some(), "W.{name} has no words");
            }
            // A key English lacks is drawn as itself.
            let all = format!("{words}{shared}");
            assert!(
                !all.contains("\"mcp-view-") && !all.contains("\"snooze-menu-"),
                "{all}"
            );
            // What the draft's states and fields are called, taken by their names.
            if words.get("queued").is_some() {
                for name in [
                    "to",
                    "cc",
                    "bcc",
                    "queued",
                    "sent",
                    "deleted",
                    "gone",
                    "scheduled",
                ] {
                    assert!(words[name].is_string(), "{name}");
                }
            }
        }
        // Every time offered has its words, and none is there for nothing.
        let mail = mail_words();
        let times = mail["times"].as_object().unwrap();
        let named: std::collections::BTreeSet<&str> =
            super::super::show::TIMES.map(|(name, _)| name).into();
        let said: std::collections::BTreeSet<&str> = times.keys().map(String::as_str).collect();
        assert_eq!(said, named);
    }

    #[test]
    fn a_count_and_a_name_are_filled_in_by_the_page() {
        let words = mail_words();
        assert_eq!(words["returns"][1], "\u{1}0\u{1} email comes back later.");
        assert_eq!(words["returns"][21], "\u{1}0\u{1} emails come back later.");
        assert_eq!(words["snoozed"], "\u{1}0\u{1} comes back \u{1}1\u{1}");
    }

    #[test]
    fn nothing_put_in_a_page_ends_its_script() {
        let text = embedded(&json!({"a": "</script><script>alert(1)"}));
        assert!(!text.contains('<'), "{text}");
        let back: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(back["a"], "</script><script>alert(1)");
    }

    #[test]
    fn a_card_never_says_the_assistants_words() {
        assert_eq!(
            for_card("HTTP 500 from imap.example"),
            t!("mcp-view-failed")
        );
        assert_eq!(
            for_card("me@x.test doesn't allow this: the user can change it"),
            t!("mcp-view-error-level")
        );
    }
}

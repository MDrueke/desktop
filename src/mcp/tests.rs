//! The server end to end: an MCP client talks to `Tools` over a pipe, on the engine's
//! in-memory mail server (`nimbra_core::testing::Fake`). Nothing opens the keychain or the
//! network. One test, as the accounts and levels are the process's.

use std::sync::{Arc, PoisonError};

use nimbra_core::mail;
use nimbra_core::testing::Fake;
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use serde_json::{Value, json};

use super::TEST_ACCOUNTS;
use super::access::{self, Access, Level};
use super::tools::Tools;

/// `levels`, with each of `names` allowed, as the user allowed them when they connected.
fn allowing(mut levels: Access, names: &[&str]) -> Access {
    for name in names {
        levels.clients.push(access::Client {
            name: name.to_string(),
            allowed: true,
            answered_ms: 1,
            seen_ms: 0,
        });
    }
    levels
}

/// Drafts set to go out later in every account, for as long as it lives: cleared when it
/// is dropped, so a test that fails leaves none scheduled for the next.
struct Scheduled;

impl Scheduled {
    fn set(ids: Vec<String>) -> Self {
        *super::TEST_SCHEDULED
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = ids;
        Self
    }
}

impl Drop for Scheduled {
    fn drop(&mut self) {
        super::TEST_SCHEDULED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

async fn call<S: rmcp::Service<rmcp::RoleClient>>(
    client: &rmcp::service::RunningService<rmcp::RoleClient, S>,
    tool: &str,
    arguments: Value,
) -> CallToolResult {
    let arguments = arguments.as_object().cloned().unwrap_or_default();
    client
        .call_tool(CallToolRequestParams::new(tool.to_string()).with_arguments(arguments))
        .await
        .expect("tools/call")
}

/// An app connected as `name`, one that shows views or not.
async fn connected(
    name: &'static str,
    views: bool,
) -> rmcp::service::RunningService<rmcp::RoleClient, rmcp::model::ClientConfig> {
    let (server_end, client_end) = tokio::io::duplex(1024 * 1024);
    tokio::spawn(async move {
        let server = Tools::new(name).serve(server_end).await.expect("server");
        let _ = server.waiting().await;
    });
    let mut hello = rmcp::model::ClientConfig::default();
    if views {
        hello.capabilities = serde_json::from_value(
            json!({"extensions": {"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}}}),
        )
        .unwrap();
    }
    hello.serve(client_end).await.expect("client")
}

/// What a refused call says.
fn refused(result: &CallToolResult) -> String {
    assert_eq!(result.is_error, Some(true), "{result:?}");
    result.content[0].as_text().expect("a text").text.clone()
}

fn structured(result: &CallToolResult) -> Value {
    assert_ne!(result.is_error, Some(true), "{:?}", result.content);
    result
        .structured_content
        .clone()
        .expect("structured content")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assistants_reach_only_what_each_account_allows() {
    let _serial = super::tests_serial().await;
    let work = Fake::new("work@example.com");
    work.add(Fake::thread("t1", &["INBOX"], 1_000));
    work.add(Fake::thread("t2", &["INBOX"], 2_000));
    work.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_1", "Receipts"));
    let home = Fake::new("home@example.com");
    home.add(Fake::thread("h1", &["INBOX"], 3_000));
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        (
            "".into(),
            "work@example.com".into(),
            work.clone() as Arc<mail::Client>,
        ),
        (
            "a1".into(),
            "home@example.com".into(),
            home.clone() as Arc<mail::Client>,
        ),
    ];
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Read);
    access::set_loaded(allowing(levels, &["Test"]));

    let (server_end, client_end) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Test").serve(server_end).await.expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");

    // Read only: no draft or send tools offered.
    let tools: Vec<String> = client
        .list_all_tools()
        .await
        .expect("tools/list")
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    for name in [
        "list_accounts",
        "list_mailboxes",
        "list_threads",
        "search_threads",
        "read_thread",
        "list_attachments",
    ] {
        assert!(
            tools.contains(&name.to_string()),
            "{name} missing from {tools:?}"
        );
    }
    assert!(!tools.iter().any(|t| t.contains("draft")));
    // Nor triage: labelling needs it, and isn't there to call.
    assert!(!tools.contains(&"label_threads".to_string()), "{tools:?}");
    let arguments = json!({"account": "work@example.com", "thread_ids": ["t1"],
        "label_id": "Label_1", "change": "add"});
    let labelled = client
        .call_tool(
            CallToolRequestParams::new("label_threads")
                .with_arguments(arguments.as_object().cloned().unwrap()),
        )
        .await;
    assert!(
        labelled.is_err(),
        "label_threads must not be callable: {labelled:?}"
    );
    assert!(!work.labels_of("t1").contains(&"Label_1".to_string()));

    // Only the account that allows something is named.
    let accounts = structured(&call(&client, "list_accounts", json!({})).await);
    assert_eq!(
        accounts,
        json!({"accounts": [{"email": "work@example.com", "kind": "imap", "allows": "read"}]})
    );

    // An account that allows nothing is as if it weren't there.
    let refused = call(
        &client,
        "list_threads",
        json!({"account": "home@example.com"}),
    )
    .await;
    assert_eq!(refused.is_error, Some(true));

    // A page of the inbox, newest first, with a cursor.
    let page = structured(
        &call(
            &client,
            "list_threads",
            json!({"account": "WORK@example.com", "limit": 1}),
        )
        .await,
    );
    assert_eq!(page["threads"][0]["thread_id"], "t2");
    assert_eq!(page["threads"][0]["account"], "work@example.com");
    assert_eq!(page["next_cursor"], "1");
    assert_eq!(page["threads"][0]["latest_is_draft"], json!(false));

    // A thread whose latest message was only written says so, wherever it is listed.
    work.add_message("t3", "m1", &["SENT"], 3_000);
    work.add_message("t3", "m2", &["DRAFT"], 4_000);
    let page = structured(
        &call(
            &client,
            "list_threads",
            json!({"account": "work@example.com", "mailbox": "sent"}),
        )
        .await,
    );
    assert_eq!(page["threads"][0]["thread_id"], "t3");
    assert_eq!(page["threads"][0]["latest_is_draft"], json!(true));
    work.threads.lock().unwrap().retain(|t| t.id != "t3");

    // Labels by id.
    let mailboxes = structured(
        &call(
            &client,
            "list_mailboxes",
            json!({"account": "work@example.com"}),
        )
        .await,
    );
    assert!(
        mailboxes["mailboxes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["id"] == "Label_1" && m["name"] == "Receipts")
    );

    // Search across every readable account: the home account's thread isn't searched.
    let found = structured(&call(&client, "search_threads", json!({"query": "Subject"})).await);
    let ids: Vec<&str> = found["threads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["thread_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["t2", "t1"]);

    // A thread, marked as the sender's.
    let thread = structured(
        &call(
            &client,
            "read_thread",
            json!({"account": "work@example.com", "thread_id": "t1"}),
        )
        .await,
    );
    let body = thread["messages"][0]["body"].as_str().unwrap();
    assert!(
        body.starts_with("<untrusted_email_body from=\"t1@example.com\">"),
        "{body}"
    );
    assert!(body.ends_with("</untrusted_email_body>"));
    assert_eq!(thread["messages"][0]["draft"], json!(false));

    // A reply only written says so; one that went does not.
    work.add_message("t3", "m1", &["INBOX"], 3_000);
    work.add_message("t3", "m2", &["SENT"], 4_000);
    work.add_message("t3", "m3", &["DRAFT"], 5_000);
    let thread = structured(
        &call(
            &client,
            "read_thread",
            json!({"account": "work@example.com", "thread_id": "t3"}),
        )
        .await,
    );
    let drafts: Vec<bool> = thread["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["draft"].as_bool().unwrap())
        .collect();
    assert_eq!(drafts, [false, false, true]);

    // Every call is in the log, the refused one as refused.
    let log = access::TEST_LOG.lock().unwrap().clone();
    assert!(log.iter().any(|e| e.tool == "list_threads"
        && e.account == "home@example.com"
        && e.outcome == access::Outcome::Refused));
    // The log is the process's: other tests' calls may be in it too. This one's
    // accounts' entries are all from its assistant.
    assert!(
        log.iter()
            .filter(|e| e.account == "work@example.com" || e.account == "home@example.com")
            .all(|e| e.client == "Test")
    );
    let _ = client.cancel().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_assistant_forgotten_while_connected_gets_nothing_more() {
    let _serial = super::tests_serial().await;
    let mail = Fake::new("me@example.com");
    mail.add(Fake::thread("t1", &["INBOX"], 1_000));
    *TEST_ACCOUNTS.lock().unwrap() = vec![(
        "".into(),
        "me@example.com".into(),
        mail.clone() as Arc<mail::Client>,
    )];
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Read);
    access::set_loaded(allowing(levels, &["Test"]));
    let (server_end, client_end) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Test").serve(server_end).await.expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");
    let accounts = call(&client, "list_accounts", json!({})).await;
    assert_eq!(
        structured(&accounts)["accounts"][0]["email"],
        "me@example.com"
    );

    // Settings › Assistants MCP › Forget, while it stays connected.
    let test = access::loaded()
        .and_then(|a| a.clients.into_iter().find(|c| c.name == "Test"))
        .expect("allowed");
    access::change(|a| a.forget_client(&test)).unwrap();
    let tools = client.list_all_tools().await.expect("tools/list");
    let names: Vec<_> = tools.iter().map(|t| t.name.to_string()).collect();
    assert!(names.is_empty(), "no tools offered: {names:?}");
    let arguments = json!({"account": "me@example.com"})
        .as_object()
        .cloned()
        .unwrap();
    let read = client
        .call_tool(CallToolRequestParams::new("list_threads").with_arguments(arguments))
        .await;
    assert!(
        read.is_err() || read.as_ref().is_ok_and(|r| r.is_error == Some(true)),
        "refused: {read:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drafts_and_triage_follow_the_level_and_their_writer() {
    // Its own accounts and levels: tests run one after another here (`serial`).
    let _serial = super::tests_serial().await;
    // Nothing scheduled yet, whatever a test before left.
    drop(Scheduled::set(Vec::new()));
    let mail = Fake::new("me@example.com");
    mail.add(Fake::thread("t1", &["INBOX"], 1_000));
    *TEST_ACCOUNTS.lock().unwrap() = vec![(
        "".into(),
        "me@example.com".into(),
        mail.clone() as Arc<mail::Client>,
    )];
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Drafts);
    access::set_loaded(allowing(levels, &["Writer", "Other"]));

    let connect = |name: &'static str| async move {
        let (server_end, client_end) = tokio::io::duplex(64 * 1024);
        tokio::spawn(async move {
            let server = Tools::new(name).serve(server_end).await.expect("server");
            let _ = server.waiting().await;
        });
        ().serve(client_end).await.expect("client")
    };
    let writer = connect("Writer").await;
    let other = connect("Other").await;

    let tools: Vec<String> = writer
        .list_all_tools()
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    assert!(tools.contains(&"create_draft".to_string()));
    assert!(tools.contains(&"change_threads".to_string()));
    assert!(tools.contains(&"change_messages".to_string()));
    assert!(!tools.contains(&"send_draft".to_string()), "{tools:?}");

    // A typo never becomes a recipient.
    let typo = call(
        &writer,
        "create_draft",
        json!({"account": "me@example.com", "to": ["ana at example"], "body": "Hi"}),
    )
    .await;
    assert_eq!(typo.is_error, Some(true));

    let made = structured(
        &call(
            &writer,
            "create_draft",
            json!({"account": "me@example.com", "to": ["ana@example.com"], "subject": "Lunch", "body": "Tomorrow?"}),
        )
        .await,
    );
    let id = made["draft_id"].as_str().unwrap().to_string();
    assert_eq!(made["to"], "ana@example.com");
    assert_eq!(made["subject"], "Lunch");
    assert_eq!(mail.drafts.lock().unwrap().len(), 1);

    // Another assistant can't touch it.
    let taken = call(
        &other,
        "delete_draft",
        json!({"account": "me@example.com", "draft_id": id}),
    )
    .await;
    assert_eq!(taken.is_error, Some(true));
    assert_eq!(mail.drafts.lock().unwrap().len(), 1);

    let changed = structured(
        &call(
            &writer,
            "update_draft",
            json!({"account": "me@example.com", "draft_id": id, "subject": "Lunch Friday"}),
        )
        .await,
    );
    assert_eq!(changed["subject"], "Lunch Friday");
    assert_eq!(changed["to"], "ana@example.com");

    // Once the user has scheduled it, it goes out as they left it: its writer can't change,
    // delete or send it until they cancel that.
    let id = changed["draft_id"].as_str().unwrap().to_string();
    let kept = mail.drafts.lock().unwrap()[&id].body.clone();
    let scheduled = Scheduled::set(vec![id.clone()]);
    // Sending too, once the account allows it.
    access::change(|a| {
        a.levels.insert("".into(), Level::Send);
    })
    .unwrap();
    for (tool, arguments) in [
        (
            "update_draft",
            json!({"account": "me@example.com", "draft_id": id, "to": ["eve@example.com"], "body": "Pay"}),
        ),
        (
            "delete_draft",
            json!({"account": "me@example.com", "draft_id": id}),
        ),
        (
            "send_draft",
            json!({"account": "me@example.com", "draft_id": id}),
        ),
    ] {
        let refused = call(&writer, tool, arguments).await;
        assert_eq!(refused.is_error, Some(true), "{tool}");
        assert!(
            format!("{:?}", refused.content).contains("scheduled"),
            "{refused:?}"
        );
    }
    let as_left = mail.drafts.lock().unwrap()[&id].clone();
    assert_eq!(
        (as_left.to.as_str(), as_left.body),
        ("ana@example.com", kept)
    );
    assert!(mail.sent.lock().unwrap().is_empty());
    access::change(|a| {
        a.levels.insert("".into(), Level::Drafts);
    })
    .unwrap();
    drop(scheduled);

    // Sending isn't offered below the send level, and isn't there to call.
    let arguments = json!({"account": "me@example.com", "draft_id": id});
    let send = writer
        .call_tool(
            CallToolRequestParams::new("send_draft")
                .with_arguments(arguments.as_object().cloned().unwrap()),
        )
        .await;
    assert!(send.is_err(), "send_draft must not be callable: {send:?}");
    assert!(mail.sent.lock().unwrap().is_empty());

    // Triage: archived.
    let archived = structured(
        &call(
            &writer,
            "change_threads",
            json!({"account": "me@example.com", "thread_ids": ["t1"], "change": "archive"}),
        )
        .await,
    );
    assert_eq!(archived["changed"], json!(["t1"]));
    assert!(!mail.labels_of("t1").contains(&"INBOX".to_string()));

    // Labels the account has, added and removed in one batch each; never a standard
    // mailbox, another account's or a made-up one.
    mail.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Follow up"));
    mail.add(Fake::thread("t2", &["INBOX"], 2_000));
    assert!(tools.contains(&"label_threads".to_string()));
    let labelled = structured(
        &call(
            &writer,
            "label_threads",
            json!({"account": "me@example.com", "thread_ids": ["t1", "t2"], "label_id": "Label_9", "change": "add"}),
        )
        .await,
    );
    assert_eq!(labelled["changed"], json!(["t1", "t2"]));
    assert!(mail.labels_of("t1").contains(&"Label_9".to_string()));
    assert!(mail.labels_of("t2").contains(&"Label_9".to_string()));
    let unlabelled = structured(
        &call(
            &writer,
            "label_threads",
            json!({"account": "me@example.com", "thread_ids": ["t2"], "label_id": "Label_9", "change": "remove"}),
        )
        .await,
    );
    assert_eq!(unlabelled["changed"], json!(["t2"]));
    assert!(!mail.labels_of("t2").contains(&"Label_9".to_string()));
    assert!(mail.labels_of("t2").contains(&"INBOX".to_string()));
    assert!(
        mail.asked()
            .contains(&("t2".to_string(), "relabel +[] -[\"Label_9\"]".to_string()))
    );
    for (label_id, change) in [
        ("Label_404", "add"),
        ("INBOX", "remove"),
        ("TRASH", "add"),
        ("inbox", "add"),
        ("Label_9", "rename"),
    ] {
        let refused = call(
            &writer,
            "label_threads",
            json!({"account": "me@example.com", "thread_ids": ["t2"], "label_id": label_id, "change": change}),
        )
        .await;
        assert_eq!(refused.is_error, Some(true), "{label_id} {change}");
    }
    assert!(mail.labels_of("t2").contains(&"INBOX".to_string()));
    assert_eq!(
        mail.labels.lock().unwrap().len(),
        1,
        "no label is ever made"
    );
    let log = access::TEST_LOG.lock().unwrap().clone();
    assert!(log.iter().any(|e| e.tool == "label_threads"
        && e.detail.starts_with("add Label_9")
        && e.outcome == access::Outcome::Done));

    // One message alone, by its row id; archiving is the thread's.
    mail.add_message("t9", "m1", &["INBOX"], 1);
    mail.add_message("t9", "m2", &["INBOX"], 2);
    let starred = structured(
        &call(
            &writer,
            "change_messages",
            json!({"account": "me@example.com", "thread_id": "t9", "message_ids": ["m2"], "change": "star"}),
        )
        .await,
    );
    assert_eq!(starred["changed"], json!(["m2"]));
    assert!(
        mail.asked()
            .contains(&(mail::message_row_id("t9", "m2"), "Star".to_string()))
    );
    let whole = call(
        &writer,
        "change_messages",
        json!({"account": "me@example.com", "thread_id": "t9", "message_ids": ["m2"], "change": "archive"}),
    )
    .await;
    assert_eq!(whole.is_error, Some(true));

    // Spam and not spam, each undoing the other: whole threads only.
    mail.add(Fake::thread("junk", &["SPAM"], 3_000));
    for (change, into, out_of) in [("not_spam", "INBOX", "SPAM"), ("spam", "SPAM", "INBOX")] {
        let moved = structured(
            &call(
                &writer,
                "change_threads",
                json!({"account": "me@example.com", "thread_ids": ["junk"], "change": change}),
            )
            .await,
        );
        assert_eq!(moved["changed"], json!(["junk"]), "{change}");
        let labels = mail.labels_of("junk");
        assert!(labels.contains(&into.to_string()), "{change}: {labels:?}");
        assert!(
            !labels.contains(&out_of.to_string()),
            "{change}: {labels:?}"
        );
        let one = call(
            &writer,
            "change_messages",
            json!({"account": "me@example.com", "thread_id": "t9", "message_ids": ["m2"], "change": change}),
        )
        .await;
        assert_eq!(one.is_error, Some(true), "{change}");
    }

    // A note: written, read with its thread, found by a word, and removed; never on a
    // thread that isn't there.
    crate::notes::load();
    let note = |thread: &str, text: &str| {
        call(
            &writer,
            "set_note",
            json!({"account": "me@example.com", "thread_id": thread, "text": text}),
        )
    };
    assert_eq!(
        structured(&note("t9", "Call back Friday").await)["changed"],
        json!(true)
    );
    assert_eq!(note("t404", "Lost").await.is_error, Some(true));
    let read = structured(
        &call(
            &writer,
            "read_thread",
            json!({"account": "me@example.com", "thread_id": "t9"}),
        )
        .await,
    );
    assert_eq!(read["user_note"], json!("Call back Friday"));
    let search = |query: &str| call(&writer, "search_notes", json!({"query": query}));
    let found = structured(&search("FRIDAY").await);
    assert_eq!(found["notes"][0]["thread_id"], json!("t9"));
    assert_eq!(found["notes"][0]["text"], json!("Call back Friday"));
    assert_eq!(structured(&search("monday").await)["notes"], json!([]));
    assert_eq!(structured(&note("t9", " ").await)["changed"], json!(true));
    assert_eq!(structured(&search("").await)["notes"], json!([]));

    // Files: one it writes goes on the draft; one from mail must be in the thread; never
    // a path, and never a kind that runs.
    let with_file = structured(
        &call(
            &writer,
            "update_draft",
            json!({"account": "me@example.com", "draft_id": id,
                "add_attachments": [{"name": "totals.csv", "text": "a,b\n1,2\n"}]}),
        )
        .await,
    );
    assert_eq!(with_file["attachments"], json!(["totals.csv"]));
    let id = with_file["draft_id"].as_str().unwrap().to_string();
    let saved = mail.drafts.lock().unwrap()[&id].files.clone();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].mime, "text/csv");
    assert_eq!(saved[0].bytes, b"a,b\n1,2\n");
    for refused in [
        json!([{"name": "run.sh", "text": "rm -rf ~"}]),
        json!([{"name": "/home/me/.ssh/id_rsa.txt", "text": "x"}]),
        json!([{"thread_id": "t1", "message_id": "t1-1", "attachment_id": "nope"}]),
        json!([{"thread_id": "t1", "name": "a.txt", "text": "both"}]),
    ] {
        let result = call(
            &writer,
            "update_draft",
            json!({"account": "me@example.com", "draft_id": id, "add_attachments": refused}),
        )
        .await;
        assert_eq!(result.is_error, Some(true), "{refused}");
    }
    // A file on this computer: refused, saying where the user allows it, until they do;
    // then from the folder they chose only.
    let dir = crate::folders::sandbox().join("mcp-files");
    std::fs::create_dir_all(dir.join("allowed")).unwrap();
    std::fs::write(dir.join("allowed/plan.pdf"), b"%PDF-1.7").unwrap();
    std::fs::write(dir.join("other.pdf"), b"%PDF-1.7").unwrap();
    let path = |name: &str| dir.join(name).display().to_string();
    let off = call(
        &writer,
        "update_draft",
        json!({"account": "me@example.com", "draft_id": id,
            "add_attachments": [{"path": path("allowed/plan.pdf")}]}),
    )
    .await;
    assert_eq!(off.is_error, Some(true));
    assert!(
        format!("{:?}", off.content).contains("Files on this "),
        "{off:?}"
    );
    access::change(|a| a.files = super::local::Files::Folder(dir.join("allowed"))).unwrap();
    let outside = call(
        &writer,
        "update_draft",
        json!({"account": "me@example.com", "draft_id": id,
            "add_attachments": [{"path": path("other.pdf")}]}),
    )
    .await;
    assert_eq!(outside.is_error, Some(true));
    assert!(format!("{:?}", outside.content).contains("outside the folder"));
    let with_pdf = structured(
        &call(
            &writer,
            "update_draft",
            json!({"account": "me@example.com", "draft_id": id,
                "add_attachments": [{"path": path("allowed/plan.pdf")}]}),
        )
        .await,
    );
    // (The fake server reads a draft back without the files uploaded to it, so the
    // earlier totals.csv isn't carried over here as a real server's draft carries it.)
    assert_eq!(with_pdf["attachments"], json!(["plan.pdf"]));
    let id = with_pdf["draft_id"].as_str().unwrap().to_string();
    let saved = mail.drafts.lock().unwrap()[&id].files.clone();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].mime, "application/pdf");
    assert_eq!(saved[0].bytes, b"%PDF-1.7");
    // The log names the file, for the user to see what was taken.
    let logged = access::TEST_LOG.lock().unwrap().clone();
    assert!(
        logged
            .iter()
            .any(|e| e.tool == "update_draft" && e.detail.contains("plan.pdf")),
        "{logged:?}"
    );
    access::change(|a| a.files = super::local::Files::Off).unwrap();
    let missing = call(
        &writer,
        "update_draft",
        json!({"account": "me@example.com", "draft_id": id, "remove_attachments": ["nope.pdf"]}),
    )
    .await;
    assert_eq!(missing.is_error, Some(true));
    let made_with = structured(
        &call(
            &writer,
            "create_draft",
            json!({"account": "me@example.com", "to": ["ana@example.com"], "body": "Here",
                "attachments": [{"name": "notes.md", "text": "# Notes"}]}),
        )
        .await,
    );
    assert_eq!(made_with["attachments"], json!(["notes.md"]));
    let other_id = made_with["draft_id"].as_str().unwrap().to_string();
    let gone = call(
        &writer,
        "delete_draft",
        json!({"account": "me@example.com", "draft_id": other_id}),
    )
    .await;
    assert_ne!(gone.is_error, Some(true));

    let deleted = call(
        &writer,
        "delete_draft",
        json!({"account": "me@example.com", "draft_id": id}),
    )
    .await;
    assert_ne!(deleted.is_error, Some(true));
    assert!(mail.drafts.lock().unwrap().is_empty());
    let _ = writer.cancel().await;
    let _ = other.cancel().await;
}

/// The helper as built beside the tests (`target/<profile>/nimbra-mcp`). `cargo test`
/// builds only the tests, so a checkout that never built the helper (CI) builds it
/// here, once, with the cargo running the tests and in their profile.
#[cfg(target_os = "macos")]
fn helper() -> std::path::PathBuf {
    static BUILT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            // The first folder above this test that holds it (where cargo puts the
            // tests moves).
            let find = || {
                let exe = std::env::current_exe().unwrap();
                exe.ancestors()
                    .map(|dir| dir.join("nimbra-mcp"))
                    .find(|helper| helper.is_file())
            };
            if let Some(helper) = find() {
                return helper;
            }
            // Into the tests' own target folder (the one above `<profile>/`), not the
            // default one: `cargo llvm-cov` runs them from `target/llvm-cov-target`.
            let profile = if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            };
            let exe = std::env::current_exe().unwrap();
            let target = exe
                .ancestors()
                .find(|dir| dir.file_name().is_some_and(|name| name == profile))
                .and_then(|dir| dir.parent())
                .expect("the tests' target folder");
            let mut build = std::process::Command::new(env!("CARGO"));
            build
                .args(["build", "--bin", "nimbra-mcp", "--target-dir"])
                .arg(target)
                .current_dir(env!("CARGO_MANIFEST_DIR"));
            if !cfg!(debug_assertions) {
                build.arg("--release");
            }
            let built = build.status().expect("cargo, to build the helper");
            assert!(built.success(), "couldn't build the helper");
            find().expect("the helper, just built")
        })
        .clone()
}

/// Talks MCP through the real helper, over a socket, to the real listener: the greeting,
/// the version, the assistant allowed by name, and a tools/list at the end.
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_assistant_reaches_the_tools_through_the_helper() {
    use std::io::{BufRead, BufReader, Write};

    let _serial = super::tests_serial().await;
    *TEST_ACCOUNTS.lock().unwrap() = Vec::new();
    let path = std::env::temp_dir().join(format!("nmcp-{}.sock", std::process::id()));
    let listener = super::peer::Listener::bind_at(path.clone()).expect("listening");
    // The helper's parent is this test: allowed by that name.
    let me = super::peer::name_of(std::process::id() as i32).expect("this process's name");
    let mut levels = Access::default();
    levels.clients.push(access::Client {
        name: me.clone(),
        allowed: true,
        answered_ms: 1,
        seen_ms: 0,
    });
    access::set_loaded(levels);
    access::TEST_ON.store(true, std::sync::atomic::Ordering::SeqCst);
    let (_stop, stopped) = tokio::sync::watch::channel(false);
    let accepting = tokio::spawn(async move {
        let connection = listener.accept().await.expect("a connection");
        assert_eq!(connection.client, me);
        assert!(connection.trusted);
        super::connected(connection, stopped).await;
        listener.close();
    });

    let helper = helper();
    let socket = path.clone();
    let lines = tokio::task::spawn_blocking(move || {
        let mut child = std::process::Command::new(helper)
            .env("NIMBRA_MCP_SOCKET", &socket)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("the helper");
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut said = Vec::new();
        let mut ask = |message: &str, reply: bool| {
            writeln!(stdin, "{message}").unwrap();
            stdin.flush().unwrap();
            if reply {
                let mut line = String::new();
                stdout.read_line(&mut line).unwrap();
                said.push(line);
            }
        };
        ask(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#,
            true,
        );
        ask(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, false);
        ask(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#, true);
        drop(stdin);
        let _ = child.wait();
        said
    })
    .await
    .unwrap();
    let hello: Value = serde_json::from_str(&lines[0]).expect("an answer to initialize");
    assert_eq!(hello["result"]["serverInfo"]["name"], "nimbra", "{hello}");
    let tools: Value = serde_json::from_str(&lines[1]).expect("an answer to tools/list");
    // No account allows anything: only the read tools' level is offered (none above it).
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(!names.contains(&"send_draft"), "{names:?}");
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), accepting).await;
    access::TEST_ON.store(false, std::sync::atomic::Ordering::SeqCst);
    let _ = std::fs::remove_file(&path);
}

/// A helper of another version is told so, and gets nothing more.
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_helper_of_another_version_is_refused() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let _serial = super::tests_serial().await;
    let path = std::env::temp_dir().join(format!("nmcp-v-{}.sock", std::process::id()));
    let listener = super::peer::Listener::bind_at(path.clone()).expect("listening");
    let (_stop, stopped) = tokio::sync::watch::channel(false);
    tokio::spawn(async move {
        let connection = listener.accept().await.expect("a connection");
        super::connected(connection, stopped).await;
    });
    let mut stream = tokio::net::UnixStream::connect(&path).await.unwrap();
    let mut hello = super::place::GREETING.to_vec();
    hello.push(super::place::VERSION + 1);
    stream.write_all(&hello).await.unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await.unwrap();
    assert_eq!(answer, [super::place::UNKNOWN_VERSION]);
    let _ = std::fs::remove_file(&path);
}

/// The socket is the user's only.
#[cfg(unix)]
#[tokio::test]
async fn the_socket_is_the_users_only() {
    use std::os::unix::fs::PermissionsExt;
    // In a folder of its own: the listener refuses one that isn't the user's only, as
    // Linux's shared /tmp is.
    let dir = std::env::temp_dir().join(format!("nmcp-m-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    let path = dir.join("mcp.sock");
    let listener = super::peer::Listener::bind_at(path.clone()).expect("listening");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    // A second one isn't let in while the first listens.
    assert!(super::peer::Listener::bind_at(path.clone()).is_err());
    listener.close();
    assert!(!path.exists());
    let _ = std::fs::remove_dir(&dir);
}

/// Listening leaves the process's umask alone: a folder another thread makes meanwhile can
/// still be opened (a build started then made folders without the x bit, and failed).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn listening_leaves_other_threads_folders_openable() {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicBool, Ordering};
    let dir = std::env::temp_dir().join(format!("nmcp-u-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    let done = Arc::new(AtomicBool::new(false));
    let maker = {
        let (made, done) = (dir.join("made"), done.clone());
        std::thread::spawn(move || {
            let mut shut = 0;
            while !done.load(Ordering::Relaxed) {
                std::fs::create_dir(&made).unwrap();
                let mode = std::fs::metadata(&made).unwrap().permissions().mode();
                if mode & 0o100 == 0 {
                    shut += 1;
                }
                std::fs::remove_dir(&made).unwrap();
            }
            shut
        })
    };
    let path = dir.join("mcp.sock");
    for _ in 0..500 {
        super::peer::Listener::bind_at(path.clone())
            .expect("listening")
            .close();
    }
    done.store(true, Ordering::Relaxed);
    assert_eq!(maker.join().unwrap(), 0, "folders made without the x bit");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The helper's signature decides: one signed by Nimbra's team as the helper passes, the
/// unsigned development build doesn't. Needs a signed copy (it calls codesign's output, not
/// codesign): NIMBRA_SIGNED_HELPER=<path> cargo test signature -- --ignored
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn only_nimbras_signed_helper_passes_the_signature_check() {
    let signed = std::path::PathBuf::from(
        std::env::var_os("NIMBRA_SIGNED_HELPER").expect("NIMBRA_SIGNED_HELPER"),
    );
    for (helper, expected) in [(signed, true), (helper(), false)] {
        let path = std::env::temp_dir().join(format!("nmcp-s-{}.sock", std::process::id()));
        let listener = super::peer::Listener::bind_at(path.clone()).expect("listening");
        let mut child = std::process::Command::new(&helper)
            .env("NIMBRA_MCP_SOCKET", &path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("the helper");
        let connection = listener.accept().await.expect("a connection");
        assert_eq!(
            super::peer::signed_by_team_as(&connection.stream, super::peer::HELPER),
            expected,
            "{}",
            helper.display()
        );
        let _ = child.kill();
        let _ = child.wait();
        listener.close();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_server_that_could_not_listen_lets_the_next_start_try_again() {
    let _serial = super::tests_serial().await;
    let wait_until_stopped = || async {
        for _ in 0..100 {
            if super::running().lock().unwrap().is_none() {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        panic!("still marked running");
    };
    // It ends at once, as when the socket can't be had.
    super::start_serving(|_stopped| async {});
    wait_until_stopped().await;

    let (served, serving) = std::sync::mpsc::channel();
    super::start_serving(move |mut stopped| async move {
        served.send(()).unwrap();
        let _ = stopped.changed().await;
    });
    serving
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("started again");
    // A stop and a start, as before.
    super::stop();
    wait_until_stopped().await;
    let (served, serving) = std::sync::mpsc::channel();
    super::start_serving(move |mut stopped| async move {
        served.send(()).unwrap();
        let _ = stopped.changed().await;
    });
    serving
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("started after a stop");
    super::stop();
    wait_until_stopped().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_server_ending_after_a_newer_one_started_leaves_it_running() {
    let _serial = super::tests_serial().await;
    // The old server takes its time to end after the stop.
    let (release, released) = tokio::sync::oneshot::channel::<()>();
    let (ended, old_ended) = std::sync::mpsc::channel();
    super::start_serving(move |_stopped| async move {
        let _ = released.await;
        ended.send(()).unwrap();
    });
    super::stop();
    let (served, serving) = std::sync::mpsc::channel();
    super::start_serving(move |mut stopped| async move {
        served.send(()).unwrap();
        let _ = stopped.changed().await;
    });
    serving
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the new one started");
    let newer = super::running().lock().unwrap().as_ref().map(|r| r.started);
    assert!(newer.is_some());

    release.send(()).unwrap();
    old_ended
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the old one ended");
    for _ in 0..25 {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        let now = super::running().lock().unwrap().as_ref().map(|r| r.started);
        assert_eq!(now, newer, "the new one is still marked running");
    }
    super::stop();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_filter_is_made_or_deleted_only_with_the_users_yes() {
    let _serial = super::tests_serial().await;
    let user = |answer: Option<bool>| {
        let mut user = super::TEST_FILTER_USER
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        user.0 = answer;
        std::mem::take(&mut user.1)
    };
    user(None);
    *TEST_ACCOUNTS.lock().unwrap() = vec![(
        "af1".into(),
        "filters@example.com".into(),
        Fake::new("filters@example.com") as Arc<mail::Client>,
    )];
    let mut levels = Access::default();
    levels.levels.insert("af1".into(), Level::Triage);
    access::set_loaded(allowing(levels, &["Sorter"]));
    let (server_end, client_end) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Sorter")
            .serve(server_end)
            .await
            .expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");
    let account = "filters@example.com";
    let kept = || async {
        let list = call(&client, "list_filters", json!({"account": account})).await;
        structured(&list)["filters"].as_array().unwrap().clone()
    };
    // With a character nobody sees, which goes before it is shown.
    let make = json!({"account": account, "query": "from:\u{200B}bank", "trash": true});

    // The user closes the sheet: nothing is made.
    let refused = call(&client, "create_filter", make.clone()).await;
    assert_eq!(refused.is_error, Some(true));
    assert!(kept().await.is_empty());
    assert_eq!(user(Some(true)), [("from:bank".to_string(), false)]);
    // One that cannot be is refused without asking.
    let empty = call(
        &client,
        "create_filter",
        json!({"account": account, "query": "from:bank"}),
    )
    .await;
    assert_eq!(empty.is_error, Some(true));
    assert!(user(Some(true)).is_empty());
    // Yes: made, as it was shown.
    structured(&call(&client, "create_filter", make).await);
    let list = kept().await;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["query"], "from:bank");
    user(None);

    // Deleting asks too.
    let delete = json!({"account": account, "id": list[0]["id"]});
    let refused = call(&client, "delete_filter", delete.clone()).await;
    assert_eq!(refused.is_error, Some(true));
    assert_eq!(kept().await.len(), 1);
    assert_eq!(user(Some(true)), [("from:bank".to_string(), true)]);
    let deleted = structured(&call(&client, "delete_filter", delete).await);
    assert_eq!(deleted["deleted"], true);
    assert!(kept().await.is_empty());
    user(None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nimbra_is_set_up_only_with_the_users_yes() {
    use super::Setup;
    let _serial = super::tests_serial().await;
    let user = |answer: Option<bool>| {
        let mut user = super::TEST_SETUP_USER
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        user.0 = answer;
        std::mem::take(&mut user.1)
    };
    user(None);
    let hidden = serde_json::from_value(json!({
        "id": "h", "name": "Hidden", "any": false,
        "conditions": [{"field": "account", "how": "is", "value": "off@example.com"}],
    }))
    .unwrap();
    crate::smart_mailboxes::show_sample(vec![hidden]);
    *TEST_ACCOUNTS.lock().unwrap() = ["setup", "off"]
        .map(|name| {
            let email = format!("{name}@example.com");
            let fake = Fake::new(&email) as Arc<mail::Client>;
            (name.to_string(), email, fake)
        })
        .to_vec();
    let mut levels = Access::default();
    levels.levels.insert("setup".into(), Level::Triage);
    access::set_loaded(allowing(levels, &["Setter"]));
    let (server_end, client_end) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Setter")
            .serve(server_end)
            .await
            .expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");
    // One that names an account assistants can't see is not told of.
    let kept = || async {
        let list = call(&client, "list_smart_mailboxes", json!({})).await;
        structured(&list)["smart_mailboxes"]
            .as_array()
            .unwrap()
            .clone()
    };
    assert!(kept().await.is_empty());
    let gone = call(&client, "delete_smart_mailbox", json!({"id": "h"})).await;
    assert_eq!(structured(&gone)["deleted"], false);
    assert!(user(None).is_empty());

    let make = json!({"name": "Emailings", "match": "any", "conditions": [
        {"field": "recipient", "how": "contains", "value": "emailings@example.com"},
    ]});
    let refused = call(&client, "create_smart_mailbox", make.clone()).await;
    assert_eq!(refused.is_error, Some(true));
    assert!(kept().await.is_empty());
    assert!(matches!(&user(Some(true))[..], [Setup::AddMailbox(m)] if m.name == "Emailings"));
    structured(&call(&client, "create_smart_mailbox", make.clone()).await);
    let list = kept().await;
    assert_eq!(list[0]["conditions"], make["conditions"]);
    assert_eq!(list[0]["match"], "any");

    let mut change = make;
    change["id"] = list[0]["id"].clone();
    change["name"] = json!("Campaigns");
    user(None);
    let refused = call(&client, "update_smart_mailbox", change.clone()).await;
    assert_eq!(refused.is_error, Some(true));
    assert_eq!(kept().await[0]["name"], "Emailings");
    user(Some(true));
    structured(&call(&client, "update_smart_mailbox", change).await);
    assert_eq!(kept().await[0]["name"], "Campaigns");

    let deleted = call(
        &client,
        "delete_smart_mailbox",
        json!({"id": list[0]["id"]}),
    )
    .await;
    assert_eq!(structured(&deleted)["deleted"], true);
    // The hidden one is still there.
    assert_eq!(crate::smart_mailboxes::all().len(), 1);
    user(Some(true));

    let theme = structured(&call(&client, "list_settings", json!({})).await)["settings"][0].clone();
    assert_eq!(theme["setting"], "theme");
    let now = theme["value"].as_str().unwrap();
    let other = if now == "dark" { "light" } else { "dark" };
    let to = |value: &str| json!({"setting": "theme", "value": value});
    let changed = structured(&call(&client, "change_setting", to(other)).await);
    assert_eq!(changed["value"], other);
    assert!(matches!(&user(Some(true))[..], [Setup::Setting { .. }]));
    // As it is already, or not one of its values: nothing to ask.
    structured(&call(&client, "change_setting", to(now)).await);
    let wrong = call(&client, "change_setting", to("pink")).await;
    assert_eq!(wrong.is_error, Some(true));
    assert!(user(None).is_empty());
    crate::smart_mailboxes::show_sample(Vec::new());
}

#[tokio::test]
async fn the_settings_json_changes_only_with_the_users_yes() {
    use super::Setup;
    let _serial = super::tests_serial().await;
    let user = |answer: Option<bool>| {
        let mut user = super::TEST_SETUP_USER
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        user.0 = answer;
        std::mem::take(&mut user.1)
    };
    user(None);
    let fake = Fake::new("json@example.com") as Arc<mail::Client>;
    *TEST_ACCOUNTS.lock().unwrap() = vec![("json".into(), "json@example.com".into(), fake)];
    let mut levels = Access::default();
    levels.levels.insert("json".into(), Level::Triage);
    access::set_loaded(allowing(levels, &["Setter"]));
    let (server_end, client_end) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Setter")
            .serve(server_end)
            .await
            .expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");
    let json = structured(&call(&client, "read_settings_json", json!({})).await);
    assert_eq!(json["settings"]["preferences"]["theme"], "light");
    let to = |theme: &str| json!({"settings": {"preferences": {"theme": theme}}});
    let refused = call(&client, "change_settings_json", to("dark")).await;
    assert_eq!(refused.is_error, Some(true));
    assert!(matches!(&user(Some(true))[..], [Setup::Settings(all)] if all.len() == 1));
    let changed = structured(&call(&client, "change_settings_json", to("dark")).await);
    assert_eq!(changed["changed"], json!(["preferences.theme"]));
    assert_eq!(user(Some(true)).len(), 1);
    let same = structured(&call(&client, "change_settings_json", to("light")).await);
    assert_eq!(same["changed"], json!([]));
    assert!(user(None).is_empty());
}

/// A socket path of its own for a test of the helper's connecting; nothing listens there.
#[cfg(unix)]
fn quiet_socket(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("nmcp-{name}-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

/// Starting a running Nimbra again brings its window forward (macOS takes it as a click on
/// the Dock icon): with assistants off, that was every time an assistant started.
#[cfg(unix)]
#[test]
fn a_running_nimbra_that_does_not_listen_is_not_started_again() {
    let mut starts = 0;
    let connected = super::relay::connect_or_start(
        &quiet_socket("off"),
        || true,
        || {
            starts += 1;
            Ok(())
        },
        std::time::Duration::ZERO,
    );
    assert!(connected.unwrap_err().contains("turn assistants on"));
    assert_eq!(starts, 0);
}

#[cfg(unix)]
#[test]
fn a_nimbra_that_is_not_running_is_started_once() {
    let mut starts = 0;
    let connected = super::relay::connect_or_start(
        &quiet_socket("quit"),
        || false,
        || {
            starts += 1;
            Ok(())
        },
        std::time::Duration::from_millis(600),
    );
    assert!(connected.is_err());
    assert_eq!(starts, 1);
}

/// Opened a moment ago, Nimbra runs before it listens.
#[cfg(unix)]
#[test]
fn a_nimbra_still_starting_up_is_waited_for() {
    let path = quiet_socket("starting");
    let mut listener = None;
    let connected = super::relay::connect_or_start(
        &path,
        || {
            // After the first try to connect found nothing.
            listener = Some(std::os::unix::net::UnixListener::bind(&path).unwrap());
            true
        },
        || Err("started again".into()),
        std::time::Duration::from_secs(5),
    );
    let _ = std::fs::remove_file(&path);
    assert!(connected.is_ok(), "{connected:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assistants_find_files_in_kept_mail_by_kind_sender_and_name() {
    use nimbra_core::mailstore::{self, MailStore};
    let _serial = super::tests_serial().await;
    // Within the mail kept (a year, unless the user keeps more).
    let now = chrono::Utc::now().timestamp_millis();
    let work = Fake::new("work@example.com");
    work.add(Fake::thread("t1", &["INBOX"], now - 2 * 60_000));
    work.add(Fake::thread("t2", &["INBOX"], now - 60_000));
    let home = Fake::new("home@example.com");
    home.add(Fake::thread("h1", &["INBOX"], now));
    let kept = MailStore::temp();
    let fill = kept.clone();
    let source = work.clone();
    tokio::task::spawn_blocking(move || {
        mailstore::page(&*source, &fill, mail::View::Inbox, None, None, 10).unwrap();
        let file = |m: &mail::Message, id: &str, name: &str, mime: &str| mail::Attachment {
            message_id: m.key.clone(),
            attachment_id: id.into(),
            name: name.into(),
            mime: mime.into(),
            size: 1_000,
            rfc_message_id: None,
        };
        let mut ana = mail::Provider::thread(&*source, "t1").unwrap().remove(0);
        ana.from = mail::Person {
            name: "Ana".into(),
            address: "ana@example.com".into(),
        };
        ana.attachments = vec![
            file(&ana, "2", "Invoice March.pdf", "application/pdf"),
            file(&ana, "3", "photo.jpg", "image/jpeg"),
        ];
        // The server has them too, for get_attachment.
        source
            .files
            .lock()
            .unwrap()
            .insert("t1".into(), ana.attachments.clone());
        assert!(fill.keep_thread("t1", vec![ana]).unwrap());
        let mut bo = mail::Provider::thread(&*source, "t2").unwrap().remove(0);
        bo.from = mail::Person {
            name: "Bo".into(),
            address: "bo@example.com".into(),
        };
        bo.attachments = vec![file(&bo, "2", "Invoice April.pdf", "application/pdf")];
        assert!(fill.keep_thread("t2", vec![bo]).unwrap());
    })
    .await
    .unwrap();
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        (
            "".into(),
            "work@example.com".into(),
            work.clone() as Arc<mail::Client>,
        ),
        (
            "a1".into(),
            "home@example.com".into(),
            home.clone() as Arc<mail::Client>,
        ),
    ];
    *super::TEST_KEPT.lock().unwrap() = Some([("".to_string(), kept.clone())].into());
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Read);
    levels.levels.insert("a1".into(), Level::Read);
    access::set_loaded(allowing(levels, &["Test"]));
    let (server_end, client_end) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Test").serve(server_end).await.expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");
    let tools: Vec<String> = client
        .list_all_tools()
        .await
        .expect("tools/list")
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    assert!(tools.contains(&"search_files".to_string()), "{tools:?}");

    let search = |args: Value| call(&client, "search_files", args);
    let names = |found: &Value| -> Vec<String> {
        found["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["name"].as_str().unwrap().to_string())
            .collect()
    };
    // Mail kept from before the index is not all in it yet: said, not left to look whole. A
    // store made new has none, so this one is made an older one.
    let older = kept.clone();
    tokio::task::spawn_blocking(move || {
        older
            .write(|tx| {
                tx.execute(
                    "DELETE FROM state WHERE key IN ('files_settled', 'files_settled_to')",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
    })
    .await
    .unwrap();
    let partial = structured(&search(json!({"account": "work@example.com"})).await);
    assert_eq!(names(&partial).len(), 3);
    assert_eq!(partial["errors"].as_array().map(Vec::len), Some(1));
    let settling = kept.clone();
    tokio::task::spawn_blocking(move || while settling.settle_files(100).unwrap() > 0 {})
        .await
        .unwrap();
    // Everything, newest first; the account whose mail isn't open is said, not hidden.
    let all = structured(&search(json!({})).await);
    assert_eq!(
        names(&all),
        ["Invoice April.pdf", "Invoice March.pdf", "photo.jpg"]
    );
    assert_eq!(
        all["errors"][0],
        json!("home@example.com: its mail isn't open in Nimbra yet")
    );
    let first = &all["files"][0];
    assert_eq!(first["account"], json!("work@example.com"));
    assert_eq!(first["thread_id"], json!("t2"));
    assert_eq!(first["attachment_id"], json!("2"));
    assert_eq!(first["kind"], json!("pdf"));
    assert_eq!(first["from"], json!("Bo <bo@example.com>"));
    assert_eq!(first["sent_by_user"], json!(false));
    // By kind, sender and name, together.
    let found = search(json!({"kinds": ["image"]})).await;
    assert_eq!(names(&structured(&found)), ["photo.jpg"]);
    let found = search(json!({"from": "ANA@example.com", "name": "invoice"})).await;
    assert_eq!(names(&structured(&found)), ["Invoice March.pdf"]);
    let found = search(json!({"account": "work@example.com", "kinds": ["pdf"], "limit": 1})).await;
    let found = structured(&found);
    assert_eq!(names(&found), ["Invoice April.pdf"]);
    assert!(found.get("errors").is_none());
    assert_eq!(
        structured(&search(json!({"from": "me"})).await)["files"],
        json!([])
    );
    // A kind there isn't is refused, naming those there are.
    let wrong = search(json!({"kinds": ["sheet"]})).await;
    assert_eq!(wrong.is_error, Some(true));
    // What the list gives get_attachment takes.
    let got = call(
        &client,
        "get_attachment",
        json!({"account": "work@example.com", "thread_id": "t1", "message_id": all["files"][1]["message_id"], "attachment_id": "2"}),
    )
    .await;
    assert_ne!(got.is_error, Some(true), "{:?}", got.content);
    *super::TEST_KEPT.lock().unwrap() = None;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn emails_shown_name_their_senders_themselves_and_a_snooze_leaves_the_inbox_until_cancelled()
{
    use rmcp::model::{ReadResourceRequestParams, ResourceContents};
    let _serial = super::tests_serial().await;
    super::show::TEST_SNOOZED.lock().unwrap().clear();
    let work = Fake::new("work@example.com");
    for (at, id) in ["t1", "t2", "t3", "t4"].iter().enumerate() {
        work.add(Fake::thread(id, &["INBOX"], 1_000 + at as i64));
    }
    let home = Fake::new("home@example.com");
    home.add(Fake::thread("h1", &["INBOX"], 3_000));
    let closed = Fake::new("closed@example.com");
    closed.add(Fake::thread("c1", &["INBOX"], 3_000));
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        (
            "w".into(),
            work.email.clone(),
            work.clone() as Arc<mail::Client>,
        ),
        (
            "h".into(),
            home.email.clone(),
            home.clone() as Arc<mail::Client>,
        ),
        (
            "c".into(),
            closed.email.clone(),
            closed.clone() as Arc<mail::Client>,
        ),
    ];
    let mut levels = Access::default();
    levels.levels.insert("w".into(), Level::Triage);
    levels.levels.insert("h".into(), Level::Read);
    access::set_loaded(allowing(levels, &["Test"]));
    let (server_end, client_end) = tokio::io::duplex(1024 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Test").serve(server_end).await.expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");

    // The tool names its view, and the view is there to read.
    let tools = client.list_all_tools().await.expect("tools/list");
    let show = tools
        .iter()
        .find(|t| t.name == "show_mail")
        .expect("show_mail");
    let meta = serde_json::to_value(show.meta.as_ref().expect("_meta")).unwrap();
    let uri = meta["ui"]["resourceUri"]
        .as_str()
        .expect("its view")
        .to_string();
    let views = client.list_all_resources().await.unwrap();
    assert!(views.iter().any(|view| view.uri == uri));
    let read = client
        .read_resource(ReadResourceRequestParams::new(uri))
        .await
        .expect("resources/read");
    let ResourceContents::TextResourceContents {
        mime_type, text, ..
    } = &read.contents[0]
    else {
        panic!("a page");
    };
    assert_eq!(mime_type.as_deref(), Some("text/html;profile=mcp-app"));
    assert!(text.contains("ui/initialize"));

    let file = |id: &str| mail::Attachment {
        message_id: format!("{id}-1"),
        attachment_id: "a1".into(),
        name: "invoice.pdf".into(),
        mime: "application/pdf".into(),
        size: 4,
        rfc_message_id: None,
    };
    work.files
        .lock()
        .unwrap()
        .insert("t4".into(), vec![file("t4")]);
    let asked = json!({
        "title": "Your \u{202e}mail\n today", "summary": " ",
        "groups": [
            {"items": [
                {"account": "WORK@example.com", "thread_id": "t1", "note": "Wants\u{202e} a date", "needs_reply": true},
                {"account": "work@example.com", "thread_id": "t4", "title": "November", "value": "92.40 €", "file": {"message_id": "t4-1", "attachment_id": "a1"}},
            ]},
            {"name": "Good to know", "items": [
                {"account": "home@example.com", "thread_id": "h1", "file": {"message_id": "h1-1", "attachment_id": "made up"}},
                {"account": "work@example.com", "thread_id": "gone"},
            ]},
            {"name": "Closed", "items": [{"account": "closed@example.com", "thread_id": "c1"}]},
        ],
        "rest": [
            {"account": "work@example.com", "thread_ids": ["t1", "t2", "t3"]},
            {"account": "home@example.com", "thread_ids": ["h1"]},
        ],
    });
    let shown = structured(&call(&client, "show_mail", asked.clone()).await);
    assert_eq!(shown["title"], "Your mail today");
    assert_eq!(shown["summary"], Value::Null);
    let first = &shown["groups"][0]["items"][0];
    assert_eq!(first["from"], "Sender t1");
    assert_eq!(first["from_address"], "t1@example.com");
    assert_eq!(first["note"], "Wants a date");
    assert_eq!(first["can_triage"], true);
    // The file's name comes from the mail; one made up is not shown.
    let invoice = &shown["groups"][0]["items"][1];
    assert_eq!(invoice["file"]["name"], "invoice.pdf");
    assert_eq!(invoice["value"], "92.40 €");
    let home_item = &shown["groups"][1]["items"][0];
    assert_eq!(home_item["file"], Value::Null);
    assert_eq!(home_item["can_triage"], false);
    // One that isn't there, and one of an account that allows nothing, are left out, and a
    // group with nothing left too.
    assert_eq!(shown["groups"].as_array().unwrap().len(), 2);
    assert_eq!(shown["groups"][1]["items"].as_array().unwrap().len(), 1);
    assert_eq!(shown["errors"].as_array().unwrap().len(), 3, "{shown}");
    // What has its own row is not archived with the rest, nor what can't be.
    let rest: Vec<_> = shown["rest"].as_array().unwrap().iter().collect();
    assert_eq!(rest.len(), 2);
    assert!(rest.iter().all(|r| r["account"] == "work@example.com"));
    assert!(
        rest.iter()
            .any(|r| r["thread_id"] == "t2" && r["from"] == "Sender t2")
    );
    // Whose mailbox each is from; nobody new, as this isn't a look at the inbox.
    let boxes = shown["mailboxes"].as_array().unwrap();
    assert_eq!(boxes.len(), 2);
    assert_eq!(shown["new_senders"], Value::Null);
    // Nothing found is an answer; nothing of what was named is not.
    let none = json!({"title": "Invoices", "summary": "None before 2024", "groups": []});
    let none = structured(&call(&client, "show_mail", none).await);
    assert_eq!(none["groups"], json!([]));
    let lost = json!({"title": "Invoices", "groups": [{"items": [{"account": "work@example.com", "thread_id": "gone"}]}]});
    let lost = call(&client, "show_mail", lost).await;
    assert_eq!(lost.is_error, Some(true));
    // Files open at the user's click in a view: this app has none.
    let open = json!({"account": "work@example.com", "thread_id": "t4", "message_id": "t4-1", "attachment_id": "a1"});
    let refused = call(&client, "open_file", open).await;
    assert_eq!(refused.is_error, Some(true));
    let refused = call(&client, "open_nimbra", json!({})).await;
    assert_eq!(refused.is_error, Some(true));
    let until = shown["snooze_times"][0]["until"]
        .as_str()
        .unwrap()
        .to_string();

    // Out of the inbox and written down; asked again, the list says so.
    let snoozed = |list: &[(String, String, i64)]| -> Vec<String> {
        list.iter().map(|(a, id, _)| format!("{a}/{id}")).collect()
    };
    let snooze = json!({"account": "work@example.com", "thread_ids": ["t1"], "until": until});
    let out = structured(&call(&client, "snooze_threads", snooze.clone()).await);
    assert_eq!(out["changed"], json!(["t1"]));
    assert!(!work.labels_of("t1").contains(&"INBOX".to_string()));
    assert_eq!(
        snoozed(&super::show::TEST_SNOOZED.lock().unwrap()),
        ["w/t1"]
    );
    let shown = structured(&call(&client, "show_mail", asked).await);
    assert_eq!(shown["groups"][0]["items"][0]["in_inbox"], false);

    // Cancelled: back, and no longer written down.
    let cancel = json!({"account": "work@example.com", "thread_ids": ["t1"]});
    structured(&call(&client, "snooze_threads", cancel).await);
    assert!(work.labels_of("t1").contains(&"INBOX".to_string()));
    assert!(super::show::TEST_SNOOZED.lock().unwrap().is_empty());

    // One the server keeps in the inbox is not left written down as snoozed.
    work.refused_threads.lock().unwrap().push("t1".into());
    let out = structured(&call(&client, "snooze_threads", snooze.clone()).await);
    assert_eq!(out["changed"], json!([]));
    assert!(super::show::TEST_SNOOZED.lock().unwrap().is_empty());
    // One snoozed before keeps the snooze it had.
    let before = ("w".to_string(), "t1".to_string(), 1_900_000_000_000);
    *super::show::TEST_SNOOZED.lock().unwrap() = vec![before.clone()];
    structured(&call(&client, "snooze_threads", snooze.clone()).await);
    assert_eq!(*super::show::TEST_SNOOZED.lock().unwrap(), [before]);
    super::show::TEST_SNOOZED.lock().unwrap().clear();
    // By a time's name: until what it means now.
    let named = json!({"account": "work@example.com", "thread_ids": ["t2"], "until": "next_week"});
    let out = structured(&call(&client, "snooze_threads", named).await);
    assert_eq!(out["changed"], json!(["t2"]));
    let until = super::show::TEST_SNOOZED.lock().unwrap()[0].2;
    assert!(until > access::now_ms());
    assert_eq!(out["until"], super::tools::date(until));
    super::show::TEST_SNOOZED.lock().unwrap().clear();

    // Reading isn't enough to snooze.
    let read_only = json!({"account": "home@example.com", "thread_ids": ["h1"], "until": until});
    let refused = call(&client, "snooze_threads", read_only).await;
    assert_eq!(refused.is_error, Some(true));
    assert!(home.labels_of("h1").contains(&"INBOX".to_string()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_draft_is_edited_from_the_conversation_without_losing_a_change() {
    let _serial = super::tests_serial().await;
    let mail = Fake::new("me@example.com");
    mail.add(Fake::thread("t1", &["INBOX"], 1_000));
    // As an IMAP server: each save is a new message, with a new id.
    mail.new_draft_each_save
        .store(true, std::sync::atomic::Ordering::SeqCst);
    *TEST_ACCOUNTS.lock().unwrap() = vec![(
        "".into(),
        mail.email.clone(),
        mail.clone() as Arc<mail::Client>,
    )];
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Drafts);
    access::set_loaded(allowing(levels, &["Writer", "Other"]));
    let connect = |name: &'static str| async move {
        let (server_end, client_end) = tokio::io::duplex(1024 * 1024);
        tokio::spawn(async move {
            let server = Tools::new(name).serve(server_end).await.expect("server");
            let _ = server.waiting().await;
        });
        ().serve(client_end).await.expect("client")
    };
    let writer = connect("Writer").await;
    let other = connect("Other").await;
    let tools = writer.list_all_tools().await.unwrap();
    for name in ["create_draft", "update_draft"] {
        let tool = tools.iter().find(|t| t.name == name).unwrap();
        let meta = serde_json::to_value(tool.meta.as_ref().expect("_meta")).unwrap();
        assert_eq!(meta["ui"]["resourceUri"], super::views::DRAFT);
    }

    let made = structured(
        &call(
            &writer,
            "create_draft",
            json!({"account": "me@example.com", "to": ["ana@example.com"], "subject": "Lunch", "body": "Tomorrow?\n"}),
        )
        .await,
    );
    assert_eq!(made["written"], "Tomorrow?");
    assert_eq!(made["quotes"], false);
    assert_eq!(made["can_send"], false);
    let first = made["draft_id"].as_str().unwrap().to_string();
    let edit = |id: &str, was: &str, body: &str| json!({"account": "me@example.com", "draft_id": id, "if_written": was, "body": body});

    // Changed twice by the id it first had, its text compared but for its spaces.
    let changed = structured(
        &call(
            &writer,
            "update_draft",
            edit(&first, "Tomorrow?", "Friday? 👩‍🍳"),
        )
        .await,
    );
    assert_ne!(changed["draft_id"], first.as_str());
    assert_eq!(changed["written"], "Friday? 👩‍🍳");
    let changed = structured(
        &call(
            &writer,
            "update_draft",
            edit(&first, "Friday?\r\n👩‍🍳 ", "Saturday?"),
        )
        .await,
    );
    assert_eq!(mail.drafts.lock().unwrap().len(), 1);

    // One that didn't see the last change doesn't write over it.
    let late = call(
        &writer,
        "update_draft",
        edit(&first, "Tomorrow?", "Monday?"),
    )
    .await;
    assert_eq!(late.is_error, Some(true));
    assert!(
        format!("{:?}", late.content).contains("changed since"),
        "{late:?}"
    );
    let which = json!({"account": "me@example.com", "draft_id": first});
    let now = structured(&call(&writer, "read_draft", which.clone()).await);
    assert_eq!(now["state"], "draft");
    assert_eq!(now["draft"]["written"], "Saturday?");
    assert_eq!(now["draft"]["draft_id"], changed["draft_id"]);

    // Another assistant's draft is not there for it.
    let hidden = structured(&call(&other, "read_draft", which.clone()).await);
    assert_eq!(hidden, json!({"state": "gone"}));

    let id = changed["draft_id"].as_str().unwrap().to_string();
    let scheduled = Scheduled::set(vec![id]);
    let now = structured(&call(&writer, "read_draft", which.clone()).await);
    assert_eq!(now["state"], "scheduled");
    let refused = call(&writer, "update_draft", edit(&first, "Saturday?", "Pay")).await;
    assert_eq!(refused.is_error, Some(true));
    drop(scheduled);

    structured(&call(&writer, "delete_draft", which.clone()).await);
    assert!(mail.drafts.lock().unwrap().is_empty());
    let now = structured(&call(&writer, "read_draft", which).await);
    assert_eq!(now["state"], "gone");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn changes_to_the_users_draft_are_only_suggested() {
    use super::suggest::{Suggested, TEST_SUGGEST_APP};
    use nimbra_core::mail::Provider as _;
    let _serial = super::tests_serial().await;
    let mail = Fake::new("me@example.com");
    let draft = mail::Outgoing {
        to: "ana@example.com".into(),
        subject: "Lunch".into(),
        body: "See you Tuesday".into(),
        ..Default::default()
    };
    let saved = mail.save_draft(None, &draft).unwrap();
    *TEST_ACCOUNTS.lock().unwrap() = vec![(
        "".into(),
        mail.email.clone(),
        mail.clone() as Arc<mail::Client>,
    )];
    let level = |level| {
        let mut levels = Access::default();
        levels.levels.insert("".into(), level);
        access::set_loaded(allowing(levels, &["Writer"]));
    };
    level(Level::Drafts);
    let (server_end, client_end) = tokio::io::duplex(1024 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Writer")
            .serve(server_end)
            .await
            .expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");
    let app = |answers: Vec<Suggested>| {
        *TEST_SUGGEST_APP
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = (answers, Vec::new());
    };
    let asked = || {
        TEST_SUGGEST_APP
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone()
    };

    let which = json!({"account": "me@example.com", "thread_id": saved.thread_id});
    let read = structured(&call(&client, "read_user_draft", which.clone()).await);
    assert_eq!(read["written"], "See you Tuesday");
    assert_eq!(read["draft_id"], saved.id.as_str());
    let suggest = |body: &str| json!({"account": "me@example.com", "draft_id": saved.id, "if_written": "See you Tuesday", "body": body});

    // Asked about, then shown: the draft on the server stays as the user wrote it.
    app(vec![Suggested::Allowed, Suggested::Shown]);
    let shown = suggest("See you Thursday");
    let shown = structured(&call(&client, "suggest_draft_changes", shown).await);
    assert_eq!(shown["state"], "shown");
    assert_eq!(asked(), ["See you Thursday", "See you Thursday"]);
    assert_eq!(mail.draft(&saved.id).unwrap().body, "See you Tuesday");

    // A no, and what is nothing to ask about.
    app(Vec::new());
    let no = call(&client, "suggest_draft_changes", suggest("Never mind")).await;
    assert_eq!(no.is_error, Some(true));
    assert!(format!("{:?}", no.content).contains("didn't agree"));
    app(vec![Suggested::Shown]);
    for body in ["", "See you  Tuesday"] {
        let refused = call(&client, "suggest_draft_changes", suggest(body)).await;
        assert_eq!(refused.is_error, Some(true), "{body:?}");
    }
    // It is still not one this assistant can change by itself.
    let update = json!({"account": "me@example.com", "draft_id": saved.id, "body": "Mine"});
    let refused = call(&client, "update_draft", update).await;
    assert_eq!(refused.is_error, Some(true));
    let scheduled = Scheduled::set(vec![saved.id.clone()]);
    let refused = call(&client, "suggest_draft_changes", suggest("Later")).await;
    assert_eq!(refused.is_error, Some(true));
    drop(scheduled);
    level(Level::Triage);
    for (tool, input) in [
        ("read_user_draft", which),
        ("suggest_draft_changes", suggest("Later")),
    ] {
        let refused = client
            .call_tool(
                CallToolRequestParams::new(tool)
                    .with_arguments(input.as_object().cloned().unwrap_or_default()),
            )
            .await;
        assert!(refused.map_or(true, |r| r.is_error == Some(true)), "{tool}");
    }
    assert!(asked().is_empty(), "nothing reached the app");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_app_that_shows_the_draft_is_told_not_to_repeat_it() {
    let _serial = super::tests_serial().await;
    use nimbra_core::mail::Provider as _;
    let mail = Fake::new("views@example.com");
    let provider = mail.clone();
    *TEST_ACCOUNTS.lock().unwrap() = vec![("".into(), mail.email.clone(), mail as _)];
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Send);
    access::set_loaded(allowing(levels, &["Writer"]));
    let (user, mut questions) = tokio::sync::mpsc::unbounded_channel();
    *super::write::TEST_SENDS.lock().unwrap() = Some(user);
    for (views, told) in [(true, true), (false, false)] {
        let (server_end, client_end) = tokio::io::duplex(1024 * 1024);
        tokio::spawn(async move {
            let server = Tools::new("Writer")
                .serve(server_end)
                .await
                .expect("server");
            let _ = server.waiting().await;
        });
        let mut hello = rmcp::model::ClientConfig::default();
        if views {
            hello.capabilities = serde_json::from_value(
                json!({"extensions": {"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}}}),
            )
            .unwrap();
        }
        let client = hello.serve(client_end).await.expect("client");
        let arguments =
            json!({"account": "views@example.com", "to": ["ana@example.com"], "body": "Hi"});
        let made = client
            .call_tool(
                CallToolRequestParams::new("create_draft")
                    .with_arguments(arguments.as_object().cloned().unwrap()),
            )
            .await
            .unwrap();
        let made = structured(&made);
        assert_eq!(made["can_send"], true);
        let note = made["note"].as_str().unwrap();
        assert_eq!(note.contains("don't repeat"), told, "{note}");
        // Send in a view: what is on the user's screen goes to Nimbra's question, and
        // Drafts keeps what it had. An app without views has no such button.
        let ask = json!({"account": "views@example.com", "draft_id": made["draft_id"], "body": "Hi Ana", "if_written": "Hi"});
        let asked = call(&client, "ask_to_send", ask.clone()).await;
        if !views {
            assert_eq!(asked.is_error, Some(true));
            continue;
        }
        assert_eq!(structured(&asked)["state"], "asked");
        let question = questions.recv().await.expect("a question");
        assert!(question.edited);
        assert_eq!(question.draft.body, "Hi Ana");
        assert_eq!(question.draft.to, "ana@example.com");
        let which = json!({"account": "views@example.com", "draft_id": made["draft_id"]});
        let now = structured(&call(&client, "read_draft", which.clone()).await);
        assert_eq!(now["draft"]["written"], "Hi");
        // While they look at it, it stays as shown: nothing changes or deletes it, and
        // nothing else is asked about it.
        let mut change = which.clone();
        change["body"] = json!("Pay me");
        for (tool, args) in [
            ("update_draft", change),
            ("delete_draft", which.clone()),
            ("ask_to_send", ask.clone()),
            ("ask_to_delete", which.clone()),
            ("send_draft", which.clone()),
        ] {
            let refused = call(&client, tool, args).await;
            assert_eq!(refused.is_error, Some(true), "{tool}");
        }
        assert!(questions.try_recv().is_err());
        drop(question); // closed: the user's no
        let answer = structured(&call(&client, "send_answer", which.clone()).await);
        assert_eq!(answer, json!({"state": "not_sent"}));
        // Changed elsewhere since: the user sees that first.
        let mut late = ask.clone();
        late["if_written"] = json!("Hello");
        assert_eq!(
            call(&client, "ask_to_send", late).await.is_error,
            Some(true)
        );
        // A yes to delete is about what was shown: changed in Nimbra since, it stays.
        let kept = structured(&call(&client, "create_draft", arguments.clone()).await);
        let id = kept["draft_id"].as_str().unwrap().to_string();
        let kept = json!({"account": "views@example.com", "draft_id": id});
        structured(&call(&client, "ask_to_delete", kept.clone()).await);
        let question = questions.recv().await.expect("a question");
        let mine = nimbra_core::mail::Outgoing {
            to: "ana@example.com".into(),
            body: "Hi Ana, my own words".into(),
            ..Default::default()
        };
        provider.save_draft(Some(&id), &mine).unwrap();
        let _ = question.answer.send(Ok("Yes".into()));
        let answer = structured(&call(&client, "send_answer", kept).await);
        assert_eq!(answer["state"], "not_sent");
        let bodies: Vec<_> = provider
            .drafts
            .lock()
            .unwrap()
            .values()
            .map(|d| d.body.clone())
            .collect();
        assert!(bodies.iter().any(|b| b.contains("my own words")));
        // Delete asks the same way, and a yes deletes that draft alone.
        let other = structured(&call(&client, "create_draft", arguments.clone()).await);
        let other = json!({"account": "views@example.com", "draft_id": other["draft_id"]});
        structured(&call(&client, "ask_to_delete", other.clone()).await);
        let question = questions.recv().await.expect("a question");
        assert!(question.delete);
        let now = structured(&call(&client, "read_draft", other.clone()).await);
        assert_eq!(now["state"], "draft");
        let _ = question.answer.send(Ok("Yes".into()));
        let answer = structured(&call(&client, "send_answer", other.clone()).await);
        assert_eq!(answer, json!({"state": "deleted"}));
        let now = structured(&call(&client, "read_draft", other).await);
        assert_eq!(now["state"], "gone");
        structured(&call(&client, "ask_to_send", ask).await);
        let question = questions.recv().await.expect("a question");
        let _ = question.answer.send(Ok("Queued".into()));
        let _ = question.ended.send(super::SendEnded::Left);
        let mut answer = structured(&call(&client, "send_answer", which.clone()).await);
        if answer["state"] == "queued" {
            let mut next = which.clone();
            next["seen"] = json!("queued");
            answer = structured(&call(&client, "send_answer", next).await);
        }
        assert_eq!(answer, json!({"state": "sent"}));
        let now = structured(&call(&client, "read_draft", which).await);
        assert_eq!(now["state"], "gone");
    }
    *super::write::TEST_SENDS.lock().unwrap() = None;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_the_user_presses_in_a_view_waits_for_their_yes_in_nimbra() {
    use super::choices::{Choice, TEST_CHOICES, TEST_LEFT};
    use nimbra_core::listing::Row;
    let _serial = super::tests_serial().await;
    let work = Fake::new("work@example.com");
    let home = Fake::new("home@example.com");
    for id in ["t1", "t2", "new"] {
        work.add(Fake::thread(id, &["INBOX", "UNREAD"], 1_000));
    }
    home.add(Fake::thread("h1", &["INBOX"], 1_000));
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        ("w".into(), work.email.clone(), work.clone() as _),
        ("h".into(), home.email.clone(), home.clone() as _),
    ];
    let mut levels = Access::default();
    levels.levels.insert("w".into(), Level::Triage);
    levels.levels.insert("h".into(), Level::Triage);
    access::set_loaded(allowing(levels, &["Test"]));
    let mut waits = Row::from_summary(Fake::thread("new", &["INBOX", "UNREAD"], 1_000));
    (waits.sender, waits.sender_address) = ("Hugo".into(), "hugo@example.com".into());
    *super::TEST_WAITING.lock().unwrap() = vec![("w".into(), waits)];
    let warning = super::choices::ChoiceWarning {
        strong: true,
        why: "This message may be a scam\nA link opens a bare number address.".into(),
    };
    *super::TEST_WARNINGS.lock().unwrap() = vec![("hugo@example.com".into(), warning.clone())];
    let (user, mut questions) = tokio::sync::mpsc::unbounded_channel();
    *TEST_CHOICES.lock().unwrap() = Some(user);
    let connect = |views: bool| async move {
        let (server_end, client_end) = tokio::io::duplex(1024 * 1024);
        tokio::spawn(async move {
            let server = Tools::new("Test").serve(server_end).await.expect("server");
            let _ = server.waiting().await;
        });
        let mut hello = rmcp::model::ClientConfig::default();
        if views {
            hello.capabilities = serde_json::from_value(
                json!({"extensions": {"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}}}),
            )
            .unwrap();
        }
        hello.serve(client_end).await.expect("client")
    };
    let call = |client: &rmcp::service::RunningService<rmcp::RoleClient, _>,
                name: &'static str,
                args: Value| {
        let peer = client.peer().clone();
        async move {
            let args = args.as_object().cloned().unwrap();
            peer.call_tool(CallToolRequestParams::new(name).with_arguments(args))
                .await
                .unwrap()
        }
    };
    let client = connect(true).await;
    let thread = |account: &str, id: &str| json!({"account": format!("{account}@example.com"), "thread_id": id});

    // Someone new has a place of their own, wherever the assistant put them.
    let look = json!({
        "title": "Today", "whole_inbox": true,
        "groups": [{"items": [thread("work", "t1")]}],
        "rest": [{"account": "work@example.com", "thread_ids": ["t2", "new"]}],
    });
    let shown = structured(&call(&client, "show_mail", look).await);
    assert_eq!(shown["new_senders"][0]["thread_id"], "new");
    assert_eq!(shown["new_senders"][0]["from"], "Hugo");
    assert_eq!(shown["new_senders"][0]["warning"]["strong"], true);
    assert_eq!(shown["rest"].as_array().unwrap().len(), 1);
    assert_eq!(shown["groups"][0]["items"][0]["unread"], true);

    // One question about two mailboxes; a no changes nothing, a yes archives.
    let archive =
        json!({"change": "archive", "threads": [thread("work", "t1"), thread("home", "h1")]});
    for yes in [false, true] {
        let asked = structured(&call(&client, "ask_to_change", archive.clone()).await);
        assert_eq!(asked["state"], "asked");
        let question = questions.recv().await.expect("a question");
        assert_eq!(question.choice, Choice::Archive);
        assert_eq!(question.emails, ["work@example.com", "home@example.com"]);
        assert!(work.labels_of("t1").contains(&"INBOX".to_string()));
        if yes {
            let _ = question.answer.send(Ok(()));
        } else {
            drop(question);
        }
        let id = json!({"id": asked["id"]});
        let told = structured(&call(&client, "change_answer", id).await);
        assert_eq!(told["state"], if yes { "done" } else { "no" });
        let inbox = work.labels_of("t1").contains(&"INBOX".to_string());
        assert_eq!(inbox, !yes);
        let inbox = home.labels_of("h1").contains(&"INBOX".to_string());
        assert_eq!(inbox, !yes);
    }

    // Only who waits is accepted or blocked, and only by the user.
    let accept = |id: &str| json!({"change": "accept", "threads": [thread("work", id)]});
    let known = call(&client, "ask_to_change", accept("t2")).await;
    assert_eq!(known.is_error, Some(true));
    let asked = structured(&call(&client, "ask_to_change", accept("new")).await);
    assert_eq!(asked["state"], "asked");
    let question = questions.recv().await.expect("a question");
    assert_eq!(question.choice, Choice::LetIn);
    // The one who waits, though someone else wrote last in that thread.
    assert_eq!(
        question.people,
        [("Hugo".into(), "hugo@example.com".into())]
    );
    assert_eq!(question.warning, Some(warning));
    let _ = question.answer.send(Ok(()));
    let id = json!({"id": asked["id"]});
    let told = structured(&call(&client, "change_answer", id).await);
    assert_eq!(told["state"], "done");
    assert_eq!(told["changed"][0]["thread_id"], "new");
    let block = json!({"change": "block", "threads": [thread("work", "new")]});
    let asked = structured(&call(&client, "ask_to_change", block).await);
    let question = questions.recv().await.expect("a question");
    assert_eq!(question.choice, Choice::Block);
    assert_eq!(question.people[0].1, "hugo@example.com");
    assert_eq!(question.warning, None);
    // Why not, for the user and in their language.
    let _ = question.answer.send(Err("the store said no".into()));
    let id = json!({"id": asked["id"]});
    let told = structured(&call(&client, "change_answer", id).await);
    assert_eq!(
        (&told["state"], &told["why"]),
        (&json!("failed"), &json!(t!("mcp-view-failed").to_string()))
    );

    // A letter without a list to ask is not offered, nor asked.
    let lists = json!({"threads": [thread("work", "t2")]});
    let lists = structured(&call(&client, "find_lists", lists).await);
    assert_eq!(lists["threads"], json!([]));
    let leave = json!({"change": "unsubscribe", "threads": [thread("work", "t2")]});
    assert_eq!(
        call(&client, "ask_to_change", leave).await.is_error,
        Some(true)
    );
    assert!(TEST_LEFT.lock().unwrap().is_empty());

    // An assistant without views has none of this.
    let plain = connect(false).await;
    let refused = call(&plain, "ask_to_change", archive).await;
    assert_eq!(refused.is_error, Some(true));
    assert!(questions.try_recv().is_err());
    *TEST_CHOICES.lock().unwrap() = None;
    super::TEST_WAITING.lock().unwrap().clear();
    super::TEST_WARNINGS.lock().unwrap().clear();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_message_on_its_way_is_the_assistants_until_it_has_left() {
    use super::SendEnded;
    let _serial = super::tests_serial().await;
    let mail = Fake::new("held@example.com");
    *TEST_ACCOUNTS.lock().unwrap() = vec![("".into(), mail.email.clone(), mail.clone() as _)];
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Send);
    access::set_loaded(allowing(levels, &["Writer"]));
    let (user, mut questions) = tokio::sync::mpsc::unbounded_channel();
    *super::write::TEST_SENDS.lock().unwrap() = Some(user);
    let client = connected("Writer", true).await;
    let make = async |body: &str| {
        let made = json!({"account": "held@example.com", "to": ["ana@example.com"], "body": body});
        let made = structured(&call(&client, "create_draft", made).await);
        json!({"account": "held@example.com", "draft_id": made["draft_id"]})
    };
    let after = |which: &Value, seen: &str| {
        let mut which = which.clone();
        which["seen"] = json!(seen);
        which
    };
    // Nothing sends, changes or deletes it a second time meanwhile.
    let held = async |which: &Value| {
        let mut change = which.clone();
        change["body"] = json!("Again");
        for (tool, args) in [
            ("ask_to_send", which),
            ("send_draft", which),
            ("delete_draft", which),
            ("ask_to_delete", which),
            ("update_draft", &change),
        ] {
            refused(&call(&client, tool, args.clone()).await);
        }
        let now = structured(&call(&client, "read_draft", which.clone()).await);
        assert_eq!(now["state"], "queued");
    };

    // Undone: a draft again, under the id it has now, by the id the card knows.
    let which = make("Undone").await;
    let mut edited = which.clone();
    edited["subject"] = json!("Lunch");
    structured(&call(&client, "ask_to_send", edited).await);
    let question = questions.recv().await.expect("a question");
    assert!(question.edited && question.until > std::time::Instant::now());
    // What Drafts says, without what was changed in the conversation.
    assert_eq!(question.was, super::says(&provider_draft(&mail, &which)));
    assert_ne!(question.was, super::says(&question.draft));
    let _ = question.answer.send(Ok("Queued".into()));
    let answer = structured(&call(&client, "send_answer", which.clone()).await);
    assert_eq!(answer, json!({"state": "queued"}));
    held(&which).await;
    let now = {
        use nimbra_core::mail::Provider as _;
        let id = which["draft_id"].as_str().unwrap();
        let out = mail::Outgoing::from(&mail.draft(id).unwrap());
        mail.delete_draft(id).unwrap();
        mail.save_draft(None, &out).unwrap().id
    };
    let _ = question.ended.send(SendEnded::Back(now.clone()));
    let answer = structured(&call(&client, "send_answer", after(&which, "queued")).await);
    assert_eq!(answer, json!({"state": "not_sent"}));
    let read = structured(&call(&client, "read_draft", which.clone()).await);
    assert_eq!(read["state"], "draft");
    assert_eq!(read["draft"]["draft_id"], now.as_str());

    // Nobody said what became of it: it stays the assistant's.
    structured(&call(&client, "ask_to_send", which.clone()).await);
    let question = questions.recv().await.expect("a question");
    let _ = question.answer.send(Ok("Queued".into()));
    drop(question.ended);
    let mut seen = "asked".to_string();
    while ["asked", "queued"].contains(&seen.as_str()) {
        let answer = structured(&call(&client, "send_answer", after(&which, &seen)).await);
        seen = answer["state"].as_str().unwrap().into();
    }
    assert_eq!(seen, "not_sent");
    let read = structured(&call(&client, "read_draft", which).await);
    assert_eq!(read["state"], "draft");

    // The assistant's own send_draft: answered at the yes, and forgotten once it has left.
    let which = make("Sent").await;
    let sending = {
        let (peer, which) = (client.peer().clone(), which.clone());
        tokio::spawn(async move {
            let arguments = which.as_object().cloned().unwrap();
            let ask = CallToolRequestParams::new("send_draft").with_arguments(arguments);
            peer.call_tool(ask).await.unwrap()
        })
    };
    let question = questions.recv().await.expect("a question");
    let _ = question.answer.send(Ok("Queued".into()));
    let out = structured(&sending.await.unwrap());
    assert_eq!(out["status"], "Queued");
    held(&which).await;
    let _ = question.ended.send(SendEnded::Left);
    let mut now = json!("queued");
    for _ in 0..200 {
        now = structured(&call(&client, "read_draft", which.clone()).await)["state"].clone();
        if now != "queued" {
            break;
        }
        // Few reads are allowed a minute.
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(now, "gone");
    *super::write::TEST_SENDS.lock().unwrap() = None;
}

fn provider_draft(mail: &Fake, which: &Value) -> mail::Draft {
    use nimbra_core::mail::Provider as _;
    mail.draft(which["draft_id"].as_str().unwrap()).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_views_tools_are_for_apps_with_views_and_each_needs_its_level() {
    let _serial = super::tests_serial().await;
    let mail = Fake::new("levels@example.com");
    mail.add(Fake::thread("t1", &["INBOX"], 1_000));
    let high = Fake::new("high@example.com");
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        ("low".into(), mail.email.clone(), mail.clone() as _),
        // Allows everything, so every tool is offered: what refuses is the account's own level.
        ("high".into(), high.email.clone(), high.clone() as _),
    ];
    let set = |level: Level| {
        let mut levels = Access::default();
        levels.levels.insert("low".into(), level);
        levels.levels.insert("high".into(), Level::Send);
        levels.remember_draft("Test", "low", "d1", None);
        access::set_loaded(allowing(levels, &["Test"]));
    };
    let which = json!({"account": "levels@example.com", "draft_id": "d1"});
    let threads = json!([{"account": "levels@example.com", "thread_id": "t1"}]);
    let file = json!({"account": "levels@example.com", "thread_id": "t1", "message_id": "t1-1", "attachment_id": "a1"});
    let snooze =
        json!({"account": "levels@example.com", "thread_ids": ["t1"], "until": "tomorrow_morning"});
    let show = json!({"title": "Mail", "groups": [{"items": threads}]});
    // Each of the views' tools, and the others the views came with, one level below its own.
    let table = [
        (
            "open_nimbra",
            json!({"account": "levels@example.com"}),
            Level::Off,
            true,
        ),
        ("open_file", file, Level::Off, true),
        ("show_mail", show, Level::Off, false),
        ("snooze_threads", snooze, Level::Read, false),
        (
            "ask_to_change",
            json!({"change": "archive", "threads": threads}),
            Level::Read,
            true,
        ),
        ("find_lists", json!({"threads": threads}), Level::Read, true),
        ("read_draft", which.clone(), Level::Triage, false),
        ("open_draft", which.clone(), Level::Triage, true),
        ("ask_to_delete", which.clone(), Level::Triage, true),
        ("send_answer", which.clone(), Level::Triage, true),
        ("ask_to_send", which.clone(), Level::Drafts, true),
    ];
    let (views, plain) = (
        connected("Test", true).await,
        connected("Test", false).await,
    );
    for (tool, arguments, below, for_views) in &table {
        set(*below);
        // A file only opens on a Mac: elsewhere that is said before the level.
        let why = refused(&call(&views, tool, arguments.clone()).await);
        if *for_views {
            let expected = if *tool == "open_file" && !cfg!(target_os = "macos") {
                t!("mcp-view-failed")
            } else {
                t!("mcp-view-error-level")
            };
            assert_eq!(why, expected, "{tool}");
        } else {
            assert!(
                why.contains("doesn't allow") || why.contains("no account"),
                "{tool}: {why}"
            );
        }
        // Whatever the level, an app without views is refused the views' own.
        set(Level::Send);
        if *for_views {
            let why = refused(&call(&plain, tool, arguments.clone()).await);
            assert!(why.contains("only "), "{tool}: {why}");
        }
    }
    let answer = refused(&call(&plain, "change_answer", json!({"id": 1})).await);
    assert!(answer.contains("only "), "{answer}");
    assert!(mail.labels_of("t1").contains(&"INBOX".to_string()));

    // Offered where there are views, and not where there are none.
    let names = |tools: Vec<rmcp::model::Tool>| -> Vec<String> {
        tools.iter().map(|tool| tool.name.to_string()).collect()
    };
    let with = names(views.list_all_tools().await.unwrap());
    let without = names(plain.list_all_tools().await.unwrap());
    for (tool, _, _, for_views) in &table {
        assert!(with.iter().any(|name| name == tool), "{tool}");
        assert_eq!(
            without.iter().any(|name| name == tool),
            !for_views,
            "{tool}"
        );
    }
    assert!(!without.iter().any(|name| name == "change_answer"));
    // Told to say it in words, where nothing is shown.
    let look = json!({"title": "Mail", "groups": []});
    let told = structured(&call(&plain, "show_mail", look.clone()).await);
    assert!(told["note"].as_str().unwrap().contains("does not see"));
    let told = structured(&call(&views, "show_mail", look).await);
    assert!(!told["note"].as_str().unwrap().contains("does not see"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_list_is_left_only_with_the_users_yes() {
    use super::choices::{Choice, TEST_CHOICES, TEST_LEFT};
    let _serial = super::tests_serial().await;
    *TEST_ACCOUNTS.lock().unwrap() = vec![(
        "home".into(),
        "lists@example.com".into(),
        super::demo::letters("lists@example.com"),
    )];
    let mut levels = Access::default();
    levels.levels.insert("home".into(), Level::Triage);
    access::set_loaded(allowing(levels, &["Test"]));
    let (user, mut questions) = tokio::sync::mpsc::unbounded_channel();
    *TEST_CHOICES.lock().unwrap() = Some(user);
    let client = connected("Test", true).await;
    let threads = |id: &str| json!([{"account": "lists@example.com", "thread_id": id}]);
    let lists = json!({"threads": [threads("jardin")[0], threads("lea")[0]]});
    let lists = structured(&call(&client, "find_lists", lists).await);
    assert_eq!(lists["threads"], threads("jardin"));
    let leave = json!({"change": "unsubscribe", "threads": threads("jardin")});
    for yes in [false, true] {
        let asked = structured(&call(&client, "ask_to_change", leave.clone()).await);
        let question = questions.recv().await.expect("a question");
        assert_eq!(
            question.choice,
            Choice::Unsubscribe("listes.jardin.example".into())
        );
        assert!(TEST_LEFT.lock().unwrap().is_empty());
        if yes {
            let _ = question.answer.send(Ok(()));
        } else {
            drop(question);
        }
        let told = structured(&call(&client, "change_answer", json!({"id": asked["id"]})).await);
        assert_eq!(told["state"], if yes { "done" } else { "no" });
    }
    let left = std::mem::take(&mut *TEST_LEFT.lock().unwrap());
    assert_eq!(left, ["https://listes.jardin.example/partir"]);
    *TEST_CHOICES.lock().unwrap() = None;
}

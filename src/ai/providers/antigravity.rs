//! The user's own installed Antigravity CLI (`agy acp`), Google's agent, signed in by them
//! (their Google account, Gemini Enterprise or a key). Nimbra never reads its sign-in.
//! Talked with over the Agent Client Protocol: JSON-RPC, a message a line.
//!
//! Antigravity has tools of its own that can't be turned off by name, so, as with Codex, it
//! fails closed:
//! - it runs on a clean Antigravity folder of its own (`--gemini-dir`), removed after, so none
//!   of the user's hooks, MCP servers or plugins are there: those can start before a request
//!   can be refused. The folder has links to the user's sign-in files, never copies, and the
//!   few settings that say which model and account to use (`clean_folder`);
//! - where that can't be done (a version without the flag, a sign-in it can't see from there),
//!   it runs on the user's own folder, and only if that has no hooks or MCP servers;
//! - it runs in an empty folder of its own, in its approval-asking mode (`default`), told it
//!   can read no file and has no terminal;
//! - every request it makes (a permission, a file, a terminal, a question) is refused, and
//!   so is any tool call it reports: the run ends at once;
//! - after, its working folder may hold only the empty skill folders it makes, and any files of
//!   the session in the user's Antigravity folder are removed: nothing is kept.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use super::super::locate;
use super::super::model::{AiError, Cancel, Ending, Model, Request};
use super::super::process::{self, Conversation, Next, Run, TempFolder};

const TIMEOUT: Duration = Duration::from_secs(180);
/// The first release that serves any ACP client, not only the editors it lists.
const MIN_VERSION: [u32; 3] = [1, 5, 1];
/// The most text an answer may have, in characters.
const MAX_ANSWER: usize = 128_000;
/// A hooks or MCP file bigger than this is taken as set up.
const MAX_CONFIG: u64 = 64_000;
/// The app's folder in the Antigravity folder.
const APP: &str = "antigravity-cli";
/// Where a sign-in kept in files is, by version, and the mark of the newer kind. Most
/// sign-ins are in the system's keyring instead, which needs nothing from here.
const SIGN_IN_FILES: [&str; 3] = [
    "antigravity-cli/antigravity-oauth-token",
    "antigravity-cli/antigravity-oauth-token-unified",
    "antigravity-unified-session",
];
/// The settings a clean folder keeps: the model, the kind of sign-in and its Cloud project.
const KEPT_SETTINGS: [&str; 3] = ["model", "modelProvider", "gcp"];
/// What it prints instead of opening a browser when it needs a sign-in.
const SIGN_IN: [&str; 2] = [
    "Open the following link to authenticate",
    "No browser is available here",
];

pub struct Antigravity {
    pub program: PathBuf,
    /// Empty: the model the user's Antigravity has chosen.
    pub model: String,
    /// The user's Antigravity folder (`folder()`), for its hooks and its sessions.
    pub folder: Option<PathBuf>,
}

/// The arguments, all Nimbra's own: the mail goes in the prompt message, never here.
/// `clean` is the Antigravity folder to use instead of the user's.
fn args(clean: Option<&str>) -> Vec<String> {
    let mut args = vec!["acp".into()];
    if let Some(clean) = clean {
        args.extend([
            "--gemini-dir".into(),
            clean.into(),
            "--include-default-customizations=false".into(),
            "--disable-telemetry".into(),
        ]);
    }
    args
}

/// Variables for its process: no update while it answers, and no browser opened by a
/// request in the background (a missing sign-in is said instead).
fn env() -> Vec<(&'static str, &'static str)> {
    vec![
        ("AGY_CLI_DISABLE_AUTO_UPDATE", "true"),
        (
            "BROWSER",
            if cfg!(windows) {
                "nimbra-no-browser"
            } else {
                "false"
            },
        ),
    ]
}

pub fn find(set_by_user: Option<&Path>) -> Option<PathBuf> {
    locate::find("agy", set_by_user)
}

/// The user's Antigravity folder: `GEMINI_HOME`, or `.gemini` in their home folder.
pub fn folder() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("GEMINI_HOME").map(PathBuf::from)
        && home.is_absolute()
    {
        return Some(home);
    }
    locate::home().map(|home| home.join(".gemini"))
}

impl Model for Antigravity {
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<Ending, AiError> {
        let mut talk = Acp::new(
            Job::Answer {
                prompt: prompt(request),
                on_text,
                length: 0,
            },
            &self.model,
        );
        converse(
            &self.program,
            self.folder.as_deref(),
            TIMEOUT,
            cancel,
            &mut talk,
        )?;
        talk.ending.ok_or(AiError::BadAnswer)
    }
}

/// The models the user's Antigravity offers, from a session that asks nothing. Blocking.
pub fn models(program: &Path, folder: Option<&Path>) -> Result<Vec<String>, AiError> {
    let mut talk = Acp::new(Job::List(Vec::new()), "");
    converse(
        program,
        folder,
        Duration::from_secs(60),
        &Cancel::new(),
        &mut talk,
    )?;
    match talk.job {
        Job::List(models) => Ok(models),
        Job::Answer { .. } => Err(AiError::BadAnswer),
    }
}

/// Talks with Antigravity on a clean folder, or, where that can't be done, on the user's own
/// `folder` if it has no hooks or MCP servers.
fn converse(
    program: &Path,
    folder: Option<&Path>,
    timeout: Duration,
    cancel: &Cancel,
    talk: &mut Acp<'_>,
) -> Result<(), AiError> {
    let talk_on = |clean: Option<&str>, talk: &mut Acp<'_>| {
        let talked = process::talk(
            Run {
                program,
                args: args(clean),
                stdin: String::new(),
                timeout,
                env: env(),
            },
            cancel,
            talk,
        );
        if let (Some(folder), Some(session)) = (folder, &talk.session) {
            remove_session(folder, session);
        }
        talked
    };

    let mut signed_out = false;
    if let Ok(clean) = clean_folder(folder)
        && let Some(path) = clean.path().to_str()
    {
        let talked = talk_on(Some(path), talk);
        signed_out = talked == Err(AiError::CliSignedOut);
        // It ended without a word: a version that doesn't know the flags.
        let unknown_flags = talked == Err(AiError::BadAnswer) && !talk.heard;
        // Without a session, nothing of the request was sent yet, so it can be asked again.
        if talk.session.is_some() || !(signed_out || unknown_flags) {
            return talked;
        }
    }
    if folder.is_none_or(has_extras) {
        return Err(if signed_out {
            AiError::CliSignedOut
        } else {
            AiError::CliExtras
        });
    }
    talk.restart();
    talk_on(None, talk)
}

/// An Antigravity folder with nothing of the user's `folder` but links to its sign-in files
/// and `KEPT_SETTINGS`. An error when those can't be carried over: running without them could
/// use another account or model than the user chose.
fn clean_folder(folder: Option<&Path>) -> std::io::Result<TempFolder> {
    let clean = TempFolder::new()?;
    let app = clean.path().join(APP);
    std::fs::create_dir(&app)?;
    let Some(folder) = folder else {
        return Ok(clean);
    };
    // File by file, never a whole folder: Antigravity tidies up what it finds in its own.
    for file in SIGN_IN_FILES {
        let from = folder.join(file);
        if from.is_file() {
            link(&from, &clean.path().join(file))?;
        }
    }
    let settings = folder.join(APP).join("settings.json");
    if settings.try_exists()? {
        if std::fs::metadata(&settings)?.len() > MAX_CONFIG {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let text = std::fs::read_to_string(&settings)?;
        if !text.trim().is_empty() {
            let mut all: serde_json::Map<String, Value> = serde_json::from_str(&text)?;
            all.retain(|key, _| KEPT_SETTINGS.contains(&key.as_str()));
            std::fs::write(app.join("settings.json"), Value::Object(all).to_string())?;
        }
    }
    Ok(clean)
}

/// A link at `to` to the file `from`, so a sign-in is never copied.
#[cfg(unix)]
fn link(from: &Path, to: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(from, to)
}

/// A hard link: a symbolic one needs a privilege most Windows accounts don't have.
#[cfg(windows)]
fn link(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::hard_link(from, to)
}

/// Our instructions, then the request: Antigravity's own system prompt can't be replaced,
/// so ours leads the one message, as with Codex.
fn prompt(request: &Request) -> String {
    format!(
        "Use only the input below. Do not use tools, read or write files, run commands, or ask questions.\n\n{}\n\n{}",
        request.system, request.user
    )
}

enum Job<'a> {
    /// The answer's text goes to `on_text` as it comes.
    Answer {
        prompt: String,
        on_text: &'a mut dyn FnMut(&str),
        length: usize,
    },
    /// The models offered, once the session says.
    List(Vec<String>),
}

/// What our last request was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Initialize,
    Authenticate,
    NewSession,
    Mode,
    Model,
    Thinking,
    Prompt,
}

/// Our side of one session.
struct Acp<'a> {
    job: Job<'a>,
    /// The model to use; empty for Antigravity's own choice.
    model: String,
    /// Its working folder, for the session.
    cwd: String,
    next_id: u64,
    waiting: Option<(u64, Step)>,
    /// A sign-in method to try once, if the session asks for one.
    sign_in: Option<String>,
    signed_in: bool,
    /// The session's id, once it is made (checked to be a UUID).
    session: Option<String>,
    /// Settings still to change before the prompt, in order.
    setup: Vec<(Step, &'static str, Value)>,
    ending: Option<Ending>,
    /// Whether it has said anything in the protocol.
    heard: bool,
}

impl<'a> Acp<'a> {
    fn new(job: Job<'a>, model: &str) -> Self {
        Self {
            job,
            model: model.trim().to_string(),
            cwd: String::new(),
            next_id: 0,
            waiting: None,
            sign_in: None,
            signed_in: false,
            session: None,
            setup: Vec::new(),
            ending: None,
            heard: false,
        }
    }

    /// Ready to be asked again by a new process, before any session was made.
    fn restart(&mut self) {
        self.waiting = None;
        self.sign_in = None;
        self.signed_in = false;
        self.heard = false;
    }

    fn ask(&mut self, step: Step, method: &str, params: Value, say: &mut dyn FnMut(String)) {
        self.next_id += 1;
        self.waiting = Some((self.next_id, step));
        say(
            json!({ "jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params })
                .to_string(),
        );
    }

    fn new_session(&mut self, folder_path: &str, say: &mut dyn FnMut(String)) {
        self.ask(
            Step::NewSession,
            "session/new",
            json!({ "cwd": folder_path, "mcpServers": [] }),
            say,
        );
    }

    /// The next setting to change, or the prompt once they're all done.
    fn go_on(&mut self, say: &mut dyn FnMut(String)) -> Result<Next, AiError> {
        if !self.setup.is_empty() {
            let (step, method, params) = self.setup.remove(0);
            self.ask(step, method, params, say);
            return Ok(Next::More);
        }
        let session = self.session.clone().ok_or(AiError::BadAnswer)?;
        match &self.job {
            Job::List(_) => Ok(Next::Done),
            Job::Answer { prompt, .. } => {
                let params = json!({
                    "sessionId": session,
                    "prompt": [ { "type": "text", "text": prompt } ],
                });
                self.ask(Step::Prompt, "session/prompt", params, say);
                Ok(Next::More)
            }
        }
    }

    /// The session is made: what to change before asking, from what it offers.
    fn plan(&mut self, result: &Value) -> Result<(), AiError> {
        let session = self.session.clone().ok_or(AiError::BadAnswer)?;
        let options = result["configOptions"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let by_category = |category: &str| {
            options
                .iter()
                .find(|o| o["category"] == category && o["type"] == "select")
                .cloned()
        };

        // The mode that asks before acting: every ask is refused, so nothing happens.
        if let Some(mode) = by_category("mode") {
            if mode["currentValue"] != "default" {
                if !values(&mode).iter().any(|v| v == "default") {
                    return Err(AiError::ToolRefused);
                }
                self.setup.push((
                    Step::Mode,
                    "session/set_config_option",
                    json!({ "sessionId": session, "configId": mode["id"], "value": "default" }),
                ));
            }
        } else if let Some(current) = result["modes"]["currentModeId"].as_str()
            && current != "default"
        {
            let offered = result["modes"]["availableModes"]
                .as_array()
                .is_some_and(|m| m.iter().any(|m| m["id"] == "default"));
            if !offered {
                return Err(AiError::ToolRefused);
            }
            self.setup.push((
                Step::Mode,
                "session/set_mode",
                json!({ "sessionId": session, "modeId": "default" }),
            ));
        }

        let model_option = options
            .iter()
            .find(|o| o["id"] == "model" && o["type"] == "select")
            .cloned()
            .or_else(|| by_category("model"));
        let offered: Vec<String> = match &model_option {
            Some(option) => values(option),
            None => result["models"]["availableModels"]
                .as_array()
                .map(|list| {
                    list.iter()
                        .filter_map(|m| m["modelId"].as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
        };
        if let Job::List(models) = &mut self.job {
            *models = offered;
            return Ok(());
        }
        if !self.model.is_empty() {
            let current = model_option
                .as_ref()
                .and_then(|o| o["currentValue"].as_str())
                .or_else(|| result["models"]["currentModelId"].as_str());
            if current != Some(self.model.as_str()) {
                if !offered.contains(&self.model) {
                    return Err(AiError::NoSuchModel);
                }
                let config = model_option
                    .as_ref()
                    .map(|o| o["id"].clone())
                    .unwrap_or_else(|| json!("model"));
                self.setup.push((
                    Step::Model,
                    "session/set_config_option",
                    json!({ "sessionId": session, "configId": config, "value": self.model }),
                ));
            }
        }

        // Mail needs little thinking: the least it offers, which is quicker and cheaper.
        if let Some(thinking) = by_category("thought_level") {
            let offered = values(&thinking);
            let least = ["minimal", "low"]
                .iter()
                .find_map(|want| offered.iter().find(|v| v.eq_ignore_ascii_case(want)));
            if let Some(least) = least
                && thinking["currentValue"].as_str() != Some(least.as_str())
            {
                self.setup.push((
                    Step::Thinking,
                    "session/set_config_option",
                    json!({ "sessionId": session, "configId": thinking["id"], "value": least }),
                ));
            }
        }
        Ok(())
    }

    /// The answer to one of our requests.
    fn answered(
        &mut self,
        step: Step,
        message: &Value,
        say: &mut dyn FnMut(String),
    ) -> Result<Next, AiError> {
        if let Some(error) = message.get("error") {
            let code = error["code"].as_i64().unwrap_or(0);
            return match (step, code) {
                // Not signed in: one try with its own sign-in, which finds a saved one.
                (Step::NewSession, -32000) if !self.signed_in => match self.sign_in.clone() {
                    Some(method) => {
                        self.signed_in = true;
                        self.ask(
                            Step::Authenticate,
                            "authenticate",
                            json!({ "methodId": method }),
                            say,
                        );
                        Ok(Next::More)
                    }
                    None => Err(AiError::CliSignedOut),
                },
                (Step::NewSession | Step::Authenticate, _) => Err(AiError::CliSignedOut),
                (Step::Model, -32602) => Err(AiError::NoSuchModel),
                // A thinking level it won't take: it thinks as it would.
                (Step::Thinking, _) => self.go_on(say),
                (_, 429) => Err(AiError::RateLimited),
                _ => Err(AiError::Provider),
            };
        }
        let result = &message["result"];
        match step {
            Step::Initialize => {
                if let Some(version) = result["agentInfo"]["version"].as_str()
                    && parse_version(version).is_some_and(|v| v < MIN_VERSION)
                {
                    return Err(AiError::CliOutdated);
                }
                self.sign_in = result["authMethods"]
                    .as_array()
                    .and_then(|m| m.first())
                    .and_then(|m| m["id"].as_str())
                    .map(str::to_string);
                let folder = self.cwd.clone();
                self.new_session(&folder, say);
                Ok(Next::More)
            }
            Step::Authenticate => {
                let folder = self.cwd.clone();
                self.new_session(&folder, say);
                Ok(Next::More)
            }
            Step::NewSession => {
                let session = result["sessionId"].as_str().ok_or(AiError::BadAnswer)?;
                if !is_uuid(session) {
                    return Err(AiError::BadAnswer);
                }
                self.session = Some(session.to_string());
                self.plan(result)?;
                self.go_on(say)
            }
            Step::Mode | Step::Model | Step::Thinking => self.go_on(say),
            Step::Prompt => {
                self.ending = Some(match result["stopReason"].as_str() {
                    Some("end_turn") => Ending::Whole,
                    Some("max_tokens") => Ending::Cut,
                    // Antigravity refuses when the plan's allowance is used up.
                    Some("refusal") => return Err(AiError::RateLimited),
                    Some("cancelled") => return Err(AiError::Cancelled),
                    _ => return Err(AiError::Provider),
                });
                Ok(Next::Done)
            }
        }
    }

    /// Something the agent tells us while it works.
    fn update(&mut self, params: &Value) -> Result<(), AiError> {
        let update = &params["update"];
        match update["sessionUpdate"].as_str() {
            // It's using a tool: never, whatever it is.
            Some("tool_call" | "tool_call_update") => Err(AiError::ToolRefused),
            Some("agent_message_chunk")
                if self.session.as_deref() == params["sessionId"].as_str()
                    && update["content"]["type"] == "text" =>
            {
                if let Job::Answer {
                    on_text, length, ..
                } = &mut self.job
                {
                    let text = update["content"]["text"].as_str().unwrap_or_default();
                    *length += text.chars().count();
                    if *length > MAX_ANSWER {
                        return Err(AiError::BadAnswer);
                    }
                    on_text(text);
                }
                Ok(())
            }
            // Its thinking, its commands, its usage: not the answer.
            _ => Ok(()),
        }
    }
}

impl Conversation for Acp<'_> {
    fn start(&mut self, folder: &Path, say: &mut dyn FnMut(String)) -> Result<(), AiError> {
        self.cwd = folder.to_str().ok_or(AiError::Provider)?.to_string();
        self.ask(
            Step::Initialize,
            "initialize",
            json!({
                "protocolVersion": 1,
                "clientCapabilities": {
                    "fs": { "readTextFile": false, "writeTextFile": false },
                    "terminal": false,
                },
                "clientInfo": {
                    "name": "nimbra",
                    "title": "Nimbra",
                    "version": env!("CARGO_PKG_VERSION"),
                },
            }),
            say,
        );
        Ok(())
    }

    fn line(&mut self, line: &str, say: &mut dyn FnMut(String)) -> Result<Next, AiError> {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            // Not a message: a sign-in it can't do here, or its own chatter.
            if SIGN_IN.iter().any(|s| line.contains(s)) {
                return Err(AiError::CliSignedOut);
            }
            return Ok(Next::More);
        };
        self.heard = true;
        let id = message.get("id").filter(|id| !id.is_null());
        match (id, message["method"].as_str()) {
            // It asks something of us: always no, and the run ends.
            (Some(id), Some(method)) => {
                let answer = match method {
                    "session/request_permission" => {
                        json!({ "jsonrpc": "2.0", "id": id, "result": { "outcome": { "outcome": "cancelled" } } })
                    }
                    "elicitation/create" => {
                        json!({ "jsonrpc": "2.0", "id": id, "result": { "action": "decline" } })
                    }
                    _ => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32601, "message": "Nimbra gives no tools and asks nothing." },
                    }),
                };
                say(answer.to_string());
                Err(AiError::ToolRefused)
            }
            // It tells us something.
            (None, Some(method)) => {
                if method == "session/update" {
                    self.update(&message["params"])?;
                }
                Ok(Next::More)
            }
            // An answer to one of ours.
            (Some(id), None) => match self.waiting {
                Some((waiting, step)) if id.as_u64() == Some(waiting) => {
                    self.waiting = None;
                    self.answered(step, &message, say)
                }
                _ => Ok(Next::More),
            },
            (None, None) => Ok(Next::More),
        }
    }

    fn after(&mut self, folder: &Path) -> Result<(), AiError> {
        // It may make its empty skill folders; anything else is work it did.
        if only_skill_folders(folder) {
            Ok(())
        } else {
            Err(AiError::ToolRefused)
        }
    }
}

/// A select option's values, its groups flattened.
fn values(option: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for entry in option["options"].as_array().into_iter().flatten() {
        if let Some(value) = entry["value"].as_str() {
            out.push(value.to_string());
        }
        for inner in entry["options"].as_array().into_iter().flatten() {
            if let Some(value) = inner["value"].as_str() {
                out.push(value.to_string());
            }
        }
    }
    out
}

/// "agy_acp_server_1.5.12", "v1.5.12" or "1.5.12": its three numbers.
fn parse_version(text: &str) -> Option<[u32; 3]> {
    let text = text.trim();
    let text = text
        .strip_prefix("agy_acp_server_")
        .or_else(|| text.strip_prefix('v'))
        .unwrap_or(text);
    let mut parts = text.splitn(3, '.');
    let mut next = || -> Option<u32> {
        let part = parts.next()?;
        let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
        digits.parse().ok()
    };
    Some([next()?, next()?, next()?])
}

/// Whether `id` is a UUID: hex digits and dashes in the 8-4-4-4-12 shape. A session's
/// files are named after it, so nothing else is ever used in a path.
fn is_uuid(id: &str) -> bool {
    let parts: Vec<&str> = id.split('-').collect();
    parts.len() == 5
        && parts
            .iter()
            .zip([8, 4, 4, 4, 12])
            .all(|(p, n)| p.len() == n && p.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Whether the user's Antigravity has hooks or MCP servers set up, its own or a plugin's
/// (turned off or not), or plugins kept in other folders.
fn has_extras(folder: &Path) -> bool {
    let config = folder.join("config");
    let sets_up = |at: &Path| {
        is_set_up(&at.join("hooks.json"), "hooks")
            || is_set_up(&at.join("mcp_config.json"), "mcpServers")
            || is_set_up(&at.join("mcp.json"), "mcpServers")
    };
    if sets_up(&config) || is_set_up(&config.join("plugins.json"), "plugins") {
        return true;
    }
    match std::fs::read_dir(config.join("plugins")) {
        Ok(mut plugins) => plugins.any(|plugin| match plugin {
            Ok(plugin) => sets_up(&plugin.path()),
            Err(_) => true,
        }),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// Whether the file at `path` lists anything under `key`. An empty file, `{}` or an empty
/// list is nothing; a file that can't be read or is too big counts as something.
fn is_set_up(path: &Path, key: &str) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() > MAX_CONFIG {
        return true;
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return true;
    };
    if text.trim().is_empty() {
        return false;
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(all)) => match all.get(key) {
            Some(Value::Object(map)) => !map.is_empty(),
            Some(Value::Array(list)) => !list.is_empty(),
            Some(Value::Null) => false,
            Some(_) => true,
            // The file itself is the list.
            None => !all.is_empty(),
        },
        _ => true,
    }
}

/// Whether `folder` holds nothing but the empty `.gemini/skills` and `.agents/skills`
/// folders Antigravity makes in its working folder (no links, no files).
fn only_skill_folders(folder: &Path) -> bool {
    const ALLOWED: [&str; 4] = [".gemini", ".gemini/skills", ".agents", ".agents/skills"];
    fn walk(root: &Path, at: &Path) -> bool {
        let Ok(entries) = std::fs::read_dir(at) else {
            return false;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(relative) = path.strip_prefix(root) else {
                return false;
            };
            let relative = relative.to_string_lossy().replace('\\', "/");
            let real_folder = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir());
            if !ALLOWED.contains(&relative.as_str()) || !real_folder || !walk(root, &path) {
                return false;
            }
        }
        true
    }
    walk(folder, folder)
}

/// Removes what Antigravity kept of session `session` in the user's folder: its
/// conversation database, its notes and its annotations, in any of its app folders.
fn remove_session(folder: &Path, session: &str) {
    if !is_uuid(session) {
        return;
    }
    let mut apps = vec![folder.to_path_buf()];
    if let Ok(entries) = std::fs::read_dir(folder) {
        for entry in entries.flatten() {
            if std::fs::symlink_metadata(entry.path()).is_ok_and(|m| m.is_dir()) {
                apps.push(entry.path());
            }
        }
    }
    for app in apps {
        let conversations = app.join("conversations");
        for end in ["db", "db-wal", "db-shm", "db-journal", "meta"] {
            remove_file(&conversations.join(format!("{session}.{end}")));
        }
        remove_file(&app.join("annotations").join(format!("{session}.pbtxt")));
        let brain = app.join("brain").join(session);
        if std::fs::symlink_metadata(&brain).is_ok_and(|m| m.is_dir()) {
            let _ = std::fs::remove_dir_all(&brain);
        }
    }
}

/// Removes `path` if it is a file (never through a link).
fn remove_file(path: &Path) {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file()) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const SESSION: &str = "0b7e2f3a-1c4d-4e5f-8a9b-0c1d2e3f4a5b";

    /// A shell line that prints `json`, with `@ID@` as the id of the request it answers.
    fn say(json: &str) -> String {
        assert!(!json.contains('\''));
        format!("printf '%s\\n' '{}'", json.replace("@ID@", "'\"$id\"'"))
    }

    fn init(version: &str) -> String {
        say(&format!(
            r#"{{"jsonrpc":"2.0","id":@ID@,"result":{{"protocolVersion":2,"agentInfo":{{"name":"antigravity-acp","version":"{version}"}},"authMethods":[{{"id":"oauth-personal","name":"Google"}}]}}}}"#
        ))
    }

    fn session_new(mode: &str) -> String {
        say(&format!(
            r#"{{"jsonrpc":"2.0","id":@ID@,"result":{{"sessionId":"{SESSION}","configOptions":[{{"id":"mode","name":"Session Mode","category":"mode","type":"select","currentValue":"{mode}","options":[{{"value":"default","name":"Default"}},{{"value":"auto","name":"Auto"}}]}},{{"id":"model","name":"Model","category":"model","type":"select","currentValue":"gemini-3.8-flash","options":[{{"group":"gemini","name":"Gemini","options":[{{"value":"gemini-3.8-flash","name":"Gemini 3.8 Flash"}},{{"value":"gemini-3.5-flash-lite","name":"Gemini 3.5 Flash-Lite"}}]}}]}},{{"id":"thinking_level","name":"Thinking","category":"thought_level","type":"select","currentValue":"high","options":[{{"value":"low","name":"Low"}},{{"value":"high","name":"High"}}]}}]}}}}"#
        ))
    }

    fn chunk(text: &str) -> String {
        say(&format!(
            r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"{SESSION}","update":{{"sessionUpdate":"agent_message_chunk","content":{{"type":"text","text":"{text}"}}}}}}}}"#
        ))
    }

    fn stop(reason: &str) -> String {
        say(&format!(
            r#"{{"jsonrpc":"2.0","id":@ID@,"result":{{"stopReason":"{reason}"}}}}"#
        ))
    }

    /// A pretend `agy acp` in `dir`: it logs what it's asked to `asked.log`, keeps session
    /// files in `dir/gemini` as Antigravity does, and answers each method with the shell
    /// lines given.
    struct Agent {
        dir: PathBuf,
        program: PathBuf,
    }

    impl Agent {
        fn new(init: &str, auth: &str, new: &str, prompt: &str) -> Self {
            let mut random = [0u8; 8];
            getrandom::fill(&mut random).unwrap();
            let name: String = random.iter().map(|b| format!("{b:02x}")).collect();
            let dir = std::env::temp_dir().join(format!("nimbra-agy-test-{name}"));
            let app = dir.join("gemini/antigravity-acp");
            std::fs::create_dir_all(app.join("conversations")).unwrap();
            let program = dir.join("agy");
            let script = format!(
                r#"#!/bin/sh
log="{log}"
[ "$1" = acp ] || exit 9
printf '%s\n' "$*" >> "{args}"
if [ "$2" = --gemini-dir ]; then
  [ -e "{old}" ] && {{ echo "flags provided but not defined: -gemini-dir" >&2; exit 2; }}
  (cd "$3" && ls -A . antigravity-cli) > "{seen}"
  cat "$3/antigravity-cli/settings.json" > "{settings}" 2>/dev/null
  readlink "$3/antigravity-cli/antigravity-oauth-token" > "{token}"
fi
while IFS= read -r line; do
  printf '%s\n' "$line" >> "$log"
  id=$(printf '%s' "$line" | sed -n 's/^{{[^{{]*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) {init};;
    *'"method":"authenticate"'*) {auth};;
    *'"method":"session/new"'*)
      mkdir -p .gemini/skills .agents/skills
      : > "{app}/conversations/{SESSION}.db"
      mkdir -p "{app}/brain/{SESSION}" && : > "{app}/brain/{SESSION}/notes.md"
      {new};;
    *'"method":"session/prompt"'*) {prompt};;
    *'"method":"session/set_'*) {ok};;
  esac
done
"#,
                log = dir.join("asked.log").display(),
                args = dir.join("args.log").display(),
                old = dir.join("old").display(),
                seen = dir.join("seen").display(),
                settings = dir.join("settings").display(),
                token = dir.join("token").display(),
                app = app.display(),
                ok = say(r#"{"jsonrpc":"2.0","id":@ID@,"result":{}}"#),
            );
            std::fs::write(&program, script).unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
            Self { dir, program }
        }

        fn folder(&self) -> PathBuf {
            self.dir.join("gemini")
        }

        fn ask(&self, model: &str) -> (Result<Ending, AiError>, String) {
            let agy = Antigravity {
                program: self.program.clone(),
                model: model.into(),
                folder: Some(self.folder()),
            };
            let request = Request {
                system: "Be a translator.".into(),
                user: "Translate: Hi Mandro".into(),
                max_tokens: 10_000,
            };
            let mut text = String::new();
            let ended = agy.run(&request, &Cancel::new(), &mut |t| text.push_str(t));
            (ended, text)
        }

        /// Makes it a version that doesn't know the flags for a clean folder.
        fn make_old(&self) {
            std::fs::write(self.dir.join("old"), "").unwrap();
        }

        /// Writes `text` to `file` in the user's Antigravity folder.
        fn set_up(&self, file: &str, text: &str) {
            let path = self.folder().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }

        fn read(&self, file: &str) -> String {
            std::fs::read_to_string(self.dir.join(file)).unwrap_or_default()
        }

        fn asked(&self) -> Vec<Value> {
            std::fs::read_to_string(self.dir.join("asked.log"))
                .unwrap_or_default()
                .lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect()
        }
    }

    impl Drop for Agent {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn answering(prompt: &str) -> Agent {
        Agent::new(&init("1.5.22"), "", &session_new("default"), prompt)
    }

    #[test]
    fn it_answers_through_the_session_and_keeps_nothing() {
        let thought = say(&format!(
            r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"{SESSION}","update":{{"sessionUpdate":"agent_thought_chunk","content":{{"type":"text","text":"hmm"}}}}}}}}"#
        ));
        let agent = answering(&format!(
            "{thought}; {}; {}; {}",
            chunk("Szia"),
            chunk(" Mandro!"),
            stop("end_turn")
        ));
        let keep = agent
            .folder()
            .join("antigravity-acp/conversations/other.db");
        std::fs::write(&keep, "").unwrap();
        assert_eq!(
            agent.ask("gemini-3.5-flash-lite"),
            (Ok(Ending::Whole), "Szia Mandro!".into())
        );
        let asked = agent.asked();
        let methods: Vec<&str> = asked.iter().filter_map(|m| m["method"].as_str()).collect();
        assert_eq!(
            methods,
            [
                "initialize",
                "session/new",
                "session/set_config_option",
                "session/set_config_option",
                "session/prompt"
            ]
        );
        let caps = &asked[0]["params"]["clientCapabilities"];
        assert_eq!(caps["fs"]["readTextFile"], false);
        assert_eq!(caps["terminal"], false);
        let new = &asked[1]["params"];
        assert!(new["cwd"].as_str().unwrap().contains("nimbra-ai-"));
        assert_eq!(new["mcpServers"], json!([]));
        assert_eq!(asked[2]["params"]["value"], "gemini-3.5-flash-lite");
        assert_eq!(asked[3]["params"]["configId"], "thinking_level");
        assert_eq!(asked[3]["params"]["value"], "low");
        let prompt = asked[4]["params"]["prompt"][0]["text"].as_str().unwrap();
        assert!(prompt.contains("Be a translator.") && prompt.contains("Hi Mandro"));
        let app = agent.folder().join("antigravity-acp");
        assert!(!app.join(format!("conversations/{SESSION}.db")).exists());
        assert!(!app.join(format!("brain/{SESSION}")).exists());
        assert!(keep.exists(), "another session's files stay");
    }

    #[test]
    fn its_own_model_is_left_alone() {
        let agent = answering(&format!("{}; {}", chunk("ok"), stop("end_turn")));
        assert_eq!(agent.ask("").0, Ok(Ending::Whole));
        let asked = agent.asked();
        assert!(!asked.iter().any(|m| m["params"]["configId"] == "model"));
    }

    #[test]
    fn stopped_at_its_limit_is_cut() {
        let agent = answering(&format!("{}; {}", chunk("Szia"), stop("max_tokens")));
        assert_eq!(agent.ask(""), (Ok(Ending::Cut), "Szia".into()));
    }

    #[test]
    fn a_used_up_plan_is_said() {
        let agent = answering(&stop("refusal"));
        assert_eq!(agent.ask("").0, Err(AiError::RateLimited));
    }

    #[test]
    fn a_tool_call_ends_it_and_still_keeps_nothing() {
        let tool = say(&format!(
            r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"{SESSION}","update":{{"sessionUpdate":"tool_call","toolCallId":"t1","title":"Read file"}}}}}}"#
        ));
        let agent = answering(&format!("{tool}; sleep 30"));
        assert_eq!(agent.ask("").0, Err(AiError::ToolRefused));
        let db = agent
            .folder()
            .join(format!("antigravity-acp/conversations/{SESSION}.db"));
        assert!(!db.exists());
    }

    #[test]
    fn any_request_of_ours_is_refused_and_ends_it() {
        for method in [
            "session/request_permission",
            "fs/read_text_file",
            "_agy/anything",
        ] {
            let ask = say(&format!(
                r#"{{"jsonrpc":"2.0","id":99,"method":"{method}","params":{{"sessionId":"{SESSION}"}}}}"#
            ));
            let agent = answering(&format!("{ask}; sleep 30"));
            assert_eq!(agent.ask("").0, Err(AiError::ToolRefused), "{method}");
        }
    }

    #[test]
    fn files_it_made_in_its_folder_end_it() {
        let agent = answering(&format!(
            ": > notes.txt; {}; {}",
            chunk("ok"),
            stop("end_turn")
        ));
        assert_eq!(agent.ask("").0, Err(AiError::ToolRefused));
    }

    #[test]
    fn it_must_ask_before_acting() {
        let agent = Agent::new(&init("1.5.22"), "", &session_new("auto"), &stop("end_turn"));
        assert_eq!(agent.ask("").0, Ok(Ending::Whole));
        let asked = agent.asked();
        assert_eq!(asked[2]["params"]["configId"], "mode");
        assert_eq!(asked[2]["params"]["value"], "default");
    }

    #[test]
    fn a_model_it_doesnt_offer_is_said() {
        let agent = answering(&stop("end_turn"));
        assert_eq!(agent.ask("gpt-9").0, Err(AiError::NoSuchModel));
    }

    #[test]
    fn an_old_version_is_said() {
        let agent = Agent::new(
            &init("agy_acp_server_1.5.0"),
            "",
            &session_new("default"),
            &stop("end_turn"),
        );
        assert_eq!(agent.ask("").0, Err(AiError::CliOutdated));
    }

    #[test]
    fn signed_out_is_said_after_one_try_with_its_own_sign_in() {
        let refused = say(
            r#"{"jsonrpc":"2.0","id":@ID@,"error":{"code":-32000,"message":"Authentication required"}}"#,
        );
        let agent = Agent::new(&init("1.5.22"), &refused, &refused, &stop("end_turn"));
        assert_eq!(agent.ask("").0, Err(AiError::CliSignedOut));
        let asked = agent.asked();
        assert_eq!(asked[2]["method"], "authenticate");
        assert_eq!(asked[2]["params"]["methodId"], "oauth-personal");
        // A sign-in link instead of a message.
        let link = "printf 'Open the following link to authenticate the ACP server: https://accounts.google.com/x\\n'";
        let agent = Agent::new(&init("1.5.22"), "", link, &stop("end_turn"));
        assert_eq!(agent.ask("").0, Err(AiError::CliSignedOut));
    }

    const SERVER: &str = r#"{"mcpServers":{"files":{"command":"x"}}}"#;

    #[test]
    fn it_runs_on_a_clean_folder_whatever_the_user_has_set_up() {
        let agent = answering(&stop("end_turn"));
        agent.set_up("config/mcp_config.json", SERVER);
        agent.set_up("config/plugins/own/hooks.json", r#"{"hooks":{"x":[1]}}"#);
        agent.set_up("antigravity-cli/antigravity-oauth-token", "secret");
        agent.set_up(
            "antigravity-cli/settings.json",
            r#"{"model":"m","gcp":{"project":"p"},"allowed":["all"]}"#,
        );
        assert_eq!(agent.ask("").0, Ok(Ending::Whole));
        assert_eq!(
            agent.read("seen"),
            ".:\nantigravity-cli\n\nantigravity-cli:\nantigravity-oauth-token\nsettings.json\n"
        );
        let token = agent
            .folder()
            .join("antigravity-cli/antigravity-oauth-token");
        assert_eq!(agent.read("token").trim(), token.to_str().unwrap());
        assert_eq!(
            serde_json::from_str::<Value>(&agent.read("settings")).unwrap(),
            json!({ "model": "m", "gcp": { "project": "p" } })
        );
        let args = agent.read("args.log");
        assert_eq!(args.lines().count(), 1);
        let clean = args.split_whitespace().nth(2).unwrap();
        assert!(clean.contains("nimbra-ai-"));
        assert!(!Path::new(clean).exists(), "removed after");
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "secret",
            "the sign-in itself stays"
        );
    }

    #[test]
    fn an_older_version_runs_on_the_users_folder_only_without_extras() {
        let agent = answering(&stop("end_turn"));
        agent.make_old();
        agent.set_up("config/mcp_config.json", r#"{"mcpServers":{}}"#);
        agent.set_up("config/hooks.json", "");
        agent.set_up("config/plugins/words/plugin.json", r#"{"name":"words"}"#);
        assert_eq!(agent.ask("").0, Ok(Ending::Whole), "empty ones are none");
        assert_eq!(agent.read("args.log").lines().last(), Some("acp"));

        for file in [
            "config/mcp_config.json",
            "config/plugins/own/mcp_config.json",
            "config/plugins/own/hooks.json",
            "config/plugins.json",
        ] {
            let agent = answering(&stop("end_turn"));
            agent.make_old();
            agent.set_up(file, SERVER);
            assert_eq!(agent.ask("").0, Err(AiError::CliExtras), "{file}");
            assert!(agent.asked().is_empty(), "it never started: {file}");
        }
    }

    #[test]
    fn settings_it_cant_read_are_never_left_out_quietly() {
        let agent = answering(&stop("end_turn"));
        agent.set_up("antigravity-cli/settings.json", "{ not json");
        assert_eq!(agent.ask("").0, Ok(Ending::Whole));
        assert_eq!(agent.read("args.log"), "acp\n", "the user's own folder");
        agent.set_up("config/mcp_config.json", SERVER);
        assert_eq!(agent.ask("").0, Err(AiError::CliExtras));
    }

    #[test]
    fn the_models_come_from_a_session_that_asks_nothing() {
        let agent = answering(&stop("end_turn"));
        let models = models(&agent.program, Some(&agent.folder())).unwrap();
        assert_eq!(models, ["gemini-3.8-flash", "gemini-3.5-flash-lite"]);
        assert!(
            !agent
                .asked()
                .iter()
                .any(|m| m["method"] == "session/prompt")
        );
    }

    #[test]
    fn versions_and_session_ids_are_read_strictly() {
        assert_eq!(parse_version("agy_acp_server_1.5.12"), Some([1, 5, 12]));
        assert_eq!(parse_version("v1.5.1-beta"), Some([1, 5, 1]));
        assert_eq!(parse_version("nightly"), None);
        assert!(is_uuid(SESSION));
        for bad in [
            "../../etc",
            "0b7e2f3a-1c4d-4e5f-8a9b-0c1d2e3f4a5",
            "",
            "a/b-c-d-e-f",
        ] {
            assert!(!is_uuid(bad), "{bad}");
        }
    }
}

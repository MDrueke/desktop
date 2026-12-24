//! Running an installed CLI for one request, safely:
//!
//! - no shell: the program by absolute path, with arguments Nimbra wrote (never mail text);
//! - the prompt goes in on stdin, then stdin is closed; or, for an agent Nimbra talks with
//!   (`talk`, the Agent Client Protocol), only Nimbra's own messages go in, one a line;
//! - an empty folder of its own as the working folder, removed after;
//! - the environment Nimbra was started with, minus Nimbra's own variables;
//! - its own process group (a job's whole tree on Windows), ended on Stop, on time-out, or
//!   when the request is dropped;
//! - capped output, read line by line; stderr is read and thrown away (it can echo mail).
//!
//! Some of this follows kejdis01's runner in nimbra-mail/desktop#494.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::locate;
use super::model::{AiError, Cancel};
use super::stream::MAX_LINE;

/// The most a CLI may print in all, before it is stopped.
const MAX_OUTPUT: usize = 8 << 20;
/// How often Stop and the time limit are checked while waiting for output.
const TICK: Duration = Duration::from_millis(50);

pub struct Run<'a> {
    pub program: &'a Path,
    pub args: Vec<String>,
    pub stdin: String,
    pub timeout: Duration,
    /// Extra variables for the child.
    pub env: Vec<(&'static str, &'static str)>,
}

/// Runs it, giving each line of stdout to `on_line` as it comes. `on_line` returning an
/// error stops the program. Returns the exit status's success.
pub fn run(
    run: Run<'_>,
    cancel: &Cancel,
    on_line: &mut dyn FnMut(&str) -> Result<(), AiError>,
) -> Result<bool, AiError> {
    let folder = TempFolder::new().map_err(|_| AiError::Provider)?;
    let (mut child, mut guard) = spawn(run.program, &run.args, &run.env, &folder.0)?;

    // The prompt, then end of input. On its own thread so a CLI that doesn't read stdin
    // until it has printed something can't deadlock us.
    if let Some(mut stdin) = child.stdin.take() {
        let prompt = run.stdin;
        std::thread::spawn(move || {
            let _ = stdin.write_all(prompt.as_bytes());
        });
    }
    let lines_rx = read_lines(&mut child)?;

    let deadline = Instant::now() + run.timeout;
    let outcome = loop {
        if cancel.is_cancelled() {
            break Err(AiError::Cancelled);
        }
        if Instant::now() >= deadline {
            break Err(AiError::TimedOut);
        }
        match lines_rx.recv_timeout(TICK) {
            Ok(Ok(line)) => {
                if let Err(e) = on_line(&line) {
                    break Err(e);
                }
            }
            Ok(Err(e)) => break Err(e),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break Ok(()),
        }
    };
    match outcome {
        Ok(()) => {
            let status = wait(&mut child, deadline, cancel)?;
            guard.0 = None;
            Ok(status)
        }
        Err(e) => {
            // `guard` ends the whole group.
            drop(guard);
            let _ = child.kill();
            let _ = child.wait();
            Err(e)
        }
    }
}

/// What a conversation with an agent (`talk`) does after a line.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    /// Keep listening.
    More,
    /// It has all it needs: the agent is ended.
    Done,
}

/// One side of a conversation with an agent over stdin and stdout, a message a line: Nimbra
/// writes its own messages only, through `say`.
pub trait Conversation {
    /// The agent has started in `folder`, its empty working folder: the first messages.
    fn start(&mut self, folder: &Path, say: &mut dyn FnMut(String)) -> Result<(), AiError>;
    /// A line the agent wrote.
    fn line(&mut self, line: &str, say: &mut dyn FnMut(String)) -> Result<Next, AiError>;
    /// Done, the agent ended: a last look at `folder` before it is removed.
    fn after(&mut self, folder: &Path) -> Result<(), AiError>;
}

/// Runs an agent Nimbra talks with until `conversation` says it's done, then ends the
/// agent's whole group, whatever it was still doing. The agent ending first, a line that
/// is too long, Stop and the time limit all end it with an error.
pub fn talk(
    run: Run<'_>,
    cancel: &Cancel,
    conversation: &mut dyn Conversation,
) -> Result<(), AiError> {
    let folder = TempFolder::new().map_err(|_| AiError::Provider)?;
    let (mut child, guard) = spawn(run.program, &run.args, &run.env, &folder.0)?;
    // Nimbra's messages, each written on its own thread's turn so a full pipe can't block
    // reading the agent.
    let (say_tx, say_rx) = mpsc::channel::<String>();
    if let Some(mut stdin) = child.stdin.take() {
        std::thread::spawn(move || {
            for message in say_rx {
                let written = stdin
                    .write_all(message.as_bytes())
                    .and_then(|()| stdin.write_all(b"\n"))
                    .and_then(|()| stdin.flush());
                if written.is_err() {
                    return;
                }
            }
        });
    }
    let mut say = |message: String| {
        let _ = say_tx.send(message);
    };
    let lines_rx = read_lines(&mut child)?;
    let deadline = Instant::now() + run.timeout;
    let outcome = conversation.start(&folder.0, &mut say).and_then(|()| {
        loop {
            if cancel.is_cancelled() {
                break Err(AiError::Cancelled);
            }
            if Instant::now() >= deadline {
                break Err(AiError::TimedOut);
            }
            match lines_rx.recv_timeout(TICK) {
                Ok(Ok(line)) => match conversation.line(&line, &mut say) {
                    Ok(Next::More) => {}
                    Ok(Next::Done) => break Ok(()),
                    Err(e) => break Err(e),
                },
                Ok(Err(e)) => break Err(e),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                // It ended before the answer was done.
                Err(mpsc::RecvTimeoutError::Disconnected) => break Err(AiError::BadAnswer),
            }
        }
    });
    drop(say_tx);
    drop(guard);
    let _ = child.kill();
    let _ = child.wait();
    outcome?;
    conversation.after(&folder.0)
}

/// Starts `program` in `folder`, with its own process group and the environment cleaned.
fn spawn(
    program: &Path,
    args: &[String],
    env: &[(&'static str, &'static str)],
    folder: &Path,
) -> Result<(Child, Guard), AiError> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(target_os = "linux")]
    gpui::restore_host_environment(&mut command);
    command.current_dir(folder);
    for (name, _) in std::env::vars_os() {
        let text = name.to_string_lossy();
        if text.starts_with("NIMBRA_") || text == "CLAUDECODE" || text == "CLAUDE_CODE_ENTRYPOINT" {
            command.env_remove(&name);
        }
    }
    command.env("PATH", locate::child_path(program));
    for (name, value) in env {
        command.env(name, value);
    }
    own_group(&mut command);

    let child = command.spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => AiError::CliMissing,
        _ => AiError::Provider,
    })?;
    let guard = Guard(Some(child.id()));
    Ok((child, guard))
}

/// The child's stdout a line at a time, capped; its stderr read and thrown away.
fn read_lines(child: &mut Child) -> Result<mpsc::Receiver<Result<String, AiError>>, AiError> {
    if let Some(mut stderr) = child.stderr.take() {
        std::thread::spawn(move || {
            let mut sink = [0u8; 8192];
            while matches!(stderr.read(&mut sink), Ok(n) if n > 0) {}
        });
    }
    let stdout = child.stdout.take().ok_or(AiError::Provider)?;
    let (lines_tx, lines_rx) = mpsc::sync_channel::<Result<String, AiError>>(64);
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut total = 0usize;
        let mut buf = Vec::new();
        loop {
            buf.clear();
            let read = match (&mut reader)
                .take(MAX_LINE as u64 + 1)
                .read_until(b'\n', &mut buf)
            {
                Ok(0) => return,
                Ok(n) => n,
                Err(_) => return,
            };
            total += read;
            let line = if read > MAX_LINE || total > MAX_OUTPUT {
                Err(AiError::BadAnswer)
            } else {
                Ok(String::from_utf8_lossy(&buf)
                    .trim_end_matches(['\r', '\n'])
                    .to_string())
            };
            let stop = line.is_err();
            if lines_tx.send(line).is_err() || stop {
                return;
            }
        }
    });

    Ok(lines_rx)
}

fn wait(child: &mut Child, deadline: Instant, cancel: &Cancel) -> Result<bool, AiError> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) => {}
            Err(_) => return Err(AiError::Provider),
        }
        if cancel.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        if Instant::now() >= deadline {
            return Err(AiError::TimedOut);
        }
        std::thread::sleep(TICK);
    }
}

/// Ends the child's whole process group (tree on Windows) when dropped, unless it already
/// exited (`.0` set to `None`).
struct Guard(Option<u32>);

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(pid) = self.0.take() {
            end_group(pid);
        }
    }
}

#[cfg(unix)]
fn own_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(unix)]
fn end_group(pid: u32) {
    // The group's id is the child's pid (`process_group(0)`). Negative: the whole group.
    if let Ok(pid) = i32::try_from(pid) {
        // SAFETY: kill takes any pid and signal; for a group already gone it only fails (ESRCH).
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
}

#[cfg(windows)]
fn own_group(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    // No console window; its own process group.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    command.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
}

#[cfg(windows)]
fn end_group(pid: u32) {
    // The tree, through the system's taskkill by its absolute path.
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let taskkill = PathBuf::from(root).join("System32\\taskkill.exe");
    let _ = Command::new(taskkill)
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// An empty folder of the run's own, removed when dropped (links in it, never what they
/// point to).
pub struct TempFolder(PathBuf);

impl TempFolder {
    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn new() -> std::io::Result<Self> {
        let mut random = [0u8; 12];
        getrandom::fill(&mut random).map_err(std::io::Error::other)?;
        let name: String = random.iter().map(|b| format!("{b:02x}")).collect();
        let path = std::env::temp_dir().join(format!("nimbra-ai-{name}"));
        std::fs::create_dir(&path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(Self(path))
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn sh() -> &'static Path {
        Path::new("/bin/sh")
    }

    fn collect(
        args: &[&str],
        stdin: &str,
        timeout: Duration,
    ) -> (Result<bool, AiError>, Vec<String>) {
        let mut lines = Vec::new();
        let got = run(
            Run {
                program: sh(),
                args: args.iter().map(|s| s.to_string()).collect(),
                stdin: stdin.into(),
                timeout,
                env: vec![],
            },
            &Cancel::new(),
            &mut |l| {
                lines.push(l.to_string());
                Ok(())
            },
        );
        (got, lines)
    }

    #[test]
    fn prompt_goes_through_stdin() {
        let (got, lines) = collect(&["-c", "cat"], "hello\nworld", Duration::from_secs(5));
        assert_eq!(got, Ok(true));
        assert_eq!(lines, vec!["hello", "world"]);
    }

    #[test]
    fn runs_in_an_empty_folder_of_its_own() {
        let (_, lines) = collect(&["-c", "pwd; ls -A | wc -l"], "", Duration::from_secs(5));
        assert!(lines[0].contains("nimbra-ai-"), "{lines:?}");
        assert_eq!(lines[1].trim(), "0");
        assert!(!Path::new(&lines[0]).exists(), "removed after");
    }

    #[test]
    fn drops_nimbra_variables() {
        // SAFETY: tests in this module don't read this variable concurrently.
        unsafe { std::env::set_var("NIMBRA_SECRET_TEST", "x") };
        let (_, lines) = collect(
            &["-c", "echo \"[$NIMBRA_SECRET_TEST]\""],
            "",
            Duration::from_secs(5),
        );
        assert_eq!(lines, vec!["[]"]);
    }

    #[test]
    fn time_limit_ends_the_whole_group() {
        let started = Instant::now();
        // A grandchild that would outlive a plain kill of the shell.
        let (got, _) = collect(
            &["-c", "sleep 30 & sleep 30"],
            "",
            Duration::from_millis(300),
        );
        assert_eq!(got, Err(AiError::TimedOut));
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn stop_ends_it() {
        let cancel = Cancel::new();
        let stopper = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            stopper.cancel();
        });
        let got = run(
            Run {
                program: sh(),
                args: vec!["-c".into(), "sleep 30".into()],
                stdin: String::new(),
                timeout: Duration::from_secs(30),
                env: vec![],
            },
            &cancel,
            &mut |_| Ok(()),
        );
        assert_eq!(got, Err(AiError::Cancelled));
    }

    #[test]
    fn a_line_handler_error_stops_it() {
        let got = run(
            Run {
                program: sh(),
                args: vec!["-c".into(), "echo tool; sleep 30".into()],
                stdin: String::new(),
                timeout: Duration::from_secs(30),
                env: vec![],
            },
            &Cancel::new(),
            &mut |_| Err(AiError::ToolRefused),
        );
        assert_eq!(got, Err(AiError::ToolRefused));
    }
}

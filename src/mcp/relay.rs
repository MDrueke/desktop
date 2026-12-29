//! The helper's relay (`nimbra-mcp`, or `nimbra --mcp` where only one program can be
//! started, as in an AppImage): std only (and on Windows the `windows` crate's pipe I/O),
//! shared by both.

use super::place;

use std::io::{Read, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

/// How long to wait for Nimbra to start and listen.
const STARTING: Duration = Duration::from_secs(20);

/// Relays until either side ends; what it says on failure goes to stderr.
pub fn run() -> ExitCode {
    if std::env::args().any(|arg| arg == "--version") {
        println!(
            "nimbra-mcp {} (protocol {})",
            env!("CARGO_PKG_VERSION"),
            place::VERSION
        );
        return ExitCode::SUCCESS;
    }
    let Some(path) = place::socket() else {
        return fail("can't tell where Nimbra listens (no home or runtime folder)");
    };
    let mut stream = match connect(&path) {
        Ok(stream) => stream,
        Err(error) => return fail(&error),
    };
    // The greeting, then the app's answer.
    let mut hello = place::GREETING.to_vec();
    hello.push(place::VERSION);
    let mut answer = [0u8; 1];
    if stream.write_all(&hello).is_err() || stream.read_exact(&mut answer).is_err() {
        return fail("Nimbra closed the connection");
    }
    if answer[0] != place::ACCEPTED {
        return fail(place::refusal(answer[0]));
    }
    relay(stream);
    ExitCode::SUCCESS
}

fn fail(why: &str) -> ExitCode {
    eprintln!("nimbra-mcp: {why}");
    ExitCode::FAILURE
}

/// Copies stdin to Nimbra and Nimbra to stdout until either side ends.
fn relay(stream: Stream) {
    let Ok(mut to_app) = stream.try_clone() else {
        return;
    };
    let mut from_app = stream;
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut to_app);
        // The assistant hung up: let Nimbra know, so the session ends there too.
        shut_writing(&to_app);
    });
    let mut out = std::io::stdout().lock();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match from_app.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                // Flushed at once: a reply must not wait in a buffer.
                if out.write_all(&buffer[..read]).is_err() || out.flush().is_err() {
                    break;
                }
            }
        }
    }
}

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = PipeFile;

#[cfg(unix)]
fn shut_writing(stream: &Stream) {
    let _ = stream.shutdown(std::net::Shutdown::Write);
}

/// Connects, starting Nimbra first if it isn't running.
fn connect(path: &std::path::Path) -> Result<Stream, String> {
    connect_or_start(path, is_running, start_nimbra, STARTING)
}

/// `connect`, with how to tell whether Nimbra runs, how to start it and how long to wait.
/// One that runs without listening (assistants are off, or it is only starting up) is
/// waited for, never started again: that would bring its window forward.
pub(super) fn connect_or_start(
    path: &std::path::Path,
    is_running: impl FnOnce() -> bool,
    start: impl FnOnce() -> Result<(), String>,
    wait: Duration,
) -> Result<Stream, String> {
    if let Ok(stream) = open(path) {
        return Ok(stream);
    }
    if !is_running() {
        start()?;
    }
    let started = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(250));
        if let Ok(stream) = open(path) {
            return Ok(stream);
        }
        if started.elapsed() > wait {
            return Err(
                "Nimbra isn't listening: open Nimbra and turn assistants on in Settings › Assistants MCP"
                    .into(),
            );
        }
    }
}

/// Whether Nimbra is running, as Launch Services knows it. Asked because `open -g` on a
/// running app counts as a click on its Dock icon: with its window closed, Nimbra would show
/// it and come to the front. If it can't be told, no.
#[cfg(target_os = "macos")]
fn is_running() -> bool {
    std::process::Command::new("/usr/bin/lsappinfo")
        .args(["find", "bundleid=com.riangle.nimbra"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        // It prints the app's serial number ("ASN:0x0-0x1234-"Nimbra":"), or an empty line.
        .is_ok_and(|found| String::from_utf8_lossy(&found.stdout).contains("ASN:"))
}

/// Not told apart here: Nimbra is started, and one already running takes it from there
/// (`one_instance`).
#[cfg(not(target_os = "macos"))]
fn is_running() -> bool {
    false
}

#[cfg(unix)]
fn open(path: &std::path::Path) -> std::io::Result<Stream> {
    Stream::connect(path)
}

/// What Nimbra is started with: `tray::AT_LOGIN`, so it starts as it does at login, with no
/// window (on Linux and Windows, when it keeps to the tray). Not shared with `tray`, which
/// this helper doesn't build; `tray`'s tests hold the two together.
pub(crate) const IN_BACKGROUND: &str = "--background";

/// Starts Nimbra without bringing it forward or showing its window. `open -g` alone keeps the
/// focus where it is but still shows the window.
#[cfg(target_os = "macos")]
fn start_nimbra() -> Result<(), String> {
    // The app this helper is inside, if it is (Nimbra.app/Contents/MacOS/nimbra-mcp), else
    // whichever Nimbra Launch Services knows.
    let bundle = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.parent()?.to_path_buf()))
        .filter(|app| app.extension().is_some_and(|ext| ext == "app"));
    let mut open = std::process::Command::new("/usr/bin/open");
    open.arg("-g");
    match bundle {
        Some(app) => open.arg(app),
        None => open.args(["-b", "com.riangle.nimbra"]),
    };
    let status = open
        .args(["--args", IN_BACKGROUND])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .map_err(|error| format!("couldn't start Nimbra: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("couldn't start Nimbra: is it installed?".into())
    }
}

/// Starts the `nimbra` beside this helper (both are installed together), in the background.
#[cfg(not(target_os = "macos"))]
fn start_nimbra() -> Result<(), String> {
    // In an AppImage, the image itself (`nimbra --mcp` runs from inside it).
    let image = crate::program::appimage();
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let name = if cfg!(windows) {
        "nimbra.exe"
    } else {
        "nimbra"
    };
    let app = image
        .or_else(|| exe.parent().map(|dir| dir.join(name)))
        .filter(|app| app.exists())
        .ok_or("couldn't find Nimbra beside nimbra-mcp: open Nimbra yourself")?;
    std::process::Command::new(app)
        .arg(IN_BACKGROUND)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("couldn't start Nimbra: {error}"))
}

/// A named pipe, opened for overlapped I/O. One thread reads while another writes, and on a
/// handle opened without it Windows runs one call at a time: the read waiting for the app's
/// answer would hold back the request it answers, and both would wait for good.
#[cfg(windows)]
struct PipeFile(std::sync::Arc<std::fs::File>);

#[cfg(windows)]
impl PipeFile {
    fn try_clone(&self) -> std::io::Result<PipeFile> {
        Ok(PipeFile(self.0.clone()))
    }

    /// Starts one read or write with `start` and waits for it to end. With an event of its
    /// own: the handle's signal would also say the other thread's call had ended.
    fn wait_for(
        &self,
        start: impl FnOnce(
            windows::Win32::Foundation::HANDLE,
            *mut windows::Win32::System::IO::OVERLAPPED,
        ) -> windows::core::Result<()>,
    ) -> std::io::Result<usize> {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::{CloseHandle, ERROR_IO_PENDING, HANDLE};
        use windows::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};
        use windows::Win32::System::Threading::CreateEventW;
        let handle = HANDLE(self.0.as_raw_handle());
        // SAFETY: `overlapped` and the buffer `start` holds stay in place until the call has
        // ended (GetOverlappedResult waits for it); the event is closed after.
        unsafe {
            let event = CreateEventW(None, true, false, windows::core::PCWSTR::null())?;
            let mut overlapped = OVERLAPPED {
                hEvent: event,
                ..Default::default()
            };
            let mut done = 0u32;
            let ended = match start(handle, &mut overlapped) {
                Err(error) if error.code() != ERROR_IO_PENDING.to_hresult() => Err(error),
                _ => GetOverlappedResult(handle, &overlapped, &mut done, true),
            };
            let _ = CloseHandle(event);
            ended?;
            Ok(done as usize)
        }
    }
}

#[cfg(windows)]
impl Read for PipeFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        use windows::Win32::Storage::FileSystem::ReadFile;
        // SAFETY: `wait_for` keeps `buf` in use until the read has ended.
        self.wait_for(|handle, overlapped| unsafe {
            ReadFile(handle, Some(buf), None, Some(overlapped))
        })
    }
}

#[cfg(windows)]
impl Write for PipeFile {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        use windows::Win32::Storage::FileSystem::WriteFile;
        // SAFETY: as in `read`.
        self.wait_for(|handle, overlapped| unsafe {
            WriteFile(handle, Some(buf), None, Some(overlapped))
        })
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(windows)]
fn shut_writing(_stream: &Stream) {
    // A pipe can't be half closed: the helper ends when stdin does, closing it.
    std::process::exit(0);
}

#[cfg(windows)]
fn open(path: &std::path::Path) -> std::io::Result<Stream> {
    use std::os::windows::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(windows::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED.0)
        .open(path)?;
    Ok(PipeFile(std::sync::Arc::new(file)))
}

#[cfg(all(test, windows))]
mod tests {
    use std::io::{Read, Write};
    use std::time::Duration;

    /// The relay reads the app's answers while it writes the assistant's requests: a read
    /// waiting on the pipe must not hold back a write from another thread.
    #[test]
    fn a_waiting_read_does_not_hold_back_a_write() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let name = format!(r"\\.\pipe\nimbra-relay-test-{}", std::process::id());
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let mut server = runtime
            .block_on(async { tokio::net::windows::named_pipe::ServerOptions::new().create(&name) })
            .unwrap();
        // The app's end: answers what it is sent.
        let echo = runtime.spawn(async move {
            server.connect().await.unwrap();
            let mut got = [0u8; 5];
            server.read_exact(&mut got).await.unwrap();
            server.write_all(&got).await.unwrap();
        });
        let mut reading = super::open(std::path::Path::new(&name)).unwrap();
        let mut writing = reading.try_clone().unwrap();
        let reader = std::thread::spawn(move || {
            let mut got = [0u8; 5];
            reading.read_exact(&mut got).map(|()| got)
        });
        // The read is waiting before the write starts.
        std::thread::sleep(Duration::from_millis(200));
        let (wrote, written) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = wrote.send(writing.write_all(b"hello"));
        });
        written
            .recv_timeout(Duration::from_secs(5))
            .expect("the write went while the read waited")
            .unwrap();
        assert_eq!(&reader.join().unwrap().unwrap(), b"hello");
        runtime.block_on(echo).unwrap();
    }
}

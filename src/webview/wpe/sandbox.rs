//! Whether WebKit's sandbox can run here, asked once before WPE WebKit starts.
//!
//! WPE WebKit's 2.0 API always runs its web and network processes in bubblewrap, with the
//! system's `/usr/bin/bwrap` and `/usr/bin/xdg-dbus-proxy` (a package can build both WebKit
//! and Nimbra with other paths, see `PROGRAMS`), and when it can't start them
//! it aborts the app. So the app tries first: both programs there, a bubblewrap
//! that can make its namespaces (Ubuntu 24.04 and newer allow them only to programs with an
//! AppArmor profile that says so: the .deb installs one), and an xdg-dbus-proxy that starts
//! with only the folders WebKit gives it (NixOS keeps its libraries in /nix/store, which is
//! not one of them). If it can't, WPE WebKit is not
//! used: emails show in Nimbra's own reader and messages are written in the plain editor.
//! The sandbox is never turned off: mail is untrusted.
//!
//! There is nothing to ask when whoever started the app turned WebKit's sandbox off
//! themselves (`WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS`, as CI's AppImage check does in
//! containers that can't make namespaces): the app never sets it.

use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// The programs WebKit runs its sandbox with, at the paths it was built with (its CMake
/// `BWRAP_EXECUTABLE` and `DBUS_PROXY_EXECUTABLE`). A package whose WebKit has them elsewhere
/// says where when it builds Nimbra. Never read while Nimbra runs: whoever sets its
/// environment must not choose what untrusted mail is sandboxed with.
const PROGRAMS: [&str; 2] = [
    program(option_env!("NIMBRA_BWRAP"), "/usr/bin/bwrap"),
    program(option_env!("NIMBRA_DBUS_PROXY"), "/usr/bin/xdg-dbus-proxy"),
];

/// More folders this build's WebKit was patched to show in its sandbox, separated by colons
/// (`/nix/store`). They only tell the check what WebKit does: they open nothing in its sandbox.
const MORE_FOLDERS: Option<&str> = option_env!("NIMBRA_SANDBOX_FOLDERS");

/// The path a build was given for a program, else its usual one. A relative path, which would
/// be looked up on `PATH`, fails the build.
const fn program(built: Option<&'static str>, usual: &'static str) -> &'static str {
    match built {
        Some(path) if !path.is_empty() => {
            assert!(
                path.as_bytes()[0] == b'/',
                "NIMBRA_BWRAP and NIMBRA_DBUS_PROXY must be absolute paths"
            );
            path
        }
        _ => usual,
    }
}

/// The absolute paths in a list separated by colons.
fn folders(list: Option<&str>) -> impl Iterator<Item = &str> {
    list.unwrap_or_default()
        .split(':')
        .filter(|folder| folder.starts_with('/'))
}

/// The folders of WebKit's sandbox that a program's loader and libraries can come from, as in
/// its `BubblewrapLauncher.cpp` (2.54.5). `LD_LIBRARY_PATH`'s are added to them.
const FOLDERS: [&str; 7] = [
    "/etc",
    "/lib",
    "/usr/lib",
    "/usr/local/lib",
    "/lib64",
    "/usr/lib64",
    "/usr/local/lib64",
];

/// How long bubblewrap may take to run a program before it is taken as not working.
const PATIENCE: Duration = Duration::from_secs(3);

/// Whether WPE WebKit can start its processes; `Err` says why not, for the log.
pub fn check() -> Result<(), String> {
    let unsandboxed = std::env::var_os("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS")
        .is_some_and(|value| !value.is_empty() && value != "0");
    if unsandboxed {
        eprintln!(
            "nimbra: WebKit's sandbox was turned off (WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS)"
        );
    }
    decide(
        unsandboxed,
        |path| Path::new(path).exists(),
        try_bwrap,
        try_proxy,
    )
}

/// The decision, from what is known about the system: whether WebKit needs the system's
/// bubblewrap at all (`needless`: its sandbox turned off), whether a
/// program is there (`exists`), how a bubblewrap run went (`run`, asked only when both
/// programs are there), and whether xdg-dbus-proxy starts in it (`proxy`, asked last).
fn decide(
    needless: bool,
    exists: impl Fn(&str) -> bool,
    run: impl FnOnce() -> Result<(), String>,
    proxy: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if needless {
        return Ok(());
    }
    if let Some(missing) = PROGRAMS.iter().find(|program| !exists(program)) {
        return Err(format!("{missing} is missing"));
    }
    run().map_err(|why| format!("bubblewrap can't run ({why})"))?;
    proxy().map_err(|why| format!("xdg-dbus-proxy can't start in it ({why})"))
}

/// Runs `true` in a bubblewrap sandbox with every namespace new, as WebKit's.
fn try_bwrap() -> Result<(), String> {
    let mut bwrap = Command::new(PROGRAMS[0]);
    bwrap.args([
        "--ro-bind",
        "/",
        "/",
        "--unshare-all",
        "--die-with-parent",
        "true",
    ]);
    match finish(bwrap)? {
        (status, _) if status.success() => Ok(()),
        (status, said) => Err(first_line(&said).unwrap_or_else(|| status.to_string())),
    }
}

/// Runs `xdg-dbus-proxy --version` with only the folders WebKit gives it. Only a proxy that
/// clearly can't start is an error: anything else that goes wrong here is logged and left to
/// WebKit, so this check never takes away web views that work.
fn try_proxy() -> Result<(), String> {
    let mut bwrap = Command::new(PROGRAMS[0]);
    bwrap.args(["--unshare-all", "--die-with-parent"]);
    bwrap.args(["--dev", "/dev", "--proc", "/proc"]);
    for folder in FOLDERS.into_iter().chain(folders(MORE_FOLDERS)) {
        bwrap.args(["--ro-bind-try", folder, folder]);
    }
    if let Some(paths) = std::env::var_os("LD_LIBRARY_PATH") {
        for path in std::env::split_paths(&paths).filter(|path| path.is_absolute()) {
            // Where a link leads too, as WebKit does.
            if let Ok(real) = path.canonicalize()
                && real != path
            {
                bwrap.arg("--ro-bind-try").arg(&real).arg(&real);
            }
            bwrap.arg("--ro-bind-try").arg(&path).arg(&path);
        }
    }
    bwrap.args(["--ro-bind", PROGRAMS[1], PROGRAMS[1]]);
    bwrap.args(["--", PROGRAMS[1], "--version"]);
    let unclear = match finish(bwrap) {
        Ok((status, _)) if status.success() => return Ok(()),
        Ok((status, said)) => {
            if let Some(why) = cannot_start(status.code(), &said) {
                return Err(why);
            }
            first_line(&said).unwrap_or_else(|| status.to_string())
        }
        Err(why) => why,
    };
    eprintln!("nimbra: could not tell if xdg-dbus-proxy starts in WebKit's sandbox: {unclear}");
    Ok(())
}

/// Why a program run by bubblewrap never started, from how the run ended: bubblewrap could
/// not execute it (it or its loader is not in the sandbox), or its loader did not find a
/// library (127). `None` when it ended for another reason.
fn cannot_start(code: Option<i32>, said: &str) -> Option<String> {
    if let Some(line) = said.lines().find(|line| line.contains("execvp")) {
        return Some(line.trim().to_string());
    }
    (code == Some(127)).then(|| first_line(said).unwrap_or_else(|| "exit status: 127".into()))
}

/// The first line of what a program said, if it said anything.
fn first_line(said: &str) -> Option<String> {
    let line = said.lines().next()?.trim();
    (!line.is_empty()).then(|| line.to_string())
}

/// Runs a command to its end, waiting at most `PATIENCE`: how it ended and what it wrote to
/// stderr. `Err` when it could not be run or did not finish.
fn finish(mut command: Command) -> Result<(ExitStatus, String), String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut said = Vec::new();
                if let Some(mut stderr) = child.stderr.take() {
                    use std::io::Read as _;
                    let _ = stderr.read_to_end(&mut said);
                }
                return Ok((status, String::from_utf8_lossy(&said).into_owned()));
            }
            Ok(None) if started.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("it did not finish".into());
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsandboxed_webkit_needs_no_bubblewrap() {
        let ran = std::cell::Cell::new(false);
        let decided = decide(
            true,
            |_| false,
            || {
                ran.set(true);
                Err("no".into())
            },
            || Err("no".into()),
        );
        assert_eq!(decided, Ok(()));
        assert!(!ran.get());
    }

    #[test]
    fn a_build_can_say_where_the_programs_are() {
        let usual = "/usr/bin/bwrap";
        assert_eq!(program(None, usual), usual);
        assert_eq!(program(Some(""), usual), usual);
        let nix = "/nix/store/abc-bubblewrap/bin/bwrap";
        assert_eq!(program(Some(nix), usual), nix);
    }

    #[test]
    #[should_panic(expected = "absolute")]
    fn a_program_is_never_looked_up_on_path() {
        program(Some("bwrap"), "/usr/bin/bwrap");
    }

    #[test]
    fn a_build_can_name_more_folders() {
        assert_eq!(folders(None).count(), 0);
        assert_eq!(folders(Some("")).count(), 0);
        let named: Vec<_> = folders(Some("/nix/store::relative:/opt/lib")).collect();
        assert_eq!(named, ["/nix/store", "/opt/lib"]);
    }

    #[test]
    fn a_missing_program_says_which_without_running_bubblewrap() {
        let ran = std::cell::Cell::new(false);
        let run = || {
            ran.set(true);
            Ok(())
        };
        let decided = decide(false, |path| path != PROGRAMS[1], run, || Ok(()));
        assert_eq!(decided, Err(format!("{} is missing", PROGRAMS[1])));
        assert_eq!(
            decide(false, |_| false, || Ok(()), || Ok(())),
            Err(format!("{} is missing", PROGRAMS[0]))
        );
        assert!(!ran.get());
    }

    #[test]
    fn bubblewrap_decides_once_both_programs_are_there() {
        assert_eq!(decide(false, |_| true, || Ok(()), || Ok(())), Ok(()));
        assert_eq!(
            decide(
                false,
                |_| true,
                || Err("bwrap: setting up uid map: Permission denied".into()),
                || panic!("asked without a bubblewrap that runs")
            ),
            Err("bubblewrap can't run (bwrap: setting up uid map: Permission denied)".into())
        );
    }

    #[test]
    fn a_proxy_that_cannot_start_in_the_sandbox_decides_last() {
        let why = "bwrap: execvp /usr/bin/xdg-dbus-proxy: No such file or directory";
        assert_eq!(
            decide(false, |_| true, || Ok(()), || Err(why.into())),
            Err(format!("xdg-dbus-proxy can't start in it ({why})"))
        );
    }

    #[test]
    fn only_a_program_that_never_started_counts_as_one() {
        let nixos = "bwrap: execvp /usr/bin/xdg-dbus-proxy: No such file or directory";
        assert_eq!(
            cannot_start(Some(1), &format!("{nixos}\n")).as_deref(),
            Some(nixos)
        );
        let library = "xdg-dbus-proxy: error while loading shared libraries: libgio-2.0.so.0";
        assert_eq!(cannot_start(Some(127), library).as_deref(), Some(library));
        // A sandbox that could not be made this way, an older proxy without --version, a signal.
        let mount = "bwrap: Can't mount proc on /newroot/proc: Operation not permitted";
        assert_eq!(cannot_start(Some(1), mount), None);
        assert_eq!(cannot_start(Some(1), ""), None);
        assert_eq!(cannot_start(None, ""), None);
    }
}

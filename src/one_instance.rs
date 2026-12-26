//! One Nimbra at a time for each user. Two copies would open the same encrypted stores and
//! settings at once. A Mac never starts a second copy of an app (Launch Services brings
//! the running one forward). On Windows a second launch (the Start menu, a shortcut, a
//! `mailto:` link) would, so it brings the running one's window forward and ends, handing
//! it the link it was started with (a click on a notification, an email link) if it was.
//! Linux does the same over a socket.

/// Whether this is the only Nimbra running for this user. When it is not, the running one
/// has been brought forward and this one should end without opening anything.
pub fn claim() -> bool {
    platform::claim()
}

/// The longest link taken from a launch or a second Nimbra.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
pub const LINK_MOST: usize = 8 * 1024;

/// At most this many links are taken from one launch.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
const MOST_LINKS: usize = 16;

/// The links among a launch's arguments (or a second Nimbra's message): `mailto:` ones,
/// links to an email (`nimbra://message/…`, `nimbra_core::links`), which only ever open it,
/// and `.eml` files (a full path or a `file:` link, `eml_files`), which open in a window of
/// their own. Nothing else is ever acted on.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
pub fn links_in(args: impl Iterator<Item = String>) -> Vec<String> {
    args.filter(|arg| {
        arg.len() <= LINK_MOST
            && (crate::mailto::is_mailto(arg)
                || nimbra_core::links::parse(arg).is_some()
                || crate::eml_files::is_eml_arg(arg))
    })
    .take(MOST_LINKS)
    .collect()
}

/// Whether a launch asks only for Nimbra to run (`nimbra-mcp`'s, or the one at sign-in):
/// one that already does is left as it is, not brought forward.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn only_to_run(mut args: impl Iterator<Item = String>, links: &[String]) -> bool {
    links.is_empty() && args.any(|arg| arg == crate::tray::AT_LOGIN)
}

#[cfg(target_os = "windows")]
mod platform {
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::core::w;

    use crate::integration::{Event, post};

    pub fn claim() -> bool {
        // Started for an email link (Windows' mail app is Nimbra: `mail_app_windows`), or
        // to open an `.eml` file (Open with). A `nimbra:` one, a notification's or a link to
        // an email, is the notifications' own to take (`notify::launch_link`), so it is
        // never taken twice.
        let links = super::links_in(std::env::args().skip(1));
        let only_to_run = super::only_to_run(std::env::args().skip(1), &links);
        let mailto = links
            .into_iter()
            .find(|link| crate::mailto::is_mailto(link) || crate::eml_files::is_eml_arg(link));
        // Named in this sign-in session only (`Local\`): another user on the PC runs their own.
        // SAFETY: plain Win32 calls with constant strings.
        let mutex = unsafe { CreateMutexW(None, true, w!("Local\\Nimbra.OneInstance")) };
        // The handle is never closed: the mutex is held until the process ends, when Windows
        // lets it go.
        if mutex.is_err() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
            // The only one, or cannot tell: better to run than to refuse to start. The link
            // waits in `integration` until the app reads it.
            if let Some(link) = mailto {
                post(Event::OpenUrls(vec![link]));
            }
            return true;
        }
        if only_to_run {
            return false;
        }
        // To the running one's link window (`notify::forward`), which takes a `nimbra:` link
        // from a notification, a `mailto:` one or an `.eml` file's path.
        let link = crate::notify::launch_link().or(mailto);
        let handed = link
            .as_deref()
            .is_some_and(|link| crate::notify::forward(link));
        // Brought forward from here too: this process is the one the person's click started,
        // which Windows lets put a window in front, while the running one may be refused and
        // only flash its taskbar button. A notification's buttons act in the background.
        if !handed || link.as_deref().is_some_and(crate::notify::brings_forward) {
            // A launch from the Start menu may put a window in front.
            crate::notify::bring_forward();
        }
        false
    }
}

/// Linux: the running Nimbra listens on a Unix socket in the user's runtime folder (only
/// they can reach it); a second one hands it the `mailto:` links it was started with (from
/// the desktop's mail handler), which also brings its window forward, and ends. It hands
/// over its activation token too (`TOKEN`), which lets the window come forward on Wayland
/// rather than only be marked as wanting attention.
#[cfg(target_os = "linux")]
mod platform {
    use std::io::{Read, Write};
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;

    use crate::integration::{Event, post};

    use super::{links_in, only_to_run};

    /// At most this much is read from a second Nimbra: a few links.
    const MOST: u64 = 64 * 1024;
    /// A launch says what it has at once: one that stalls is left after this long, so the
    /// launches after it still get through.
    const SAYING: std::time::Duration = std::time::Duration::from_secs(2);
    /// A line that hands over the second launch's activation token (`activation`). Not a
    /// link, so a Nimbra from before it took tokens passes over it.
    const TOKEN: &str = "activation-token ";

    pub fn claim() -> bool {
        let links = links_in(std::env::args().skip(1));
        let Some(socket) = socket() else {
            // Cannot tell: better to run than to refuse to start.
            post(Event::OpenUrls(links));
            return true;
        };
        if only_to_run(std::env::args().skip(1), &links) && runs(&socket) {
            return false;
        }
        if hand_over(&socket, &links, crate::activation::from_launch()) {
            return false;
        }
        // None listening there: what is left is from a Nimbra that has ended.
        let _ = std::fs::remove_file(&socket);
        match UnixListener::bind(&socket) {
            Ok(listener) => listen(listener),
            // Another one started at the same moment and took it.
            Err(_) if hand_over(&socket, &links, crate::activation::from_launch()) => {
                return false;
            }
            Err(_) => {}
        }
        if !links.is_empty() {
            post(Event::OpenUrls(links));
        }
        true
    }

    /// Whether a Nimbra listens at `socket`. It is told nothing, so it stays where it is.
    pub(super) fn runs(socket: &std::path::Path) -> bool {
        UnixStream::connect(socket).is_ok()
    }

    /// Sends `links` (none: only to come forward), and the activation `token` to come
    /// forward with, to the Nimbra listening at `socket`. Whether one was.
    fn hand_over(socket: &std::path::Path, links: &[String], token: Option<String>) -> bool {
        let Ok(mut stream) = UnixStream::connect(socket) else {
            return false;
        };
        stream.write_all(message(links, token).as_bytes()).is_ok()
    }

    /// What a second launch sends: its links, a line each, then its token's line.
    pub(super) fn message(links: &[String], token: Option<String>) -> String {
        let mut message = links.join("\n");
        message.push('\n');
        if let Some(token) = token.filter(|token| crate::activation::usable(token)) {
            message.push_str(TOKEN);
            message.push_str(&token);
            message.push('\n');
        }
        message
    }

    /// The token in a second launch's message, if it sent one.
    pub(super) fn token_in(message: &str) -> Option<&str> {
        message.lines().find_map(|line| line.strip_prefix(TOKEN))
    }

    fn listen(listener: UnixListener) {
        std::thread::Builder::new()
            .name("nimbra-one-instance".into())
            .spawn(move || {
                for stream in listener.incoming().flatten() {
                    if stream.set_read_timeout(Some(SAYING)).is_err() {
                        continue;
                    }
                    let mut text = String::new();
                    if stream.take(MOST).read_to_string(&mut text).is_err() {
                        continue;
                    }
                    // Only looked whether this one runs (`runs`): a launch that wants
                    // the window says at least a line.
                    if text.is_empty() {
                        continue;
                    }
                    // Kept before the window is brought forward for the links.
                    if let Some(token) = token_in(&text) {
                        crate::activation::offer(token);
                    }
                    post(Event::OpenUrls(links_in(text.lines().map(str::to_string))));
                }
            })
            .ok();
    }

    /// The socket's path, in a folder of this user's only.
    fn socket() -> Option<PathBuf> {
        let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
        if !runtime.is_absolute() {
            return None;
        }
        let folder = runtime.join(crate::freedesktop::APP_ID);
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)
            .ok()?;
        // Ours, and no one else's to open.
        let meta = std::fs::metadata(&folder).ok()?;
        // SAFETY: getuid has no preconditions and cannot fail.
        if meta.uid() != unsafe { libc::getuid() } || meta.permissions().mode() & 0o077 != 0 {
            return None;
        }
        Some(folder.join("instance"))
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod platform {
    /// macOS keeps one copy itself.
    pub fn claim() -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{LINK_MOST, links_in, only_to_run};

    #[test]
    fn only_mail_links_are_taken_from_a_launch() {
        let args = ["--foo", "mailto:a@b.c", "https://x.y", "MAILTO:c@d.e"].map(String::from);
        assert_eq!(
            links_in(args.into_iter()),
            vec!["mailto:a@b.c".to_string(), "MAILTO:c@d.e".to_string()]
        );
    }

    #[test]
    fn a_launch_in_the_background_leaves_a_running_nimbra_where_it_is() {
        let asks = |args: &[&str]| {
            let args = || args.iter().map(|arg| arg.to_string());
            only_to_run(args(), &links_in(args()))
        };
        assert!(asks(&["--background"]));
        // A click on the icon, or a link to open, still brings it forward.
        assert!(!asks(&[]));
        assert!(!asks(&["--background", "mailto:a@b.c"]));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn looking_whether_nimbra_runs_tells_it_nothing() {
        use std::io::Read;
        let path = std::env::temp_dir().join(format!("nimbra-runs-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert!(!super::platform::runs(&path));
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        assert!(super::platform::runs(&path));
        let mut said = String::new();
        listener
            .accept()
            .unwrap()
            .0
            .read_to_string(&mut said)
            .unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(said.is_empty());
        // One that wants the window always says something.
        assert!(!super::platform::message(&[], None).is_empty());
    }

    #[test]
    fn a_link_to_an_email_is_taken_too() {
        let link = "nimbra://message/%3Ca1%40x.test%3E".to_string();
        assert_eq!(
            links_in([link.clone(), "nimbra:message/a2@x.test".into()].into_iter()),
            vec![link, "nimbra:message/a2@x.test".to_string()]
        );
        // Not a link to an email: a notification's (the notifications' own check takes
        // those), one that is not a Message-ID, another kind, or one too long.
        let long = format!("nimbra://message/{}", "a".repeat(LINK_MOST));
        let args = [
            "nimbra:notification?id=1",
            "nimbra://message/a%20b",
            "nimbra://thread/1",
            &long,
        ]
        .map(String::from);
        assert!(links_in(args.into_iter()).is_empty());
    }

    #[test]
    fn what_could_pass_for_a_mail_link_is_not_taken() {
        // Windows starts Nimbra with `"%1"`: never a flag, a scheme that only starts like
        // `mailto:`, a link with it further in, a notification's `nimbra:` link (the
        // notifications' own check takes those), or one too long.
        let too_long = format!("mailto:{}@b.c", "a".repeat(LINK_MOST));
        let args = [
            "--at-login",
            "mailto",
            "mailtox:a@b.c",
            " mailto:a@b.c",
            "nimbra:notification?id=1",
            "https://example.com/?mailto:a@b.c",
            &too_long,
        ]
        .map(String::from);
        assert!(links_in(args.into_iter()).is_empty());
        // Only so many from one launch.
        let many = (0..40).map(|n| format!("mailto:{n}@b.c"));
        assert_eq!(links_in(many).len(), 16);
    }

    #[cfg(unix)]
    #[test]
    fn an_eml_file_is_taken_from_a_launch() {
        // A file manager's Open with: a path, or a `file:` link to one.
        let args = [
            "/home/ana/Downloads/Plans.eml",
            "file:///home/ana/My%20mail/Plans.eml",
            "/home/ana/Downloads/Plans.pdf",
            "Plans.eml",
        ]
        .map(String::from);
        assert_eq!(
            links_in(args.into_iter()),
            vec![
                "/home/ana/Downloads/Plans.eml".to_string(),
                "file:///home/ana/My%20mail/Plans.eml".to_string()
            ]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_second_launch_hands_over_its_links_and_token() {
        use super::platform::{message, token_in};
        let links = vec!["mailto:a@b.c".to_string()];
        let sent = message(&links, Some("4f1c-9b0d".into()));
        assert_eq!(sent, "mailto:a@b.c\nactivation-token 4f1c-9b0d\n");
        assert_eq!(token_in(&sent), Some("4f1c-9b0d"));
        // The token's line is no link.
        assert_eq!(links_in(sent.lines().map(str::to_string)), links);
        // None, or one that could not be a token: only the links.
        assert_eq!(message(&links, None), "mailto:a@b.c\n");
        assert_eq!(message(&[], Some("two words".into())), "\n");
        assert_eq!(token_in("mailto:a@b.c\n"), None);
    }
}

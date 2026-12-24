//! The server's end of the helper's connection on each system, and who is on the other end:
//! whether it is this user's (and on a Mac, a program signed by Nimbra's team), and which
//! app started the helper, to name it when asking the user.
//!
//! Naming the app is best effort: any program the user runs can start the helper, so the
//! name only tells well-behaved assistants apart. What the user allows each account to do,
//! and confirming each send in Nimbra, is what keeps mail safe.

/// One accepted connection.
pub struct Connection {
    pub stream: Stream,
    /// The process is this user's (and on a Mac, signed as Nimbra's helper).
    pub trusted: bool,
    /// The app that started the helper ("Claude", "Cursor", "claude"…).
    pub client: String,
}

/// When the app that started the helper can't be told.
const UNKNOWN: &str = "An assistant";

#[cfg(unix)]
pub use unix::*;

#[cfg(unix)]
mod unix {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};

    use anyhow::Context;
    use tokio::net::{UnixListener, UnixStream};

    use super::Connection;
    use crate::mcp::place;

    pub type Stream = UnixStream;

    pub struct Listener {
        listener: UnixListener,
        path: std::path::PathBuf,
    }

    impl Listener {
        /// Listens at `place::socket()`, in a folder only this user can open, as a socket
        /// only they can use. One left by an app that ended is replaced; one another Nimbra
        /// still answers on is not.
        pub fn bind() -> anyhow::Result<Listener> {
            Self::bind_at(place::socket().context("no folder for the assistants' socket")?)
        }

        pub fn bind_at(path: std::path::PathBuf) -> anyhow::Result<Listener> {
            let listener = listen_privately(&path)?;
            listener.set_nonblocking(true)?;
            Ok(Listener {
                listener: UnixListener::from_std(listener)?,
                path,
            })
        }

        pub async fn accept(&self) -> std::io::Result<Connection> {
            let (stream, _) = self.listener.accept().await?;
            let credentials = stream.peer_cred()?;
            // SAFETY: getuid has no preconditions and cannot fail.
            let same_user = credentials.uid() == unsafe { libc::getuid() };
            let pid = credentials.pid().filter(|pid| *pid > 0);
            let trusted = same_user && super::signed_as_helper(&stream);
            let client = pid
                .and_then(super::starter)
                .unwrap_or_else(|| super::UNKNOWN.into());
            Ok(Connection {
                stream,
                trusted,
                client,
            })
        }

        pub fn close(self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    /// Listens at `path`, in a folder only this user can open, as a socket only they can
    /// use. One left by an app that ended is replaced; one another Nimbra still answers on
    /// is not. Also the desktop widgets' socket (`widgets`).
    pub(crate) fn listen_privately(
        path: &std::path::Path,
    ) -> anyhow::Result<std::os::unix::net::UnixListener> {
        use std::os::unix::net::{UnixListener, UnixStream};

        if path.as_os_str().len() > place::MOST_PATH {
            anyhow::bail!("the socket's path is too long: {}", path.display());
        }
        let folder = path.parent().context("no folder")?;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)?;
        // SAFETY: getuid has no preconditions and cannot fail.
        let uid = unsafe { libc::getuid() };
        if std::fs::metadata(folder)?.uid() != uid {
            anyhow::bail!(
                "the socket's folder isn't this user's: {}",
                folder.display()
            );
        }
        if UnixStream::connect(path).is_ok() {
            anyhow::bail!("another Nimbra is already listening there");
        }
        let _ = std::fs::remove_file(path);
        // Closed to others before it takes its name: bound under a short name of this
        // process's, made the user's only, then linked (which fails if another Nimbra
        // got there first). Not through umask: every thread shares it, and folders they
        // made meanwhile lost their x bit.
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let first = name.chars().next().unwrap_or('s');
        let staged = folder.join(format!("~{first}{:x}", std::process::id()));
        let _ = std::fs::remove_file(&staged);
        let listener = UnixListener::bind(&staged)?;
        let linked = std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o600))
            .and_then(|()| std::fs::hard_link(&staged, path));
        let _ = std::fs::remove_file(&staged);
        linked?;
        Ok(listener)
    }
}

/// Nimbra's team at Apple: the app and its helper are signed by it.
#[cfg(target_os = "macos")]
const TEAM: &str = "62TSR9B3L6";

/// The assistants' helper, as its signature names it.
#[cfg(target_os = "macos")]
pub(super) const HELPER: &str = "com.riangle.nimbra.mcp";

#[cfg(target_os = "macos")]
fn signed_as_helper(stream: &tokio::net::UnixStream) -> bool {
    signed_as(stream, HELPER)
}

/// Whether the process on the other end of `stream` is the part of Nimbra named
/// `identifier`, as its code signature says (Nimbra's team and that identifier), checked by
/// the audit token the kernel gives for the connection (a process id could have been
/// reused). A build of the app that isn't signed by Nimbra's team (development) trusts any
/// process of the user's, as Linux does.
#[cfg(target_os = "macos")]
pub(crate) fn signed_as(stream: &impl std::os::fd::AsRawFd, identifier: &str) -> bool {
    !signed_by_team() || signed_by_team_as(stream, identifier)
}

/// The strict half of `signed_as`: the peer's signature, whatever this app's is.
#[cfg(target_os = "macos")]
pub(super) fn signed_by_team_as(stream: &impl std::os::fd::AsRawFd, identifier: &str) -> bool {
    use core_foundation::base::TCFType;
    use core_foundation::data::CFData;
    use security_framework::os::macos::code_signing::{
        Flags, GuestAttributes, SecCode, SecRequirement,
    };
    use std::str::FromStr;

    // <sys/un.h>: the peer's audit token, for a local socket.
    const SOL_LOCAL: libc::c_int = 0;
    const LOCAL_PEERTOKEN: libc::c_int = 6;
    let mut token = [0u8; 32];
    let mut len = token.len() as libc::socklen_t;
    // SAFETY: the buffer is `len` bytes, the descriptor the connection's own.
    let read = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            SOL_LOCAL,
            LOCAL_PEERTOKEN,
            token.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if read != 0 || len as usize != token.len() {
        return false;
    }
    let data = CFData::from_buffer(&token);
    let mut attributes = GuestAttributes::new();
    attributes.set_audit_token(data.as_concrete_TypeRef());
    let Ok(code) = SecCode::copy_guest_with_attribues(None, &attributes, Flags::NONE) else {
        return false;
    };
    let requirement = format!(
        "anchor apple generic and identifier \"{identifier}\" and certificate leaf[subject.OU] = \"{TEAM}\""
    );
    SecRequirement::from_str(&requirement)
        .is_ok_and(|requirement| code.check_validity(Flags::NONE, &requirement).is_ok())
}

/// Whether this app is signed by Nimbra's team (a release or a signed build), once.
#[cfg(target_os = "macos")]
fn signed_by_team() -> bool {
    use security_framework::os::macos::code_signing::{Flags, SecCode, SecRequirement};
    use std::str::FromStr;
    static SIGNED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SIGNED.get_or_init(|| {
        let requirement =
            format!("anchor apple generic and certificate leaf[subject.OU] = \"{TEAM}\"");
        let (Ok(me), Ok(requirement)) = (
            SecCode::for_self(Flags::NONE),
            SecRequirement::from_str(&requirement),
        ) else {
            return false;
        };
        me.check_validity(Flags::NONE, &requirement).is_ok()
    })
}

/// Linux has no code signatures to check: the socket's folder and mode keep it to the user.
#[cfg(target_os = "linux")]
fn signed_as_helper(_stream: &tokio::net::UnixStream) -> bool {
    true
}

/// A process's name as `starter` gives it for its child (tests: the helper's parent).
#[cfg(all(test, target_os = "macos"))]
pub(super) fn name_of(pid: i32) -> Option<String> {
    path_of(pid).map(|path| app_name(&path))
}

/// The app that started process `pid` (the helper): its parent, named by the app it is in
/// when it is one (Claude Desktop's helper process is inside Claude.app), else by its
/// program's name (a command-line assistant: "claude", "codex").
#[cfg(target_os = "macos")]
fn starter(pid: i32) -> Option<String> {
    let parent = parent_of(pid)?;
    let path = path_of(parent)?;
    Some(app_name(&path))
}

#[cfg(target_os = "macos")]
fn parent_of(pid: i32) -> Option<i32> {
    // SAFETY: proc_bsdinfo is plain integers and byte arrays: all zeros is a valid value.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: the buffer is a proc_bsdinfo of the size given.
    let read = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            (&mut info as *mut libc::proc_bsdinfo).cast(),
            size,
        )
    };
    (read == size && info.pbi_ppid > 1).then_some(info.pbi_ppid as i32)
}

#[cfg(target_os = "macos")]
fn path_of(pid: i32) -> Option<String> {
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is as long as said.
    let len = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    if len <= 0 {
        return None;
    }
    buffer.truncate(len as usize);
    String::from_utf8(buffer).ok()
}

/// The outermost app a program is inside ("/Applications/Claude.app/Contents/Frameworks/
/// Claude Helper.app/…" is "Claude"), or the program's own name. A program named by its
/// version (".local/share/claude/versions/2.1.300") is named by the folder it is kept in.
/// Only macOS can tell which app started the helper (`starter`); the tests run everywhere.
#[cfg(any(target_os = "macos", test))]
fn app_name(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if let Some(app) = parts.iter().find_map(|part| part.strip_suffix(".app")) {
        return app.to_string();
    }
    parts
        .iter()
        .rev()
        .find(|part| {
            !part.starts_with(|c: char| c.is_ascii_digit())
                && **part != "versions"
                && **part != "bin"
        })
        .map(|name| name.to_string())
        .unwrap_or_else(|| UNKNOWN.into())
}

#[cfg(target_os = "linux")]
fn starter(pid: i32) -> Option<String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The name is in parentheses and may hold spaces: the fields after it are plain.
    let after = &stat[stat.rfind(')')? + 1..];
    let parent: i32 = after.split_whitespace().nth(1)?.parse().ok()?;
    if parent <= 1 {
        return None;
    }
    let exe = std::fs::read_link(format!("/proc/{parent}/exe")).ok();
    let name = exe
        .as_ref()
        .and_then(|exe| exe.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .or_else(|| {
            std::fs::read_to_string(format!("/proc/{parent}/comm"))
                .ok()
                .map(|comm| comm.trim().to_string())
        })?;
    Some(name)
}

#[cfg(windows)]
pub use windows_pipe::*;

#[cfg(windows)]
mod windows_pipe {
    use std::os::windows::io::AsRawHandle;

    use anyhow::Context;
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
    use tokio::sync::Mutex;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Pipes::GetNamedPipeClientProcessId;
    use windows::core::HSTRING;

    use super::Connection;
    use crate::mcp::place;

    pub type Stream = NamedPipeServer;

    /// A named pipe takes one client per instance: the next instance is made as each is
    /// taken. Every instance lets in only this user (and the system), and only programs on
    /// this computer.
    pub struct Listener {
        name: String,
        /// Its security descriptor, for every instance made (freed with the listener).
        security: Security,
        next: Mutex<Option<NamedPipeServer>>,
    }

    struct Security(PSECURITY_DESCRIPTOR);

    // SAFETY: the descriptor is read only, by the calls that make instances.
    unsafe impl Send for Security {}
    unsafe impl Sync for Security {}

    impl Drop for Security {
        fn drop(&mut self) {
            // SAFETY: allocated by ConvertStringSecurityDescriptorToSecurityDescriptorW.
            unsafe {
                LocalFree(Some(HLOCAL(self.0.0)));
            }
        }
    }

    impl Listener {
        pub fn bind() -> anyhow::Result<Listener> {
            let name = place::socket()
                .context("no name for the assistants' pipe")?
                .to_string_lossy()
                .into_owned();
            let security = Security(only_this_user()?);
            // The first instance, so another program can't have made the pipe first.
            let first = make(&name, &security, true)
                .context("another Nimbra is already listening for assistants")?;
            Ok(Listener {
                name,
                security,
                next: Mutex::new(Some(first)),
            })
        }

        pub async fn accept(&self) -> std::io::Result<Connection> {
            let mut next = self.next.lock().await;
            let server = match next.take() {
                Some(server) => server,
                None => make(&self.name, &self.security, false)?,
            };
            server.connect().await?;
            *next = Some(make(&self.name, &self.security, false)?);
            let client = client_name(&server).unwrap_or_else(|| super::UNKNOWN.into());
            Ok(Connection {
                stream: server,
                // Only this user's programs can open the pipe (its descriptor).
                trusted: true,
                client,
            })
        }

        pub fn close(self) {}
    }

    fn make(name: &str, security: &Security, first: bool) -> std::io::Result<NamedPipeServer> {
        let mut attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: security.0.0,
            bInheritHandle: false.into(),
        };
        // SAFETY: the attributes and the descriptor they point to outlive the call.
        unsafe {
            ServerOptions::new()
                .first_pipe_instance(first)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(
                    name,
                    (&mut attributes as *mut SECURITY_ATTRIBUTES).cast(),
                )
        }
    }

    /// A descriptor that gives this user (by their SID) and the system full access, and no
    /// one else any: not Everyone's read access a pipe has by default.
    fn only_this_user() -> anyhow::Result<PSECURITY_DESCRIPTOR> {
        let sid = crate::windows_user::sid()?;
        let sddl = HSTRING::from(format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)"));
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: a valid string and an out pointer.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                &sddl,
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )?;
        }
        Ok(descriptor)
    }

    /// The program that started the helper on the other end: the helper's parent, by its
    /// program's name ("claude", "Cursor").
    fn client_name(server: &NamedPipeServer) -> Option<String> {
        let mut pid = 0u32;
        // SAFETY: the pipe's own handle.
        unsafe {
            GetNamedPipeClientProcessId(HANDLE(server.as_raw_handle()), &mut pid).ok()?;
        }
        let processes = processes()?;
        let parent = processes.iter().find(|(id, _, _)| *id == pid)?.1;
        let name = &processes.iter().find(|(id, _, _)| *id == parent)?.2;
        let name = name.strip_suffix(".exe").unwrap_or(name);
        (!name.is_empty()).then(|| name.to_string())
    }

    /// Every process: its id, its parent's, its program's file name.
    fn processes() -> Option<Vec<(u32, u32, String)>> {
        // SAFETY: the snapshot is closed below; each entry says its own size.
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut found = Vec::new();
            let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
            while more {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|c| *c == 0)
                    .unwrap_or(entry.szExeFile.len());
                found.push((
                    entry.th32ProcessID,
                    entry.th32ParentProcessID,
                    String::from_utf16_lossy(&entry.szExeFile[..len]),
                ));
                more = Process32NextW(snapshot, &mut entry).is_ok();
            }
            let _ = CloseHandle(snapshot);
            Some(found)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::app_name;

    #[test]
    fn an_app_is_named_by_its_outermost_bundle() {
        assert_eq!(
            app_name(
                "/Applications/Claude.app/Contents/Frameworks/Claude Helper.app/Contents/MacOS/Claude Helper"
            ),
            "Claude"
        );
        assert_eq!(app_name("/Users/me/.local/bin/claude"), "claude");
        assert_eq!(
            app_name("/Users/me/.local/share/claude/versions/2.1.300"),
            "claude"
        );
        assert_eq!(app_name(""), "An assistant");
    }
}

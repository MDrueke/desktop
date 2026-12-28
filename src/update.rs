//! Nimbra's own updates. A release build checks `nimbra.me/releases/latest.json` a minute
//! after it opens and then every few hours. When there is a newer version it downloads the
//! disk image, checks it, and keeps the new Nimbra.app ready in its caches; the sidebar then
//! offers a restart, and the new app takes the old one's place when Nimbra quits.
//!
//! Nothing in the manifest is trusted on its own. The disk image must match its SHA-256,
//! and the app in it must carry Nimbra's Developer ID signature (this team's, not any
//! developer's), pass Gatekeeper's notarization check, and be the version the manifest
//! names. Only then is it kept.
//!
//! On Windows (`update_windows.rs`) the feed and the download are the Windows release's:
//! its installer, which must match its SHA-256 and carry Nimbra's own Ed25519 signature
//! for that version, then runs quietly once Nimbra quits. A portable copy takes the same
//! feed's zip instead, checked the same way, and puts its programs in place itself; in a
//! folder it can't write to, it only says the new version is there, to download.
//!
//! On Linux (`update_linux.rs`) the system installs the .deb's and the .rpm's updates from
//! Nimbra's repositories: the check only finds the newer version, and once it is asked to,
//! PackageKit installs it. The tarball's Nimbra updates itself, as on Windows: its feed and
//! download are the Linux release's tarball for this machine, which must match its SHA-256
//! and carry Nimbra's Ed25519 signature for that version and machine.
//!
//! The Intel Macs' build reads its own feed, `latest-intel.json` on the newest release,
//! whose disk image is the Intel one; under Rosetta it reads the main feed instead.
//!
//! A build without `NIMBRA_UPDATE_FEED` (any build that isn't a release) never updates.
//! Settings › General › Update automatically turns the checks off.

use std::io::Read;
use std::path::{Path, PathBuf};
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use sha2::{Digest, Sha256};

/// Where release builds read the newest version from (set by `scripts/bundle-macos.sh`, and
/// on Windows by the release build in `.github/workflows/windows.yml`).
const FEED: Option<&str> = option_env!("NIMBRA_UPDATE_FEED");
/// Only downloads from Nimbra's own GitHub releases are fetched.
const DOWNLOADS: &str = "https://github.com/nimbra-mail/desktop/releases/download/";
/// Where the releases were before the repo moved to the nimbra-mail organization. GitHub
/// redirects it to `DOWNLOADS`, and 0.1.4 and older only accept it, so feeds keep using it
/// until those versions are gone.
const LEGACY_DOWNLOADS: &str = "https://github.com/luangjokaj/nimbra/releases/download/";
/// The signature an update must carry: Apple's Developer ID chain, this team's leaf.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
const REQUIREMENT: &str = "anchor apple generic and certificate leaf[subject.OU] = \"62TSR9B3L6\"";
/// A download (disk image, installer or tarball) bigger than this is not Nimbra.
#[cfg(not(test))]
const MAX_DOWNLOAD: u64 = 300 * 1024 * 1024;
/// Tests go over it without holding 300 MB.
#[cfg(test)]
const MAX_DOWNLOAD: u64 = 1024 * 1024;

/// The Intel Macs' own feed, among the newest release's files: the main feed's disk image
/// is for Apple silicon only, and the Intel build is its own (`Nimbra-Intel-<version>.dmg`).
#[cfg(target_os = "macos")]
const INTEL_FEED: &str =
    "https://github.com/nimbra-mail/desktop/releases/latest/download/latest-intel.json";

/// The feed for this Mac: the Intel build reads its own, except under Rosetta. On an Apple
/// silicon Mac (moved there with Migration Assistant, say) it moves to the main build.
#[cfg(target_os = "macos")]
fn mac_feed(feed: String) -> String {
    if cfg!(target_arch = "x86_64") && !translated() {
        INTEL_FEED.to_string()
    } else {
        feed
    }
}

/// Whether this process runs under Rosetta.
#[cfg(target_os = "macos")]
fn translated() -> bool {
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    // SAFETY: a NUL-terminated name, and a buffer of an int with its size.
    let found = unsafe {
        libc::sysctlbyname(
            c"sysctl.proc_translated".as_ptr(),
            (&raw mut value).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    found == 0 && value == 1
}

/// Where each version's release notes are: a page of its own, named by the version.
const RELEASE_NOTES: &str = "https://nimbra.me/release-notes/";

/// The page of `version`'s release notes on the website (its number, without a "v").
pub fn release_notes(version: &str) -> String {
    format!("{RELEASE_NOTES}{}", version.trim_start_matches('v'))
}

/// Whether `current` runs for the first time after an update from `last_run`, the version
/// that ran before. Versions before this was kept left none: then it is an update when
/// Nimbra was in use already (`used_before`), and a new install when it was not.
pub fn first_run_after_update(last_run: &str, current: &str, used_before: bool) -> bool {
    if last_run.is_empty() {
        used_before
    } else {
        newer(current, last_run)
    }
}

/// First check, a moment after launch; then this often.
pub const FIRST: Duration = Duration::from_secs(60);
pub const EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// The newest release, as the website serves it.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Manifest {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub notes: String,
    /// Windows and the Linux tarball: Nimbra's Ed25519 signature of the version and
    /// checksum (base64). The Mac's feed has none; its download is checked by its Developer
    /// ID signature.
    #[serde(default)]
    pub signature: String,
    /// Windows: the portable copy's zip, beside the installer (`update_windows.rs`). Feeds
    /// from before it have none, and Nimbras from before it skip it as a field they don't
    /// know.
    #[serde(default)]
    pub portable: Option<PortableZip>,
}

/// The Windows release's zip for a portable copy: its address, its SHA-256, and Nimbra's
/// Ed25519 signature of a text of its own (`update_windows.rs`), so neither the zip nor the
/// installer passes for the other.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct PortableZip {
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub signature: String,
}

impl Manifest {
    /// The same release with the portable zip as its download, for the checks every download
    /// goes through (`checked`, `download`); `None` when the feed has no zip.
    #[cfg(any(target_os = "windows", test))]
    fn for_portable(&self) -> Option<Manifest> {
        let zip = self.portable.as_ref()?;
        Some(Manifest {
            version: self.version.clone(),
            url: zip.url.clone(),
            sha256: zip.sha256.clone(),
            notes: self.notes.clone(),
            signature: zip.signature.clone(),
            portable: None,
        })
    }
}

/// How far a new version has got on its way in, for the window to show meanwhile.
#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    pub version: String,
    pub stage: Stage,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stage {
    /// Asked for, and the feed is being read: nothing known yet. `check` never reports
    /// this one; the app shows it as the check starts.
    Checking,
    /// Bytes of the disk image so far, and all of them when the server says.
    Downloading { done: u64, total: Option<u64> },
    /// Downloaded: its checksum, signature and notarization are being checked.
    Verifying,
    /// Checked and waiting: it is installed when Nimbra restarts. `check` never reports
    /// this one; the app shows it once `check` says the version is ready.
    Ready,
    /// Linux: there is a newer version, and the system installs it once asked to (the
    /// card's Update); on Windows, a portable copy that can't replace itself opens the
    /// download page. `check` never reports this one either.
    Available,
    /// Asked for, and there is nothing newer: the version is the one running. `check`
    /// never reports this one either.
    Current,
}

impl Progress {
    /// From 0 to 1; `None` while the size is not known.
    pub fn fraction(&self) -> Option<f32> {
        match self.stage {
            Stage::Downloading { done, total } => total
                .filter(|t| *t > 0)
                .map(|t| (done as f64 / t as f64).clamp(0., 1.) as f32),
            Stage::Verifying | Stage::Ready | Stage::Available | Stage::Current => Some(1.),
            Stage::Checking => None,
        }
    }
}

/// Where `check` says how far it has got, read from the main thread while it works.
pub type Reporter = Arc<Mutex<Option<Progress>>>;

fn report(reporter: &Reporter, progress: Option<Progress>) {
    if let Ok(mut slot) = reporter.lock() {
        *slot = progress;
    }
}

/// Whether this build can update itself at all: a release build, installed (on Windows, by
/// the installer, or a portable copy).
pub fn enabled() -> bool {
    FEED.is_some() && bundle().is_some()
}

/// Whether this is a Linux copy that downloads its updates itself (the tarball's, an
/// AppImage), rather than the system (the .deb's, the .rpm's).
pub fn downloads_own() -> bool {
    // Asked on every draw of Settings, and telling a package apart runs dpkg-query.
    #[cfg(target_os = "linux")]
    return {
        static OWN: std::sync::LazyLock<bool> =
            std::sync::LazyLock::new(|| bundle().is_some_and(|exe| !linux::by_the_system(&exe)));
        *OWN
    };
    #[cfg(not(target_os = "linux"))]
    false
}

/// Where a copy that can't update itself is sent for the newest version (Windows).
pub const DOWNLOAD_PAGE: &str = "https://nimbra.me/downloads";

/// What a check found.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    /// Nothing newer.
    Current,
    /// A newer version, downloaded and checked: it opens with a restart.
    Ready(String),
    /// Linux: a newer version the system can install, once asked to (`install`). Windows: a
    /// portable copy that can't replace itself, to download by hand (`DOWNLOAD_PAGE`).
    #[cfg_attr(not(any(target_os = "linux", target_os = "windows")), allow(dead_code))]
    Available(String),
}

/// The installed Nimbra.app this process runs from.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    // …/Nimbra.app/Contents/MacOS/nimbra
    let app = exe.parent()?.parent()?.parent()?.to_path_buf();
    (app.extension().is_some_and(|e| e == "app")).then_some(app)
}

/// Where a downloaded update waits: `~/Library/Caches/Nimbra/update` (on Linux,
/// `~/.cache/nimbra/update`).
fn work_dir() -> Option<PathBuf> {
    crate::folders::cache().map(|dir| dir.join("update"))
}

/// The new app, once it is downloaded and checked.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn staged_app() -> Option<PathBuf> {
    Some(work_dir()?.join("Nimbra.app"))
}

/// The version waiting in the caches, if one is (and it is newer than this one).
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn staged() -> Option<String> {
    staged_in(&work_dir()?)
}

/// The version of the app waiting in `work`, if it is newer than this one. Only an app that
/// passed every check is there by that name (`promote`); one cut short by a quit or crash
/// is still `Nimbra.app.partial`, and never counts.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn staged_in(work: &Path) -> Option<String> {
    let app = work.join("Nimbra.app");
    // Most launches have none waiting: no `defaults` to run and wait for then.
    if !app.exists() {
        return None;
    }
    let version = version_of(&app)?;
    newer(&version, env!("CARGO_PKG_VERSION")).then_some(version)
}

/// The checked app `partial` takes the place of the one ready to install, `ready`: renamed,
/// so it is either there whole or not at all.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn promote(partial: &Path, ready: &Path) -> Result<()> {
    match std::fs::remove_dir_all(ready) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    std::fs::rename(partial, ready)?;
    Ok(())
}

/// Whether `app` is signed by Nimbra's team, whole and unchanged.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn signed(app: &Path) -> Result<()> {
    run(Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict", "-R"])
        .arg(format!("={REQUIREMENT}"))
        .arg(app))
    .with_context(|| t!("system-update-error-not-signed"))
}

/// Whether `a` is a newer `x.y.z` than `b`.
pub fn newer(a: &str, b: &str) -> bool {
    let parse = |v: &str| -> Option<(u64, u64, u64)> {
        let mut parts = v.trim().split('.').map(|p| p.parse::<u64>().ok());
        Some((parts.next()??, parts.next()??, parts.next()??))
    };
    matches!((parse(a), parse(b)), (Some(a), Some(b)) if a > b)
}

/// Checks the manifest only what the app expects, from where it expects it.
fn checked(manifest: Manifest) -> Result<Manifest> {
    let numbers = manifest.version.split('.').count() == 3
        && manifest
            .version
            .split('.')
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    if !numbers {
        bail!("{}", t!("system-update-error-bad-version"));
    }
    let ours = [DOWNLOADS, LEGACY_DOWNLOADS]
        .iter()
        .any(|base| manifest.url.starts_with(base));
    if !ours || manifest.url.contains("..") {
        bail!("{}", t!("system-update-error-not-ours"));
    }
    if manifest.sha256.len() != 64 || !manifest.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("{}", t!("system-update-error-no-checksum"));
    }
    Ok(manifest)
}

/// Looks for a newer version and, if there is one, gets it ready (on Linux, says it is
/// there). Blocking: run off the main thread. While it downloads and checks one, it says how
/// far it has got in `reporter` (empty again when it returns).
pub fn check(reporter: &Reporter) -> Result<Found> {
    if cfg!(not(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "linux"
    ))) {
        return Ok(Found::Current);
    }
    let result = check_reporting(reporter);
    report(reporter, None);
    result
}

fn check_reporting(reporter: &Reporter) -> Result<Found> {
    let asked = std::env::var("NIMBRA_UPDATE_FEED").ok();
    let built_in = FEED;
    if asked.is_none() && built_in.is_none() {
        bail!("{}", t!("system-update-error-not-here"));
    }
    let install = bundle().ok_or_else(|| anyhow!("{}", t!("system-update-error-not-bundle")))?;
    // Asked for (to try a feed), or the build's own: on Linux the tarball reads its own.
    let built_in = built_in.map(str::to_string);
    #[cfg(target_os = "linux")]
    let built_in = built_in.map(|feed| linux::feed(&feed, &install));
    #[cfg(target_os = "macos")]
    let built_in = built_in.map(mac_feed);
    let feed = asked
        .or(built_in)
        .ok_or_else(|| anyhow!("{}", t!("system-update-error-not-here")))?;
    // The engine's TLS: behind antivirus or a work network that looks inside HTTPS, the
    // certificate it shows is taken when the system trusts its root, as the engine's are.
    let agent = crate::http::agent(
        crate::http::settings()
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_global(Some(Duration::from_secs(600)))
            .build(),
    );
    // At most ureq's 10 MB, for a manifest of a few hundred bytes.
    let manifest: Manifest = agent
        .get(&feed)
        .call()
        .with_context(|| t!("system-update-error-asking"))?
        .body_mut()
        .read_json()
        .with_context(|| t!("system-update-error-reading"))?;
    let manifest = checked(manifest)?;
    if !newer(&manifest.version, env!("CARGO_PKG_VERSION")) {
        return Ok(Found::Current);
    }
    if staged().as_deref() == Some(manifest.version.as_str()) {
        return Ok(Found::Ready(manifest.version));
    }
    get_ready(&agent, manifest, &install, reporter)
}

/// Linux: the system installs the .deb's and the .rpm's, once asked to; the tarball's
/// Nimbra gets it ready itself.
#[cfg(target_os = "linux")]
fn get_ready(
    agent: &ureq::Agent,
    manifest: Manifest,
    install: &Path,
    reporter: &Reporter,
) -> Result<Found> {
    if linux::by_the_system(install) {
        return Ok(Found::Available(manifest.version));
    }
    download_ready(agent, manifest, install, reporter)
}

/// Windows: the installer's copy runs the new installer; a portable copy takes the zip and
/// replaces its own programs, when its folder lets it. One that can't (a folder it can't
/// write to, or a feed with no zip) says the new version is there, to download by hand.
#[cfg(target_os = "windows")]
fn get_ready(
    agent: &ureq::Agent,
    manifest: Manifest,
    install: &Path,
    reporter: &Reporter,
) -> Result<Found> {
    if !windows::portable(install) {
        return download_ready(agent, manifest, install, reporter);
    }
    let can_replace = install.parent().is_some_and(writable);
    match manifest.for_portable() {
        Some(zip) if can_replace => download_ready(agent, checked(zip)?, install, reporter),
        _ => Ok(Found::Available(manifest.version)),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn get_ready(
    agent: &ureq::Agent,
    manifest: Manifest,
    install: &Path,
    reporter: &Reporter,
) -> Result<Found> {
    download_ready(agent, manifest, install, reporter)
}

/// Downloads the newer version and checks it, ready for a restart.
fn download_ready(
    agent: &ureq::Agent,
    manifest: Manifest,
    install: &Path,
    reporter: &Reporter,
) -> Result<Found> {
    // The new app replaces the old one in its folder: that folder must be writable.
    let folder = install
        .parent()
        .ok_or_else(|| anyhow!("{}", t!("system-update-error-no-folder")))?;
    if !writable(folder) {
        bail!(
            "{}",
            t!(
                "system-update-error-folder",
                folder = folder.display().to_string()
            )
        );
    }
    let work = work_dir().ok_or_else(|| anyhow!("{}", t!("system-update-error-no-home")))?;
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).with_context(|| t!("system-update-error-making-folder"))?;
    let result = fetch_and_unpack(agent, &manifest, &work, reporter);
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&work);
    }
    result.map(|()| Found::Ready(manifest.version))
}

fn writable(folder: &Path) -> bool {
    let probe = folder.join(".nimbra-update-probe");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// The update's file (the disk image, the Windows installer or the Linux tarball), no bigger
/// than Nimbra can be, and only if it matches the manifest's checksum. Says how far it has
/// got meanwhile, and `Verifying` once it is all there.
fn download(agent: &ureq::Agent, manifest: &Manifest, reporter: &Reporter) -> Result<Vec<u8>> {
    let progress = |stage| {
        report(
            reporter,
            Some(Progress {
                version: manifest.version.clone(),
                stage,
            }),
        )
    };
    progress(Stage::Downloading {
        done: 0,
        total: None,
    });
    let response = agent
        .get(&manifest.url)
        .call()
        .with_context(|| t!("system-update-error-downloading"))?;
    // Only for the progress bar: the size limit and the checksum decide what is kept.
    let total = response
        .headers()
        .get("Content-Length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|t| *t <= MAX_DOWNLOAD);
    let mut reader = response.into_body().into_reader().take(MAX_DOWNLOAD + 1);
    let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let read = reader
            .read(&mut chunk)
            .with_context(|| t!("system-update-error-downloading"))?;
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read]);
        progress(Stage::Downloading {
            done: bytes.len() as u64,
            total,
        });
    }
    if bytes.len() as u64 > MAX_DOWNLOAD {
        bail!("{}", t!("system-update-error-too-large"));
    }
    progress(Stage::Verifying);
    let sum = Sha256::digest(&bytes);
    let hex: String = sum.iter().map(|b| format!("{b:02x}")).collect();
    if hex != manifest.sha256.to_ascii_lowercase() {
        bail!("{}", t!("system-update-error-damaged"));
    }
    Ok(bytes)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn fetch_and_unpack(
    agent: &ureq::Agent,
    manifest: &Manifest,
    work: &Path,
    reporter: &Reporter,
) -> Result<()> {
    let bytes = download(agent, manifest, reporter)?;
    let dmg = work.join("Nimbra.dmg");
    std::fs::write(&dmg, &bytes).with_context(|| t!("system-update-error-saving"))?;

    // Its app, copied out of the mounted image.
    let mount = work.join("mount");
    std::fs::create_dir_all(&mount)?;
    run(Command::new("/usr/bin/hdiutil")
        .args([
            "attach",
            "-nobrowse",
            "-readonly",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(&mount)
        .arg(&dmg))?;
    // Copied and checked under another name: only once every check has passed is it the
    // app ready to install (`promote`), so a quit or crash on the way leaves nothing that
    // counts as ready (`staged`).
    let staged = work.join("Nimbra.app.partial");
    let _ = std::fs::remove_dir_all(&staged);
    let copied = run(Command::new("/usr/bin/ditto")
        .arg(mount.join("Nimbra.app"))
        .arg(&staged));
    let _ = run(Command::new("/usr/bin/hdiutil")
        .args(["detach", "-quiet", "-force"])
        .arg(&mount));
    let _ = std::fs::remove_dir(&mount);
    copied?;
    let _ = std::fs::remove_file(&dmg);

    // Signed by this team, notarized, and the version it says it is.
    signed(&staged)?;
    run(Command::new("/usr/sbin/spctl")
        .args(["--assess", "--type", "execute"])
        .arg(&staged))
    .with_context(|| t!("system-update-error-not-notarized"))?;
    if version_of(&staged).as_deref() != Some(manifest.version.as_str()) {
        bail!(
            "{}",
            t!(
                "system-update-error-wrong-version",
                version = &manifest.version
            )
        );
    }
    // Nimbra quarantines what it writes (LSFileQuarantineEnabled), this copy included. Once
    // it is checked above, it is ours: left quarantined, macOS would run it from a random
    // read-only copy (App Translocation), where it is not the app in Applications (the
    // default mail app could never be it) and cannot update itself.
    run(Command::new("/usr/bin/xattr")
        .args(["-d", "-r", "com.apple.quarantine"])
        .arg(&staged))
    .with_context(|| t!("system-update-error-quarantine"))?;
    promote(&staged, &work.join("Nimbra.app"))
}

/// The version in an app's Info.plist.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn version_of(app: &Path) -> Option<String> {
    let output = Command::new("/usr/bin/defaults")
        .arg("read")
        .arg(app.join("Contents/Info"))
        .arg("CFBundleShortVersionString")
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|v| !v.is_empty())
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn run(command: &mut Command) -> Result<()> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("running {:?}", command.get_program()))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "{:?} failed: {}",
            command.get_program(),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Once this process has quit, puts the waiting app in the installed one's place (keeping
/// the old one until the new one is there), and opens it again if `relaunch`. Does nothing
/// when no update is waiting.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn install_on_quit(relaunch: bool) {
    let (Some(new), Some(app)) = (staged_app(), bundle()) else {
        return;
    };
    if staged().is_none() {
        return;
    }
    let old = app.with_extension("app.old");
    // Paths go in as arguments, never into the script's text. The waiting app is checked
    // again just before it goes in (as `signed` does, once this process has quit, so
    // quitting does not wait for it): anything could have changed it in the caches since
    // it was checked, and it is about to replace the app in Applications.
    let script = r#"
pid="$1"; new="$2"; app="$3"; old="$4"; relaunch="$5"; requirement="$6"
while kill -0 "$pid" 2>/dev/null; do sleep 0.2; done
if ! /usr/bin/codesign --verify --deep --strict -R "$requirement" "$new" 2>/dev/null; then
  rm -rf "$new"
  [ "$relaunch" = 1 ] && /usr/bin/open "$app"
  exit 0
fi
rm -rf "$old"
if mv "$app" "$old"; then
  if mv "$new" "$app"; then
    rm -rf "$old"
  else
    mv "$old" "$app"
  fi
fi
[ "$relaunch" = 1 ] && /usr/bin/open "$app"
exit 0
"#;
    let _ = Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("nimbra-update")
        .arg(std::process::id().to_string())
        .arg(&new)
        .arg(&app)
        .arg(&old)
        .arg(if relaunch { "1" } else { "0" })
        .arg(format!("={REQUIREMENT}"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[cfg(target_os = "windows")]
#[path = "update_windows.rs"]
mod windows;
#[cfg(target_os = "windows")]
use windows::fetch_and_unpack;
#[cfg(target_os = "windows")]
pub use windows::{bundle, install_on_quit, remove_replaced, staged, wait_for_previous};

#[cfg(target_os = "linux")]
#[path = "update_linux.rs"]
mod linux;
#[cfg(target_os = "linux")]
use linux::fetch_and_unpack;
#[cfg(target_os = "linux")]
pub use linux::{bundle, install, install_on_quit, staged};

/// The public half of Nimbra's update key (Ed25519), for Windows and the Linux tarball. Its
/// private half signs each release in `.github/workflows/windows.yml` and `linux.yml` (the
/// `NIMBRA_WINDOWS_UPDATE_KEY` secret); each system signs a text of its own (`nimbra-windows-
/// update`, `nimbra-linux-update`), so one's signature never passes for the other's.
#[cfg(any(target_os = "windows", target_os = "linux"))]
const UPDATE_KEY: [u8; 32] = [
    0x41, 0xec, 0x2d, 0x10, 0x25, 0x77, 0x68, 0x93, 0xdd, 0x33, 0x60, 0xa5, 0xf0, 0xe9, 0x1f, 0x64,
    0x53, 0x3b, 0x6e, 0xfd, 0xfb, 0x67, 0x91, 0x5b, 0x15, 0xe4, 0x48, 0xf7, 0x62, 0xf0, 0x9e, 0xa4,
];

/// Whether `signature` (base64) is `key`'s Ed25519 signature of `message`.
#[cfg(any(target_os = "windows", target_os = "linux"))]
fn signed_with(key: &[u8; 32], message: &str, signature: &str) -> bool {
    use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
    use base64::Engine as _;
    let Ok(signature) = base64::engine::general_purpose::STANDARD.decode(signature.trim()) else {
        return false;
    };
    UnparsedPublicKey::new(&ED25519, key)
        .verify(message.as_bytes(), &signature)
        .is_ok()
}

/// Only Linux's system installs an update when asked: elsewhere `check` gets it ready.
#[cfg(not(target_os = "linux"))]
pub fn install(_version: &str, _reporter: &Reporter) -> Result<()> {
    bail!("{}", t!("system-update-error-system-installs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(version: &str, url: &str, sha: &str) -> Manifest {
        Manifest {
            version: version.into(),
            url: url.into(),
            sha256: sha.into(),
            notes: "https://github.com/nimbra-mail/desktop/releases/tag/v0.1.1".into(),
            signature: String::new(),
            portable: None,
        }
    }

    /// A feed as the Windows release writes it, with or without the portable zip.
    fn windows_feed(with_zip: bool) -> String {
        let zip = r#", "portable": {
            "url": "https://github.com/nimbra-mail/desktop/releases/download/v0.2.0/Nimbra-Portable-0.2.0.zip",
            "sha256": "ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
            "signature": "c2lnbmVk"
        }"#;
        format!(
            r#"{{"version": "0.2.0",
            "url": "https://github.com/nimbra-mail/desktop/releases/download/v0.2.0/Nimbra-Setup-0.2.0.exe",
            "sha256": "{SHA}",
            "notes": "https://github.com/nimbra-mail/desktop/releases/tag/v0.2.0",
            "signature": "aW5zdGFsbGVy"{}}}"#,
            if with_zip { zip } else { "" }
        )
    }

    #[test]
    fn a_feed_without_the_portable_zip_reads_as_before() {
        let manifest: Manifest = serde_json::from_str(&windows_feed(false)).unwrap();
        assert_eq!(manifest.portable, None);
        assert_eq!(manifest.for_portable(), None);
        assert_eq!(manifest.signature, "aW5zdGFsbGVy");
        assert!(checked(manifest).is_ok());
    }

    #[test]
    fn the_portable_zip_is_its_own_download_of_the_same_version() {
        let manifest: Manifest = serde_json::from_str(&windows_feed(true)).unwrap();
        // The installer's fields are untouched, for the installed copies.
        assert!(manifest.url.ends_with("/Nimbra-Setup-0.2.0.exe"));
        assert_eq!(manifest.sha256, SHA);
        assert_eq!(manifest.signature, "aW5zdGFsbGVy");
        let zip = manifest.for_portable().expect("the zip");
        assert_eq!(zip.version, "0.2.0");
        assert!(zip.url.ends_with("/v0.2.0/Nimbra-Portable-0.2.0.zip"));
        assert_eq!(&zip.sha256[..6], "ABCDEF");
        assert_eq!(zip.signature, "c2lnbmVk");
        assert_eq!(zip.portable, None);
        // Checked as every download is: from Nimbra's releases, with a checksum.
        assert!(checked(zip.clone()).is_ok());
        let elsewhere = Manifest {
            url: "https://example.com/Nimbra-Portable-0.2.0.zip".into(),
            ..zip
        };
        assert!(checked(elsewhere).is_err());
    }

    #[test]
    fn a_feed_older_nimbras_read_still_reads_with_the_zip_in_it() {
        // The fields an older Nimbra knows, and nothing it fails on: serde skips the rest.
        #[derive(serde::Deserialize)]
        #[allow(dead_code)]
        struct Before {
            version: String,
            url: String,
            sha256: String,
            notes: String,
            #[serde(default)]
            signature: String,
        }
        let before: Before = serde_json::from_str(&windows_feed(true)).unwrap();
        assert_eq!(before.version, "0.2.0");
        assert!(before.url.ends_with("/Nimbra-Setup-0.2.0.exe"));
    }

    const SHA: &str = "d0d8030a50fa031a48be09b83a7d431be96e9d6581c54e85a04cc4da604fc81a";

    /// A folder of its own for a test, empty.
    #[cfg(target_os = "macos")]
    fn work(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nimbra-update-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An app at `path` whose Info.plist says `version`.
    #[cfg(target_os = "macos")]
    fn app(path: &Path, version: &str) {
        std::fs::create_dir_all(path.join("Contents")).unwrap();
        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleShortVersionString</key><string>{version}</string></dict></plist>
"#
        );
        std::fs::write(path.join("Contents/Info.plist"), plist).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_update_cut_short_before_its_checks_is_never_ready() {
        let work = work("cut-short");
        // Copied, or half copied, when the app quit: its checks never ran.
        app(&work.join("Nimbra.app.partial"), "999.0.0");
        assert_eq!(staged_in(&work), None);
        // Checked: now it is the one ready.
        promote(&work.join("Nimbra.app.partial"), &work.join("Nimbra.app")).unwrap();
        assert_eq!(staged_in(&work).as_deref(), Some("999.0.0"));
        assert!(!work.join("Nimbra.app.partial").exists());
        let _ = std::fs::remove_dir_all(&work);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_checked_update_takes_the_place_of_one_ready_before() {
        let work = work("replaced");
        app(&work.join("Nimbra.app"), "998.0.0");
        app(&work.join("Nimbra.app.partial"), "999.0.0");
        promote(&work.join("Nimbra.app.partial"), &work.join("Nimbra.app")).unwrap();
        assert_eq!(staged_in(&work).as_deref(), Some("999.0.0"));
        let _ = std::fs::remove_dir_all(&work);
    }

    #[test]
    fn progress_is_a_fraction_once_the_size_is_known() {
        let at = |done, total| Progress {
            version: "0.1.4".into(),
            stage: Stage::Downloading { done, total },
        };
        assert_eq!(at(0, None).fraction(), None);
        assert_eq!(at(5, Some(0)).fraction(), None);
        assert_eq!(at(25, Some(100)).fraction(), Some(0.25));
        assert_eq!(at(120, Some(100)).fraction(), Some(1.));
        let verifying = Progress {
            version: "0.1.4".into(),
            stage: Stage::Verifying,
        };
        assert_eq!(verifying.fraction(), Some(1.));
    }

    #[test]
    fn release_notes_open_only_on_the_first_run_after_an_update() {
        // Updated from a version that kept the last one that ran.
        assert!(first_run_after_update("0.1.3", "0.1.4", true));
        // The same version again, or an older one put back: no.
        assert!(!first_run_after_update("0.1.4", "0.1.4", true));
        assert!(!first_run_after_update("0.1.5", "0.1.4", true));
        // Nothing kept yet: an update for someone signed in, a new install otherwise.
        assert!(first_run_after_update("", "0.1.4", true));
        assert!(!first_run_after_update("", "0.1.4", false));
        assert_eq!(
            release_notes("0.1.3"),
            "https://nimbra.me/release-notes/0.1.3"
        );
        assert_eq!(
            release_notes("v0.1.3"),
            "https://nimbra.me/release-notes/0.1.3"
        );
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(newer("0.1.10", "0.1.9"));
        assert!(newer("1.0.0", "0.9.9"));
        assert!(!newer("0.1.0", "0.1.0"));
        assert!(!newer("0.1.0", "0.2.0"));
        assert!(!newer("0.1", "0.0.1"));
        assert!(!newer("x.y.z", "0.0.1"));
    }

    #[test]
    fn only_nimbras_own_releases_are_fetched() {
        let good = format!("{DOWNLOADS}v0.1.1/Nimbra-0.1.1.dmg");
        assert!(checked(manifest("0.1.1", &good, SHA)).is_ok());
        let legacy = format!("{LEGACY_DOWNLOADS}v0.1.1/Nimbra-0.1.1.dmg");
        assert!(checked(manifest("0.1.1", &legacy, SHA)).is_ok());
        for url in [
            "https://example.com/Nimbra.dmg",
            "http://github.com/nimbra-mail/desktop/releases/download/v0.1.1/Nimbra.dmg",
            "http://github.com/luangjokaj/nimbra/releases/download/v0.1.1/Nimbra.dmg",
            "https://github.com/nimbra-mail/desktop-x/releases/download/v0.1.1/Nimbra.dmg",
            "https://github.com/someone/nimbra/releases/download/v0.1.1/Nimbra.dmg",
            "https://github.com/nimbra-mail/desktop/releases/download/../../x/Nimbra.dmg",
        ] {
            assert!(checked(manifest("0.1.1", url, SHA)).is_err(), "{url}");
        }
        assert!(checked(manifest("0.1.1-beta", &good, SHA)).is_err());
        assert!(checked(manifest("0.1.1", &good, "abc")).is_err());
    }

    /// Serves `body` once over plain HTTP on this machine, at the address returned.
    fn served(body: Vec<u8>) -> String {
        use std::io::{BufRead as _, BufReader, Write as _};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream);
            // The request's head, up to its blank line.
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let mut stream = reader.into_inner();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        });
        format!("http://{address}/Nimbra.dmg")
    }

    fn sha_of(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    /// `download` with the app's own agent, of `body` served here, against `sha`; and what
    /// it said last.
    fn downloaded(body: Vec<u8>, sha: &str) -> (Result<Vec<u8>>, Option<Progress>) {
        let agent = crate::http::agent(crate::http::settings().build());
        let reporter = Reporter::default();
        let got = download(&agent, &manifest("0.1.1", &served(body), sha), &reporter);
        let last = reporter.lock().unwrap().clone();
        (got, last)
    }

    #[test]
    fn a_download_is_kept_when_its_checksum_matches() {
        let body = b"the disk image".to_vec();
        // The manifest's checksum in capitals is the same checksum.
        let (got, last) = downloaded(body.clone(), &sha_of(&body).to_ascii_uppercase());
        assert_eq!(got.unwrap(), body);
        assert!(matches!(last.map(|p| p.stage), Some(Stage::Verifying)));
    }

    #[test]
    fn a_download_whose_checksum_differs_is_refused() {
        let (got, _) = downloaded(b"the disk image".to_vec(), &sha_of(b"another one"));
        let error = got.unwrap_err().to_string();
        assert_eq!(error, t!("system-update-error-damaged").to_string());
    }

    #[test]
    fn a_download_bigger_than_nimbra_can_be_is_refused() {
        // Its checksum matches: the size alone refuses it.
        let body = vec![7u8; MAX_DOWNLOAD as usize + 1];
        let (got, _) = downloaded(body.clone(), &sha_of(&body));
        let error = got.unwrap_err().to_string();
        assert_eq!(error, t!("system-update-error-too-large").to_string());
    }

    /// Nimbra's real update key against real releases (0.1.79's `latest-windows.json`,
    /// `latest-tarball-x86_64.json` and `latest-appimage-x86_64.json`): each signature passes
    /// for its own text, and fails with one byte of it flipped or for another version, so a
    /// verifier that takes every signature, or none of Nimbra's, can never ship.
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    #[test]
    fn nimbras_released_signatures_pass_with_its_key_and_altered_ones_do_not() {
        use base64::Engine as _;
        let b64 = base64::engine::general_purpose::STANDARD;
        let releases = [
            (
                "nimbra-windows-update\n",
                "9bc64ff7e75dbc4ed389ae9a23a05573b365501b3e12b1a0e3c319615503091d",
                concat!(
                    "XNG/lpr6WA2060nUroimHkMTNGMgZmtFUj1m5kNw52m8B8",
                    "9lXigtIpJDzP8N0nh54fZuaZ/K+D9+B0Pyn40gAA=="
                ),
            ),
            (
                "nimbra-linux-update\nmachine=x86_64\n",
                "67368ae2c9dbd4fadde831c0a54edc894f22e37b2e78cecf4108a5170530c4b4",
                concat!(
                    "7skYoJyO94F820BqAjQq91RhZ1mIz3WKkYo+5KfcjSE7kf",
                    "BA1WSrWFp2TCnShyYHPp1Pm+GYagybM1GQ0ESTBQ=="
                ),
            ),
            (
                "nimbra-linux-update\nkind=appimage\nmachine=x86_64\n",
                "a28ccb2cb85aaa59f29c3d7d50012e04077dc12b32b30c0453d3d1a461613447",
                concat!(
                    "YAifXlr+RInWzS2f+MSCkoW98IahX+MCx689IaVAg7ej9B",
                    "fT4uLXXp1Kagr6lE9dD4fVagoxTJEOdXjoOSQrAA=="
                ),
            ),
        ];
        for (header, sha, signature) in releases {
            let text = |version: &str| format!("{header}version={version}\nsha256={sha}\n");
            assert!(signed_with(&UPDATE_KEY, &text("0.1.79"), signature));
            assert!(!signed_with(&UPDATE_KEY, &text("0.1.80"), signature));
            let mut flipped = b64.decode(signature).unwrap();
            flipped[0] ^= 1;
            let flipped = b64.encode(flipped);
            assert!(!signed_with(&UPDATE_KEY, &text("0.1.79"), &flipped));
        }
    }
}

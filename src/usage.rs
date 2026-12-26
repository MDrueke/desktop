//! Anonymous usage counts: how many computers open Nimbra each day, on which system, and how
//! often it is opened.
//!
//! Each launch sends one event to PostHog (EU) with the app's version, the system and its
//! major version (`os`: `macos`, `windows` or `linux`; `os_version`: `26`, `11`, or on Linux
//! the distribution and its version, `ubuntu 26.04`), and whether this is
//! the first launch on this computer today. Nothing else: no ID that lasts beyond
//! the one event, no address, nothing about accounts or mail. The event's `distinct_id` is
//! random every time and PostHog keeps no person profile for it, so two launches cannot be
//! linked. Daily users are the launches marked `first_today`; opens are all of them.
//!
//! Only builds made with `NIMBRA_POSTHOG_KEY` set send anything (the release builds; see
//! `scripts/bundle-macos.sh`), and never debug builds, test runs or when the switch in
//! Settings › Privacy is off.

use std::path::PathBuf;
use std::time::Duration;

/// PostHog's capture endpoint for the EU region.
const ENDPOINT: &str = "https://eu.i.posthog.com/i/v0/e/";

/// The project's write-only key, given at build time.
const KEY: Option<&str> = option_env!("NIMBRA_POSTHOG_KEY");

/// Counts this launch, off the main thread. Does nothing when counting is off or not built in.
pub fn opened(enabled: bool) {
    let Some(key) = KEY.map(str::trim).filter(|k| k.starts_with("phc_")) else {
        return;
    };
    if !enabled || cfg!(debug_assertions) || test_run() {
        return;
    }
    let key = key.to_string();
    std::thread::spawn(move || {
        let first_today = first_today();
        let Ok(distinct_id) = crate::mail::random_hex(16) else {
            return;
        };
        let event = event(&key, &distinct_id, first_today, OS, &system_version());
        // Best effort: offline or refused, the launch is simply not counted.
        let agent = crate::http::agent(
            crate::http::settings()
                .timeout_global(Some(Duration::from_secs(5)))
                .build(),
        );
        let _ = agent.post(ENDPOINT).send_json(event);
    });
}

/// The event sent, and all of it. `macos_version` stays on Mac events, as before `os` was
/// added, so older charts keep working.
fn event(
    key: &str,
    distinct_id: &str,
    first_today: bool,
    os: &str,
    os_version: &str,
) -> serde_json::Value {
    let mut event = serde_json::json!({
        "api_key": key,
        "event": "app_opened",
        "distinct_id": distinct_id,
        "properties": {
            "$process_person_profile": false,
            "$geoip_disable": true,
            "first_today": first_today,
            "app_version": env!("CARGO_PKG_VERSION"),
            "os": os,
            "os_version": os_version,
        },
    });
    if os == "macos" {
        event["properties"]["macos_version"] = os_version.into();
    }
    event
}

/// A run made for testing or screenshots, which should not count.
fn test_run() -> bool {
    ["NIMBRA_DEMO", "NIMBRA_SCREEN"]
        .iter()
        .any(|name| std::env::var_os(name).is_some())
}

/// Where the day of the last launch is kept: a date, nothing else.
fn last_opened_path() -> Option<PathBuf> {
    crate::folders::data_file("last-opened")
}

/// Whether this is the first launch today on this computer, noting today as seen.
fn first_today() -> bool {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let Some(path) = last_opened_path() else {
        return false;
    };
    let before = std::fs::read_to_string(&path).unwrap_or_default();
    if before.trim() == today {
        return false;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, &today);
    true
}

/// The system, as the events name it.
#[cfg(target_os = "macos")]
pub const OS: &str = "macos";
#[cfg(target_os = "windows")]
pub const OS: &str = "windows";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const OS: &str = "linux";

/// The system as people name it, for reports: "macOS", "Windows".
pub fn system_name() -> &'static str {
    match OS {
        "macos" => "macOS",
        "windows" => "Windows",
        _ => "Linux",
    }
}

/// The system's version (`read_system_version`), read once a run: it does not change
/// while the app runs, and Settings › Diagnostics asks for it as it draws.
pub fn system_version() -> String {
    static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    VERSION.get_or_init(read_system_version).clone()
}

/// The system's major version ("26" on a Mac, "11" or "10" on Windows), or empty when it
/// cannot be read.
#[cfg(target_os = "macos")]
fn read_system_version() -> String {
    let mut text = [0u8; 32];
    let mut size = text.len();
    // SAFETY: a NUL-terminated name, and a buffer with its size.
    let read = unsafe {
        libc::sysctlbyname(
            c"kern.osproductversion".as_ptr(),
            text.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if read != 0 {
        return String::new();
    }
    std::ffi::CStr::from_bytes_until_nul(&text)
        .ok()
        .and_then(|version| version.to_str().ok())
        .and_then(|version| version.split('.').next())
        .unwrap_or_default()
        .to_string()
}

/// Windows 11 still calls itself 10.0; its builds start at 22000.
#[cfg(target_os = "windows")]
fn read_system_version() -> String {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::w;

    let mut text = [0u16; 32];
    let mut size = std::mem::size_of_val(&text) as u32;
    // SAFETY: the buffer and its size in bytes are passed together.
    let read = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if read.is_err() {
        return String::new();
    }
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    windows_major(&String::from_utf16_lossy(&text[..end]))
}

/// The distribution and its version ("ubuntu 26.04", "fedora 43"), from os-release.
#[cfg(target_os = "linux")]
fn read_system_version() -> String {
    ["/etc/os-release", "/usr/lib/os-release"]
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .map(|text| distribution(&text))
        .unwrap_or_default()
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn read_system_version() -> String {
    String::new()
}

/// "ubuntu 26.04" from an os-release file: its `ID` and `VERSION_ID`, kept short and plain.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn distribution(os_release: &str) -> String {
    let field = |name: &str| {
        os_release
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
            .map(|value| {
                value
                    .trim()
                    .trim_matches(['"', '\''])
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
                    .take(24)
                    .collect::<String>()
                    .to_ascii_lowercase()
            })
            .unwrap_or_default()
    };
    let (id, version) = (field("ID"), field("VERSION_ID"));
    match (id.is_empty(), version.is_empty()) {
        (true, _) => String::new(),
        (false, true) => id,
        (false, false) => format!("{id} {version}"),
    }
}

/// "11" or "10" from a Windows build number.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn windows_major(build: &str) -> String {
    match build.trim().parse::<u32>() {
        Ok(build) if build >= 22000 => "11".into(),
        Ok(_) => "10".into(),
        Err(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_event_carries_nothing_but_the_counts() {
        let keys = |event: &serde_json::Value| {
            let mut keys: Vec<String> = event["properties"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect();
            keys.sort_unstable();
            keys
        };
        let mac = event("phc_test", "abc", true, "macos", "26");
        assert_eq!(
            keys(&mac),
            [
                "$geoip_disable",
                "$process_person_profile",
                "app_version",
                "first_today",
                "macos_version",
                "os",
                "os_version"
            ]
        );
        assert_eq!(mac["properties"]["os"], "macos");
        assert_eq!(mac["properties"]["macos_version"], "26");
        assert_eq!(mac["properties"]["$process_person_profile"], false);
        assert_eq!(mac["event"], "app_opened");
        let pc = event("phc_test", "abc", true, "windows", "11");
        assert_eq!(
            keys(&pc),
            [
                "$geoip_disable",
                "$process_person_profile",
                "app_version",
                "first_today",
                "os",
                "os_version"
            ]
        );
        assert_eq!(pc["properties"]["os_version"], "11");
    }

    /// The kernel's version of the system is the one the Mac gives people.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_macs_version_is_the_one_sw_vers_says() {
        let out = std::process::Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()
            .unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            read_system_version(),
            said.trim().split('.').next().unwrap()
        );
    }

    #[test]
    fn a_linux_system_is_its_distribution_and_version() {
        let ubuntu = "NAME=\"Ubuntu\"\nVERSION_ID=\"26.04\"\nID=ubuntu\nID_LIKE=debian\n";
        assert_eq!(distribution(ubuntu), "ubuntu 26.04");
        assert_eq!(distribution("ID=arch\nBUILD_ID=rolling\n"), "arch");
        assert_eq!(distribution("ID='Fedora'\nVERSION_ID=43\n"), "fedora 43");
        assert_eq!(distribution("ID=\"x y<z>\"\n"), "xyz");
        assert_eq!(distribution(""), "");
    }

    #[test]
    fn windows_11_is_told_from_10_by_its_build() {
        assert_eq!(windows_major("26100"), "11");
        assert_eq!(windows_major("22000"), "11");
        assert_eq!(windows_major("19045"), "10");
        assert_eq!(windows_major("?"), "");
    }
}

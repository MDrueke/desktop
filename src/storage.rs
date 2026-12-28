//! How much room Nimbra's mail takes on this device, for Settings: each account's size on
//! disk and what its mail database keeps, and the size and free space of the drive the
//! mail is on. Measured off the main thread (`measure`), and drawn as a bar of shares
//! (`Shares`).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use nimbra_core::mailstore::{KeptMail, MailStore};

use crate::store::Store;

/// The drive the mail is on: its size and the room left for new files, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Drive {
    pub total: u64,
    pub free: u64,
}

/// One account's mail on this device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountUse {
    /// Its records and its mail database, in bytes.
    pub bytes: u64,
    /// What its database keeps, when the database is open.
    pub kept: Option<KeptMail>,
}

/// Every account's mail on this device, and its drive.
#[derive(Debug, Clone, Default)]
pub struct Usage {
    pub accounts: HashMap<String, AccountUse>,
    pub drive: Option<Drive>,
}

impl Usage {
    /// Every account's bytes together.
    pub fn bytes(&self) -> u64 {
        self.accounts.values().map(|a| a.bytes).sum()
    }

    /// Every account's kept messages together, as far as their databases are open.
    pub fn messages(&self) -> u64 {
        self.accounts
            .values()
            .filter_map(|a| a.kept)
            .map(|k| k.messages)
            .sum()
    }

    pub fn of(&self, account: &str) -> Option<&AccountUse> {
        self.accounts.get(account)
    }
}

/// An account to measure: its id, its record store and its mail database, either of which
/// may not be open.
pub type AccountFiles = (String, Option<Arc<Store>>, Option<Arc<MailStore>>);

/// How long a measure waits for a clear handed over just before it to reach the disk.
const SETTLE: Duration = Duration::from_secs(10);

/// Measures each account and the drive the mail is on. Waits first for the writes handed over
/// before it, so a clear just made shows as freed. Blocking (disk), in the background.
pub fn measure(accounts: Vec<AccountFiles>) -> Usage {
    let deadline = Instant::now() + SETTLE;
    // One writer saves every record store: waiting for it once covers them all.
    nimbra_core::store::flush(deadline);
    let mut usage = Usage::default();
    for (id, store, db) in accounts {
        if let Some(db) = &db {
            db.flush(deadline);
        }
        let bytes = store.as_deref().map_or(0, Store::size_on_disk);
        let kept = db.and_then(|db| db.kept().ok());
        // What a file weighs hangs on when SQLite last tidied it: always the same in the user
        // flows' pictures.
        #[cfg(test)]
        let bytes = if crate::app::flow_tests::playing() {
            48_000_000
        } else {
            bytes
        };
        usage.accounts.insert(id, AccountUse { bytes, kept });
    }
    // Asking the Mac what it can make room for takes a while: a test has a drive of its own.
    usage.drive = if cfg!(test) {
        Some(Drive {
            total: 500_000_000_000,
            free: 120_000_000_000,
        })
    } else {
        crate::folders::data().and_then(|dir| drive(&dir))
    };
    usage
}

/// The size and free space of the drive `path` is on. On a Mac the free space counts what
/// macOS can make room for (old caches, files kept in iCloud), as Finder and System
/// Settings › Storage do.
pub fn drive(path: &Path) -> Option<Drive> {
    let path = existing(path)?;
    let drive = system_drive(path)?;
    (drive.total > 0).then_some(Drive {
        total: drive.total,
        free: drive.free.min(drive.total),
    })
}

/// `path`, or the nearest folder above it that exists (the data folder before the first
/// account is added).
fn existing(path: &Path) -> Option<&Path> {
    path.ancestors().find(|p| p.exists())
}

#[cfg(target_os = "macos")]
fn system_drive(path: &Path) -> Option<Drive> {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_foundation::{
        NSNumber, NSString, NSURL, NSURLResourceKey,
        NSURLVolumeAvailableCapacityForImportantUsageKey, NSURLVolumeTotalCapacityKey,
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?));
    let number = |key: &NSURLResourceKey| -> Option<u64> {
        let mut value: Option<Retained<AnyObject>> = None;
        // SAFETY: both keys' values are NSNumbers, checked by the downcast below.
        unsafe { url.getResourceValue_forKey_error(&mut value, key) }.ok()?;
        let number = value?.downcast::<NSNumber>().ok()?;
        u64::try_from(number.longLongValue()).ok()
    };
    // SAFETY: Foundation's constant keys, valid for the life of the process.
    let (total_key, free_key) = unsafe {
        (
            NSURLVolumeTotalCapacityKey,
            NSURLVolumeAvailableCapacityForImportantUsageKey,
        )
    };
    let total = number(total_key)?;
    let free = number(free_key).or_else(|| statvfs_free(path))?;
    Some(Drive { total, free })
}

#[cfg(target_os = "macos")]
fn statvfs_free(path: &Path) -> Option<u64> {
    statvfs(path).map(|drive| drive.free)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn system_drive(path: &Path) -> Option<Drive> {
    statvfs(path)
}

// Its fields are 32 bits on some systems and 64 on others: widened on every one.
#[cfg(unix)]
#[allow(clippy::useless_conversion)]
fn statvfs(path: &Path) -> Option<Drive> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: a NUL-terminated path and a buffer the size statvfs writes.
    if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: statvfs filled it in, as it returned 0.
    let stats = unsafe { stats.assume_init() };
    let block = u64::from(stats.f_frsize);
    Some(Drive {
        total: u64::from(stats.f_blocks).saturating_mul(block),
        free: u64::from(stats.f_bavail).saturating_mul(block),
    })
}

#[cfg(target_os = "windows")]
fn system_drive(path: &Path) -> Option<Drive> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::PCWSTR;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: a NUL-terminated wide path, and two u64s for the answers.
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(wide.as_ptr()),
            Some(&mut free),
            Some(&mut total),
            None,
        )
    }
    .ok()?;
    Some(Drive { total, free })
}

/// How many of a unit make the next one: as the system's own file manager counts them, so a
/// file or a disk is as large here as there. Windows' counts by 1024, macOS' and Linux
/// desktops' by 1000.
const STEP: u64 = if cfg!(target_os = "windows") {
    1024
} else {
    1000
};

/// "1.8 TB", "820 MB", "4.2 MB", "340 KB": the size of a file, a download or a disk.
pub fn size(bytes: u64) -> String {
    const KB: u64 = STEP;
    const MB: u64 = KB * STEP;
    const GB: u64 = MB * STEP;
    const TB: u64 = GB * STEP;
    let tenths = |unit: u64| crate::i18n::tenths(bytes as f64 / unit as f64);
    match bytes {
        b if b < KB => t!("reading-size-bytes", size = b).to_string(),
        b if b < MB => t!("reading-size-kb", size = b / KB).to_string(),
        b if b < 100 * MB => t!("reading-size-mb", size = tenths(MB)).to_string(),
        b if b < GB => t!("reading-size-mb", size = b / MB).to_string(),
        b if b < TB => t!("reading-size-gb", size = tenths(GB)).to_string(),
        _ => t!("reading-size-tb", size = tenths(TB)).to_string(),
    }
}

/// The bar's shares of the drive, each from 0 to 1: the account shown (none on the
/// Privacy page, where `this` is every account's mail), the other accounts, other apps
/// and files, and free space. Mail that would not show at the bar's width gets `MIN` of
/// it, taken from the other apps' share.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shares {
    pub this: f32,
    pub others: f32,
    pub other_apps: f32,
    pub free: f32,
}

impl Shares {
    /// The least share of the bar a non-empty piece of mail takes, to stay visible.
    pub const MIN: f32 = 0.008;

    pub fn of(this: u64, others: u64, drive: Drive) -> Shares {
        let total = drive.total.max(1) as f32;
        let share = |bytes: u64| {
            if bytes == 0 {
                0.
            } else {
                (bytes as f32 / total).max(Self::MIN)
            }
        };
        let (this, others) = (share(this), share(others));
        let free = (drive.free as f32 / total).clamp(0., 1.);
        let other_apps = (1. - free - this - others).max(0.);
        Shares {
            this,
            others,
            other_apps,
            free: (1. - this - others - other_apps).max(0.),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = STEP * STEP * STEP;

    #[test]
    fn sizes_take_the_unit_that_reads_best() {
        assert_eq!(size(512), "512 B");
        assert_eq!(size(340 * STEP), "340 KB");
        assert_eq!(size(STEP * STEP * 42 / 10), "4.2 MB");
        assert_eq!(size(820 * STEP * STEP), "820 MB");
        assert_eq!(size(GB * 48 / 10), "4.8 GB");
        assert_eq!(size(GB * STEP * 18 / 10), "1.8 TB");
        // A disk sold as 500 GB is one, but on Windows, whose Explorer says so too.
        let sold = if cfg!(target_os = "windows") {
            "465.7 GB"
        } else {
            "500.0 GB"
        };
        assert_eq!(size(500_000_000_000), sold);
    }

    #[test]
    fn shares_fill_the_bar_and_mail_stays_visible() {
        let drive = Drive {
            total: 494 * GB,
            free: 177 * GB,
        };
        let shares = Shares::of(GB, 3 * GB, drive);
        let sum = shares.this + shares.others + shares.other_apps + shares.free;
        assert!((sum - 1.).abs() < 1e-4, "{shares:?}");
        assert_eq!(shares.this, Shares::MIN);
        assert!(shares.others >= Shares::MIN);
        assert!((shares.free - 177. / 494.).abs() < 1e-4);
    }

    #[test]
    fn no_mail_takes_no_share() {
        let drive = Drive {
            total: 100 * GB,
            free: 40 * GB,
        };
        let shares = Shares::of(0, 0, drive);
        assert_eq!((shares.this, shares.others), (0., 0.));
        assert!((shares.other_apps - 0.6).abs() < 1e-4);
    }

    #[test]
    fn a_full_drive_leaves_no_free_share() {
        let drive = Drive {
            total: 10 * GB,
            free: 0,
        };
        let shares = Shares::of(9 * GB, GB, drive);
        assert!(shares.free.abs() < 1e-6, "{shares:?}");
        assert!(shares.other_apps.abs() < 1e-6, "{shares:?}");
    }

    #[test]
    fn the_drive_is_found_from_a_folder_not_made_yet() {
        let missing = std::env::temp_dir().join("nimbra-no-such-folder/inside");
        let drive = drive(&missing).expect("the temporary folder's drive");
        assert!(drive.total > 0 && drive.free <= drive.total);
    }

    #[test]
    fn measure_adds_up_each_accounts_store_and_database() {
        let store = Arc::new(Store::temp());
        store.save("view-0", &"x".repeat(20_000)).unwrap();
        let db = MailStore::temp();
        let usage = measure(vec![
            ("a".into(), Some(store.clone()), Some(db.clone())),
            ("b".into(), None, None),
        ]);
        let a = usage.of("a").unwrap();
        assert!(a.bytes >= 20_000);
        assert_eq!(a.kept, Some(KeptMail::default()));
        assert_eq!(usage.of("b"), Some(&AccountUse::default()));
        assert_eq!(usage.bytes(), a.bytes);
        db.close();
    }
}

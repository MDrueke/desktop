//! Memory the app has freed, handed back to the system. The allocator keeps freed pages
//! for the next allocation, and Activity Monitor counts them as the app's own until the
//! system runs short and asks for them: after a burst (an email's picture decoded, a large
//! mailbox listed) Nimbra would look as large as it was at its busiest. Measured on a Mac:
//! 269 MB down to 117 MB after reading a few emails.

#[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
mod settling {
    use std::sync::{Condvar, Mutex, PoisonError};
    use std::time::{Duration, Instant};

    /// How long things stay quiet after the last `settle` before the memory is handed
    /// back: a burst (pictures decoded one after another, a mailbox listed) is let finish.
    const QUIET: Duration = Duration::from_secs(2);
    /// Nothing is handed back sooner after the app starts: launching is left alone.
    const LAUNCHING: Duration = Duration::from_secs(5);

    /// When `settle` was last asked, while a give-back is due.
    static ASKED: Mutex<Option<Instant>> = Mutex::new(None);
    static WAKE: Condvar = Condvar::new();

    pub fn settle() {
        *ASKED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        WAKE.notify_one();
    }

    /// The thread: asleep until asked (no timer, so an idle app is never woken), then
    /// once things have been quiet for `QUIET`, and not while launching, hands back.
    pub fn run() {
        let started = Instant::now();
        let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let Some(at) = *asked else {
                asked = WAKE.wait(asked).unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            let due = (at + QUIET).max(started + LAUNCHING);
            let now = Instant::now();
            if now < due {
                asked = WAKE
                    .wait_timeout(asked, due - now)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
                continue;
            }
            *asked = None;
            drop(asked);
            super::give_back();
            asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Shapes glibc's heap so that freed memory can go back at all: `malloc_trim` returns only
/// whole free pages, and the holes that short large blocks leave inside the heap stay.
/// - Blocks of 512 KiB and up (an email's HTML, a decoded picture) get a mapping of their
///   own, which goes back to the system when freed. glibc otherwise raises this threshold
///   to 32 MiB after the first large free, and puts such blocks in the heap from then on.
/// - Two heaps (arenas) for every thread, not up to eight per core, each keeping the holes
///   of its own thread's blocks. One heap would make threads that allocate together wait on
///   each other's lock.
///
/// WebKit's processes get the same two limits from the environment they inherit: one draws
/// every email read, and kept most of what each email drawn on the GPU had freed. A limit
/// the user set stays. Those set here are named in `NIMBRA_APPIMAGE_ENV`, so the programs
/// Nimbra opens don't get them (`gpui::restore_host_environment`).
///
/// Call it first in `main`, before other threads allocate.
pub fn shape_heap() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: mallopt only sets glibc's own parameters, under its own lock; the environment
    // is changed before any other thread exists.
    unsafe {
        if libc::mallopt(libc::M_MMAP_THRESHOLD, 512 * 1024) == 0 {
            eprintln!("nimbra: the heap's mmap threshold could not be set");
        }
        if libc::mallopt(libc::M_ARENA_MAX, 2) == 0 {
            eprintln!("nimbra: the heap's arena count could not be set");
        }
        for (name, limit) in [
            ("MALLOC_MMAP_THRESHOLD_", "524288"),
            ("MALLOC_ARENA_MAX", "2"),
        ] {
            // The same value came from the Nimbra that opened this one (after an update).
            if std::env::var_os(name).is_none_or(|set| set == limit) {
                std::env::set_var(name, limit);
                let own = std::env::var("NIMBRA_APPIMAGE_ENV").unwrap_or_default();
                std::env::set_var("NIMBRA_APPIMAGE_ENV", format!("{own} {name}"));
            }
        }
    }
}

/// Starts the thread that hands freed memory back after activity (`settle`).
pub fn install() {
    #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
    let _ = std::thread::Builder::new()
        .name("nimbra-memory".into())
        .spawn(settling::run);
}

#[cfg(test)]
thread_local! {
    /// How often this thread called `settle`, for the tests: each has a thread of its own.
    pub static ASKED_HERE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Memory was let go (an email's picture decoded, a conversation closed, a mailbox listed,
/// an account's mail downloaded, the app sent to the background): it is handed back once
/// things are quiet. Cheap: call it as often as it happens.
pub fn settle() {
    #[cfg(test)]
    ASKED_HERE.set(ASKED_HERE.get() + 1);
    #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
    settling::settle();
}

/// Hands back what the allocator holds freed, now.
#[cfg(target_os = "macos")]
fn give_back() {
    unsafe extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
    }
    // SAFETY: a null zone asks every malloc zone; a goal of 0 frees all it can. The call
    // takes the zones' own locks, so it is safe while other threads allocate.
    unsafe {
        malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
    }
}

/// Hands back what the allocator holds freed, now.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn give_back() {
    // SAFETY: glibc's malloc_trim takes the arenas' locks; 0 keeps no padding at the top.
    unsafe {
        libc::malloc_trim(0);
    }
}

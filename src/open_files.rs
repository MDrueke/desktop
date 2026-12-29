//! How many files Nimbra may have open at once, connections included. macOS gives an app
//! started from the Dock 256, which some thirty accounts go over (about five store files each,
//! and two descriptors per IMAP connection): checks and saves then fail until it is restarted.

/// macOS's own `OPEN_MAX`, the most every version takes. A limit still, so a leak would show.
const WANTED: libc::rlim_t = 10_240;

/// Raises the limit for this process. Before the engine opens anything.
#[cfg(target_os = "macos")]
pub fn raise_limit() {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid rlimit for the call to fill.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        let error = std::io::Error::last_os_error();
        eprintln!("nimbra: could not read the open files limit: {error}");
        return;
    }
    let Some(raised) = raised(limit.rlim_cur, limit.rlim_max) else {
        return;
    };
    limit.rlim_cur = raised;
    // SAFETY: `limit` is a valid rlimit, only read by the call.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
        let error = std::io::Error::last_os_error();
        eprintln!("nimbra: could not raise the open files limit to {raised}: {error}");
    }
}

/// The soft limit to set, never over the hard one; `None` when it is high enough already.
fn raised(soft: libc::rlim_t, hard: libc::rlim_t) -> Option<libc::rlim_t> {
    let wanted = WANTED.min(hard);
    (soft < wanted).then_some(wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_raised_but_never_lowered_or_over_the_hard_one() {
        assert_eq!(raised(256, libc::RLIM_INFINITY), Some(WANTED));
        assert_eq!(raised(256, 4096), Some(4096));
        assert_eq!(raised(4096, 4096), None);
        assert_eq!(raised(WANTED, libc::RLIM_INFINITY), None);
        assert_eq!(raised(libc::RLIM_INFINITY, libc::RLIM_INFINITY), None);
    }
}

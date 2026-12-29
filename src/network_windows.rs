//! The network going away and coming back on Windows, as macOS and Linux say it
//! (`Event::NoNetwork`, `Event::Online`).

use crate::integration::{Event, post};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Networking::Connectivity::{
    NetworkConnectivityLevel, NetworkInformation, NetworkStatusChangedEventHandler,
};

/// Whether there was a network when last asked.
static THERE: AtomicBool = AtomicBool::new(true);

/// Follows the network for the life of the app. On a thread of its own: Windows is asked
/// through a service, which may take a moment.
pub fn watch() {
    std::thread::spawn(|| {
        let changed = NetworkStatusChangedEventHandler::new(|_| {
            look();
            Ok(())
        });
        if NetworkInformation::NetworkStatusChanged(&changed).is_ok() {
            look();
        }
    });
}

/// Windows says that something changed (also a connection's cost), not what.
fn look() {
    let Some(there) = network() else {
        return;
    };
    let was = THERE.swap(there, Ordering::Relaxed);
    if !there {
        post(Event::NoNetwork);
    } else if !was {
        post(Event::Online);
    }
}

/// Whether there is a network; `None` when Windows does not say.
fn network() -> Option<bool> {
    let level = NetworkInformation::GetInternetConnectionProfile()
        .and_then(|profile| profile.GetNetworkConnectivityLevel());
    match level {
        Ok(level) => Some(level != NetworkConnectivityLevel::None),
        // No profile and no error: nothing is connected.
        Err(error) if error.code().is_ok() => Some(false),
        Err(_) => None,
    }
}

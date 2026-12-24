//! Signature pictures drawn natively, over the core's cache (`nimbra_core::signature_images`):
//! the downloaded copies as GPUI images, and downloading the missing ones in the background.

use std::collections::HashMap;
use std::sync::Arc;

use nimbra_core::rich::ImageKind;
use nimbra_core::signature_images::{cached, fetch, wanted};

thread_local! {
    static DRAWN: std::cell::RefCell<HashMap<String, Arc<gpui::Image>>> = Default::default();
    /// Why the last download of an address failed, until it is asked for again.
    static FAILED: std::cell::RefCell<HashMap<String, Failure>> = Default::default();
}

/// Why a picture has no kept copy after it was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Its address leads to this computer or its local network, which is never asked.
    Private,
    /// Anything else: offline, not found, not a picture.
    Other,
}

/// Why one of `urls` can't be shown, if a download failed.
pub fn failure(urls: &[String]) -> Option<Failure> {
    FAILED.with_borrow(|failed| {
        urls.iter()
            .filter(|url| cached(url).is_none())
            .find_map(|url| failed.get(url).copied())
    })
}

/// Why `url` could not be downloaded (blocking: it may look its name up). Only to say so:
/// `fetch` has refused or tried it already, and nothing connects to what is found here.
fn why(url: &str) -> Failure {
    use std::net::{IpAddr, ToSocketAddrs as _};
    let Ok(url) = url::Url::parse(url) else {
        return Failure::Other;
    };
    let addresses: Vec<IpAddr> = match url.host() {
        Some(url::Host::Ipv4(ip)) => vec![ip.into()],
        Some(url::Host::Ipv6(ip)) => vec![ip.into()],
        Some(url::Host::Domain(host)) => (host, 443)
            .to_socket_addrs()
            .map(|found| found.map(|address| address.ip()).collect())
            .unwrap_or_default(),
        None => Vec::new(),
    };
    if addresses.into_iter().any(is_private) {
        Failure::Private
    } else {
        Failure::Other
    }
}

/// This computer, or a home, office or shared (VPN) network.
fn is_private(ip: std::net::IpAddr) -> bool {
    match ip.to_canonical() {
        std::net::IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || (a == 100 && (64..128).contains(&b))
        }
        std::net::IpAddr::V6(ip) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
    }
}

/// The kept copy, for drawing natively (Settings' Preview).
pub fn image(url: &str) -> Option<Arc<gpui::Image>> {
    if let Some(image) = DRAWN.with(|drawn| drawn.borrow().get(url).cloned()) {
        return Some(image);
    }
    let (kind, bytes) = cached(url)?;
    let format = match kind {
        ImageKind::Png => gpui::ImageFormat::Png,
        ImageKind::Jpeg => gpui::ImageFormat::Jpeg,
        ImageKind::Gif => gpui::ImageFormat::Gif,
        ImageKind::Webp => gpui::ImageFormat::Webp,
    };
    let image = Arc::new(gpui::Image::from_bytes(format, bytes.as_ref().clone()));
    DRAWN.with(|drawn| drawn.borrow_mut().insert(url.to_string(), image.clone()));
    Some(image)
}

/// Downloads the images of `urls` that are not kept yet, in the background, then calls
/// `done` (on the main thread) with whether at least one arrived; `failure` says why one
/// didn't. Nothing happens when they are all kept or were tried already.
pub fn ensure(
    urls: Vec<String>,
    cx: &mut gpui::App,
    done: impl FnOnce(bool, &mut gpui::App) + 'static,
) {
    let missing = wanted(&urls);
    if missing.is_empty() {
        return;
    }
    cx.spawn(async move |cx| {
        let asked = missing.len();
        let failed: Vec<(String, Failure)> = cx
            .background_executor()
            .spawn(async move {
                // Every one is tried, not just up to the first that arrives.
                missing
                    .into_iter()
                    .filter(|url| fetch(url).is_err())
                    .map(|url| {
                        let failure = why(&url);
                        (url, failure)
                    })
                    .collect()
            })
            .await;
        let arrived = failed.len() < asked;
        FAILED.with_borrow_mut(|known| known.extend(failed));
        cx.update(|cx| done(arrived, cx));
    })
    .detach();
}

/// Forgets the kept copies of `urls`, so the next `ensure` downloads them again (the
/// "Refresh images" button, after a logo changed).
pub fn forget(urls: &[String]) {
    nimbra_core::signature_images::forget(urls);
    for url in urls {
        DRAWN.with(|drawn| drawn.borrow_mut().remove(url));
        FAILED.with_borrow_mut(|failed| failed.remove(url));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_on_the_local_network_is_told_from_one_that_failed() {
        for private in [
            "https://localhost/logo.png",
            "https://127.0.0.1/logo.png",
            "https://10.20.30.40/logo.png",
            "https://192.168.1.2/logo.png",
            "https://100.64.0.1/logo.png",
            "https://[::1]/logo.png",
            "https://[fd00::1]/logo.png",
            "https://[::ffff:10.0.0.1]/logo.png",
        ] {
            assert_eq!(why(private), Failure::Private, "{private}");
        }
        for other in [
            "https://8.8.8.8/logo.png",
            "https://100.128.0.1/logo.png",
            "https://[2001:4860:4860::8888]/logo.png",
            "not an address",
        ] {
            assert_eq!(why(other), Failure::Other, "{other}");
        }
    }
}

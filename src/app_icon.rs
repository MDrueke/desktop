//! The app's icon in the Dock: the default (the bundle's own, from `assets/AppIcon.icon`)
//! or one of the alternates picked in Settings › Appearance. An alternate is the Dock icon
//! while Nimbra runs, and the Dock tile plug-in (macos/DockTile) keeps it there while it is
//! closed, and Finder shows it as the app's custom icon (as it shows one set in Get Info).
//! The choice is kept next to the window's frame and put back at launch.
//!
//! The alternates are designed in Figma (🎨 Brand · App icon › Alternate app icons). Each
//! is a picture from there, rendered through Icon Composer to a 512 px PNG with the Dock's
//! margin, `assets/app-icons/<key>.png`, by `scripts/app-icons.py`.

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};

/// An icon to choose: its key (kept in `app-icon.json`, and naming its message
/// `settings-app-icon-<key>`, its name in Settings) and its picture for the Dock (none for
/// the default, the bundle's own, which follows the system's icon style), which Settings
/// shows too (the default as its light and dark pictures side by side).
pub struct Choice {
    pub key: &'static str,
    png: Option<&'static [u8]>,
}

macro_rules! alternate {
    ($key:literal) => {
        Choice {
            key: $key,
            png: Some(include_bytes!(concat!(
                "../assets/app-icons/",
                $key,
                ".png"
            ))),
        }
    };
}

/// Every icon, the default first, in the order Settings shows them.
pub const CHOICES: [Choice; 17] = [
    Choice {
        key: DEFAULT,
        png: None,
    },
    Choice {
        key: "nimbra-light",
        png: Some(DEFAULT_LIGHT),
    },
    Choice {
        key: "nimbra-dark",
        png: Some(DEFAULT_DARK),
    },
    alternate!("daybreak"),
    alternate!("borealis"),
    alternate!("ember"),
    alternate!("tide"),
    alternate!("graphite"),
    alternate!("paper"),
    alternate!("full-moon"),
    alternate!("synthwave"),
    alternate!("sakura"),
    alternate!("spectrum"),
    alternate!("luxe"),
    alternate!("blue-moon"),
    alternate!("lunar-tide"),
    alternate!("starlight"),
];

pub const DEFAULT: &str = "nimbra";

/// The size Settings shows an icon at, in points.
pub const THUMB: f32 = 64.;

/// The default icon in each look, as the alternates are made (`scripts/app-icons.py`), and
/// named as the choices that keep to one (the Dock tile plug-in finds them by key).
const DEFAULT_LIGHT: &[u8] = include_bytes!("../assets/app-icons/nimbra-light.png");
const DEFAULT_DARK: &[u8] = include_bytes!("../assets/app-icons/nimbra-dark.png");

/// Thumbnails by icon and pixels.
type Thumbs = std::collections::HashMap<(&'static str, u32), Arc<gpui::Image>>;

/// Thumbnails made so far (`make_thumbnails`).
static THUMBS: LazyLock<Mutex<Thumbs>> = LazyLock::new(Default::default);

impl Choice {
    /// What Settings shows, `pixels` wide. `None` until `make_thumbnails` has made it.
    pub fn thumbnail(&self, pixels: u32) -> Option<Arc<gpui::Image>> {
        let thumbs = THUMBS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        thumbs.get(&self.thumb_key(pixels)).cloned()
    }

    fn thumb_key(&self, pixels: u32) -> (&'static str, u32) {
        (self.key, pixels.clamp(16, 512))
    }
}

/// Makes every icon's thumbnail `pixels` wide that isn't made yet, from its 512 px picture
/// at exactly the pixels it is drawn at: the GPU draws a picture shrunk or grown with jagged
/// or soft edges. Blocking (a few tens of milliseconds): call it off the main thread.
pub fn make_thumbnails(pixels: u32) {
    for choice in &CHOICES {
        let key = choice.thumb_key(pixels);
        let made = THUMBS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(&key);
        if made {
            continue;
        }
        let source = choice.png.unwrap_or(DEFAULT_LIGHT);
        let bytes = match choice.png {
            #[cfg(test)]
            Some(png) => {
                let from: &[&[u8]] = &[b"icon", &key.1.to_le_bytes(), png];
                crate::app::flow_tests::flow_text::kept(from, || shrunk(png, key.1))
            }
            #[cfg(not(test))]
            Some(png) => shrunk(png, key.1),
            None => automatic(key.1),
        };
        let image = Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            bytes.unwrap_or_else(|| source.to_vec()),
        ));
        THUMBS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(key, image);
    }
}

/// The default's tile, `pixels` wide: the light icon's left half beside the dark icon's right
/// half, as it follows the system's icon style.
fn automatic(pixels: u32) -> Option<Vec<u8>> {
    let read = |png| image::load_from_memory_with_format(png, image::ImageFormat::Png).ok();
    let size = |picture: image::DynamicImage| {
        picture
            .resize_exact(pixels, pixels, image::imageops::FilterType::Lanczos3)
            .to_rgba8()
    };
    let mut tile = size(read(DEFAULT_LIGHT)?);
    let dark = size(read(DEFAULT_DARK)?);
    for (x, y, pixel) in tile.enumerate_pixels_mut() {
        if x >= pixels / 2 {
            *pixel = *dark.get_pixel(x, y);
        }
    }
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(tile)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

/// `png` as a PNG `pixels` wide, smoothed (Lanczos), or `None` if it can't be read.
fn shrunk(png: &[u8], pixels: u32) -> Option<Vec<u8>> {
    let picture = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    let small = picture.resize_exact(pixels, pixels, image::imageops::FilterType::Lanczos3);
    let mut out = Vec::new();
    small
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

thread_local! {
    /// The icon in use (main thread).
    static CURRENT: Cell<&'static str> = const { Cell::new(DEFAULT) };
}

/// The key of the icon in use.
pub fn current() -> &'static str {
    CURRENT.with(Cell::get)
}

/// At launch: the kept choice goes back on the Dock. Main thread.
pub fn restore() {
    if let Some(choice) = load().and_then(|key| find(&key)) {
        CURRENT.with(|current| current.set(choice.key));
        show(choice);
        // For the Dock tile plug-in, also when the choice was kept before it came.
        tell_dock(choice.key);
        // Again after an update, which puts back a bundle without it.
        tell_finder(choice);
    }
}

/// Picked in Settings: shown in the Dock at once, and kept. Main thread.
pub fn choose(key: &str) {
    let Some(choice) = find(key) else {
        return;
    };
    if current() == choice.key {
        return;
    }
    CURRENT.with(|current| current.set(choice.key));
    show(choice);
    tell_dock(choice.key);
    tell_finder(choice);
    if crate::window_frame::kept() {
        SAVING.set(choice.key);
        std::thread::spawn(save);
    }
}

/// The Dock tile plug-in (macos/DockTile) keeps the icon on the Dock while Nimbra is
/// closed: it reads the choice from the app's preferences (`DockIcon`) and shows it again
/// when told it changed. Only for a kept choice: sample mail and screenshots change nothing.
#[cfg(target_os = "macos")]
fn tell_dock(key: &str) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    if !crate::window_frame::kept() {
        return;
    }
    // SAFETY: main thread. The strings are made here and autoreleased; the defaults and the
    // notification centre are the shared ones, checked for nil before use.
    unsafe {
        let string = |text: &str| -> *mut AnyObject {
            let text = std::ffi::CString::new(text).unwrap_or_default();
            msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()]
        };
        let defaults: *mut AnyObject = msg_send![class!(NSUserDefaults), standardUserDefaults];
        if !defaults.is_null() {
            let _: () = msg_send![defaults, setObject: string(key), forKey: string("DockIcon")];
            let _: bool = msg_send![defaults, synchronize];
        }
        let center: *mut AnyObject =
            msg_send![class!(NSDistributedNotificationCenter), defaultCenter];
        if !center.is_null() {
            let nil: *mut AnyObject = std::ptr::null_mut();
            let _: () = msg_send![center,
                postNotificationName: string("com.riangle.nimbra.DockIconChanged"),
                object: nil,
                userInfo: nil,
                deliverImmediately: true];
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn tell_dock(_: &str) {}

/// Finder (the Applications folder, Launchpad, Spotlight) shows the choice as the app's
/// custom icon, the default as the bundle's own. Only for a kept choice, and only from an
/// app bundle: a binary run from a build folder has no icon of its own to change. Off the
/// main thread: writing the icon into the bundle takes a moment, and launch never waits.
#[cfg(target_os = "macos")]
fn tell_finder(choice: &'static Choice) {
    if !crate::window_frame::kept() {
        return;
    }
    *FINDER_WANTED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = choice.key;
    std::thread::spawn(give_finder);
}

#[cfg(not(target_os = "macos"))]
fn tell_finder(_: &'static Choice) {}

/// The icon Finder is to show, the newest pick (`tell_finder`).
#[cfg(target_os = "macos")]
static FINDER_WANTED: Mutex<&'static str> = Mutex::new(DEFAULT);

/// Where the icon last given to Finder is kept, so it is given again only when it changes,
/// or when the bundle lost it (an update puts back a bundle without one).
#[cfg(target_os = "macos")]
fn finder_path() -> Option<PathBuf> {
    crate::folders::data_file("app-icon-finder")
}

/// What Finder's icon needs, for `wanted` when `given` was the last one given and the
/// bundle has a custom icon now or not (`custom`).
#[derive(Debug, PartialEq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
enum FinderStep {
    /// Nothing: it shows `wanted` already, or Nimbra never gave it one (a custom icon set
    /// by hand in Get Info stays).
    Leave,
    /// Only note `wanted` as given: the bundle has no custom icon left to clear.
    Note,
    /// Give it `wanted` (for the default, clear the custom icon, so the bundle is as signed).
    Set,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn finder_step(wanted: &str, given: Option<&str>, custom: bool) -> FinderStep {
    if wanted == DEFAULT {
        match given {
            None | Some(DEFAULT) => FinderStep::Leave,
            Some(_) if custom => FinderStep::Set,
            Some(_) => FinderStep::Note,
        }
    } else if given == Some(wanted) && custom {
        FinderStep::Leave
    } else {
        FinderStep::Set
    }
}

/// Gives Finder the newest pick, if it needs it. Blocking: off the main thread. One at a
/// time, each with the newest pick, so the last one wins.
#[cfg(target_os = "macos")]
fn give_finder() {
    static GIVING: Mutex<()> = Mutex::new(());
    let _one = GIVING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let key = *FINDER_WANTED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (Some(choice), Some(app), Some(record)) =
        (find(key), crate::update::bundle(), finder_path())
    else {
        return;
    };
    let given = std::fs::read_to_string(&record).ok();
    let custom = app.join("Icon\r").exists();
    match finder_step(choice.key, given.as_deref().map(str::trim), custom) {
        FinderStep::Leave => return,
        FinderStep::Note => {}
        FinderStep::Set => {
            if !writable(&app) || !set_finder_icon(&app, choice) {
                return;
            }
        }
    }
    if std::fs::write(&record, choice.key).is_err() {
        eprintln!("nimbra: could not note the app icon given to Finder");
    }
}

/// Whether the bundle at `app` is one to change: not a read-only copy macOS runs a
/// quarantined app from (App Translocation), not on a read-only disk (a disk image), and
/// writable by this user.
#[cfg(target_os = "macos")]
fn writable(app: &std::path::Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    if app.to_string_lossy().contains("/AppTranslocation/") {
        return false;
    }
    let Ok(path) = std::ffi::CString::new(app.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: a valid C string; `access` only reads it.
    unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
}

/// Sets `choice` as the custom icon of the bundle at `app` (nil, the default, clears it):
/// what pasting one in Get Info does.
#[cfg(target_os = "macos")]
fn set_finder_icon(app: &std::path::Path, choice: &Choice) -> bool {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use std::os::unix::ffi::OsStrExt;
    let Ok(text) = std::ffi::CString::new(app.as_os_str().as_bytes()) else {
        return false;
    };
    objc2::rc::autoreleasepool(|_| {
        // SAFETY: NSWorkspace, NSString, NSData and NSImage may be used from any thread.
        // The string is autoreleased into this pool; the NSImage made here is released after
        // use; nil clears the custom icon.
        unsafe {
            let path: *mut AnyObject =
                msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()];
            if path.is_null() {
                return false;
            }
            let image = ns_image(choice);
            if choice.png.is_some() && image.is_null() {
                return false;
            }
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            let set = !workspace.is_null() && {
                let set: bool =
                    msg_send![workspace, setIcon: image, forFile: path, options: 0usize];
                set
            };
            if !image.is_null() {
                let _: () = msg_send![image, release];
            }
            set
        }
    })
}

pub fn find(key: &str) -> Option<&'static Choice> {
    CHOICES.iter().find(|choice| choice.key == key)
}

#[cfg(target_os = "macos")]
fn show(choice: &Choice) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // SAFETY: main thread. The NSData copies the bytes; the NSImage made from it is handed
    // to NSApp, which keeps it, and released here. Nil puts the bundle's own icon back.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            return;
        }
        let image = ns_image(choice);
        if choice.png.is_some() && image.is_null() {
            return;
        }
        let _: () = msg_send![app, setApplicationIconImage: image];
        if !image.is_null() {
            let _: () = msg_send![image, release];
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn show(_: &Choice) {}

/// The choice's picture as a retained NSImage (the caller releases it), or nil for the
/// default or a picture that can't be read.
///
/// # Safety
/// Any thread (NSData and NSImage are made from bytes there).
#[cfg(target_os = "macos")]
unsafe fn ns_image(choice: &Choice) -> *mut objc2::runtime::AnyObject {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    let Some(png) = choice.png else {
        return std::ptr::null_mut();
    };
    // SAFETY: the NSData copies the bytes; the NSImage made from it is returned retained.
    unsafe {
        let bytes = png.as_ptr().cast::<std::ffi::c_void>();
        let data: *mut AnyObject =
            msg_send![class!(NSData), dataWithBytes: bytes, length: png.len()];
        let image: *mut AnyObject = msg_send![class!(NSImage), alloc];
        msg_send![image, initWithData: data]
    }
}

fn path() -> Option<PathBuf> {
    crate::folders::data_file("app-icon.json")
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    icon: String,
}

fn load() -> Option<String> {
    if !crate::window_frame::kept() {
        return None;
    }
    let bytes = std::fs::read(path()?).ok()?;
    serde_json::from_slice::<Kept>(&bytes)
        .ok()
        .map(|kept| kept.icon)
}

/// The choice to keep: the last pick wins, whichever save finishes last.
static SAVING: crate::folders::Latest<&'static str> = crate::folders::Latest::new();

/// Keeps the newest choice. Blocking: off the main thread.
fn save() {
    let Some(path) = path() else {
        return;
    };
    let written = SAVING.write(&path, |key| {
        serde_json::to_vec(&Kept {
            icon: key.to_string(),
        })
    });
    if written.is_err() {
        eprintln!("nimbra: could not save the app icon");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_every_alternate_has_a_picture() {
        let mut keys: Vec<&str> = CHOICES.iter().map(|c| c.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), CHOICES.len());
        assert_eq!(CHOICES[0].key, DEFAULT);
        assert!(CHOICES[0].png.is_none());
        assert!(CHOICES[1..].iter().all(|c| c.png.is_some()));
    }

    #[test]
    fn every_icon_has_a_name_in_english() {
        for choice in &CHOICES {
            let key = format!("settings-app-icon-{}", choice.key);
            assert_ne!(crate::i18n::lookup(&key, None).as_ref(), key);
        }
    }

    #[test]
    fn thumbnails_are_made_at_the_pixels_they_are_drawn_at() {
        for source in CHOICES.iter().filter_map(|c| c.png).chain([DEFAULT_LIGHT]) {
            for pixels in [58, 64, 128, 160] {
                let png = shrunk(source, pixels).unwrap();
                let made = image::load_from_memory(&png).unwrap();
                assert_eq!((made.width(), made.height()), (pixels, pixels));
            }
        }
    }

    #[test]
    fn the_kept_default_key_still_reads_as_automatic() {
        // Kept before Nimbra Light and Dark came, "nimbra" stays the default, which follows
        // the system's icon style.
        assert_eq!(DEFAULT, "nimbra");
        let automatic = find("nimbra").unwrap();
        assert_eq!(automatic.key, CHOICES[0].key);
        assert!(automatic.png.is_none());
        assert_eq!(
            crate::i18n::lookup("settings-app-icon-nimbra", None).as_ref(),
            "Automatic"
        );
        // The fixed looks are the default's two pictures, under keys of their own that the
        // Dock tile plug-in finds as files (`AppIcons/<key>.png`).
        assert_eq!(find("nimbra-light").unwrap().png, Some(DEFAULT_LIGHT));
        assert_eq!(find("nimbra-dark").unwrap().png, Some(DEFAULT_DARK));
        assert_eq!(
            include_bytes!("../assets/app-icons/nimbra-light.png").as_slice(),
            DEFAULT_LIGHT
        );
    }

    #[test]
    fn finder_is_given_an_icon_only_when_it_changes() {
        use FinderStep::*;
        // Never given one: the default leaves the bundle (and a Get Info icon) alone.
        assert_eq!(finder_step(DEFAULT, None, false), Leave);
        assert_eq!(finder_step(DEFAULT, None, true), Leave);
        assert_eq!(finder_step(DEFAULT, Some(DEFAULT), true), Leave);
        // A pick is given once, and again only if the bundle lost it (an update).
        assert_eq!(finder_step("ember", None, false), Set);
        assert_eq!(finder_step("ember", Some("ember"), true), Leave);
        assert_eq!(finder_step("ember", Some("ember"), false), Set);
        assert_eq!(finder_step("tide", Some("ember"), true), Set);
        assert_eq!(finder_step("tide", Some(DEFAULT), false), Set);
        // Back to the default: the custom icon is cleared, or only noted once it is gone.
        assert_eq!(finder_step(DEFAULT, Some("ember"), true), Set);
        assert_eq!(finder_step(DEFAULT, Some("ember"), false), Note);
    }

    #[test]
    fn an_unknown_key_is_no_choice() {
        assert!(find("no-such-icon").is_none());
        assert_eq!(find("full-moon").map(|c| c.key), Some("full-moon"));
    }
}

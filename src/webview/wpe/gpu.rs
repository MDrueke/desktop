//! The GPU WebKit draws the editor on, and the few emails that need one (`view::needs_gpu`),
//! where there is more than one.
//!
//! WebKit draws them on a GPU (OpenGL) and hands the app the pixels. Told no GPU, it takes
//! Mesa's default, which on a desktop with a processor's graphics beside a graphics card can
//! be the processor's: not the one the desktop and the app's windows draw on. One user's then
//! hung there, again and again (`amdgpu: The CS has cancelled because the context is lost` in
//! the log, the desktop resetting the processor's graphics). So where there is more than one
//! GPU, WebKit is told the windows' one: the device `GPUI_DEVICE_ID` names when it is set,
//! as GPUI takes it, else the display server's (`gpui_platform_linux::compositor_gpu`),
//! which GPUI draws on.
//!
//! With one GPU WebKit is told nothing, as before, and hands frames over in shared memory.
//! Told one, it hands them over as GPU buffers the processor can read (`glue.c`). WebKit's
//! own `WPE_DRM_DEVICE` (a device file) still names one before anything here, which tries
//! that way on any machine.

use std::path::{Path, PathBuf};

/// A GPU's device files, for WebKit.
#[derive(Debug, PartialEq)]
pub struct Device {
    /// Its render node (`/dev/dri/renderD128`), which WebKit draws with.
    pub render: PathBuf,
    /// Its primary node (`/dev/dri/card0`), when it has one.
    pub primary: Option<PathBuf>,
}

/// The GPU to tell WebKit, if any, with a line in the log saying what was chosen.
pub fn for_webkit() -> Option<Device> {
    let device_id = std::env::var("GPUI_DEVICE_ID").ok();
    let compositor = gpui_platform_linux::compositor_gpu();
    let device = choose(Path::new("/sys"), device_id.as_deref(), compositor);
    match &device {
        Some(device) => eprintln!(
            "nimbra: WebKit's GPU is {}, the one the windows are drawn on",
            device.render.display()
        ),
        None if render_nodes(Path::new("/sys")).len() > 1 => {
            eprintln!("nimbra: WebKit's GPU is the system's default (the windows' one unknown)")
        }
        None => {}
    }
    device
}

/// The GPU for WebKit from the system's `sys` folder (`/sys`), with more than one: the one
/// whose PCI device is `device_id` (`GPUI_DEVICE_ID`: four hexadecimal digits, `0x` or
/// not), else (as GPUI) the one whose device number is `compositor`. None with one GPU, or
/// when neither is known.
pub fn choose(sys: &Path, device_id: Option<&str>, compositor: Option<u64>) -> Option<Device> {
    let nodes = render_nodes(sys);
    if nodes.len() < 2 {
        return None;
    }
    let drm = sys.join("class/drm");
    let named = device_id.and_then(pci_id).and_then(|id| {
        nodes
            .into_iter()
            .find(|node| hex(&drm.join(node).join("device/device")) == Some(id))
    });
    let render = match named {
        Some(node) => node,
        None => {
            let dev = compositor?;
            let (major, minor) = (libc::major(dev), libc::minor(dev));
            let device = sys.join(format!("dev/char/{major}:{minor}/device/drm"));
            names(&device)
                .into_iter()
                .find(|name| name.starts_with("renderD"))?
        }
    };
    let primary = names(&drm.join(&render).join("device/drm"))
        .into_iter()
        .find(|name| name.starts_with("card"))
        .map(|name| Path::new("/dev/dri").join(name));
    Some(Device {
        render: Path::new("/dev/dri").join(render),
        primary,
    })
}

/// The render nodes (`renderD128`, …), one for each GPU.
fn render_nodes(sys: &Path) -> Vec<String> {
    names(&sys.join("class/drm"))
        .into_iter()
        .filter(|name| name.starts_with("renderD"))
        .collect()
}

/// The names in `folder`, sorted; none when it can't be read.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// A sysfs file's hexadecimal number (`0x744c`).
fn hex(file: &Path) -> Option<u32> {
    pci_id(std::fs::read_to_string(file).ok()?.trim())
}

/// A PCI id as GPUI reads `GPUI_DEVICE_ID`: four hexadecimal digits, after `0x` or not.
fn pci_id(text: &str) -> Option<u32> {
    let text = text.trim();
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    (digits.len() == 4 && digits.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(digits, 16).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `sys` folder with a GPU for each of `gpus`: its render node, primary node, PCI
    /// device id, and its device number's minor.
    fn sys(name: &str, gpus: &[(&str, &str, &str, u32)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("nimbra-gpu-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (render, card, id, minor) in gpus {
            for node in [render, card] {
                let device = root.join("class/drm").join(node).join("device");
                std::fs::create_dir_all(device.join("drm").join(render)).unwrap();
                std::fs::create_dir_all(device.join("drm").join(card)).unwrap();
                std::fs::write(device.join("device"), format!("0x{id}\n")).unwrap();
            }
            // Its primary node's number, and its render node's (the number in its name).
            for number in [
                minor.to_string(),
                render.trim_start_matches("renderD").into(),
            ] {
                let char_device = root.join(format!("dev/char/226:{number}/device/drm"));
                std::fs::create_dir_all(char_device.join(render)).unwrap();
                std::fs::create_dir_all(char_device.join(card)).unwrap();
            }
        }
        root
    }

    /// Device number 226:`minor` (226 is DRM's major).
    fn dev(minor: u32) -> u64 {
        libc::makedev(226, minor)
    }

    const TWO: [(&str, &str, &str, u32); 2] = [
        ("renderD128", "card0", "164e", 0),
        ("renderD129", "card1", "744c", 1),
    ];

    #[test]
    fn one_gpu_tells_webkit_nothing() {
        let root = sys("one", &[("renderD128", "card1", "731f", 1)]);
        assert_eq!(choose(&root, Some("731f"), Some(dev(1))), None);
        assert_eq!(choose(&root, None, Some(dev(128))), None);
    }

    #[test]
    fn two_gpus_take_the_display_servers() {
        let root = sys("compositor", &TWO);
        let expected = Device {
            render: "/dev/dri/renderD129".into(),
            primary: Some("/dev/dri/card1".into()),
        };
        // By its primary node's number or its render node's: the dmabuf feedback may give
        // either.
        assert_eq!(choose(&root, None, Some(dev(1))), Some(expected));
        let render = choose(&root, None, Some(dev(129))).unwrap();
        assert_eq!(render.render, Path::new("/dev/dri/renderD129"));
        // The integrated one, when the desktop draws there.
        let integrated = choose(&root, None, Some(dev(0))).unwrap();
        assert_eq!(integrated.render, Path::new("/dev/dri/renderD128"));
    }

    #[test]
    fn gpui_device_id_wins_as_it_does_for_the_windows() {
        let root = sys("device-id", &TWO);
        for id in ["164e", "0x164e", "0X164E", " 164e\n"] {
            let device = choose(&root, Some(id), Some(dev(1))).unwrap();
            assert_eq!(device.render, Path::new("/dev/dri/renderD128"), "{id}");
            assert_eq!(device.primary, Some("/dev/dri/card0".into()));
        }
        // One GPUI can't read is passed over, as GPUI passes it over.
        let device = choose(&root, Some("radeon"), Some(dev(1))).unwrap();
        assert_eq!(device.render, Path::new("/dev/dri/renderD129"));
        // One no GPU has: GPUI then takes the display server's, and so does WebKit.
        let device = choose(&root, Some("1234"), Some(dev(1))).unwrap();
        assert_eq!(device.render, Path::new("/dev/dri/renderD129"));
    }

    #[test]
    fn nothing_known_tells_webkit_nothing() {
        let root = sys("unknown", &TWO);
        assert_eq!(choose(&root, None, None), None);
        // A device that isn't a GPU's (or gone).
        assert_eq!(choose(&root, None, Some(dev(7))), None);
        assert_eq!(
            choose(Path::new("/nonexistent-sys"), None, Some(dev(1))),
            None
        );
    }
}

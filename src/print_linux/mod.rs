//! Printing on Linux without GTK: the print page (`print::document`) made into a PDF by Blitz or WPE
//! (`render`) and handed to the desktop's print dialog through the XDG Desktop Portal's
//! Print interface, which GNOME, KDE and Hyprland (through xdg-desktop-portal-gtk) answer.
//!
//! The portal asks first (`PreparePrint`: the dialog, with its printer, paper and pages),
//! then the page is laid out on the paper chosen and the PDF is sent (`Print`, a file
//! descriptor). Where no portal answers Print, the PDF opens in the desktop's viewer
//! instead, which prints it, from a private folder of the app's.
//!
//! The WPE side is the email views' WPE shared object and thread: `Fns` is
//! `wpe_print.c`'s entry points in it, and `Run` runs a closure on its GLib thread.

use crate::{paginate, pdf};
mod render;

use std::io::{Seek as _, Write as _};
use std::os::fd::{FromRawFd as _, OwnedFd};

use ashpd::WindowIdentifier;
use ashpd::desktop::print::{
    Orientation, PageSetup, PreparePrintOptions, PrintOptions, PrintProxy, Settings,
};

pub use paginate::Sheet;
pub use render::{Fns, Run};

/// How a print ended.
#[derive(Debug)]
pub enum Outcome {
    /// Sent to the printer through the dialog.
    Printed,
    /// The dialog was closed without printing.
    Cancelled,
    /// No print dialog on this desktop: the PDF opened in the viewer.
    Opened,
    Failed(String),
}

impl Outcome {
    /// What the app tells the user about it, if anything.
    pub fn notice(&self) -> Option<gpui::SharedString> {
        match self {
            Outcome::Printed | Outcome::Cancelled => None,
            Outcome::Opened => Some(t!("reading-print-opened-pdf")),
            Outcome::Failed(_) => Some(t!("reading-print-failed")),
        }
    }
}

/// The dialog's parent: the app's window, so the dialog sits over it. On X11 its id; on
/// Wayland a handle exported for it with xdg-foreign, which lasts as long as the
/// identifier (kept until the print is over). `window` has to be a toplevel: exporting a
/// pop-up's surface is a protocol error, which ends the app's connection. None where the
/// desktop exports nothing (the dialog is then on its own).
pub fn parent(window: &gpui::Window) -> Option<WindowIdentifier> {
    use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
    let handle = HasWindowHandle::window_handle(window).ok()?.as_raw();
    let display = HasDisplayHandle::display_handle(window)
        .ok()
        .map(|display| display.as_raw());
    // On Wayland, a round trip to the compositor on a queue of ashpd's own, on its thread.
    // GPUI holds no read on the display while it runs the app's code, so this can't wait
    // on it.
    futures::executor::block_on(WindowIdentifier::from_raw_handle(&handle, display.as_ref()))
}

/// Prints the print page `page` (`print::document`) titled `title`, on a thread of its own,
/// and calls `done` with how it ended. What the WPE email view's `print` calls.
pub fn print_page(
    fns: &'static Fns,
    run: Run,
    page: String,
    title: String,
    parent: Option<WindowIdentifier>,
    done: impl FnOnce(Outcome) + Send + 'static,
) {
    let spawned = std::thread::Builder::new()
        .name("nimbra-print".into())
        .spawn(move || {
            let outcome =
                futures::executor::block_on(print(Renderer::Web(fns, run), &page, &title, parent));
            if let Outcome::Failed(error) = &outcome {
                eprintln!("nimbra: printing failed ({error})");
            }
            done(outcome);
        });
    if let Err(error) = spawned {
        eprintln!("nimbra: printing failed ({error})");
    }
}

/// `wpe_print.c`'s functions, linked with the email views' glue, while the emails are WPE's
/// (`webview::wpe::chosen`).
pub fn wpe_fns() -> Option<&'static Fns> {
    #[cfg(nimbra_wpe)]
    {
        use render::Done;
        use std::ffi::{c_char, c_int, c_void};
        // The C functions, with their signatures in `wpe_print.c`.
        unsafe extern "C" {
            fn nimbra_print_new(scale: f64, width: c_int, height: c_int) -> *mut c_void;
            fn nimbra_print_resize(data: *mut c_void, width: c_int, height: c_int, scale: f64);
            fn nimbra_print_load(
                data: *mut c_void,
                html: *const c_char,
                done: Done,
                ctx: *mut c_void,
            );
            fn nimbra_print_eval(
                data: *mut c_void,
                script: *const c_char,
                done: Done,
                ctx: *mut c_void,
            );
            fn nimbra_print_snapshot(data: *mut c_void, done: Done, ctx: *mut c_void);
            fn nimbra_print_wait(data: *mut c_void, ms: c_int, done: Done, ctx: *mut c_void);
            fn nimbra_print_free(data: *mut c_void);
        }
        static FNS: Fns = Fns {
            new: nimbra_print_new,
            resize: nimbra_print_resize,
            load: nimbra_print_load,
            eval: nimbra_print_eval,
            snapshot: nimbra_print_snapshot,
            wait: nimbra_print_wait,
            free: nimbra_print_free,
        };
        crate::webview::wpe::chosen().then_some(&FNS)
    }
    #[cfg(not(nimbra_wpe))]
    None
}

/// Runs printing's WPE work on the email views' WebKit thread.
fn on_wpe_thread(work: Box<dyn FnOnce() + Send>) -> bool {
    crate::webview::wpe::run(work)
}

/// Prints the print page `page` titled `title` with WPE, over the window `parent`, and
/// calls `done` with how it ended; false (and nothing done) when the emails are not WPE's.
pub fn print_with_wpe(
    page: String,
    title: String,
    parent: Option<WindowIdentifier>,
    done: impl FnOnce(Outcome) + Send + 'static,
) -> bool {
    let Some(fns) = wpe_fns() else {
        return false;
    };
    print_page(fns, on_wpe_thread, page, title, parent, done);
    true
}

#[derive(Clone, Copy)]
enum Renderer {
    Web(&'static Fns, Run),
    Blitz(bool),
}

impl Renderer {
    async fn pdf(self, page: &str, title: &str, sheet: Sheet) -> Result<Vec<u8>, String> {
        match self {
            Self::Web(fns, run) => render::render(fns, run, page, title, sheet).await,
            Self::Blitz(images) => crate::webview::blitz::print_pdf(page, title, sheet, images),
        }
    }
}

pub fn print_native(
    page: String,
    title: String,
    images: bool,
    parent: Option<WindowIdentifier>,
    done: impl FnOnce(Outcome) + Send + 'static,
) -> bool {
    std::thread::Builder::new()
        .name("nimbra-print".into())
        .spawn(move || {
            done(futures::executor::block_on(print(
                Renderer::Blitz(images),
                &page,
                &title,
                parent,
            )));
        })
        .is_ok()
}

/// Prints the print page: the dialog, then the PDF on the paper it chose.
async fn print(
    renderer: Renderer,
    page: &str,
    title: &str,
    parent: Option<WindowIdentifier>,
) -> Outcome {
    let proxy = match PrintProxy::new().await {
        Ok(proxy) => proxy,
        // No portal, or none with a print dialog.
        Err(_) => return in_viewer(renderer, page, title).await,
    };
    let title = if title.trim().is_empty() {
        "Nimbra"
    } else {
        title
    };
    let local = Sheet::local();
    let request = proxy
        .prepare_print(
            parent.as_ref(),
            title,
            Settings::default(),
            // Empty: the dialog starts on the paper it remembers, or the locale's.
            PageSetup::default(),
            PreparePrintOptions::default().set_modal(true),
        )
        .await;
    let prepared = match request.and_then(|r| r.response()) {
        Ok(prepared) => prepared,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => {
            return Outcome::Cancelled;
        }
        // The portal is there but has no dialog to show (no backend implements it).
        Err(_) => return in_viewer(renderer, page, title).await,
    };
    let setup = &prepared.page_setup;
    let sheet = Sheet::from_setup(
        setup.width,
        setup.height,
        matches!(
            setup.orientation,
            Some(Orientation::Landscape | Orientation::ReverseLandscape)
        ),
        [
            setup.margin_top,
            setup.margin_right,
            setup.margin_bottom,
            setup.margin_left,
        ],
        local,
    );
    let pdf = match renderer.pdf(page, title, sheet).await {
        Ok(pdf) => pdf,
        Err(error) => return Outcome::Failed(error),
    };
    let file = match sealed(&pdf) {
        Ok(file) => file,
        Err(error) => return Outcome::Failed(error.to_string()),
    };
    let sent = proxy
        .print(
            parent.as_ref(),
            title,
            &file,
            PrintOptions::default()
                .set_token(prepared.token)
                .set_modal(true),
        )
        .await
        .and_then(|r| r.response());
    match sent {
        Ok(()) => Outcome::Printed,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => Outcome::Cancelled,
        Err(error) => Outcome::Failed(error.to_string()),
    }
}

/// The PDF in an anonymous file in memory, read-only to whoever it is handed to: nothing
/// of the mail is written to disk for the printer.
fn sealed(pdf: &[u8]) -> std::io::Result<std::fs::File> {
    // SAFETY: a fresh descriptor, owned by the file made from it.
    let fd = unsafe { libc::memfd_create(c"nimbra-print.pdf".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    file.write_all(pdf)?;
    file.rewind()?;
    Ok(file)
}

/// Opens the PDF in the desktop's viewer, from a private folder (only the user's, under
/// the runtime folder, which logging out clears).
async fn in_viewer(renderer: Renderer, page: &str, title: &str) -> Outcome {
    let pdf = match renderer.pdf(page, title, Sheet::local()).await {
        Ok(pdf) => pdf,
        Err(error) => return Outcome::Failed(error),
    };
    let saved = folder().and_then(|dir| {
        crate::app::reading::save_new(&dir, &format!("{}.pdf", file_name(title)), &pdf)
    });
    match saved {
        Ok(path) => match url::Url::from_file_path(&path) {
            Ok(url) => {
                crate::system::open_link(url.as_str());
                Outcome::Opened
            }
            Err(()) => Outcome::Failed("no file address".into()),
        },
        Err(error) => Outcome::Failed(error.to_string()),
    }
}

/// `$XDG_RUNTIME_DIR/nimbra-print`, or one in the temporary folder, made only the user's.
fn folder() -> anyhow::Result<std::path::PathBuf> {
    use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join(format!("nimbra-print-{}", unsafe { libc::getuid() }));
    match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    // Only a real folder of the user's, never a link someone else left there.
    let meta = std::fs::symlink_metadata(&dir)?;
    if !meta.is_dir() || std::os::unix::fs::MetadataExt::uid(&meta) != unsafe { libc::getuid() } {
        anyhow::bail!("{} is not the user's folder", dir.display());
    }
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    Ok(dir)
}

/// A subject made safe as a file name.
fn file_name(title: &str) -> String {
    let name: String = title
        .chars()
        .map(|c| {
            if c == '/' || c == '\0' || c.is_control() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let name = name
        .trim_start_matches(|c: char| c == '.' || c.is_whitespace())
        .trim_end();
    let name: String = name.chars().take(80).collect();
    if name.is_empty() {
        "Nimbra".into()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_name("Q4 / budget"), "Q4   budget");
        // No folder in it, nor a leading dot.
        assert_eq!(file_name("../../etc"), "etc");
        assert_eq!(file_name("  "), "Nimbra");
        assert_eq!(file_name("a\nb"), "a b");
        assert_eq!(file_name(&"x".repeat(200)).len(), 80);
    }
}

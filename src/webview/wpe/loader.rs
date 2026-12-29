//! The C glue (`glue.c` and the other C files beside it), built by `build.rs` into a shared
//! library that links WPE WebKit: its `Host` and functions, as in C. The app reaches the
//! glue only through `Fns` (`get`).
//!
//! It is opened at the first web view, not linked: WPE WebKit and the more than 70 libraries
//! it brings cost every launch about 30 ms and 6 MB, also when no email was opened.

use std::ffi::{CStr, CString, c_char, c_double, c_int, c_uint, c_void};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The glue's file (`build.rs`).
const NAME: &str = "libnimbra_wpe.so";

/// Which glue is this build's (`build.rs`), as its `nimbra_wpe_build` says; `None` in a build
/// without WPE WebKit. The packs compare the two (`scripts/bundle-linux.sh`).
const BUILD: Option<&str> = option_env!("NIMBRA_WPE_BUILD");

/// The glue's `NimbraWpeHost`: what WebKit's thread tells the app (`glue.c` says what each
/// is). Laid out as in C.
#[repr(C)]
pub struct Host {
    pub frame: extern "C" fn(
        ctx: *mut c_void,
        pixels: *const u8,
        size: usize,
        width: c_int,
        height: c_int,
        stride: c_int,
        damage: *const c_int,
        n_damage: c_int,
        tag: c_double,
    ),
    pub loaded: extern "C" fn(ctx: *mut c_void),
    pub ended: extern "C" fn(ctx: *mut c_void),
    pub hovered: extern "C" fn(ctx: *mut c_void, link: *const c_char),
    pub cursor: extern "C" fn(ctx: *mut c_void, name: *const c_char),
    pub decide: extern "C" fn(
        ctx: *mut c_void,
        uri: *const c_char,
        new_window: c_int,
        clicked: c_int,
    ) -> c_int,
    pub menu:
        extern "C" fn(ctx: *mut c_void, link: *const c_char, image: *const c_char, flags: c_int),
    pub copied: extern "C" fn(text: *const c_char),
    // The message editor's (`super::editor`).
    pub ipc: extern "C" fn(ctx: *mut c_void, message: *const c_char),
    pub caret: extern "C" fn(ctx: *mut c_void, x: c_int, y: c_int, width: c_int, height: c_int),
    pub editable: extern "C" fn(ctx: *mut c_void, editable: c_int),
    pub im_reset: extern "C" fn(ctx: *mut c_void),
    pub copied_html: extern "C" fn(html: *const c_char),
    pub guesses: extern "C" fn(ctx: *mut c_void, words: *const c_char),
    pub accessible: extern "C" fn(ctx: *mut c_void, plug: *const c_char),
}

/// A view of the glue's (`NimbraWpeView`), only ever touched on WebKit's thread.
pub type View = *mut c_void;

/// An answer to `nimbra_wpe_view_evaluate`: called once, with the data it was given.
pub type Answer = extern "C" fn(data: *mut c_void, result: *const c_char);

/// The glue's functions: one line each, as in C.
macro_rules! functions {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case, dead_code)]
        pub struct Fns {
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }

        impl Fns {
            /// Every function, from the open glue `library`.
            fn find(library: *mut c_void) -> Result<Self, String> {
                Ok(Self {$(
                    // SAFETY: of this type in the C this build's glue is made from (`open`).
                    $name: unsafe {
                        std::mem::transmute::<
                            *mut c_void,
                            unsafe extern "C" fn($($arg),*) $(-> $ret)?,
                        >(symbol(library, stringify!($name))?)
                    },
                )*})
            }
        }
    };
}

functions! {
    nimbra_wpe_init: fn(*const Host, *const c_char, *const c_char) -> c_int;
    nimbra_wpe_set_dark: fn(c_int);
    nimbra_wpe_set_clipboard_text: fn(*const c_char);
    nimbra_wpe_set_clipboard_rich: fn(*const c_char, *const c_char, *const c_char, *const u8, usize);
    nimbra_wpe_unicode_to_keyval: fn(u32) -> c_uint;
    nimbra_wpe_draws_without_gpu: fn() -> c_int;
    nimbra_wpe_view_new: fn(*mut c_void, c_int, c_int, c_double, c_int) -> View;
    nimbra_wpe_view_free: fn(View);
    nimbra_wpe_view_add_script: fn(View, *const c_char);
    nimbra_wpe_view_load_html: fn(View, *const c_char);
    nimbra_wpe_view_resize: fn(View, c_int, c_int);
    nimbra_wpe_view_set_scale: fn(View, c_double);
    nimbra_wpe_view_set_zoom: fn(View, c_double);
    nimbra_wpe_view_set_visible: fn(View, c_int);
    nimbra_wpe_view_set_background: fn(View, c_double, c_double, c_double);
    nimbra_wpe_view_evaluate: fn(View, *const c_char, Answer, *mut c_void);
    nimbra_wpe_view_scroll_to: fn(View, c_double, c_double);
    nimbra_wpe_view_pointer: fn(View, c_int, c_double, c_double, c_uint, c_uint, c_uint);
    nimbra_wpe_view_scroll: fn(View, c_double, c_double, c_int, c_double, c_double, c_uint);
    nimbra_wpe_view_key: fn(View, c_int, c_uint, c_uint, c_uint);
    nimbra_wpe_view_focus: fn(View, c_int);
    nimbra_wpe_view_editing_command: fn(View, *const c_char);
    nimbra_wpe_view_terminate: fn(View);
    nimbra_wpe_editor_new: fn(*mut c_void, c_int, c_int, c_double) -> View;
    nimbra_wpe_view_menu_guess: fn(View, c_int);
    nimbra_wpe_view_key_ending: fn(View, c_uint, c_uint, c_uint, *const c_char);
    nimbra_wpe_im_preedit: fn(View, *const c_char, c_uint);
    nimbra_wpe_im_commit: fn(View, *const c_char);
}

/// Where the glue is: in `../lib/nimbra` with WPE WebKit, as the packages have it, or beside
/// the program, as cargo builds it. Always a full path, so nothing is looked for in the
/// system's library folders. Found once, at launch (`super::chosen`), without opening it;
/// `None` in a build without WPE WebKit, or with the file missing.
pub fn file() -> Option<&'static Path> {
    static FILE: OnceLock<Option<PathBuf>> = OnceLock::new();
    FILE.get_or_init(|| {
        BUILD?;
        let program = std::env::current_exe().ok()?;
        let folder = program.parent()?;
        [folder.parent()?.join("lib/nimbra"), folder.to_path_buf()]
            .iter()
            .map(|folder| folder.join(NAME))
            .find(|file| file.is_file())
    })
    .as_deref()
}

/// All the glue's functions: the web views' and printing's.
struct Glue {
    web: Fns,
    print: crate::print_linux::Fns,
}

/// The glue, opened with WPE WebKit at the first ask and never closed; `None` when it can't
/// be, which the log says once.
fn glue() -> Option<&'static Glue> {
    static GLUE: OnceLock<Option<Glue>> = OnceLock::new();
    GLUE.get_or_init(|| {
        open(file()?)
            .inspect_err(|why| {
                eprintln!(
                    "nimbra: WPE WebKit can't be opened: {why}. Emails show in Nimbra's own \
                     reader and messages use the plain editor"
                )
            })
            .ok()
    })
    .as_ref()
}

/// The web views' functions, opening the glue the first time.
pub fn get() -> Option<&'static Fns> {
    glue().map(|glue| &glue.web)
}

/// Printing's functions, likewise.
pub fn print() -> Option<&'static crate::print_linux::Fns> {
    glue().map(|glue| &glue.print)
}

/// Opens the glue at `file`, only this build's: a package updated while the app runs has put
/// its own there, whose `Host` may be laid out otherwise. `Err` says why not.
fn open(file: &Path) -> Result<Glue, String> {
    let path = CString::new(file.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
    // SAFETY: the app's own library, by its full path. `RTLD_NOW`: a missing symbol fails here,
    // as it did at launch when linked, not in the middle of an email.
    let library = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if library.is_null() {
        return Err(dl_error());
    }
    // SAFETY: the glue's own NUL-terminated string.
    let build = unsafe { CStr::from_ptr(symbol(library, "nimbra_wpe_build")?.cast()) };
    let (build, own) = (build.to_string_lossy(), BUILD.unwrap_or_default());
    if build != own {
        return Err(format!(
            "{} is another version's ({build}, not {own}): Nimbra was updated, restart it",
            file.display()
        ));
    }
    Ok(Glue {
        web: Fns::find(library)?,
        print: crate::print_linux::Fns::find(|name| symbol(library, name))?,
    })
}

/// What `name` is in the open library.
fn symbol(library: *mut c_void, name: &str) -> Result<*mut c_void, String> {
    let name = CString::new(name).map_err(|e| e.to_string())?;
    // SAFETY: an open library, a C string.
    let found = unsafe { libc::dlsym(library, name.as_ptr()) };
    if found.is_null() {
        return Err(dl_error());
    }
    Ok(found)
}

/// Why this thread's last `dlopen` or `dlsym` failed.
fn dl_error() -> String {
    // SAFETY: NULL, or a C string until this thread's next such call.
    let error = unsafe { libc::dlerror() };
    if error.is_null() {
        return "no reason given".into();
    }
    // SAFETY: as above.
    unsafe { CStr::from_ptr(error) }
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The linker no longer says so: the glue built with the app opens, is the app's, and has
    /// every function the app asks it for, and its WebKit can draw without the GPU.
    #[test]
    fn the_glue_built_with_the_app_opens() {
        if BUILD.is_none() {
            return;
        }
        let glue = open(&Path::new(env!("OUT_DIR")).join(NAME)).unwrap();
        // A WPE WebKit that renamed one of the settings would draw emails on the GPU again.
        // SAFETY: takes nothing, and needs no display or view.
        assert_ne!(unsafe { (glue.web.nimbra_wpe_draws_without_gpu)() }, 0);
    }
}

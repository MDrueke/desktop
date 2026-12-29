//! The Linux print path without the app: a print page (`print::document`, as the
//! `print_sample` test writes them) turned into a PDF by WPE, as `print_linux` does.
//!
//! gcc -shared -fPIC src/print_linux/wpe_print.c -o /tmp/libnimbraprint.so \
//!   $(pkg-config --cflags --libs wpe-webkit-2.0 wpe-platform-2.0 wpe-platform-headless-2.0)
//! cargo run --example print_pdf -- /tmp/libnimbraprint.so page.html out.pdf [a4|letter]
//!
//! The shared object is opened at run time, so this example builds without WPE WebKit.

#[cfg(target_os = "linux")]
#[path = "../src/print_linux"]
#[allow(dead_code)] // what only the app uses
mod print_linux {
    pub mod paginate;
    pub mod pdf;
    pub mod render;
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    use print_linux::{paginate::Sheet, render};
    use std::ffi::{CString, c_void};
    use std::sync::OnceLock;

    let args: Vec<String> = std::env::args().collect();
    let [_, lib, page, out, rest @ ..] = &args[..] else {
        eprintln!("usage: print_pdf <libnimbraprint.so> <page.html> <out.pdf> [a4|letter]");
        std::process::exit(2);
    };
    let sheet = match rest.first().map(String::as_str) {
        Some("letter") => Sheet::letter(),
        _ => Sheet::a4(),
    };
    let html = std::fs::read_to_string(page).expect("the page");

    let path = CString::new(lib.as_str()).unwrap();
    // SAFETY: a library built from wpe_print.c; its symbols are looked up by name below.
    let handle = unsafe {
        libc::dlopen(
            path.as_ptr(),
            libc::RTLD_NOW | libc::RTLD_LOCAL | libc::RTLD_DEEPBIND,
        )
    };
    assert!(!handle.is_null(), "dlopen {lib}");
    let sym = |name: &str| {
        let name = CString::new(name).unwrap();
        let p = unsafe { libc::dlsym(handle, name.as_ptr()) };
        assert!(!p.is_null(), "{name:?}");
        p
    };
    static FNS: OnceLock<render::Fns> = OnceLock::new();
    let fns = FNS.get_or_init(|| render::Fns::find(|name| Ok(sym(name))).expect("its functions"));

    // A GLib thread with a context of its own, as the app's WPE thread has.
    type Invoke = unsafe extern "C" fn(*mut c_void, extern "C" fn(*mut c_void) -> i32, *mut c_void);
    struct Glib {
        context: usize,
        invoke: Invoke,
    }
    static GLIB: OnceLock<Glib> = OnceLock::new();
    let new_context: unsafe extern "C" fn() -> *mut c_void =
        unsafe { std::mem::transmute(sym("g_main_context_new")) };
    let push: unsafe extern "C" fn(*mut c_void) =
        unsafe { std::mem::transmute(sym("g_main_context_push_thread_default")) };
    let new_loop: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void =
        unsafe { std::mem::transmute(sym("g_main_loop_new")) };
    let run_loop: unsafe extern "C" fn(*mut c_void) =
        unsafe { std::mem::transmute(sym("g_main_loop_run")) };
    let invoke: Invoke = unsafe { std::mem::transmute(sym("g_main_context_invoke")) };
    let context = unsafe { new_context() } as usize;
    GLIB.get_or_init(|| Glib { context, invoke });
    std::thread::Builder::new()
        .name("nimbra-wpe".into())
        .spawn(move || unsafe {
            push(context as *mut c_void);
            run_loop(new_loop(context as *mut c_void, 0));
        })
        .unwrap();
    extern "C" fn trampoline(data: *mut c_void) -> i32 {
        // SAFETY: the box `run` leaked.
        let f = unsafe { Box::from_raw(data as *mut Box<dyn FnOnce() + Send>) };
        f();
        0
    }
    fn run(f: Box<dyn FnOnce() + Send>) -> bool {
        let glib = GLIB.get().unwrap();
        let data = Box::into_raw(Box::new(f)) as *mut c_void;
        unsafe { (glib.invoke)(glib.context as *mut c_void, trampoline, data) };
        true
    }

    let title = html
        .split_once("<title>")
        .and_then(|(_, rest)| rest.split_once("</title>"))
        .map(|(title, _)| title.to_string())
        .unwrap_or_default();
    let started = std::time::Instant::now();
    match futures::executor::block_on(render::render(fns, run, &html, &title, sheet)) {
        Ok(pdf) => {
            std::fs::write(out, &pdf).expect("written");
            eprintln!(
                "{out}: {} KB in {:.1}s",
                pdf.len() / 1024,
                started.elapsed().as_secs_f64()
            );
        }
        Err(error) => {
            eprintln!("failed: {error}");
            std::process::exit(1);
        }
    }
}

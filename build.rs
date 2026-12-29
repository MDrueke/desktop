//! Embeds the translations (`locales/<id>/**/*.ftl`, read by `src/i18n.rs`), builds Linux's
//! WPE WebKit glue (`wpe_glue`), and on Windows gives nimbra.exe its icon and version
//! details (what Explorer, the taskbar and Settings > Apps show).

use std::fmt::Write as _;
use std::hash::Hasher as _;
use std::path::{Path, PathBuf};

fn main() {
    embed_locales();
    wpe_glue();
    drawn_views();
    println!("cargo:rerun-if-changed=assets/windows/nimbra.ico");
    #[cfg(windows)]
    windows_icon();
}

/// `cfg(drawn_views)`: where emails and messages can also be drawn by the app itself, by
/// Blitz and Nimbra's own editor, next to the platform's web view (`webview::switch`,
/// `editor::switch`): Linux, Windows and macOS.
fn drawn_views() {
    println!("cargo::rustc-check-cfg=cfg(drawn_views)");
    if matches!(
        std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("linux" | "windows" | "macos")
    ) {
        println!("cargo:rustc-cfg=drawn_views");
    }
}

/// Building for Windows on Windows only: the resource compiler is the Windows SDK's (and
/// winresource is built only there). A check from a Mac (`cargo xwin clippy`) needs no icon.
#[cfg(windows)]
fn windows_icon() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/windows/nimbra.ico")
        .set("ProductName", "Nimbra")
        .set("FileDescription", "Nimbra")
        .set("InternalName", "nimbra")
        .set("OriginalFilename", "nimbra.exe");
    if let Err(error) = resource.compile() {
        // A build without the SDK's tools still makes a working exe, with the default icon.
        println!("cargo:warning=no icon in nimbra.exe: {error}");
    }
}

/// Writes `OUT_DIR/locales.rs`: `sources(id)`, each of a locale's files by its name under
/// the locale's folder ("settings", "platform/macos") with its text, built in.
fn embed_locales() {
    // Read when the script runs, not built into it: worktrees sharing a target folder
    // share this script's binary, and each must embed its own locales.
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo's CARGO_MANIFEST_DIR");
    let root = Path::new(&manifest).join("locales");
    println!("cargo:rerun-if-changed=locales");
    let mut locales: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("the locales folder")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    locales.sort();
    let mut arms = String::new();
    for locale in locales {
        let id = locale
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a locale id");
        let mut files = Vec::new();
        ftl_files(&locale, &mut files);
        files.sort();
        let mut rows = String::new();
        for file in files {
            println!("cargo:rerun-if-changed={}", file.display());
            let name = file
                .strip_prefix(&locale)
                .expect("under its locale")
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/");
            writeln!(
                rows,
                "        ({name:?}, include_str!({:?})),",
                file.display().to_string()
            )
            .unwrap();
        }
        writeln!(arms, "    {id:?} => &[\n{rows}    ],").unwrap();
    }
    let source = format!(
        "/// A locale's files, by name, with their text.\npub(crate) fn sources(id: &str) -> &'static [(&'static str, &'static str)] {{\n    match id {{\n{arms}    _ => &[],\n    }}\n}}\n"
    );
    let out = Path::new(&std::env::var("OUT_DIR").expect("cargo's OUT_DIR")).join("locales.rs");
    std::fs::write(out, source).expect("locales.rs written");
}

/// Every `.ftl` file under `dir`, in its subfolders too.
fn ftl_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a locale folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            ftl_files(&path, found);
        } else if path.extension().is_some_and(|kind| kind == "ftl") {
            found.push(path);
        }
    }
}

/// Linux's web views (`src/webview/wpe/`) and printing's renderer (`src/print_linux/`): their
/// C files built into one shared library, `libnimbra_wpe.so`, which links WPE WebKit itself
/// (`wpe-webkit-2.0`, `wpe-platform-2.0`, `wpe-platform-headless-2.0` in pkg-config) and which
/// the app opens at its first web view (`src/webview/wpe/loader.rs`). With
/// `NIMBRA_WPE_DIR` (the folder `scripts/wpe-build.sh` makes, as CI and the packs fetch it)
/// pkg-config looks there first, else at the system's (Arch, openSUSE). Found, the app is
/// built with `NIMBRA_WPE_BUILD`; not found, without web views (emails in Nimbra's own
/// reader), unless `NIMBRA_WPE_DIR` asked for it, which fails the build.
///
/// It is left beside the program too, for the packs (`scripts/bundle-linux.sh` and
/// `scripts/appimage.sh`) and to run in place, where it finds WPE WebKit on the system, or
/// through `LD_LIBRARY_PATH="$NIMBRA_WPE_DIR/lib"`. In the packs WPE WebKit is in its own
/// folder, which its RUNPATH names.
fn wpe_glue() {
    println!("cargo:rerun-if-changed=src/webview/wpe");
    println!("cargo:rerun-if-changed=src/print_linux");
    println!("cargo:rerun-if-env-changed=NIMBRA_WPE_DIR");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    let wanted = std::env::var_os("NIMBRA_WPE_DIR").filter(|dir| !dir.is_empty());
    let search = wanted.as_ref().map(|dir| {
        let own = PathBuf::from(dir).join("lib/pkgconfig");
        let mut paths = vec![own];
        paths.extend(
            std::env::var_os("PKG_CONFIG_PATH")
                .iter()
                .flat_map(std::env::split_paths),
        );
        std::env::join_paths(paths).expect("PKG_CONFIG_PATH joined")
    });
    let pkg = |flag: &str| -> Option<String> {
        let mut command = std::process::Command::new("pkg-config");
        command.args([
            flag,
            "wpe-webkit-2.0",
            "wpe-platform-2.0",
            "wpe-platform-headless-2.0",
        ]);
        if let Some(search) = &search {
            command.env("PKG_CONFIG_PATH", search);
        }
        let output = command.output().ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    };
    let (Some(cflags), Some(libs)) = (pkg("--cflags"), pkg("--libs")) else {
        if let Some(dir) = &wanted {
            panic!(
                "NIMBRA_WPE_DIR={}: pkg-config finds no wpe-webkit-2.0 in its lib/pkgconfig",
                dir.display()
            );
        }
        println!("cargo:warning=no WPE web views: pkg-config finds no wpe-webkit-2.0");
        return;
    };
    let mut sources: Vec<PathBuf> = ["src/webview/wpe", "src/print_linux"]
        .iter()
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|kind| kind == "c"))
        .collect();
    sources.sort();
    // What the app and the glue must agree on, the C and its Rust declarations: the app only
    // uses a glue made from the same.
    let mut agreed = std::hash::DefaultHasher::new();
    for file in sources.iter().map(PathBuf::as_path).chain([
        Path::new("src/webview/wpe/loader.rs"),
        Path::new("src/print_linux/render.rs"),
    ]) {
        agreed.write(&std::fs::read(file).expect("the glue's source"));
    }
    let build = format!("nimbra-wpe-{:016x}", agreed.finish());
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo's OUT_DIR"));
    let library = out.join("libnimbra_wpe.so");
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    let built = std::process::Command::new(&compiler)
        .args(["-shared", "-fPIC", "-O2", "-Wall", "-Wno-unused-parameter"])
        .arg(format!("-DNIMBRA_WPE_BUILD=\"{build}\""))
        .args(cflags.split_whitespace())
        .args(&sources)
        .arg("-o")
        .arg(&library)
        // Nothing left undefined (a build error, not one at the first email), and read-only
        // once loaded, as the app is.
        .args([
            "-Wl,-rpath,$ORIGIN",
            "-Wl,--as-needed",
            "-Wl,-z,defs",
            "-Wl,-z,relro,-z,now",
        ])
        .args(libs.split_whitespace())
        .status();
    if !built.is_ok_and(|status| status.success()) {
        panic!("building the WPE glue with {compiler} failed");
    }
    // The program's folder: `OUT_DIR` is under its `build`. Removed first, as a running app
    // may have the old one open.
    let beside = out
        .ancestors()
        .find(|dir| dir.ends_with("build"))
        .and_then(Path::parent)
        .expect("cargo's build folder")
        .join("libnimbra_wpe.so");
    let _ = std::fs::remove_file(&beside);
    std::fs::copy(&library, &beside).expect("the WPE glue beside the program");
    println!("cargo:rustc-env=NIMBRA_WPE_BUILD={build}");
}

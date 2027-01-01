# Platforms

Nimbra is built for macOS first. The same code builds for Windows (a work in progress on
the `poc/windows` branch), and Linux is the next system it should run on. This page says how
the app keeps one codebase across them, and what each part does on each system.

## The rule: the app says what, a platform file says how

Screens, settings, mail and keys are written once. Whatever differs between systems sits
behind a small module with one function or type per capability, and the system-specific
code lives in that module only:

- **One module per capability.** The rest of the app calls `folders::data()`,
  `webview::HtmlView::place(...)` or `t!("key")` and never asks which system it is on.
- **`cfg` inside the module, not at the call site.** A screen does not grow
  `#[cfg(target_os = "windows")]` branches. When a capability has no equivalent on a
  system, its module gives a version that does nothing, or the closest fallback, with the
  same signature.
- **A file per platform when the code is large.** `src/webview/` has `mod.rs` (what every
  platform shares, and the contract each one keeps), `macos.rs`, `windows.rs` and
  `other.rs` (the fallback for systems with no version yet). Small differences stay in one
  file with `cfg` on the few lines that differ (`src/folders.rs`).
- **macOS behaviour does not change** to make room for another system. A platform file
  matches the Mac's behaviour with its own system's means. Shared code that is moved out
  of a Mac file must compute the same results (keep or add a test that says so).
- **Tests run on every system's CI.** A test that spells out something that differs by
  system (a key's label, a binding) states the expectation per system, or is marked
  `#[cfg(target_os = "macos")]` with a twin for the others.

Linux runs natively on Wayland in a Wayland session and on X11 in an X11 one (`NIMBRA_X11=1`
holds it to X11, through XWayland). The emails are WPE WebKit, rendered offscreen and drawn
by the app (`src/webview/wpe/`), on both. See "Building and testing on Linux" and
"Wayland" below.

## What differs, and where

| Capability | Module | macOS | Windows | Linux |
| --- | --- | --- | --- | --- |
| App folders | `src/folders.rs` | `~/Library/Application Support`, `~/Library/Caches` | `%APPDATA%`, `%LOCALAPPDATA%` | XDG folders |
| Sign-ins | nimbra-core (`keyring`) | Keychain | Credential Manager | the Secret Service (GNOME Keyring, KWallet) |
| Words that name the computer | `locales/<id>/platform/` (`src/i18n.rs`) | this Mac, the Keychain, ⌘ | this PC, Credential Manager, Ctrl | this computer, the login keyring, Ctrl |
| Key labels | `src/shortcuts.rs` (`shown`, `glyph`) | ⇧⌘B | Ctrl+Shift+B | as Windows |
| `cmd` in key bindings | GPUI (`patches/gpui.patch`) | ⌘ | Ctrl | Ctrl |
| Emails in their own formatting | `src/webview/` | WKWebView | WebView2 | WPE WebKit rendered offscreen and drawn by the app (`wpe/`), or Blitz (`blitz/`), a Rust engine that lays out and paints the email itself, when chosen in Settings › Reading › Email renderer and wherever WPE WebKit can't run |
| Selected text for a middle click | `src/primary.rs` | none | none | the primary selection, offered once the mouse button is let go, never from a password field |
| Message editor | `src/editor.rs` | WKWebView | WebView2 | WPE WebKit, drawn by the app as the emails are (`webview::wpe::editor`), or Nimbra's own editor (`src/rich_editor/`), drawn by GPUI with no web view, when chosen in Settings › Composing › Message editor and wherever WPE WebKit can't run |
| System events (links, wake, appearance) | `src/integration.rs`, `src/freedesktop.rs`, `src/network_windows.rs` | AppKit | the network; not yet the rest | logind, NetworkManager, the Settings portal; the appearance from GPUI |
| Notifications | `src/notify.rs`, `src/notify_windows.rs`, `src/freedesktop.rs` | UserNotifications | toasts; a click comes back as a `nimbra:` link | Desktop Notifications over D-Bus (`freedesktop::notifications`) |
| Unread count on the app's icon | `src/system.rs`, `src/taskbar.rs`, `src/tray_badge_windows.rs`, `src/freedesktop.rs` | the Dock's badge | a red count over the taskbar button and on the tray icon | Unity's LauncherEntry signal (GNOME's dock, KDE, Plank) |
| Open at login | `src/system.rs`, `src/freedesktop.rs` | Login Items | not yet | an XDG autostart entry |
| Sidebar glass | `src/blur.rs`, `src/wallpaper.rs`, `src/wallpaper_windows.rs`, `src/erase.rs` | blurred wallpaper | blurred wallpaper, drawn by the app; flat without transparency effects | the desktop's blur on Wayland, else flat |
| Updates | `src/update.rs`, `src/update_windows.rs` | the DMG, checked by its Developer ID signature | the installer, checked by Nimbra's own Ed25519 signature | the package manager, or itself for the tarball and the AppImage |
| Apple Contacts | `src/system_contacts.rs` | Contacts framework | none | none |
| Window frame and title bar | `src/main.rs`, `src/csd.rs`, GPUI | the app's own | the system's | the system's; on a Wayland desktop that draws none (GNOME), the app's own |
| One copy running | `src/one_instance.rs` | macOS's own | a named mutex; a second launch hands its `nimbra:` or `mailto:` link to the first's message-only window (`WM_COPYDATA`), else brings it forward | a Unix socket in `$XDG_RUNTIME_DIR`; a second launch hands over its `mailto:` or `nimbra://message/` link |
| Another app icon (Settings › Appearance) | `src/app_icon.rs` | the Dock's, kept while closed by the Dock tile plug-in (`macos/DockTile`) | not offered | not offered |
| Icon and version of the program | `build.rs`, `assets/windows/nimbra.ico` | the bundle (`scripts/bundle-macos.sh`) | resources in nimbra.exe | the desktop file and icons (`linux/`) |
| Installing | `scripts/bundle-macos.sh`, `windows/installer.iss` | a DMG | an installer for this user (Inno Setup) | a .deb, an .rpm, a tarball and an AppImage (`scripts/bundle-linux.sh`, `scripts/appimage.sh`, `linux/`) |

## Emails in their own formatting

`src/webview/mod.rs` lists what every platform's view must do. How each system does it:

| What | macOS (`macos.rs`) | Windows (`windows.rs`) | Linux, WPE (`wpe/`) |
| --- | --- | --- | --- |
| The mail's scripts | blocked by the page's policy, and the web view's JavaScript off | blocked by the page's policy (JavaScript is on for Nimbra's own scripts: WebView2 runs none of their listeners without it) | blocked by the page's policy, and WPE's page JavaScript off (`enable-javascript-markup`); Nimbra's own scripts still run |
| Remote content, forms, `<base>`, `<link>` | blocked by the page's policy (shared) | the same | the same |
| Links | a click goes to the browser, `mailto:` to Nimbra's composer, nothing else leaves (WebKit's navigation type) | the same (WebView2's `IsUserInitiated`) | the same (WebKit's navigation type and user gesture) |
| Downloads, pop-ups | refused | refused | refused |
| Shown inside its column | a clipping view around the web view | the view window's region | drawn by the app as part of its frame, clipped as anything it draws |
| What the app draws on top (a floating reply) | a mask with a click-through view | a hole in the region (clicks there reach the app) | drawn after the email, over it: no hole |
| The sidebar sliding over it | the clip stops short of it | the region stops short of it | drawn over it |
| Scrolling over it | up and down go to the conversation (AppKit) | the same (the page hands the wheel to the app) | up and down are GPUI's own scroll, left to the conversation; sideways goes to the page |
| Very tall emails | one view as tall as the email | a view at most 4000 pt tall, its page scrolled to the part on screen | as Windows, at most 3000 pt (and 8192 pixels) tall; each frame says where its page was scrolled to and is drawn there |
| Theme | the view's appearance | DevTools media emulation, this view only | WPE's dark-mode setting, which sets `prefers-color-scheme` |
| Darkening light mail | `dark_mail.js` in its own WebKit world, put in for pages to darken | `dark_mail.js` in every page, acting only on a page carrying this view's random mark | as Windows |
| Its picture while things move | WebKit snapshot (TIFF) | WebView2 preview capture (PNG) | none needed: the app draws the email in step |
| Copy, print | WebKit's own | WebView2's own; the print page sets the paper's margins | WebKit's own copy, into the app's clipboard; printing through a PDF and the desktop portal's dialog (`print_linux`) |
| Its process going | reported, the view is made again | the same | the same |
| Right-click | the web view's own menu; on a picture, Nimbra's Save image as… and Open image stand in for WebKit's (`macos::picture`) | the web view's own menu; on a picture, Nimbra's Save image as…, Copy image and Open image stand in for WebView2's (`windows::picture`) | Nimbra's own menu (`Menu::Email`): Open link, Copy link, a picture's items, Copy, Select all; never WebKit's |

WPE's glue (`wpe/glue.c`, and printing's `print_linux/wpe_print.c`) is C, built by
`build.rs` into a shared library, `libnimbra_wpe.so`, that links WPE WebKit (`wpe-webkit-2.0`,
`wpe-platform-2.0` and `wpe-platform-headless-2.0` in pkg-config, from `NIMBRA_WPE_DIR`
first when it is set) and is left beside the binary. The app opens it at its first web view
(`wpe/loader.rs`), so WebKit costs a launch nothing: from `../lib/nimbra` (the packages), else
from beside the binary (a build run in place), and only the one of its own build (both carry
an id made from the glue's sources: a package updated while Nimbra runs replaces the file).
When it can't, the log says why and emails show in Nimbra's own reader. A build without WPE
WebKit's files still builds, with no web views.
WPE WebKit always runs its web and network processes in bubblewrap, and ends the app when
it can't start them: before the first view, Nimbra checks that `/usr/bin/bwrap` and
`/usr/bin/xdg-dbus-proxy` are there, that bubblewrap runs, and that the proxy starts with only
the folders WebKit's sandbox gives it (`wpe::sandbox`; on NixOS its libraries are in
`/nix/store`, which is not one of them). If not, it
keeps its own reader and plain editor and says why in the log; it never turns the sandbox
off (with `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS` set by whoever started it, there is
nothing to check).

## Links to an email

A link to an email (`nimbra://message/<Message-ID>`, core's `docs/links.md`) opens it in a
window of its own (`src/message_links.rs`, from `Event::OpenUrls`). Each system hands it to
Nimbra as it hands over a `mailto:` link:

- **macOS**: `CFBundleURLTypes` in the bundle's Info.plist names `nimbra` beside `mailto`
  (`scripts/bundle-macos.sh`); AppKit gives the link to the running app (`on_open_urls`).
- **Windows**: the `nimbra:` protocol notifications already use (`HKCU\Software\Classes\nimbra`,
  `notify_windows::register`). A link to an email is opened as a link from any other app
  (`notify_windows::take`), with no key: it only opens. A notification's needs its key.
- **Linux**: `x-scheme-handler/nimbra` in the desktop file's `MimeType` and the metainfo
  (`linux/`); a second launch hands the link to the running Nimbra over its socket
  (`one_instance`).

`one_instance::links_in` takes a link to an email as it takes a `mailto:` one, and nothing
else: a link Nimbra doesn't read only brings it forward.

## Notifications on Windows

`src/notify_windows.rs` gives a toast what the Mac's banner has: the sender and subject, the
sender's picture in a circle, Archive and Mark as Read, one per thread (shown again, it
replaces the one before), grouped by account, taken away when the thread is read or
archived in Nimbra, and Nimbra's own chime.

- Nimbra names itself to Windows at start, for this user (`HKCU`): its toasts' name and
  icon under the id `com.riangle.nimbra` (the Start menu shortcut carries the same id),
  and the `nimbra:` link a toast opens. The installer takes both away on uninstall.
- A click opens that link. Windows starts `nimbra.exe` with it; a second Nimbra hands it
  to the running one through a message-only window and ends. The link carries a random key
  kept in `%APPDATA%\Nimbra\notification-key`, and a link without it only brings Nimbra
  forward, so a web page opening `nimbra:` links can't archive anything.
- Windows plays only its own sounds for an app outside the Store, so the toast is silent
  and Nimbra plays `assets/sounds/mail.wav` itself, unless Windows is in Do not disturb, a
  presentation or a full-screen game.
- Settings › Notifications says when Windows has turned Nimbra's toasts off (Settings ›
  System › Notifications).

## Building and testing on Windows

CI builds, lints and tests on `windows-latest` (`.github/workflows/windows.yml`) and
uploads `nimbra.exe` (unsigned). Building on a PC needs Rust (MSVC), the Visual Studio Build
Tools, Strawberry Perl and NASM: `cargo build --release --features vendored-openssl`. From a Mac, `cargo xwin clippy --target x86_64-pc-windows-msvc` type-checks
the Windows build without linking it.

### Portable copy

On Windows, Nimbra can keep everything in one folder of its own instead of `%APPDATA%` and
`%LOCALAPPDATA%`, for someone who wants it on another drive or a USB stick, or who doesn't
want programs in their profile. Each release has `Nimbra-Portable-<version>.zip` (and
`Nimbra-Portable.zip`, always the newest): `nimbra.exe`, `nimbra-mcp.exe` and an empty file
named `portable`. Unzipped into a folder, Nimbra keeps its settings and the encrypted mail
store in `Data` in that folder, and the cache, the log and WebView2's files in `Cache`. The
settings file someone edits by hand (`preferences.json`, [guide](guide.md#the-settings-file))
is in `Data` too. Or
set `NIMBRA_HOME` to an absolute folder, which is then used the same way, with or without
the file. `src/folders.rs` (`portable_root`) decides it once at start; everything that writes
asks `folders::data()` and `folders::cache()`, so nothing else changes, and assistants are
kept out of those folders as out of the usual ones (`src/mcp/local.rs`). It is Windows only:
on a Mac the engine keeps its own folders (`folders::install` tells it none), so the store
would not follow, and Linux has the tarball.

The copy works on this PC, not carried to another. The sign-ins and passwords, and the key
that opens the encrypted store, stay in Windows' Credential Manager, for this Windows user:
on another PC, or as another Windows user, the folder's store can't be opened and its
sign-ins aren't there. Also outside the folder: the `HKCU` entries for notifications and `nimbra:`
links, and short-lived files in `%TEMP%`. A portable copy doesn't register as a mail app.

The profile's access list keeps `%APPDATA%` to its user, but a portable copy's folders would
inherit theirs from wherever the copy is, and a drive's root lets every signed-in user
change what is in it (`settings.json` names the servers a password is sent to). So at start
`Data` and `Cache` get an access list of their own: this user, the system and
administrators, and no one else (`folders::keep_to_this_user`). That is done once; a folder
whose list is already its own is left as it is. A drive with no access lists (FAT, exFAT)
can't keep one: that goes in the log, the window says so once (`app-portable-unguarded`,
then `Data\unguarded-told` keeps it from saying it again), and the folders are used as they
are.

A portable copy updates itself from the same feed as the installer's (below), from the zip.
When its folder can't be written to, it only says a new version is there, and its Update
opens the download page.

### Installer

CI builds `Nimbra-Setup-<version>.exe` from `windows/installer.iss` (Inno Setup 6) and
uploads it as `nimbra-windows-setup`. It installs for the signed-in user only, in
`%LOCALAPPDATA%\Programs\Nimbra`, so it needs no administrator password, and adds Nimbra to
the Start menu (a desktop shortcut if chosen) and to Settings > Apps for uninstalling.
Mail and settings stay in `%APPDATA%\Nimbra` and are kept when Nimbra is uninstalled.

- Like the Mac release, the build carries the Google and Microsoft sign-in clients and the
  usage counts' write-only key, from the repository secrets `NIMBRA_GOOGLE_CLIENT_ID`,
  `NIMBRA_GOOGLE_CLIENT_SECRET`, `NIMBRA_MICROSOFT_CLIENT_ID` and `NIMBRA_POSTHOG_KEY` (the
  same values as `~/.config/nimbra/oauth.env` and `build.env`). Launches are counted with
  `os` = `windows`, Mac ones with `macos` (`src/usage.rs`).
- `nimbra.exe` is built with the C runtime inside (`+crt-static`), so no Visual C++
  Redistributable is needed.
- WebView2 is part of Windows 11. On a PC without it, the installer runs Microsoft's
  WebView2 setup, which CI downloads and checks is signed by Microsoft.
- A running Nimbra is asked to quit before its files are replaced, so the same installer
  updates it (`/VERYSILENT` for the updater, with `/RELAUNCH=1` to open it again after).
- The installer registers Nimbra, for this user, as a mail app for `mailto:` links
  (`src/mail_app_windows.rs`): the ProgID `Nimbra.Url.mailto` under
  `HKCU\Software\Classes` (opening `"nimbra.exe" "%1"`), its Capabilities under
  `HKCU\Software\Clients\Mail\Nimbra` with `URLAssociations\mailto` set to that ProgID,
  and the `Nimbra` value under `HKCU\Software\RegisteredApplications` that points at them.
  Uninstalling takes them away. Windows then lists Nimbra in Settings › Apps › Default apps,
  but never lets an app make itself the default, so the installer doesn't try: Settings ›
  General › Default mail app opens `ms-settings:defaultapps?registeredAppUser=Nimbra`, where
  the user picks it, and reads the choice (`UrlAssociations\mailto\UserChoice`) again when
  Nimbra is back in front. A copy that wasn't installed leaves the row out.
- A link starts `nimbra.exe` with it. The first Nimbra opens a composer for it; a second one
  hands it to the Nimbra already running through the same message-only window a
  notification's `nimbra:` link takes (`src/notify_windows.rs`, `WM_COPYDATA`), which brings
  that one forward and opens the composer there. Only `mailto:` links up to 8 KB are taken,
  from the arguments and from the window both: nothing else a launch carries is acted on.

To build it on a PC: install Inno Setup 6, put `nimbra.exe` and `MicrosoftEdgeWebview2Setup.exe`
in a folder, then `ISCC /DAppVersion=<version> /DSourceDir=<folder> windows\installer.iss`.
Signing, when it is set up, signs `nimbra.exe` before it goes into the installer, and then
the installer.

### Updates

A Windows build updates itself like the Mac app, every few hours and from Settings, but
from a feed of its own: `latest-windows.json` on the newest (not pre-) GitHub release,
read through `releases/latest/download/`. The Mac's `latest.json` and its feed on
nimbra.me are unchanged.

- On a release tag, the `publish` job in `.github/workflows/windows.yml` attaches
  `Nimbra-Setup-<version>.exe`, a copy named `Nimbra-Setup.exe` (the website's download,
  through `releases/latest/download/`), the portable copy's `Nimbra-Portable-<version>.zip`
  and `Nimbra-Portable.zip`, and `latest-windows.json` to the release, and adds the
  installers and the zips to its `SHA256SUMS.txt`. The manifest holds
  the version, the installer's address and SHA-256, and an Ed25519 signature of
  `nimbra-windows-update\nversion=<version>\nsha256=<sha256>\n`. The job waits for
  the macOS release workflow to make the release first. The tag only builds once this workflow is
  on the tagged commit (main).
- The private key is the `NIMBRA_WINDOWS_UPDATE_KEY` secret of the `windows-release`
  environment, seen by that job only and only for a release tag, with a copy kept off the repo
  by the owner ([Releasing](releasing.md#on-github)). The public key is built in (`KEY` in
  `src/update_windows.rs`). Losing the private key means a new key, and every PC
  installing the next version by hand once.
- Nimbra downloads the installer, keeps it only if the checksum and the signature match,
  and runs it quietly once it quits. Only a copy the installer put in place updates itself
  this way (it has `unins000.exe` beside it).
- A portable copy reads the manifest's `portable` entry instead: the zip's address,
  SHA-256 and an Ed25519 signature of `nimbra-windows-portable\nversion=<version>\nsha256=<sha256>\n`
  (a text of its own, so the installer's signature never passes for the zip's). Nimbras
  from before the entry skip it. The checked zip's two programs wait in `Cache\update`; once
  Nimbra quits, each old program is renamed to `<name>.old` (Windows lets a running program
  be renamed, not replaced) and the new one renamed in, all or none: a step that fails puts
  every old one back (`swap` in `src/update_windows.rs`). Asked to restart, it starts the new
  `nimbra.exe`, which waits for the old one to end (`NIMBRA_UPDATED_FROM`). The `.old` files
  are removed at the next start. The programs in the zip are the `sign` job's when signing
  is on.
- This stands apart from Microsoft signing below: once that is on, the installer is
  signed as well, and the update check stays the same.

### Signing

Windows has no notarization: a signed `nimbra.exe` (Authenticode) shows Nimbra's name as its
publisher, and SmartScreen stops warning once signed downloads have built a reputation.
CI signs with Azure Artifact Signing (formerly Trusted Signing), where Microsoft holds the
key and checks who we are. Nothing secret is stored in the repo or in GitHub: the `sign`
job in `.github/workflows/windows.yml` signs in to Azure with GitHub's short-lived OIDC
token, and Azure accepts it only from this repo's `windows-signing` environment.

The job is off until the repository variable `WINDOWS_SIGNING` is `on`. To set it up:

1. In Azure, an Artifact Signing account and a Public Trust certificate profile, once the
   organization's identity validation is approved.
2. An app registration (Microsoft Entra ID) with a federated credential for GitHub:
   organization `nimbra-mail`, repository `desktop`, entity type Environment,
   environment `windows-signing`. Give it the **Artifact Signing Certificate Profile
   Signer** role on the certificate profile, and nothing else.
3. In GitHub, the `windows-signing` environment, limited to the branches that may sign
   (deployment branches), with secrets `AZURE_CLIENT_ID`, `AZURE_TENANT_ID` and
   `AZURE_SUBSCRIPTION_ID`, and variables `ARTIFACT_SIGNING_ENDPOINT` (the account's
   region, such as `https://weu.codesigning.azure.net/`), `ARTIFACT_SIGNING_ACCOUNT`
   and `ARTIFACT_SIGNING_PROFILE`.
4. The repository variable `WINDOWS_SIGNING` = `on`.

The signed file is uploaded as `nimbra-windows-signed`; the job fails unless Windows reads
its signature as valid and timestamped. An installer, once there is one, is signed the
same way after it is built.

## Building and testing on Linux

Nimbra on Linux draws through Wayland in a Wayland session and through X11 in an X11 one:
GPUI is built with both, and connects to `WAYLAND_DISPLAY` when it is set, else to
`DISPLAY` (`src/session.rs`). The emails are WPE WebKit 2.0's, drawn by the app on both
(see "WPE WebKit" below for where it comes from). It is built and tested on Ubuntu 24.04.
The build needs, from apt:

```sh
sudo apt install build-essential pkg-config cmake clang perl libssl-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libx11-xcb-dev \
  libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev \
  libfontconfig-dev libfreetype-dev \
  libglib2.0-dev libsoup-3.0-dev libdbus-1-dev libzstd-dev
```

Then `scripts/gpui-patch.sh sync` once, and `cargo run` or `cargo build --release`, as on a
Mac. OpenSSL comes from the system (`libssl3`): no `vendored-openssl` here.

On X11 the interface's scale comes from `Xft.dpi` (192 is 2×), or `GPUI_X11_SCALE_FACTOR` when set.
Under XWayland with neither, it is 1, as for GTK and Qt apps: XWayland gives each monitor's
physical size, not the scale the desktop was set to (`patches/gpui.patch`).

In a virtual machine with a virtio GPU (render node vendor `0x1af4`: QEMU, UTM), Mesa's virgl
OpenGL driver passes GPUI's surface check but never presents a frame, so the window would stay
empty. `main` sets `LIBGL_ALWAYS_SOFTWARE=1` there (software OpenGL, llvmpipe), unless it is
set already, and logs it (Settings › Diagnostics). A VM Vulkan driver (Venus) is still taken
first when there is one. Physical hardware never reports that vendor, so nothing changes there.

WPE WebKit draws emails with the processor, straight into shared memory: the app reads the
pixels back anyway, and drawing them on the GPU costs tens of megabytes a page. The editor is
drawn on the GPU, and so is an email with 3D transforms or `backdrop-filter`, which the
processor would draw differently (`needs_gpu` in `webview::wpe::view`); such an email's
frames are held to 60 a second (`pace_rendered` in `glue.c`).

That GPU is of WebKit's own choosing unless the app names one, and its choice (Mesa's default
render node) can be the processor's graphics on a PC that also has a graphics card. With more
than one GPU, the app names the windows' one (`webview::wpe::gpu`): `GPUI_DEVICE_ID`'s when
set, else the display server's (GPUI's `compositor_gpu`, Nimbra's patch). WebKit then hands
frames over as linear ARGB8888 GPU buffers (`glue.c` offers that one format) instead of shared
memory, read the same way. With one GPU nothing is named and frames come in shared memory, as
before. The log says which (`web views' frames come in …`). WebKit's own
`WPE_DRM_DEVICE=/dev/dri/renderD128` forces the GPU-buffer path on any machine, to try it.

### Wayland

In a Wayland session the app's windows are Wayland ones (`hyprctl clients` says
`xwayland: false`, `xprop` can't pick them). `NIMBRA_X11=1` (any value but empty or 0) holds
GPUI to X11 instead, through XWayland, to compare the two: only GPUI is told, so a browser
or an attachment's app Nimbra opens still gets the session's Wayland display. What differs:

| What | X11 (and XWayland) | Wayland |
| --- | --- | --- |
| Emails and the editor | the emails and the message editor WPE's, drawn by the app (`webview::wpe`) | the same WPE emails and editor: its input method through text-input-v3 (GPUI's input handler), its copies with their HTML on the Wayland clipboard, its menu an xdg_popup. Nothing of the app uses X11, so it stays off XWayland |
| Where a window opens | where it was, from `window.json` | where the compositor puts it, at the size it was: a Wayland window can't place itself or learn where it is. Every window is opened at 0, 0 (`ui::app_window`), and the place kept from an X11 session is left in `window.json` as it was |
| Pop-ups (Snooze's menu, text size, address suggestions, Settings' account picker) | windows of their own, placed on the screen | the compositor's pop-ups of the window in front (xdg_popup, `popup::open`), at their place in it, slid back onto the screen at an edge, moving with the window. One that takes the keyboard grabs the pointer as a menu does (a click in another app closes it), and keys pressed in the window under it are passed to it as well, for a desktop that leaves the keyboard there (sway). A click in another of the app's windows closes it (`csd::presses`). The notices and the main menus are drawn in the window, as on X11 |
| Sidebar that hides itself | the pointer from X (`x11::pointer_in`), also past the window's edge | the window's own pointer, and whether it is in the window: one that left fast from near the left edge counts as past it (`autohide::left_by`) |
| A click outside a menu over an email | GPUI sees it, the WPE views being part of the window | GPUI sees it |
| Title bar | the desktop's | the desktop's where it draws one (KDE, Hyprland, sway: GPUI asks for it). GNOME draws none, and there each window draws its own frame (`csd`): dragging the top bar moves it once the pointer has gone 4 points (Wayland's move takes the pointer at once, so a click on a button in the bar would have been lost), a double click maximizes it, a right click opens GNOME's window menu, a 6-point band along the edges resizes it (not when maximized or tiled to that edge), and a close button sits at the right of the top bar, named as the menu's Close Window. Settings and the shortcuts, with no bar of their own, take a press along their top as one |
| Scale | `Xft.dpi`, or each monitor's under XWayland (`patches/gpui.patch`) | each monitor's own, fractional (GPUI's wp-fractional-scale); the X11 patch does not run. A window's last row or column of pixels can be half in it (751 points at 1.5 are 1126.5 pixels): each window draws its colour a point past its edges, under the rest (`ui::backdrop`) |
| The print dialog (the desktop portal's) | over the window that asked, by its X11 id | over the window that asked, by a handle exported for it (xdg-foreign, `print_linux::parent`); the main window when that is a pop-up (`popup::anchored_popup`), which can't be exported. On its own where the desktop exports nothing |
| Bringing the window forward (a second launch, the tray, a notification) | X11 focus | an xdg-activation request with the token of what the person acted on, when there is one (`activation`): a second launch hands over its `XDG_ACTIVATION_TOKEN` (or `DESKTOP_STARTUP_ID`) with its links (`one_instance`), a notification server sends `ActivationToken` before the click, a tray that makes one (KDE's) calls `ProvideXdgActivationToken`. Without one, most compositors mark the window as wanting attention rather than raising it |
| Blur behind the window | none: the windows are opaque (`ui::main_window_background`), and the app draws the blurred desktop picture in the sidebar itself (`wallpaper_windows`) | behind the sidebar only (`erase::sidebar`), where the desktop says it blurs (`gpui_platform_linux::background_blur`, followed as it changes); else as on X11 |

Unchanged on Wayland, through GPUI and D-Bus: the clipboard (and the primary selection),
the input method (text-input-v3), cursor shapes, files dropped on the window, the file
pickers (the desktop portal), the light or dark look (the Settings portal), notifications,
the tray (StatusNotifierItem), the unread count on the dock, and open at login.

CI builds, lints and tests on `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (arm64)
(`.github/workflows/linux.yml`). The tests need no display. Each build packs the .deb, the
.rpm and the tarball, checks the desktop file and the metainfo, installs the .deb to see its
dependencies resolve, and uploads them as `nimbra-linux-x86_64` and `nimbra-linux-aarch64`.
`check-rpm` then installs the .rpm in a `fedora:latest` container and checks that every
library the binary and WPE WebKit link resolves. Both checks also open an email of the sample
mail (`scripts/check-opens-email.sh`), as Nimbra starts without WPE WebKit too. Both jobs that
build take WPE WebKit (below) from its release, checked by the SHA-256 in `linux/wpe.lock`; no
Linux job builds WebKit.

### WPE WebKit

The web views are WPE WebKit's with the WPE Platform API (`wpe-webkit-2.0` and
`wpe-platform-2.0` in pkg-config, WPE 2.50 or newer), which Nimbra draws itself. Few systems ship it (December 2026):

| System | WPE WebKit | WPE Platform API |
| --- | --- | --- |
| Ubuntu 22.04 | 2.36 (`libwpewebkit-1.0-3`, universe) | no |
| Ubuntu 24.04 and newer | none | no |
| Debian 12 | 2.38 (`libwpewebkit-1.1-0`) | no |
| Debian 13 | 2.48 (`libwpewebkit-2.0-1`) | too old |
| Debian testing and unstable | 2.54 | yes |
| Fedora | none (the package was retired after Fedora 32) | no |
| openSUSE Tumbleweed | 2.54 (`libWPEWebKit-2_0-1`) | yes |
| Arch | 2.54 (`wpewebkit`) | yes |

So Nimbra builds it, once per WPE version and machine, and every package carries it.
`scripts/wpe-build.sh` downloads the release from wpewebkit.org, checks it by its SHA-256
and by its PGP signature (the keys published at wpewebkit.org/release/verify, in
`linux/wpewebkit/signing-keys.gpg`), applies `patches/wpewebkit-relocatable.patch`, and
builds it with the options in `linux/wpewebkit/nimbra.cmake`: the WPE Platform API with its
headless platform only (Nimbra brings its own display), spell checking (Enchant),
accessibility (ATK and AT-SPI), AVIF, WOFF2 and color management, and no GStreamer, audio,
video, WebRTC, gamepads, WebDriver or legacy libwpe. It prints the folder it made:

```
<folder>/lib/libWPEWebKit-2.0.so.1
<folder>/lib/wpe-webkit-2.0/WPEWebProcess, WPENetworkProcess, WPEGPUProcess
<folder>/lib/wpe-webkit-2.0/injected-bundle/libWPEInjectedBundle.so
<folder>/lib/<libraries named differently across systems>   ICU, libxml2, libjpeg, AVIF and its codecs, WOFF2
<folder>/lib/libenchant-2.so.2, <folder>/lib/enchant-2/     Enchant and its Hunspell module (with libhunspell)
<folder>/lib/pkgconfig, <folder>/include                   to build Nimbra against it
```

The folder moves as a whole. WebKit looks for its helper processes and injected bundle in a
path fixed when it is built; the patch makes it look beside the library it was loaded from
first (`<lib>/wpe-webkit-2.0/`), and lets its sandbox see that folder, so the same build works
in `/usr/lib/nimbra`, in `~/.local/lib/nimbra` and inside an AppImage, with no variables and
no working-folder tricks (`WEBKIT_EXEC_PATH` only exists in WebKit's developer builds). Every
file's RUNPATH points inside the folder; what it takes from the system (glibc, GLib, libsoup,
HarfBuzz, fontconfig, the graphics libraries, ATK, GnuTLS through glib-networking)
has the same name on every supported system.

Spell checking needs care. A distribution's Enchant looks for its dictionary modules in that
distribution's own folder (Ubuntu's in `/usr/lib/x86_64-linux-gnu/enchant-2`), so a copy taken
from Ubuntu finds none on Fedora or Arch and spell checking silently does nothing. The script
builds Enchant 2.3.2 (Ubuntu 22.04's, pinned by its SHA-256; Enchant signs nothing) with
its Hunspell module only into the folder, patched (`patches/enchant-relocatable.patch`) to
look for the module beside itself, and for the dictionaries where the system keeps them
(`/usr/share/hunspell` and the XDG data folders, which AppRun keeps). The dictionaries are the system's: the .deb recommends
`hunspell-en-us | hunspell-dictionary` (every Hunspell dictionary provides the latter), the
.rpm `(hunspell-en-US or myspell-en_US)` (Fedora's and openSUSE's names), the PKGBUILD has
`hunspell-en_us` as an optional dependency.

FreeType is the system's too, but not the headers WebKit is built with. FreeType 2.13.0 made
the structs color emoji fonts in the COLRv1 format are read into larger, under the same
library name, so a WebKit built with Ubuntu 22.04's headers (2.11.1) crashed on the first
emoji where the library is newer and the emoji font is COLRv1 (Fedora). The script builds with
FreeType 2.13.3's headers, pinned by their SHA-256, and `patches/wpewebkit-colrv1.patch` stops
a build with older ones and leaves COLRv1 fonts' colors out where the system's library is older
than 2.13 (Ubuntu 22.04, Debian 12), whose own emoji fonts are bitmaps.

It is built once per version, not on every push (a WebKit build takes hours), and pinned:

- `linux/wpe.lock` names the version, its tarball's SHA-256, a build number (a new one for a
  change to the options or the patches), and the SHA-256 of the built folder for each machine.
- `.github/workflows/wpe.yml`, run by hand only (inputs: `version`, the lock's
  `<version>-<build>`, and `publish`), builds it with `scripts/wpe-build.sh` in an Ubuntu
  22.04 container pinned by its digest (glibc 2.35, so the AppImage can carry it too) on the
  x86_64 and the arm64 runner, after freeing their disks, four compile jobs at a time for
  their memory. It uploads `wpewebkit-<version>-<build>-linux-<arch>.tar.xz` and its
  `.sha256` as the run's artifacts; with `publish`, it also attaches them, with a build
  attestation, to this repo's release `wpe-<version>-<build>`: a pre-release, never
  "latest", so the website and the updaters never take it for Nimbra's. It never replaces a
  release that exists. GitHub offers a manual workflow only once it is on the default branch.
- `scripts/wpe-fetch.sh` downloads the one the lock pins for this machine, checks its SHA-256
  and unpacks it. The Linux workflow, the release, `scripts/bundle-linux.sh` and
  `scripts/appimage.sh` use it; until the lock pins one, CI builds without WPE WebKit.
- `scripts/wpe-bump.sh` moves to a new version: `source <version>` checks the tarball's
  signature and writes the version, its SHA-256 and the build number to the lock; after
  that is committed and pushed, `build` runs the workflow
  on the branch, waits for it, and pins the two SHA-256s (`pin` alone does that last step).
  Commit the lock again.

The WPE 2.0 API always runs the web and network processes in WebKit's bubblewrap sandbox,
with the system's `/usr/bin/bwrap` and `/usr/bin/xdg-dbus-proxy`: the packages depend on
`bubblewrap` and `xdg-dbus-proxy`. bubblewrap needs unprivileged user namespaces; Ubuntu
24.04 and newer allow them only to programs with an AppArmor profile that says so, so the .deb
installs `/etc/apparmor.d/nimbra` (unconfined, `userns`, as Ubuntu's own profile for
Epiphany).

A package for a system that keeps these programs elsewhere, such as NixOS, builds both WebKit
and Nimbra for it. Nimbra's side is three variables, read only when it is built:

| Variable | What | Must match, in the package's WebKit |
| --- | --- | --- |
| `NIMBRA_BWRAP` | bubblewrap's absolute path | CMake's `BWRAP_EXECUTABLE` |
| `NIMBRA_DBUS_PROXY` | xdg-dbus-proxy's absolute path | CMake's `DBUS_PROXY_EXECUTABLE` |
| `NIMBRA_SANDBOX_FOLDERS` | more folders its sandbox shows, separated by colons (`/nix/store`) | a patch to `BubblewrapLauncher.cpp` that binds them, read-only |

They only tell Nimbra's check what that WebKit does. Setting them does not change WebKit or
open its sandbox: with the prebuilt WebKit, which has the `/usr/bin` paths and does not show
`/nix/store`, the check could pass and the first email would then end the app.

To build Nimbra against it:

```sh
wpe="$(scripts/wpe-fetch.sh)"     # the pinned build
PKG_CONFIG_PATH="$wpe/lib/pkgconfig" LD_LIBRARY_PATH="$wpe/lib" cargo run
```

To build WPE WebKit itself, as the workflow does, on any machine with Podman or Docker
(`linux/wpewebkit/build-deps.sh` lists what Ubuntu 22.04 needs for it):

```sh
podman run --rm -v "$PWD:/src:ro" -v "$PWD/target/wpe:/work" -w /src -e HOME=/work \
  ubuntu:22.04 bash -c 'linux/wpewebkit/build-deps.sh && scripts/wpe-build.sh /work/wpewebkit'
```

On Arch or openSUSE Tumbleweed, the system's WPE WebKit (`wpewebkit`, `wpewebkit-devel`)
builds and runs Nimbra with no script. The packs take the `libnimbra_wpe.so` beside the
binary, and refuse one of another build; `NIMBRA_WPE_DIR` names WPE WebKit's folder (by
default the pinned one, from `scripts/wpe-fetch.sh`). To check a change to the
build script, options or patches, build it in the container as above
(`NIMBRA_WPE_KEEP_WORK=1` keeps the build folder, `NIMBRA_WPE_RESUME=1` goes on with it after
a failure, and `NIMBRA_WPE_JOBS` sets the compile jobs).

### Packages

`scripts/bundle-linux.sh` builds the release binary and packs it three ways, in `dist/`.
When the binary is built with WPE WebKit, each carries it in `lib/nimbra` beside `bin/` (the
folder `scripts/wpe-build.sh` makes, without its headers), with `libnimbra_wpe.so`.

- `nimbra-<version>-linux-<arch>.tar.gz`: the binary, the desktop file, the metainfo and
  the icons, with `install.sh`, which installs for this user into `~/.local` (no root),
  and `uninstall.sh`. The installed desktop file runs the binary by its full path, and WPE
  WebKit goes to `~/.local/lib/nimbra`. It updates itself (see below).
- `nimbra_<version>_<debarch>.deb`: the same files in `/usr`, made with plain
  `dpkg-deb`. Its dependencies are Ubuntu 24.04's package names (xkbcommon, xcb, Vulkan,
  OpenSSL, fontconfig, FreeType). dpkg's own triggers refresh the
  desktop database and the icon cache. With WPE WebKit, `dpkg-shlibdeps` adds what its
  files take from the system (so the packing machine needs those libraries installed), and
  the package depends on `bubblewrap`, `xdg-dbus-proxy`, `glib-networking` and what its web
  process opens at run time (`libegl1`, `libgles2`, `libgl1-mesa-dri`: without Mesa's drivers
  it aborts), recommends a Hunspell dictionary, and installs the AppArmor profile `/etc/apparmor.d/nimbra` (a conffile,
  loaded by its `postinst`) that lets bubblewrap make its namespaces on Ubuntu.
- `nimbra-<version>-1.<arch>.rpm`: the same files in `/usr`, for Fedora (40 or later) and
  openSUSE Tumbleweed, made with `rpmbuild` (apt's `rpm` package on the Ubuntu runner).
  rpmbuild reads its dependencies from the binary, as library names
  (`libxkbcommon.so.0()(64bit)`), which both distributions resolve to their own
  packages; Vulkan and fontconfig, opened at run time, are named in the spec. It installs
  Nimbra's DNF repository (`/etc/yum.repos.d/nimbra.repo`, and on openSUSE the same in
  `/etc/zypp/repos.d`, written by its `%post` and removed with it) and the key
  (`/usr/share/nimbra/nimbra.asc`, a copy of `linux/nimbra-archive-key.asc`), so dnf,
  zypper and GNOME Software bring new versions. dnf imports the key from the repository's
  `gpgkey=` the first time it updates from it; rpm can't import one while it installs a
  package. With WPE WebKit, the libraries in `/usr/lib/nimbra` are neither offered to other
  packages nor asked of the system (`__provides_exclude_from`, `__requires_exclude`), and it
  requires `bubblewrap`, `xdg-dbus-proxy`, `glib-networking`, EGL, OpenGL ES and Mesa's
  drivers (`mesa-dri-drivers` or openSUSE's `Mesa-dri`), and recommends an English Hunspell
  dictionary.

`scripts/appimage.sh` packs a binary as `nimbra-<version>-linux-<arch>.AppImage`: one file
that runs on most desktops with its web engine, GLib and libsoup inside it (with linuxdeploy,
appimagetool and the AppImage runtime, each pinned to a version and its SHA-256). For AppImage
managers (AppImageUpdate, AppManager) it carries update information
(`gh-releases-zsync|nimbra-mail|desktop|latest|nimbra-*-linux-<arch>.AppImage.zsync`) and its
version and home page (`X-AppImage-Homepage`) in its desktop entry; appimagetool's zsyncmake makes the `.zsync` file the release
publishes beside it. Nimbra's own updater stays the signed one (`latest-appimage-<arch>.json`). CI's
`appimage` job builds that binary again in an Ubuntu 22.04 container and packs it there, so
it needs glibc 2.35, not 24.04's 2.39: Debian 12 and Ubuntu 22.04 run it too. From the system it takes only glibc
(2.35 or newer), the graphics drivers, X11 and Wayland's client libraries, fontconfig,
FreeType, and GnuTLS with p11-kit, so TLS finds each distribution's trusted certificates.
`linux/AppRun` starts it: it points GIO at its modules inside, keeps the host's own values
as `NIMBRA_HOST_<name>`, and the programs Nimbra opens (a link's browser, an attachment's
app, the log folder) get those back (`restore_host_environment`, in the GPUI patch), so
they never load the AppImage's libraries. Links go through the system's `xdg-open` there,
not GIO, whose launcher (`gio-launch-desktop`) is not inside. WPE WebKit (from
`NIMBRA_WPE_DIR`, or the pinned one) goes in `usr/lib` as it is and finds its helpers in
`usr/lib/wpe-webkit-2.0` by itself, and `libnimbra_wpe.so` in `usr/lib/nimbra`; its sandbox
needs the system's `bwrap` and `xdg-dbus-proxy`. `check-appimage` (`scripts/check-appimage.sh`) runs it on Fedora, Debian
12 and 13, and openSUSE, and on Arch for x86_64, with no WPE WebKit installed: every
library resolves, and Nimbra starts with its web engine's processes. In CI's containers
bubblewrap can't make namespaces, so there the check turns WPE WebKit's sandbox off
(`WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1`), which Nimbra honours but never sets.

On a release, `publish` also attaches Arch's `PKGBUILD` (`nimbra-bin`), written by
`scripts/pkgbuild.sh` with the tarballs' SHA-256s: `makepkg -si` with it installs that
version on Arch, Manjaro and EndeavourOS, with the tarball's WPE WebKit in `/usr/lib/nimbra`.
Its dependencies are Arch's package names;
`openssl-3`, as Arch's `openssl` is OpenSSL 4. The same file goes to the AUR as
`nimbra-bin` (with `makepkg --printsrcinfo > .SRCINFO`) once it takes new accounts. The
same package, built by `scripts/arch-repo.sh`, is in Nimbra's pacman repository
(`https://nimbra.me/arch/$arch`, x86_64 and aarch64 for Arch Linux ARM: the package only
copies files, so the official x86_64 container makes both), which people add once (the downloads page
shows how); someone who installed with the PKGBUILD moves to it with `pacman -Syu`.

`NIMBRA_BINARY=<path>` packs a binary already built and skips the build. Like the Mac and
Windows releases, a release build carries the Google and Microsoft sign-in clients and the
usage counts' key: CI passes the repository secrets to its build step, and on a computer
`NIMBRA_RELEASE=1` reads them from `~/.config/nimbra/oauth.env`. Mail and settings live in
`~/.local/share/nimbra` (the XDG folders) and stay when Nimbra is uninstalled.

What the packages install comes from `linux/`:

- `com.riangle.nimbra.desktop`: the app's launcher. The id is the one the Mac bundle and
  Windows use, and the X11 window's class (`StartupWMClass`), so the dock matches the window
  to its icon. `Exec=nimbra %u` and `MimeType=x-scheme-handler/mailto;` let Nimbra be the
  mail app for `mailto:` links. Its **New Message** action, in the menu of the app's icon
  (the dock, the app grid), starts Nimbra with a blank `mailto:` link.
- `com.riangle.nimbra.metainfo.xml`: the AppStream entry software centers show. Add a
  `<release>` for each version. Check it with `appstreamcli validate --no-net`, and the
  desktop file with `desktop-file-validate`.
- `icons/<size>x<size>/com.riangle.nimbra.png`, from 16 to 512 px, made by
  `scripts/linux-icons.sh` from the app icon (`assets/AppIcon.icon`, through Icon Composer
  on a Mac). The PNGs are committed; run the script again when the icon changes.

On Linux the system updates the packages: the .deb adds Nimbra's APT repository (`https://nimbra.me/apt stable main`, signed with the key in `linux/nimbra-archive-keyring.gpg`), the .rpm its DNF repository (`https://nimbra.me/rpm/$basearch`), and on Arch people add its pacman repository (`https://nimbra.me/arch/$arch`), so the system's updates bring new versions. All three are signed with the one key (`DFD9 A1F5 CE28 3D88 4C38 6096 E9C5 9CB2 22B3 28D5`, in the `NIMBRA_APT_SIGNING_KEY` secret of the `linux-release` environment, see [Releasing](releasing.md#on-github)). In the app, the check reads the Mac's feed for the newest version only (`src/update_linux.rs`); for the .deb and the .rpm, **Update** asks PackageKit to install it from that source (trusted packages only; the desktop asks for the password), and a restart opens it. It refreshes the package lists first, and once more forced when the version isn't in them yet (dnf keeps lists it thinks are fresh; the .rpm's source sets `metadata_expire=1h`). A version the system installed meanwhile is offered as a restart too. At each release the Linux workflow signs the .rpm packages and the three indexes (`scripts/apt-index.sh`, `scripts/rpm-repo.sh`, `scripts/arch-repo.sh`) and attaches them to the GitHub Release; the website serves the indexes from the newest release that has them and redirects everything else there. Each index goes up after its packages, so it never names one not yet there.

The tarball's Nimbra updates itself, as on Windows: a copy outside `/usr`, `/nix` and `/snap`, in a folder the person can write to (`~/.local/bin` after `install.sh`). It reads `releases/latest/download/latest-tarball-<machine>.json` on GitHub, which the publish job writes last: the version, the tarball for that machine, its SHA-256, and an Ed25519 signature of `nimbra-linux-update`, the machine, the version and the checksum, made with the Windows update key (`NIMBRA_WINDOWS_UPDATE_KEY`; the text is Linux's own, so a Windows signature never passes for it). The app checks the signature and the checksum, unpacks `bin/nimbra` and, when the tarball carries it, its WPE WebKit (`lib/nimbra`) into `~/.cache/nimbra/update`, and once Nimbra quits replaces them as a pair (`SWAP_TARBALL` in `src/update_linux.rs`): both are copied beside the old ones first, then the old `lib/nimbra` is moved aside, the new one moved in and the new binary renamed over the old. A step that fails undoes the ones before it, so a binary never runs with another version's WPE WebKit; the update then waits for the next quit. The new Nimbra is opened if the person asked for a restart.

Releases no longer publish `latest-linux-<machine>.json`, the feed the tarballs of 0.1.65 and older read ([#657](https://github.com/nimbra-mail/desktop/issues/657)). Their updater unpacks only `bin/nimbra`, and since 0.1.66 the binary can't start without the `lib/nimbra` beside it. Finding no feed, they log `nimbra: no update` and keep the version they have; the way forward from one of them, or from 0.1.66 to 0.1.68, which read that name too, is the newest tarball's `install.sh`. Never publish that name again.

The AppImage updates itself the same way, when its runtime says which file it is (`APPIMAGE`, with this binary inside `APPDIR`) and that file's folder is writable. Its feed is `latest-appimage-<machine>.json`, signed over the same text with a `kind=appimage` line, so a tarball's signature never passes for an AppImage's, nor the other way. The new AppImage is checked, kept in `~/.cache/nimbra/update`, and once Nimbra quits copied beside the old file and renamed over it, under the old file's name.

On a release tag, the `publish` job in `.github/workflows/linux.yml` attaches both packages
for both architectures to the GitHub Release and adds them to its `SHA256SUMS.txt`, after
`scripts/release` has made the release. It and the Windows `publish` job edit that file one
at a time (a shared concurrency group).

The metainfo's screenshots, which software centers show, are served by the website
(`public/flathub/` in nimbra-mail/website, at `https://nimbra.me/flathub/`). They are
window captures on Fedora (GNOME) of the sample data: `NIMBRA_DEMO=1` with `NIMBRA_OPEN=0`
(dark and light) and `NIMBRA_SCREEN=zero`. Retake them when the window changes much.

#!/usr/bin/env bash
# Packs Nimbra as an AppImage, dist/nimbra-<version>-linux-<arch>.AppImage: one file that
# runs on most desktops, its web engine (WPE WebKit), GLib and libsoup inside it, so the
# system needs none of them. WPE WebKit is the folder scripts/wpe-build.sh makes
# (NIMBRA_WPE_DIR, or else the one linux/wpe.lock pins, from scripts/wpe-fetch.sh). From the
# system it takes glibc (the build system's: 2.35 or newer when built on Ubuntu 22.04, as CI
# does, so Ubuntu 22.04, Debian 12, Fedora 36), the graphics drivers (Mesa or NVIDIA's GL,
# EGL and Vulkan), X11 and Wayland's client libraries, fontconfig and FreeType, and GnuTLS
# with p11-kit, so TLS uses the system's trusted certificates where each distribution keeps
# them.
#
# linux/AppRun starts it: it points GIO at its modules inside and keeps the host's own
# values, which the programs Nimbra opens get back (restore_host_environment in GPUI's
# patch). WPE WebKit finds its helper processes beside its own library (usr/lib/wpe-webkit-2.0,
# patches/wpewebkit-relocatable.patch); its sandbox runs them with the system's bwrap and
# xdg-dbus-proxy.
#
# The AppImage updates itself (src/update_linux.rs) from latest-appimage-<machine>.json. For
# AppImage managers (AppImageUpdate, AppManager) it also carries update information pointing
# at the newest GitHub release's .zsync file, made beside it in dist/ and published with it,
# and its version and home page in its desktop entry (X-AppImage-Version, X-AppImage-Homepage).
#
# Run on Ubuntu 22.04 after the build (CI's `appimage` job), with the build's dependencies and
# patchelf, dpkg-dev, librsvg2-common and glib-networking (for WPE WebKit, also the libraries
# scripts/wpe-build.sh builds it against: linuxdeploy carries the ones it takes from this
# Ubuntu, such as GLib and libsoup). NIMBRA_BINARY=<path> packs that
# binary (default target/release/nimbra). The tools (linuxdeploy, appimagetool and the
# AppImage runtime) are fetched at the versions below and checked by their SHA-256.
set -euo pipefail
cd "$(dirname "$0")/.."

APP_ID=com.riangle.nimbra
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ARCH="$(uname -m)"
TRIPLET="$(dpkg-architecture -qDEB_HOST_MULTIARCH)"
BINARY="${NIMBRA_BINARY:-${CARGO_TARGET_DIR:-target}/release/nimbra}"
DIST=dist
[ -x "$BINARY" ] || { echo "error: no binary at $BINARY" >&2; exit 1; }

LINUXDEPLOY=1-alpha-20251107-1
APPIMAGETOOL=1.9.1
RUNTIME=20251108
case "$ARCH" in
  x86_64)
    linuxdeploy_sha=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
    appimagetool_sha=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
    runtime_sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
    ;;
  aarch64)
    linuxdeploy_sha=620095110d693282b8ebeb244a95b5e911cf8f65f76c88b4b47d16ae6346fcff
    appimagetool_sha=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158
    runtime_sha=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444
    ;;
  *) echo "error: no AppImage tools for $ARCH" >&2; exit 1 ;;
esac

tools="${NIMBRA_APPIMAGE_TOOLS:-${XDG_CACHE_HOME:-$HOME/.cache}/nimbra-appimage}"
mkdir -p "$tools"
# Downloads <url> to <name> in the tools folder, unless it is there, and checks its SHA-256.
fetch() {
  local name=$1 url=$2 sha=$3
  [ -f "$tools/$name" ] || curl -sSfL --retry 3 -o "$tools/$name.part" "$url"
  [ -f "$tools/$name" ] || mv "$tools/$name.part" "$tools/$name"
  echo "$sha  $tools/$name" | sha256sum -c --quiet - ||
    { rm -f "$tools/$name"; echo "error: $name is not the expected file" >&2; exit 1; }
  chmod 755 "$tools/$name"
}
fetch "linuxdeploy-$LINUXDEPLOY-$ARCH.AppImage" \
  "https://github.com/linuxdeploy/linuxdeploy/releases/download/$LINUXDEPLOY/linuxdeploy-$ARCH.AppImage" \
  "$linuxdeploy_sha"
fetch "appimagetool-$APPIMAGETOOL-$ARCH.AppImage" \
  "https://github.com/AppImage/appimagetool/releases/download/$APPIMAGETOOL/appimagetool-$ARCH.AppImage" \
  "$appimagetool_sha"
fetch "runtime-$RUNTIME-$ARCH" \
  "https://github.com/AppImage/type2-runtime/releases/download/$RUNTIME/runtime-$ARCH" \
  "$runtime_sha"
# No FUSE where this builds (containers, CI): the tools unpack themselves instead.
export APPIMAGE_EXTRACT_AND_RUN=1 ARCH

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
app="$scratch/AppDir"
lib="$app/usr/lib"

install -Dm755 "$BINARY" "$app/usr/bin/nimbra"
strip --strip-unneeded "$app/usr/bin/nimbra"
install -Dm644 "linux/$APP_ID.desktop" "$app/usr/share/applications/$APP_ID.desktop"
# The web page AppImage managers (AppManager) show for it; appimagetool adds its version.
sed -i '/^\[Desktop Entry\]$/a X-AppImage-Homepage=https://nimbra.me' \
  "$app/usr/share/applications/$APP_ID.desktop"
install -Dm644 "linux/$APP_ID.metainfo.xml" "$app/usr/share/metainfo/$APP_ID.metainfo.xml"
for icon in linux/icons/*/"$APP_ID.png"; do
  size="$(basename "$(dirname "$icon")")"
  install -Dm644 "$icon" "$app/usr/share/icons/hicolor/$size/apps/$APP_ID.png"
done

# WPE WebKit, when the binary was built with it (one built without it shows mail in Nimbra's
# own reader), with the libnimbra_wpe.so built beside it: as scripts/bundle-linux.sh.
GLUE="$(dirname "$BINARY")/libnimbra_wpe.so"
wpe_build() { grep -aos 'nimbra-wpe-[0-9a-f]\{16\}' "$1" | sort -u || true; }
build="$(wpe_build "$BINARY")"
[ "$(wpe_build "$GLUE")" = "$build" ] || { echo "error: $BINARY and $GLUE are not from one build" >&2; exit 1; }

# GIO's TLS module (remote images in mail).
mkdir -p "$lib/$TRIPLET/gio/modules"
cp -a "/usr/lib/$TRIPLET/gio/modules/libgiognutls.so" "$lib/$TRIPLET/gio/modules/"
helpers=()
for file in "$lib/$TRIPLET"/gio/modules/*.so; do
  helpers+=(--deploy-deps-only="$file")
done

# WPE WebKit: the folder scripts/wpe-build.sh made, as it is, in usr/lib: the library, the
# libraries it carries, and its helpers and injected bundle in usr/lib/wpe-webkit-2.0, found
# beside the library. linuxdeploy adds what they take from this Ubuntu (GLib, libsoup).
# libnimbra_wpe.so goes where the binary looks for it in every package, usr/lib/nimbra.
if [ -n "$build" ]; then
  wpe_dir="${NIMBRA_WPE_DIR:-$(scripts/wpe-fetch.sh)}"
  [ -f "$wpe_dir/lib/libWPEWebKit-2.0.so.1" ] || { echo "error: no WPE WebKit in $wpe_dir" >&2; exit 1; }
  mkdir -p "$lib"
  (cd "$wpe_dir/lib" && tar --exclude=./pkgconfig -cf - .) | tar -C "$lib" -xf -
  install -Dm755 "$GLUE" "$lib/nimbra/libnimbra_wpe.so"
  for file in "$lib/nimbra/libnimbra_wpe.so" "$lib"/wpe-webkit-2.0/WPE*Process \
    "$lib"/wpe-webkit-2.0/injected-bundle/*.so; do
    helpers+=(--deploy-deps-only="$file")
  done
  # So linuxdeploy finds the library they link.
  export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi

"$tools/linuxdeploy-$LINUXDEPLOY-$ARCH.AppImage" \
  --appdir "$app" "${helpers[@]}" \
  --executable "$app/usr/bin/nimbra" \
  --desktop-file "$app/usr/share/applications/$APP_ID.desktop" \
  --icon-file "$app/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"

# Nimbra's own launcher, which gives the programs Nimbra opens the host's variables back.
rm -rf "$app/apprun-hooks" "$app/AppRun.wrapped" "$app/AppRun"
sed "s|@TRIPLET@|$TRIPLET|" linux/AppRun > "$app/AppRun"
chmod 755 "$app/AppRun"
# TLS from the system, so its trusted certificates are found wherever it keeps them.
rm -f "$lib"/libgnutls.so* "$lib"/libp11-kit.so* "$lib"/libnettle.so* "$lib"/libhogweed.so* \
  "$lib"/libtasn1.so*
# Libraries linuxdeploy expects every system to have but minimal ones (and some desktops)
# lack; safe to carry. graphite2 goes with HarfBuzz, which needs it (GTK used to bring it).
for name in libharfbuzz.so.0 libgraphite2.so.3 libfribidi.so.0 libgpg-error.so.0 libcom_err.so.2; do
  cp -L "/usr/lib/$TRIPLET/$name" "$lib/$name"
  # shellcheck disable=SC2016 # $ORIGIN is for the loader, not the shell.
  patchelf --set-rpath '$ORIGIN' "$lib/$name"
done
if [ -n "$build" ]; then
  # linuxdeploy points the helpers' RUNPATH at its own idea of usr/lib: they and
  # libnimbra_wpe.so sit one folder down, their injected bundle two.
  # shellcheck disable=SC2016 # $ORIGIN is for the loader, not the shell.
  for file in "$lib/nimbra/libnimbra_wpe.so" "$lib"/wpe-webkit-2.0/WPE*Process; do
    patchelf --set-rpath '$ORIGIN/..' "$file"
  done
  # shellcheck disable=SC2016
  patchelf --set-rpath '$ORIGIN/../..' "$lib"/wpe-webkit-2.0/injected-bundle/*.so
fi

mkdir -p "$DIST"
name="nimbra-$VERSION-linux-$ARCH.AppImage"
appimage="$DIST/$name"
# appimagetool writes the .zsync file (its zsyncmake, with the AppImage's name as its relative
# URL) into the current folder: moved beside the AppImage below.
rm -f "$name.zsync"
VERSION="$VERSION" "$tools/appimagetool-$APPIMAGETOOL-$ARCH.AppImage" --no-appstream --comp zstd \
  --runtime-file "$tools/runtime-$RUNTIME-$ARCH" \
  --updateinformation "gh-releases-zsync|nimbra-mail|desktop|latest|nimbra-*-linux-$ARCH.AppImage.zsync" \
  "$app" "$appimage"
mv "$name.zsync" "$appimage.zsync"
echo "$appimage"

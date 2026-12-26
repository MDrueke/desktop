#!/usr/bin/env bash
# Builds WPE WebKit (the WPE Platform API: wpe-webkit-2.0, wpe-platform-2.0) from its release
# tarball into a folder Nimbra's Linux packages carry, as no distribution Nimbra supports
# ships one new enough everywhere (docs/platforms.md):
#
#   scripts/wpe-build.sh [<folder>]
#
#   <folder>/lib/libWPEWebKit-2.0.so.1          the library, found by libnimbra_wpe.so's RUNPATH
#   <folder>/lib/wpe-webkit-2.0/WPE*Process      its helper processes
#   <folder>/lib/wpe-webkit-2.0/injected-bundle/
#   <folder>/lib/<other libraries>               what it needs that differs between
#                                                distributions (ICU, libxml2, libjpeg, AVIF,
#                                                Enchant and Hunspell)
#   <folder>/include, <folder>/lib/pkgconfig     to build Nimbra against it
#   <folder>/share/wpe-webkit-2.0                its resources
#
# The folder moves as a whole: patches/wpewebkit-relocatable.patch makes WebKit look for its
# helpers and injected bundle beside the library it was loaded from, and lets its sandbox
# see that folder. Every file's RUNPATH points inside it.
#
# The version and the tarball's SHA-256 come from linux/wpe.lock; the tarball is also checked
# by its PGP signature (the keys of wpewebkit.org/release/verify, in
# linux/wpewebkit/signing-keys.gpg). The options are linux/wpewebkit/nimbra.cmake. Only
# .github/workflows/wpe.yml runs it in CI (Ubuntu 22.04, glibc 2.35), when the version or the
# build changes (scripts/wpe-bump.sh), and attaches the folder to a release; CI and the release
# download that (scripts/wpe-fetch.sh). Run it here to try a change, or in an Ubuntu 22.04
# container to check the script. Needs the packages listed in docs/platforms.md ("WPE
# WebKit"), patchelf and gpgv. Default folder: $NIMBRA_WPE_DIR, or
# ~/.cache/nimbra-wpe/<version>-<key>-<machine>. Prints it.
set -euo pipefail
cd "$(dirname "$0")/.."

lock() { sed -n "s/^$1=//p" linux/wpe.lock; }
WPE_VERSION="$(lock version)"
WPE_SHA256="$(lock source_sha256)"
[[ "$WPE_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] && [[ "$WPE_SHA256" =~ ^[0-9a-f]{64}$ ]] ||
  { echo "error: linux/wpe.lock has no version or source_sha256" >&2; exit 1; }
# The folder WebKit is built for; never on a user's computer, so it always looks beside
# itself (patches/wpewebkit-relocatable.patch).
PREFIX=/opt/nimbra-wpe
# Enchant, the spell checker WebKit asks, goes inside too, with patches/enchant-relocatable.patch:
# a copy taken from a distribution looks for its dictionary modules in that distribution's own
# folder (/usr/lib/x86_64-linux-gnu/enchant-2), so spell checking would silently do nothing
# elsewhere; patched, it looks beside itself (<lib>/enchant-2). Only its Hunspell module; the dictionaries are the system's (/usr/share/hunspell
# and the XDG data folders). The same release as Ubuntu 22.04's (its orig tarball has this
# SHA-256 too); Enchant publishes no signatures.
ENCHANT_VERSION=2.3.2
ENCHANT_SHA256=ce9ba47fd4d34031bd69445598a698a6611602b2b0e91d705e91a6f5099ead6e
# FreeType's headers only: the library stays the system's. Ubuntu 22.04's are 2.11.1, and
# FreeType 2.13.0 made the structs color emoji (COLRv1) are read into larger, so WebKit built
# with the older ones crashes on the first emoji where the library is newer (Fedora).
# patches/wpewebkit-colrv1.patch checks both ends: the headers here, the library at run time.
# The tarball's SHA-256 was taken from one checked by its maintainer's signature.
FREETYPE_VERSION=2.13.3
FREETYPE_SHA256=0550350666d427c74daeb85d5ac7bb353acba5f76956395995311a9c6f063289

options=linux/wpewebkit/nimbra.cmake
# patches/wpewebkit-*.patch, in order: relocatable (above), gcc12 (an assertion GCC 12, the
# compiler Ubuntu 22.04 has, rejects), colrv1 (FreeType's headers, above).
patches=(patches/wpewebkit-*.patch)
key="$(cat "$0" linux/wpe.lock "$options" "${patches[@]}" patches/enchant-relocatable.patch | sed '/_sha256=/{/^source_/!d}' | sha256sum | cut -c1-12)"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/nimbra-wpe"
out="${1:-${NIMBRA_WPE_DIR:-$cache/$WPE_VERSION-$key-$(uname -m)}}"
if [ -f "$out/.complete" ] && [ "$(cat "$out/.complete")" = "$WPE_VERSION-$key" ]; then
  echo "$out"
  exit 0
fi

# The tarball and its signature, kept in the cache and checked every time.
tarball="$cache/wpewebkit-$WPE_VERSION.tar.xz"
mkdir -p "$cache"
for file in "$tarball" "$tarball.asc"; do
  [ -f "$file" ] || curl -sSfL --retry 3 -o "$file.part" \
    "https://wpewebkit.org/releases/$(basename "$file")"
  [ -f "$file" ] || mv "$file.part" "$file"
done
echo "$WPE_SHA256  $tarball" | sha256sum -c --quiet - ||
  { rm -f "$tarball"; echo "error: wpewebkit-$WPE_VERSION.tar.xz is not the expected file" >&2; exit 1; }
gpgv --keyring "$PWD/linux/wpewebkit/signing-keys.gpg" "$tarball.asc" "$tarball" 2>/dev/null ||
  { echo "error: wpewebkit-$WPE_VERSION.tar.xz is not signed by WebKit's release keys" >&2; exit 1; }
enchant_tarball="$cache/enchant-$ENCHANT_VERSION.tar.gz"
[ -f "$enchant_tarball" ] || { curl -sSfL --retry 3 -o "$enchant_tarball.part" \
  "https://github.com/AbiWord/enchant/releases/download/v$ENCHANT_VERSION/enchant-$ENCHANT_VERSION.tar.gz" &&
  mv "$enchant_tarball.part" "$enchant_tarball"; }
echo "$ENCHANT_SHA256  $enchant_tarball" | sha256sum -c --quiet - ||
  { rm -f "$enchant_tarball"; echo "error: enchant-$ENCHANT_VERSION.tar.gz is not the expected file" >&2; exit 1; }
freetype_tarball="$cache/freetype-$FREETYPE_VERSION.tar.xz"
[ -f "$freetype_tarball" ] || { curl -sSfL --retry 3 -o "$freetype_tarball.part" \
  "https://download.savannah.gnu.org/releases/freetype/freetype-$FREETYPE_VERSION.tar.xz" &&
  mv "$freetype_tarball.part" "$freetype_tarball"; }
echo "$FREETYPE_SHA256  $freetype_tarball" | sha256sum -c --quiet - ||
  { rm -f "$freetype_tarball"; echo "error: freetype-$FREETYPE_VERSION.tar.xz is not the expected file" >&2; exit 1; }

# The build folder (kept with NIMBRA_WPE_KEEP_WORK=1). NIMBRA_WPE_RESUME=1 goes on with one
# already configured there, after a failed or stopped build, instead of starting over.
work="${NIMBRA_WPE_WORK:-$cache/work-$WPE_VERSION-$key}"
src="$work/wpewebkit-$WPE_VERSION"
if [ -n "${NIMBRA_WPE_RESUME:-}" ] && [ -f "$work/build/build.ninja" ]; then
  echo "Going on with the build in $work" >&2
else
  rm -rf "$work"
  mkdir -p "$work"
  tar -C "$work" -xf "$tarball"
  for patch in "${patches[@]}"; do
    patch -d "$src" -p1 --quiet <"$patch"
  done

  tar -C "$work" -xf "$freetype_tarball" "freetype-$FREETYPE_VERSION/include"

  # GCC 12 or newer (WebKit's minimum); Ubuntu 22.04's default is 11.
  if [ -z "${CC:-}" ] && command -v gcc-12 >/dev/null && [ "$(gcc -dumpversion | cut -d. -f1)" -lt 12 ]; then
    export CC=gcc-12 CXX=g++-12
  fi
  cmake -S "$src" -B "$work/build" -G Ninja -C "$PWD/$options" \
    -DCMAKE_INSTALL_PREFIX="$PREFIX" -DCMAKE_INSTALL_LIBDIR=lib -DCMAKE_INSTALL_LIBEXECDIR=lib \
    -DCMAKE_CXX_FLAGS="-I$work/freetype-$FREETYPE_VERSION/include" \
    -Wno-dev >"$work/configure.log" ||
    { tail -40 "$work/configure.log" >&2; exit 1; }
fi
ninja -C "$work/build" ${NIMBRA_WPE_JOBS:+-j "$NIMBRA_WPE_JOBS"}
stage="$work/stage"
DESTDIR="$stage" ninja -C "$work/build" install >/dev/null

rm -rf "$work/enchant"
mkdir -p "$work/enchant"
tar -C "$work/enchant" -xzf "$enchant_tarball"
patch -d "$work/enchant/enchant-$ENCHANT_VERSION" -p1 --quiet <patches/enchant-relocatable.patch
(
  cd "$work/enchant/enchant-$ENCHANT_VERSION"
  ./configure -q --prefix="$PREFIX" --libdir="$PREFIX/lib" --disable-static \
    --with-hunspell --with-hunspell-dir=/usr/share/hunspell --without-aspell --without-hspell \
    --without-nuspell --without-voikko >"$work/enchant.log" 2>&1
  make -j "${NIMBRA_WPE_JOBS:-$(nproc)}" >>"$work/enchant.log" 2>&1
  make install DESTDIR="$stage" >>"$work/enchant.log" 2>&1
) || { tail -40 "$work/enchant.log" >&2; exit 1; }

rm -rf "$out"
mkdir -p "$out"
cp -a "$stage$PREFIX/." "$out/"
rm -rf "${out:?}/bin" "${out:?}/share/locale" "${out:?}/share/man" "${out:?}/share/doc"
find "$out/lib" -name '*.la' -delete
lib="$out/lib"
helpers="$lib/wpe-webkit-2.0"
[ -x "$helpers/WPEWebProcess" ] && [ -x "$helpers/WPENetworkProcess" ] &&
  [ -f "$helpers/injected-bundle/libWPEInjectedBundle.so" ] ||
  { echo "error: the install has no WPE helpers in lib/wpe-webkit-2.0" >&2; exit 1; }
[ -f "$lib/libenchant-2.so.2" ] && [ -f "$lib/enchant-2/enchant_hunspell.so" ] ||
  { echo "error: the install has no Enchant with its Hunspell module" >&2; exit 1; }

# pkg-config files that work wherever the folder is.
# (Enchant's are left out: nothing builds against it.)
rm -rf "$lib/pkgconfig/enchant-2.pc" "$out/include/enchant-2" "$lib/libenchant-2.so"
sed -i -e "s|^prefix=.*|prefix=\${pcfiledir}/../..|" -e "s|=$PREFIX\(/\)|=\${prefix}\1|" "$lib"/pkgconfig/*.pc

# The libraries it needs that are not the same on every distribution go inside: anything
# but the ones below, which every supported system has under the same name (and the
# graphics, X11, fonts, TLS and D-Bus, which must be the system's own). Checked against
# Ubuntu 22.04 to 26.04, Debian 12 and 13, Fedora 40 and newer, openSUSE and Arch.
system='^(ld-linux.*|linux-vdso|libc|libm|libdl|librt|libpthread|libresolv|libutil|libstdc\+\+|libgcc_s|libglib-2\.0|libgobject-2\.0|libgio-2\.0|libgmodule-2\.0|libffi|libmount|libblkid|libuuid|libselinux|libpcre2-8|libz|libpng16|libfontconfig|libfreetype|libharfbuzz|libexpat|libbrotli(common|dec|enc)|libbz2|libEGL|libGL|libGLX|libGLdispatch|libGLESv2|libgbm|libdrm|libX11|libX11-xcb|libxcb.*|libXau|libXdmcp|libXext|libXi|libXfixes|libXtst|libwayland-.*|libxkbcommon|libepoxy|libsqlite3|libgcrypt|libgpg-error|libseccomp|libsystemd|libudev|libdbus-1|libsoup-3\.0|libpsl|libnghttp2|libgssapi_krb5|libkrb5|libk5crypto|libkrb5support|libcom_err|libkeyutils|libidn2|libunistring|libtasn1|libgnutls|libp11-kit|libnettle|libhogweed|libgmp|liblzma|libzstd|libwebp|libwebpdemux|libwebpmux|libsharpyuv|liblcms2|libatk-1\.0|libatk-bridge-2\.0|libatspi|libcap|libgraphite2|liblz4|libgomp)\.so'
# Only what a file inside names itself (its NEEDED entries), and then what those name: the
# system's libraries bring their own dependencies on the user's system.
bundled=0
mapfile -d '' queue < <(find "$lib" -maxdepth 3 -type f \( -name '*.so*' -o -name 'WPE*Process' \) -print0)
while [ "${#queue[@]}" -gt 0 ]; do
  file="${queue[0]}"
  queue=("${queue[@]:1}")
  declare -A where=()
  while read -r name path; do where[$name]="$path"; done \
    < <(LD_LIBRARY_PATH="$lib" ldd "$file" 2>/dev/null | awk '$2 == "=>" {print $1, $3}')
  while read -r name; do
    [[ "$name" =~ $system ]] && continue
    [ -e "$lib/$name" ] && continue
    path="${where[$name]:-}"
    [ -n "$path" ] && [ -f "$path" ] || continue
    cp -L "$path" "$lib/$name"
    queue+=("$lib/$name")
    bundled=$((bundled + 1))
  done < <(readelf -d "$file" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p')
  unset where
done

# Smaller, without the symbols only a debugger reads (before patchelf, which comes last).
find "$lib" -type f \( -name '*.so*' -o -name 'WPE*Process' \) -exec strip --strip-unneeded {} +

# RUNPATHs: everything finds the folder's libraries first, then the system's.
# shellcheck disable=SC2016 # $ORIGIN is for the loader, not the shell.
for file in "$lib"/*.so*; do
  [ -L "$file" ] || patchelf --set-rpath '$ORIGIN' "$file"
done
# shellcheck disable=SC2016
for file in "$helpers"/WPE*Process "$lib"/enchant-2/*.so; do patchelf --set-rpath '$ORIGIN/..' "$file"; done
# shellcheck disable=SC2016
patchelf --set-rpath '$ORIGIN/../..' "$helpers"/injected-bundle/*.so

# Every library resolves from the folder or the system.
missing="$(find "$lib" -type f \( -name '*.so*' -o -name 'WPE*Process' \) -exec ldd {} + 2>/dev/null |
  awk '/not found/ {print $1}' | sort -u)"
[ -z "$missing" ] || { echo "error: not found: $missing" >&2; exit 1; }

echo "$WPE_VERSION-$key" >"$out/.complete"
[ -n "${NIMBRA_WPE_KEEP_WORK:-}" ] || rm -rf "$work"
echo "bundled $bundled libraries, $(du -sh "$lib" | cut -f1) in lib" >&2
echo "$out"

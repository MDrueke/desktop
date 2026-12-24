#!/usr/bin/env bash
# Moves Nimbra to another WPE WebKit, or makes a new build of the same one, in three steps:
#
#   scripts/wpe-bump.sh source <version>   linux/wpe.lock: the version, its tarball's SHA-256
#                                          (checked by WebKit's signature first), and the build
#                                          number (1, or one more for the same version, as
#                                          after a change to the options or the patches).
#                                          Clears the pins.
#   (commit linux/wpe.lock and push the branch)
#   scripts/wpe-bump.sh build [<branch>]   runs .github/workflows/wpe.yml on that branch
#                                          (default: the current one), waits for it (hours),
#                                          then pins what it published, as `pin` does
#   scripts/wpe-bump.sh pin                linux/wpe.lock: the SHA-256 of each machine's
#                                          tarball on the release wpe-<version>-<build>,
#                                          from the files themselves; commit it
#
# Before `source`, a new version's tarball is checked against WebKit's release keys
# (linux/wpewebkit/signing-keys.gpg); if WebKit signs with a new key, add it there from
# https://wpewebkit.org/release/verify first. Needs curl, gpgv and, for build and pin, gh.
set -euo pipefail
cd "$(dirname "$0")/.."

LOCK=linux/wpe.lock
REPO="${NIMBRA_WPE_REPO:-nimbra-mail/desktop}"
lock() { sed -n "s/^$1=//p" "$LOCK"; }
# set_lock <key> <value>: the line `<key>=…` in the lock, in place.
set_lock() { sed -i "s|^$1=.*|$1=$2|" "$LOCK"; }

pin() {
  local version build tag scratch arch name sha
  version="$(lock version)"
  build="$(lock build)"
  tag="wpe-$version-$build"
  scratch="$(mktemp -d)"
  trap 'rm -rf "$scratch"' RETURN
  for arch in x86_64 aarch64; do
    name="wpewebkit-$version-$build-linux-$arch.tar.xz"
    gh release download "$tag" -R "$REPO" -p "$name" -D "$scratch"
    sha="$(sha256sum "$scratch/$name" | cut -d' ' -f1)"
    set_lock "${arch}_sha256" "$sha"
    echo "$arch: $sha"
  done
  echo "Pinned $tag in $LOCK: commit it."
}

case "${1:-}" in
  source)
    version="${2:?usage: wpe-bump.sh source <version>}"
    [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "error: not a version: $version" >&2; exit 1; }
    scratch="$(mktemp -d)"
    trap 'rm -rf "$scratch"' EXIT
    tarball="$scratch/wpewebkit-$version.tar.xz"
    curl -sSfL --retry 3 -o "$tarball" "https://wpewebkit.org/releases/wpewebkit-$version.tar.xz"
    curl -sSfL --retry 3 -o "$tarball.asc" "https://wpewebkit.org/releases/wpewebkit-$version.tar.xz.asc"
    gpgv --keyring "$PWD/linux/wpewebkit/signing-keys.gpg" "$tarball.asc" "$tarball" ||
      { echo "error: wpewebkit-$version.tar.xz is not signed by WebKit's release keys" >&2; exit 1; }
    sha="$(sha256sum "$tarball" | cut -d' ' -f1)"
    build=1
    [ "$(lock version)" != "$version" ] || build=$(($(lock build) + 1))
    set_lock version "$version"
    set_lock source_sha256 "$sha"
    set_lock build "$build"
    set_lock x86_64_sha256 ""
    set_lock aarch64_sha256 ""
    echo "WPE WebKit $version, build $build ($sha) in $LOCK."
    echo "Commit and push it, then: scripts/wpe-bump.sh build"
    ;;
  build)
    branch="${2:-$(git rev-parse --abbrev-ref HEAD)}"
    version="$(lock version)-$(lock build)"
    git fetch --quiet origin "$branch"
    # The workflow reads the lock from the branch on GitHub: it must be this one.
    git diff --quiet "origin/$branch" -- "$LOCK" ||
      { echo "error: $LOCK differs from origin/$branch: commit and push it first" >&2; exit 1; }
    gh workflow run wpe.yml -R "$REPO" --ref "$branch" -f version="$version" -f publish=true
    sleep 5
    run="$(gh run list -R "$REPO" --workflow wpe.yml --branch "$branch" --limit 1 --json databaseId -q '.[0].databaseId')"
    echo "Building WPE WebKit $version: run $run (this takes hours)"
    gh run watch "$run" -R "$REPO" --exit-status --interval 300
    pin
    ;;
  pin) pin ;;
  *)
    echo "usage: wpe-bump.sh source <version> | build [<branch>] | pin" >&2
    exit 1
    ;;
esac

#!/usr/bin/env bash
# Builds third_party/gpui (gitignored) from GPUI's published crates plus patches/gpui.patch.
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: scripts/gpui-patch.sh <command>

Cargo builds the GPUI crates Nimbra patches from third_party/gpui/<crate> ([patch.crates-io]
in Cargo.toml). That folder is not in the repo: it is the published crates (versions and
checksums below: GPUI's, AccessKit's AT-SPI crates and cosmic-text) with patches/gpui.patch
applied, made by this script.

  sync    make third_party/gpui from the crates and the patch; does nothing when it is current
  write   regenerate patches/gpui.patch from an edited third_party/gpui, keeping its header
  check   require third_party/gpui to equal the crates plus the patch exactly
EOF
}

root=$(git rev-parse --show-toplevel)
# The crates the patch changes: name, version and the checksum crates.io (and Cargo.lock,
# before the patch) gives for it. Every one needs a [patch.crates-io] line in Cargo.toml.
# GPUI 0.3.0's, accesskit_unix and accesskit_atspi_common, the AT-SPI adapter GPUI's Linux
# platform uses, and cosmic-text, which lays out its text there.
crates=(
  "gpui 0.3.0 92c8921628e3982138048a3f759d156040a440ca299c99977a8472e4c311035c"
  "gpui_platform_apple 0.3.0 40c66e5c761edd470af0006b280667165bc660767e4baf1f426eed6315ee7c52"
  "gpui_platform_linux 0.3.0 661f1ddbc3dd778f083f4bdffc931dfc13ad02c6d4c1b6b434c4b85dbcf12f51"
  "gpui_platform_macos 0.3.0 c824aeadb7d718d6407c7cb61912844a89e948085419446b641af737657d3afd"
  "gpui_platform_windows 0.3.0 95287a8a84146797f782a341fabb59650cb433cb24c5b02711406c3a5b30b700"
  "gpui_renderer_d3d11 0.3.0 45d177a9bb51b2ce8ec40209b89bee463d9571e4cb6844546ee8455512e07447"
  "gpui_renderer_wgpu 0.3.0 4e18c61ed6fc8c58788a14d847138a601f80e35298c7a51c03e5063624ab1a60"
  "accesskit_unix 0.22.1 03e156ed3802e35eefe894ef2671bc6c889303d8a7e110b5e1b48f504b91362f"
  "accesskit_atspi_common 0.19.1 023da0e5097f46df7092d5280b02efb9bbf8d93298daeced42652463e357d636"
  "cosmic-text 0.19.0 be17b688510d934ce13f48a2beba700e11583e281e0fda99c22bb256a14eda73"
)
patch="$root/patches/gpui.patch"
tree="$root/third_party/gpui"
# Records which crates and patch the tree was made from, so sync knows when to remake it.
stamp=.gpui-patch
excludes=(--exclude .git --exclude .DS_Store --exclude target --exclude "$stamp")
scratch=""
trap '[[ -z "$scratch" ]] || rm -rf "$scratch"' EXIT

# SHA-256 of stdin or a file: shasum on a Mac, sha256sum where that is missing (Git Bash
# on Windows, some Linux).
sha() {
  if command -v shasum >/dev/null; then shasum -a 256 "$@"; else sha256sum "$@"; fi
}

patch_sum() {
  { printf '%s\n' "${crates[@]}"; cat "$patch"; } | sha | cut -d' ' -f1
}

# Unpacks the pristine crates into $1/third_party/gpui/<crate>, verifying their checksums.
pristine_into() {
  local dir=$1 entry name version sum file
  mkdir -p "$dir/third_party/gpui"
  for entry in "${crates[@]}"; do
    read -r name version sum <<<"$entry"
    file="$dir/$name-$version.crate"
    curl -fsSL --proto '=https' --retry 3 -o "$file" \
      "https://static.crates.io/crates/$name/$name-$version.crate"
    if [[ $(sha "$file" | cut -d' ' -f1) != "$sum" ]]; then
      echo "gpui-patch: checksum mismatch for $name-$version.crate" >&2
      exit 1
    fi
    tar -xzf "$file" -C "$dir/third_party/gpui"
    rm -f "$file"
    mv "$dir/third_party/gpui/$name-$version" "$dir/third_party/gpui/$name"
    # The registry adds this; it is not part of the source.
    rm -f "$dir/third_party/gpui/$name/.cargo_vcs_info.json"
  done
}

# The crates plus the patch, in $1/third_party/gpui ($1 is a fresh scratch folder).
patched_into() {
  pristine_into "$1"
  git init -q "$1"
  # An empty patch applies nothing. (Not `--allow-empty`: git 2.34, Ubuntu 22.04's, where
  # the AppImage is built, doesn't know it.)
  if [ -s "$patch" ]; then
    git -C "$1" apply --whitespace=nowarn "$patch"
  fi
}

sync_tree() {
  local sum
  sum=$(patch_sum)
  if [[ -f "$tree/$stamp" && $(cat "$tree/$stamp") == "$sum" ]]; then
    return
  fi
  scratch=$(mktemp -d)
  patched_into "$scratch"
  echo "$sum" >"$scratch/third_party/gpui/$stamp"
  rm -rf "$tree"
  mkdir -p "$root/third_party"
  mv "$scratch/third_party/gpui" "$tree"
  echo "gpui-patch: made third_party/gpui (the crates + patches/gpui.patch)"
}

write_patch() {
  scratch=$(mktemp -d)
  pristine_into "$scratch"
  git init -q "$scratch"
  git -C "$scratch" add -A
  git -C "$scratch" -c user.name=gpui-patch -c user.email=gpui-patch@localhost commit -q -m base
  rsync -a --delete "${excludes[@]}" "$tree/" "$scratch/third_party/gpui/"
  git -C "$scratch" add -A
  {
    sed '/^diff --git /,$d' "$patch"
    git -C "$scratch" -c diff.mnemonicPrefix=false -c diff.noprefix=false diff --cached --binary --full-index
  } >"$patch.new"
  mv "$patch.new" "$patch"
  patch_sum >"$tree/$stamp"
  echo "gpui-patch: wrote $patch"
}

check_tree() {
  scratch=$(mktemp -d)
  patched_into "$scratch"
  diff -r "${excludes[@]}" "$scratch/third_party/gpui" "$tree"
  echo "gpui-patch: third_party/gpui is the crates + patches/gpui.patch"
}

case "${1:-}" in
  sync) sync_tree ;;
  write) write_patch ;;
  check) check_tree ;;
  -h | --help) usage ;;
  *) usage >&2; exit 2 ;;
esac

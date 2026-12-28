#!/usr/bin/env bash
# Builds and tests the desktop launcher (apps/launcher, docs/launcher.md) in its
# own image, so the host needs nothing but Docker. The launcher it builds runs on the host.
#
# Usage: packages/tooling/launcher.sh <command> [args...]
#   image          build the image (dwe-launcher-dev, .devcontainer/launcher.Dockerfile)
#   test           cargo test (unit tests and the fake release server test) and clippy
#   build          the release program, build/launcher/release/dwe-launcher (no bundle)
#   bundle         the AppImage, the .deb and the updater files (needs TAURI_SIGNING_PRIVATE_KEY)
#   bundle-windows the Windows installer (NSIS, per user, WebView2 bootstrapper inside) and its
#                  signature, cross-built with cargo-xwin, in build/launcher/x86_64-pc-windows-msvc
#   shell [cmd]    a shell (or a command) in the image, in apps/launcher/src-tauri
#   sign <file>... tauri signer sign each file (TAURI_SIGNING_PRIVATE_KEY), writing <file>.sig: in
#                  the image, or with DWE_TAURI_CLI when it names a tauri program on the host
# Environment:
#   DWE_LAUNCHER_PUBKEY   base64 public key to build with (the updates' signatures are checked
#                         against it); without it the build refuses every update
#   DWE_LAUNCHER_GATEWAY  the beta gateway's URL to build with (apps/beta-gateway); without it
#                         the build points at https://beta-gateway.invalid, which never answers
#   DWE_LAUNCHER_CRASH_REPORTS the crash report server's URL to build with (apps/crash-reports);
#                         without it the launcher neither asks about reports nor sends any
#   DWE_LAUNCHER_BETA_KEY the beta key to build in (the gateway's BETA_KEY); without it the
#                         launcher sends the one an older launcher kept in the system keyring, if
#                         any. Passed to the container by name, never on a command line
#   DWE_LAUNCHER_CONTENT_KEY the key of the team's own content to build in (32 bytes, base64); without
#                         it the launcher neither asks for that content nor installs it. Also by name
#   DWE_LAUNCHER_LINKS    the main screen's links to build with, a JSON object of https URLs by
#   kind:
#                         {"repo": ..., "community": ..., "web": ...}; kinds left out are not shown
#                         (without it, no links)
#   DWE_LAUNCHER_CARGO_DIR host folder for cargo's downloads (registry/ and git/); default: the
#                         dwe-launcher-cargo-* volumes. CI caches it
#   DWE_LAUNCHER_XWIN_DIR host folder for cargo-xwin's MSVC CRT and Windows SDK; default: the
#                         dwe-launcher-xwin volume
#   DWE_TAURI_CLI         a tauri program on the host for sign (CI signs without the image)
#   DWE_LAUNCHER_UNSIGNED 1: bundle and bundle-windows sign nothing and write no .sig, so they need
#                         no key; the files are signed later with sign (dw-engine's release
#                         workflow, the only one that holds the key)
#   DWE_BUILD_SLOTS       a folder of slot locks shared by every heavy build of the machine (at most
#                         two at a time); without it the build does not wait for a slot
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
image="${DWE_LAUNCHER_IMAGE:-dwe-launcher-dev}"
app="$root/apps/launcher"
target_dir="$root/build/launcher"

usage() {
  sed -n '2,40p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

# One of two machine-wide build slots, held until this script ends.
take_slot() {
  [[ -n "${DWE_BUILD_SLOTS:-}" ]] || return 0
  mkdir -p "$DWE_BUILD_SLOTS"
  local slot try
  for slot in 1 2; do
    exec {try}>"$DWE_BUILD_SLOTS/slot$slot"
    if flock -n "$try"; then return 0; fi
    exec {try}>&-
  done
  exec {try}>"$DWE_BUILD_SLOTS/slot$((RANDOM % 2 + 1))"
  echo "launcher.sh: both build slots busy, waiting (up to ${DBUILD_WAIT:-3600}s)" >&2
  flock -w "${DBUILD_WAIT:-3600}" "$try" || {
    echo "launcher.sh: no build slot" >&2
    exit 75
  }
}

# The interface's fonts come from the engine's game pack (the engine submodule).
copy_fonts() {
  local fonts="$root/engine/packages/content/packs/game/ui/fonts"
  mkdir -p "$app/ui/fonts"
  cp "$fonts/noto_sans_regular.ttf" "$fonts/noto_sans_bold.ttf" "$fonts/noto_sans_license.txt" \
    "$app/ui/fonts/"
}

# The project's LICENSE and THIRD_PARTY_NOTICES.txt (the crates' licences and the font's), which
# every bundle carries (tauri.conf.json, bundle.resources). The build looks for them, so each
# command that builds writes them first, for the target it builds.
write_notices() {
  local notices="$app/src-tauri/notices"
  mkdir -p "$notices"
  cp "$root/LICENSE" "$notices/LICENSE"
  run python3 "$root/engine/packages/tooling/package/third_party_notices.py" launcher \
    --manifest-path Cargo.toml \
    --target "$1" --extra "Noto Sans (the font)=$app/ui/fonts/noto_sans_license.txt" \
    --out "$notices/THIRD_PARTY_NOTICES.txt"
}

# The signing key and its password reach the container by name only (docker copies them from this
# environment), never on a command line, where ps would show them; set -x never expands them.
[[ -v TAURI_SIGNING_PRIVATE_KEY ]] || TAURI_SIGNING_PRIVATE_KEY=""
[[ -v TAURI_SIGNING_PRIVATE_KEY_PASSWORD ]] || TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
export TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD

# Host folders (made here, so they belong to the host user) or the named volumes.
cargo_registry="dwe-launcher-cargo-registry"
cargo_git="dwe-launcher-cargo-git"
xwin_cache="dwe-launcher-xwin"
if [[ -n "${DWE_LAUNCHER_CARGO_DIR:-}" ]]; then
  mkdir -p "$DWE_LAUNCHER_CARGO_DIR/registry" "$DWE_LAUNCHER_CARGO_DIR/git"
  cargo_registry="$(cd "$DWE_LAUNCHER_CARGO_DIR" && pwd)/registry"
  cargo_git="$(cd "$DWE_LAUNCHER_CARGO_DIR" && pwd)/git"
fi
if [[ -n "${DWE_LAUNCHER_XWIN_DIR:-}" ]]; then
  mkdir -p "$DWE_LAUNCHER_XWIN_DIR"
  xwin_cache="$(cd "$DWE_LAUNCHER_XWIN_DIR" && pwd)"
fi

run() {
  local tty=()
  [[ -t 0 && -t 1 ]] && tty=(-it)
  docker run --rm "${tty[@]}" -u "$(id -u):$(id -g)" -e HOME=/tmp/home \
    -e CARGO_TARGET_DIR="$target_dir" \
    -e DWE_LAUNCHER_PUBKEY="${DWE_LAUNCHER_PUBKEY:-}" \
    -e DWE_LAUNCHER_GATEWAY="${DWE_LAUNCHER_GATEWAY:-}" \
    -e DWE_LAUNCHER_CRASH_REPORTS="${DWE_LAUNCHER_CRASH_REPORTS:-}" \
    -e DWE_LAUNCHER_BETA_KEY -e DWE_LAUNCHER_CONTENT_KEY \
    -e DWE_LAUNCHER_LINKS="${DWE_LAUNCHER_LINKS:-}" \
    -e TAURI_SIGNING_PRIVATE_KEY -e TAURI_SIGNING_PRIVATE_KEY_PASSWORD \
    -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_STRIP=1 \
    -v "$cargo_registry:/opt/cargo/registry" -v "$cargo_git:/opt/cargo/git" \
    -v "$xwin_cache:/opt/xwin-cache" \
    -v "$root":"$root" -w "$app/src-tauri" "$image" "$@"
}

# tauri build reads the public key from the configuration; the repository has a placeholder.
# Without the updater's files tauri build signs nothing; the AppImage and the Windows installer
# are the update files themselves, and sign signs them later.
config_override() {
  local updater="" bundle=""
  if [[ -n "${DWE_LAUNCHER_PUBKEY:-}" ]]; then
    updater="$(printf '"plugins":{"updater":{"pubkey":"%s"}}' "$DWE_LAUNCHER_PUBKEY")"
  fi
  [[ "${DWE_LAUNCHER_UNSIGNED:-}" != 1 ]] || bundle='"bundle":{"createUpdaterArtifacts":false}'
  printf '{%s%s%s}' "$updater" "${updater:+${bundle:+,}}" "$bundle"
}

command="${1:-}"
shift || true
case "$command" in
  image)
    docker build -f "$root/.devcontainer/launcher.Dockerfile" -t "$image" "$root/.devcontainer"
    ;;
  test)
    take_slot
    copy_fonts
    write_notices x86_64-unknown-linux-gnu
    run bash -c 'cargo test --locked "$@" && cargo clippy --locked --all-targets -- -D warnings' \
      -- "$@"
    ;;
  build)
    take_slot
    copy_fonts
    write_notices x86_64-unknown-linux-gnu
    run tauri build --no-bundle --config "$(config_override)" "$@"
    echo "launcher.sh: $target_dir/release/dwe-launcher"
    ;;
  bundle)
    take_slot
    copy_fonts
    write_notices x86_64-unknown-linux-gnu
    run tauri build --config "$(config_override)" "$@"
    ;;
  bundle-windows)
    take_slot
    copy_fonts
    write_notices x86_64-pc-windows-msvc
    run tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc \
      --config "$(config_override)" "$@"
    ;;
  sign)
    (($#)) || {
      echo "launcher.sh: sign needs a file" >&2
      exit 2
    }
    for file in "$@"; do
      if [[ -n "${DWE_TAURI_CLI:-}" ]]; then
        "$DWE_TAURI_CLI" signer sign "$file" >/dev/null
      else
        file="$(cd "$(dirname "$file")" && pwd)/$(basename "$file")"
        [[ "$file" == "$root/"* ]] || {
          echo "launcher.sh: $file is outside the repository, which is all the image sees" >&2
          exit 1
        }
        run bash -c 'tauri signer sign "$1" >/dev/null' -- "$file"
      fi
    done
    ;;
  shell)
    if (($#)); then run bash -c "$*"; else run bash; fi
    ;;
  -h | --help | "")
    usage
    ;;
  *)
    echo "launcher.sh: unknown command $command" >&2
    usage >&2
    exit 2
    ;;
esac

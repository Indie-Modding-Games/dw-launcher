#!/usr/bin/env bash
set -euo pipefail

# Puts the game's Java (dw-android's java/game and java/sdl) where the Gradle project and the contract tests
# read it, apps/launcher/src-tauri/gen/android/app/src/main/game-java, as the game bundle lays it out. The
# release takes it from the bundle itself; CI takes it from here.
#
# Usage: packages/tooling/ci/game_java.sh [<dw-android branch or tag>]   (default: main)

readonly DW_ANDROID_URL="https://github.com/Indie-Modding-Games/dw-android.git"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
ref="${1:-main}"
dest="$root/apps/launcher/src-tauri/gen/android/app/src/main/game-java"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

git clone --quiet --depth 1 --branch "$ref" --filter=blob:none --sparse "$DW_ANDROID_URL" "$work/dw-android"
git -C "$work/dw-android" sparse-checkout set java/game java/sdl
for part in game sdl; do
  [[ -d "$work/dw-android/java/$part" ]] || { echo "dw-android $ref has no java/$part" >&2; exit 1; }
done
rm -rf "$dest"
mkdir -p "$dest"
cp -r "$work/dw-android/java/game" "$work/dw-android/java/sdl" "$dest/"
echo "The game's Java of dw-android $ref ($(git -C "$work/dw-android" rev-parse --short HEAD)):" \
  "$(find "$dest" -name '*.java' | wc -l) files in $dest"

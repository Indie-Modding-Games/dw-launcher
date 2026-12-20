#!/usr/bin/env bash
# The launcher's version against what is already out (CI's launcher-version check and
# release.yml). Installed launchers update themselves only to a higher version (dw-engine's
# releases carry latest.json with the version of the launcher they ship), so:
#   - tauri.conf.json, Cargo.toml and Cargo.lock say the same version;
#   - it is never lower than the launcher of dw-engine's newest release, nor than this
#     repository's newest release;
#   - it is higher than this repository's newest release when the launcher's sources changed since
#     that release's tag.
# Needs gh (GH_TOKEN) and a checkout with the history and the tags.
# Environment: GITHUB_REPOSITORY (this repository), DWE_ENGINE_REPO (default
# Indie-Modding-Games/dw-engine).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
repo="${GITHUB_REPOSITORY:?set GITHUB_REPOSITORY to owner/name}"
engine_repo="${DWE_ENGINE_REPO:-Indie-Modding-Games/dw-engine}"
tauri="$root/apps/launcher/src-tauri"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

json_version() {
  python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' "$1"
}
# newer A B: A is a higher X.Y.Z than B.
newer() {
  python3 - "$1" "$2" <<'PY'
import sys
a, b = (tuple(int(p) for p in v.split("-")[0].split(".")) for v in sys.argv[1:3])
sys.exit(0 if a > b else 1)
PY
}

version="$(json_version "$tauri/tauri.conf.json")"
cargo="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$tauri/Cargo.toml" | head -1)"
lock="$(awk '/^name = "dwe-launcher"$/ { getline; print; exit }' "$tauri/Cargo.lock" \
  | sed -n 's/^version = "\(.*\)"$/\1/p')"
if [[ "$version:$version" != "$cargo:$lock" ]]; then
  echo "tauri.conf.json says $version, Cargo.toml $cargo and Cargo.lock $lock;" \
    "raise them together" >&2
  exit 1
fi

engine_release="$(gh release list -R "$engine_repo" --exclude-drafts --limit 1 --json tagName \
  --jq '.[0].tagName // ""')"
if [[ -n "$engine_release" ]] \
  && gh release download "$engine_release" -R "$engine_repo" -p latest.json -O "$work/latest.json" \
    --clobber 2>/dev/null; then
  shipped="$(json_version "$work/latest.json")"
  if newer "$shipped" "$version"; then
    echo "The launcher is $version, lower than $shipped, which $engine_repo $engine_release ships:" \
      "installed launchers would never take it" >&2
    exit 1
  fi
fi

previous="$(gh release list -R "$repo" --exclude-drafts --limit 1 --json tagName \
  --jq '.[0].tagName // ""')"
if [[ -z "$previous" ]]; then
  echo "No earlier release of $repo; the launcher is $version"
  exit 0
fi
previous_version="${previous#v}"
if newer "$previous_version" "$version"; then
  echo "The launcher is $version, lower than $previous" >&2
  exit 1
fi
git -C "$root" rev-parse -q --verify "refs/tags/$previous" >/dev/null \
  || git -C "$root" fetch -q --no-tags origin "refs/tags/$previous:refs/tags/$previous"
if [[ "$version" == "$previous_version" ]] \
  && [[ -n "$(git -C "$root" diff-tree -r --name-only "$previous" HEAD -- apps/launcher/ui \
    apps/launcher/src-tauri ':(exclude)apps/launcher/src-tauri/tests')" ]]; then
  echo "The launcher changed since $previous but is still $version: raise its version" \
    "(tauri.conf.json, Cargo.toml and Cargo.lock)" >&2
  exit 1
fi
echo "The launcher is $version (newest release $previous)"

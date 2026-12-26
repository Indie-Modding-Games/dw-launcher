#!/usr/bin/env bash
# Checks a built launcher (release.yml): the program a tester runs has the beta gateway, the public key
# and the beta key built in, and the bundle carries LICENSE and THIRD_PARTY_NOTICES.txt (on Windows, the
# files the installer packs).
#
# Usage: packages/tooling/ci/check_launcher.sh linux|windows|macos   (after the build, with its bundles in out/)
# Environment: DWE_LAUNCHER_GATEWAY, DWE_LAUNCHER_PUBKEY, DWE_LAUNCHER_BETA_KEY, DWE_LAUNCHER_CONTENT_KEY (optional)
set -euo pipefail
SYSTEM="${1:?usage: check_launcher.sh linux|windows|macos}"
case "$SYSTEM" in
  linux)
    mkdir -p build/deb-check
    dpkg-deb --fsys-tarfile out/*.deb | tar -x -C build/deb-check --wildcards '*/bin/*'
    binaries=(build/deb-check/usr/bin/*)
    contents="$(dpkg-deb -c out/*.deb)"
    ;;
  windows)
    binaries=(build/launcher/x86_64-pc-windows-msvc/release/dwe-launcher.exe)
    contents="$(find build/launcher/x86_64-pc-windows-msvc/release -maxdepth 1 -type f)"
    ;;
  macos)
    binaries=(build/launcher/universal-apple-darwin/release/bundle/macos/*.app/Contents/MacOS/*)
    contents="$(find build/launcher/universal-apple-darwin/release/bundle/macos/*.app/Contents/Resources -type f)"
    ;;
  *)
    echo "check_launcher: unknown system $SYSTEM" >&2
    exit 1
    ;;
esac
for file in LICENSE THIRD_PARTY_NOTICES.txt; do
  grep -qE "/$file\$" <<<"$contents" || { echo "The launcher bundle has no $file" >&2; exit 1; }
done
public_key="$(printf '%s' "$DWE_LAUNCHER_PUBKEY" | tr -d '[:space:]')"
for binary in "${binaries[@]}"; do
  [ -f "$binary" ] || { echo "No launcher program at $binary" >&2; exit 1; }
  grep -q -a -F "$DWE_LAUNCHER_GATEWAY" "$binary" || { echo "$binary does not have the gateway" >&2; exit 1; }
  grep -q -a -F "$public_key" "$binary" || { echo "$binary does not have the public key" >&2; exit 1; }
  grep -q -a -F -e "$DWE_LAUNCHER_BETA_KEY" "$binary" || { echo "$binary does not have the beta key" >&2; exit 1; }
  [ -z "$DWE_LAUNCHER_CONTENT_KEY" ] || grep -q -a -F -e "$DWE_LAUNCHER_CONTENT_KEY" "$binary" \
    || { echo "$binary does not have the content key" >&2; exit 1; }
done
echo "The launcher has the gateway $DWE_LAUNCHER_GATEWAY, the public key and the beta key"

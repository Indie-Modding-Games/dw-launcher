# Moving the launcher out of dw-engine

The launcher and the beta gateway used to live in dw-engine (`apps/launcher`, `apps/beta-gateway`) and dw-engine's
release workflow built, signed and published the launcher next to the game. They now live here, with their history.
Installed launchers must keep updating, and they only know dw-engine.

## What installed launchers rely on

- The repository `Indie-Modding-Games/dw-engine`, built in and saved in their settings.
- The gateway's URL, built in. The gateway serves a single `GITHUB_REPO` and only rewrites that repository's download
  URLs.
- A non-draft dw-engine release with `game-manifest.json` and the package for their system.
- Their own update: `latest.json` in that same dw-engine release, with URLs on the gateway, signed with the key whose
  public half they carry. They take it only when its version is higher than theirs (0.1.28 is out).
- On Android: no self-update. The phone refreshes its packs from the `android-aarch64` package of `game-manifest.json`.

So nothing an installed launcher reads may move: the files keep going out in dw-engine's releases, signed by dw-engine.

## How it works now

1. **Here.** A new launcher version is merged, and **Actions > Release** builds every installer and one APK per Android
   ABI, unsigned (the APKs with the debug key), and publishes them as the release `v<version>`. The APKs carry the game
   from the newest dw-engine release that has `dwe-android-game-<version>.tar.xz`.
2. **dw-engine** names the launcher it ships in `packages/tooling/package/launcher-version`. Its release workflow either
   reuses the signed launcher files of the previous dw-engine release (same version, same build values) or fetches
   `v<version>` from here, signs it with the release key (the APKs with the release keystore) and writes `latest.json`
   as before.
3. **dw-engine's Android workflow** no longer builds the APK. It publishes `dwe-android-game-<version>.tar.xz` (and its
   `.sig`) in its release: `jniLibs/<abi>/{libdwe-game.so,libdwx.so}`, `assets/EXTRACTOR_VERSION` and
   `assets/packs/*.pak`. Step 1 consumes it.

The signing key, the Android keystore and the gateway's secrets stay in dw-engine and in the Worker. No Worker deploy
is needed and `GITHUB_REPO` must stay `Indie-Modding-Games/dw-engine`.

Trade-off: the game code inside the APK only changes when this repository publishes a new release. The packs on the
phone still update from every dw-engine release.

## First release, in order

1. Merge dw-engine's removal of the launcher. `launcher-version` there says `0.1.28`, so its releases keep reusing the
   launcher files already out; nothing changes for players.
2. Run a dw-engine release with the Android build on, so a release has `dwe-android-game-<version>.tar.xz`.
3. Raise the launcher here above `0.1.28`, merge, and run **Actions > Release**.
4. Set `launcher-version` in dw-engine to the new version and merge. Its next release ships it.

## Repository settings to set by hand

In this repository (Settings > Secrets and variables > Actions), the same values dw-engine has:

| Name | Kind | What |
| --- | --- | --- |
| `DWE_SIGNING_PUBKEY` | variable | the public half of dw-engine's signing key |
| `DWE_BETA_GATEWAY` | variable | the gateway's URL |
| `DWE_LAUNCHER_LINKS` | variable | optional, the main screen's links |
| `DWE_BETA_KEY` | secret | the gateway's `BETA_KEY` |

Also: a ruleset on `main` with the CI checks (`launcher-version`, `launcher`, `launcher (windows)`,
`launcher (macos)`) required. The gateway is deployed by hand from `apps/beta-gateway` (see its README); moving it here
changes nothing on Cloudflare.

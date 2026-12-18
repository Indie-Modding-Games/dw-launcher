# launcher

The desktop launcher of `dwe` (`apps/launcher`): it reads the player's disc, keeps the game up to date with the
releases published in the repository and starts it. It is a separate program from the engine, built with
[Tauri 2](https://v2.tauri.app/): the backend in Rust (`src-tauri/`) and the interface in HTML, CSS and JavaScript without a
framework (`ui/`). It is tested on Linux; for Windows there is an installer (built from Linux) and a game package
tested with Wine, and macOS is prepared but untested ([beta for Windows and macOS](../../guides/beta-windows-macos.md)).

## What the player sees

The main screen is dark and minimalist: the game's art full screen, blurred and darkened toward
the left (an image from the player's own extracted content, local only; before extracting, the launcher's abstract
art), nearly black surfaces and a single accent color, teal, reserved for "Play", the active
element and the focus ring.

- **Sidebar** (narrow, on the left): the logo; "Home", "Games", "Images", "Species", "Expansions", "Add-ons" (opens Settings →
  Add-ons) and "Settings"; below a line, the icons that add-ons add; at the very bottom, "About"
  (versions and keyboard). Each icon shows its name on mouse hover, when reached with the keyboard or controller, or when held
  on a touch screen (in a portrait phone the sidebar is a bar at the bottom with the names visible).
- **At the top, the status pills:** the installed version with "Closed beta" (while the versions are 0.x or
  prereleases), "Playing" while the game runs, the download or disc read in progress with its bar, or
  "New version: X" (opens the news).
- **In the center left:** the big title, a short description and two buttons. **The accent button**
  changes with the state: "Install" → "Downloading…"/"Extracting…" (with "Stop" next to it) → "Update (n MB)"
  when there is a new version (with "Play without updating" below) → "Play". **Configure** (ghost) opens a menu:
  Settings, read the disc again, go back to the previous version (asks first) and open the logs. On Android the last two
  read «Go back to the previous packs» and «Share logs» (see the Android section).
- **First run:** the same spot says "Welcome", "Install" picks the disc and below it explains which formats are
  read and that everything is local (the disc is processed on the player's computer and nothing is uploaded). The
  disc can be dropped anywhere on the window.
- **Bottom left, "Add-ons":** the list of installed add-ons with their state, "Open" for those that
  have a page and "Manage add-ons".
- **Bottom right:** "Join the Discord", which opens the project's Discord invite in the browser (the URL is
  `DISCORD_INVITE` in `ui/js/views/community.js`, the only place it is written; the same button is at the end of
  "News" and in "About"), "News", a collapsible panel with the notes of the latest version ("Read all" shows them
  in full) and the add-on cards, and up to three links with generic icons (repository, community and
  website). The links are set at build time with `DWE_LAUNCHER_LINKS`, a JSON object with one `https` URL per type
  (`{"repo": "https://…", "community": "https://…", "web": "https://…"}`; in the release flow, the repository
  variable `DWE_LAUNCHER_LINKS`). A missing type is not shown and, without the variable, there are none: nothing is
  linked by default.
- **Images:** export the images from the player's disc, load improved versions in bulk (folder or `.zip`)
  or one by one in the list of maps and images, and turn them on or off (see
  [Custom images](#custom-images)).
- **Species:** install species packages from a `.zip` (button or drag and drop), turn them on or off, change their
  load order, remove them, and read what the game left out the last time it loaded them (see [Species](#species)).
- **Expansions:** install optional expansions from a `.zip`, turn them on (they start off), change their order and
  remove them (see [Expansions](#expansions)).
- **Games:** four cards: the base game, active, and three more in gray with "Coming soon" (card expansion,
  second part and third part).
- An add-on's page takes the center of the screen when opened from its icon or from "Add-ons".
- **Settings**, in tabs (vertical list on the left; ↑/↓ in the list, Ctrl+Tab and Ctrl+Shift+Tab or
  Ctrl+PageDown/PageUp from anywhere in the dialog):
  - **General:** language, data folder and computer requirements. The language box lists English, Español, Português
    (Brasil), Português (Portugal), Français, Deutsch, Italiano, Català, Nederlands, Polski, Türkçe, Русский,
    Українська, 简体中文, 繁體中文, 한국어, 日本語, Tiếng Việt, Bahasa Indonesia, Bahasa Melayu, Filipino, Svenska, Dansk, Norsk
    bokmål, Suomi, Ελληνικά, Srpski, ไทย and العربية (the game's languages). A new install (no language saved) takes the
    system's language when it is one of them (zh-Hant, zh-TW, zh-HK and zh-MO pick 繁體中文, pt-PT Português (Portugal), no
    and nn Norsk bokmål, tl Filipino), else English, and saves it; a saved choice is never changed.
    The texts are one module per language in `ui/js/i18n/` (`en.js` is the reference: the
    others have the same keys and `{placeholders}`); a key a language lacks shows in English, and
    `node apps/launcher/tools/i18n_check.mjs [code]` (run by CI) fails on missing keys, extra keys or changed
    placeholders. Russian follows `apps/docs/guides/ru-glossary.md` and puts counts after a colon («Карт: {count}»), since the
    launcher has no plural forms. The codes are kept in two lists that must match: `LANGUAGES` in `ui/js/i18n.js` (with the
    native names) and in `src-tauri/src/settings/`.
  - **Updates:** the channel, check on open, check now, automatic updates, the installed
    versions and going back to the previous one.
  - **Disc:** the remembered disc and reading it again.
  - **Add-ons:** install, the list of installed ones (turn on, turn off, remove) and each
    add-on's settings section (see [Add-ons](#add-ons)).
  - **Advanced:** the logs folder and safe mode.

The four cards, the icons and the background are original art (shapes and gradients, `ui/js/art.js`, `ui/art/`); no
text, name or image of the interface comes from the original game. With the disc already read, behind it there is also a
map background from the player's own content (never included or uploaded): it reads it from `content/base/` if the pack is
loose or from `content/base.pak` (`src-tauri/src/pak.rs` reads one entry, decompresses it with zstd and checks its SHA-1);
the map backgrounds stay as PNG inside the `.pak`. The whole interface can be used with the keyboard (Tab and
Shift+Tab; ↑/↓ in the sidebar and in the "Configure" menu, which also opens with ↓; Esc closes menus, panels
and dialogs), has a visible focus ring, AA contrast and respects "reduce motion". It adapts from 960×600 to
2560×1440: the text grows with the window width.

**Appearance.** Settings › Appearance picks a theme, an accent and a wallpaper, and every change shows at once:

- Themes: System (the default: Dark or Light, following the system's `prefers-color-scheme`), Dark, Light, Midnight,
  Forest, Ember, Sakura and High contrast. Each is one file of colour tokens on `[data-theme="<id>"]` in
  `ui/css/themes/` plus one line in `THEMES` (`ui/js/appearance-boot.js`); adding a theme needs nothing else, apart from
  its name in every language (`appearance.themes`). Base tokens shared by all of them (spacing, the backdrop's veil,
  the dim floors) stay in `ui/css/base.css`. The translucent layers use channel tokens (`rgb(var(--ink-rgb) / 0.08)`), so
  one rule serves every theme. The picker's previews are the same tokens drawn on a small element with its own
  `data-theme`.
- Accent: theme default or one of six presets (`ui/css/themes/accents.css`), with a light shade for dark themes and a
  dark shade for light ones. High contrast keeps its own colours.
- Wallpaper: the theme's background, one of four built-in ones (CSS gradients drawn from the theme's own colours, no
  files) or the player's PNG, JPEG or WebP image. The image is copied next to the launcher's settings
  (`<config>/indie-modding-games/dwe-launcher/wallpaper`, at most 20 MB), so moving the source changes nothing; "Remove
  wallpaper" deletes the copy. Dim and blur sliders apply over any wallpaper, for the whole launcher (not per theme).
  The dim never goes below the theme's floor (`--wallpaper-floor` over an image, `--pattern-floor` over a built-in
  one), so text stays readable on an all-white or an all-black picture. A missing or unreadable copy falls back to the
  theme's background with a short notice.

`node apps/launcher/tools/theme_contrast.mjs` (CI runs it) checks every theme and every accent on it: text pairs at WCAG
AA (4.5:1), AAA (7:1) on High contrast, focus rings and indicators at 3:1, and both dim floors. It also fails on a theme
file missing from `THEMES`.

The choice lives in the launcher's own `settings.json` (`appearance`: `theme`, `accent`, `wallpaper`, `dim`, `blur`;
left out while it is the default), never in the game's `settings.yaml`. `set_appearance` takes names by their shape only
(lowercase, digits and dashes), so the backend never lists the themes; an unknown name shows System. `status.appearance`
adds `wallpaper_missing` and `wallpaper_stamp` (set while a copy is kept; it changes with the image). `appearance-boot.js`
runs in `<head>`: it writes the theme stylesheets' links (parsed links, so the first paint waits for them) and applies the
last choice and a small copy of the image kept in `localStorage`, so there is no flash of the wrong theme; the settings
from the backend then win. Add-ons' pages are their own documents and keep their own colours (the frames only declare
`color-scheme`).

**Input.** `ui/js/input/` follows the last device used (`<html data-input="touch|pointer|pad">`): the focus ring and the
footer's hints (A, B, LB RB, Y, X) show for a controller or the keyboard, and the «Controller connected» pill appears while a
gamepad is present. With the Gamepad API (standard mapping) the D-pad and left stick move the focus to the nearest control in
that direction inside the open dialog or menu (and scroll a list when nothing is further), A presses, B goes back (closes the
dialog, menu or goes to Home), LB/RB change the Settings tab or the sidebar section (Home, Games, Images), Y opens
«Configure» and X the news. The arrow keys (also a D-pad that reaches the page as keys) do the same outside menus, tab lists
and the sidebar, which keep their own arrows. Touch and controller can alternate at any time. Holding an icon of the
sidebar or the links for half a second shows its name (there is no hover on a touch screen).

## The disc

The launcher does the same as the game's first-run screen ([beta for Linux](../../guides/beta-linux.md#first-start)),
with the installed game's `dwx`:

1. It classifies what the player picked (`src-tauri/src/disc.rs`). `dwx` reads `.cue` (with its `.bin` files), `.bin` and
   `.iso`. A `.zip` or `.7z` is first unpacked into `<data>/tmp/disc` (with a size limit and no paths that
   leave the folder) and the `.cue`, `.iso` or `.bin` it holds is used. ECM, PBP, RAR, CHD, MDF/MDS, CCD/IMG,
   NRG, CDI, CSO and `.gz` are **not** read: the launcher says which format it is and that it must be converted first, instead of
   pretending to support it.
2. It checks the files the CUE sheet names and runs `dwx identify`: `supported` goes on; another region or another
   game is explained to the player.
3. It runs `dwx extract --progress --out <data>/content.partial/base` and shows the percentage and the step. If it
   fails, the notice shows `dwx`'s error with each file it names (in a scrolling box; without the `dwx: ` line,
   its last lines), and `launcher.log` keeps the exit code and the last 60 lines of `dwx`.
4. It runs `dwx cook-pak <data>/content.partial/base -o <data>/content.partial/base.pak --progress`, which cooks the
   base pack into a single `base.pak` and checks that every entry reads back and that the engine opens every asset
   ([`dwx cook-pak`](dwx.md#cooking-to-a-pak-in-one-go-dwx-cook-pak)). The bar gives 20 % to extraction and 80 % to
   this, which is the long part, with the steps "cooking", "packing" and "checking". Only if it finishes well is the
   `base/` folder of `content.partial` deleted. A game whose `dwx` has no `cook-pak` (older than `base.pak`; the launcher
   looks at the usage `dwx` prints with no arguments) skips this step and leaves the pack loose, as before.
5. It moves the packs to `<data>/content/` (each one replaces the one with the same name, and then the other form of
   the same pack is removed: the loose `base/` from an earlier install when `base.pak` arrives, renamed away in
   one step and then deleted, so the game never mounts half a pack) and writes `install.yaml` with the installed game's
   `ExtractorVersion` and the path of the chosen disc, with the same keys as the game, so the
   game mounts the result without asking. The launcher also remembers the file the player picked
   (`disc_source`, which may be the `.zip`).

A from-scratch install ends with `<data>/content/` like this: `base.pak`, `ui_original/` and `install.yaml`.

### Installs with the loose base pack

Installs from before `base.pak` have a loose `<data>/content/base/`. When opened, the launcher cooks it into
`base.pak` without reading the disc again (`convert_content`, `content::convert`), with the task "Preparing the content…"
and its percentage in the status pill and the Stop button:

1. Nothing to do if there is no installed game, if the content is out of date (the next disc read
   already leaves `base.pak`), if the game's `dwx` cannot cook a file or if less than 1.5 GB is free: the loose pack
   keeps being played and it is tried again at the next open.
2. `dwx cook-pak <data>/content/base -o <data>/content.convert/base.pak --progress`. The work goes in
   `content.convert/`, outside `content/`, because the cooked folder is a pack with the same id.
3. With the file checked, it moves it to `content/base.pak` and only then renames `content/base/` to
   `content.convert/base.retired` (in one step) and deletes `content.convert/`.

`install.yaml` does not change: the disc read is the same, only the shape of the pack changes. A failure or a Stop at
any point leaves `content/` with a whole base pack: the loose one until `base.pak` is in place, and then
`base.pak` (while both exist, the folder wins, as in the game). If it stopped right between the two steps of point 3,
the next open finishes removing the folder. The tests in `content/tests.rs` check it with a fake `dwx`.

If there is no installed game yet, before step 2 it downloads the latest published version.

## Updates

Each release in the repository (GitHub Releases of `Indie-Modding-Games/dw-engine`, prereleases included) carries what is
below. While the beta is closed, the launcher does not talk to GitHub: it talks to the
[beta gateway](https://github.com/Indie-Modding-Games/dw-engine/blob/main/apps/beta-gateway/README.md), which asks for the beta key and answers like the GitHub
API for that single repository.

| File | What it is |
|---|---|
| `dwe-game-<version>-<computer>.tar.xz` | The game package for each computer (`linux-x86_64` from `packages/tooling/package_linux.sh`, `windows-x86_64` from `packages/tooling/package_windows.sh`, `darwin-aarch64` and `darwin-x86_64` from `packages/tooling/package_macos.sh`): game, `dwx`, the team's packs; no disc data. |
| `dwe-game-<version>-android-aarch64.tar.xz` | The team's packs for the phone, and nothing else (the engine ships inside the APK): one folder with `game.pak` and the translation `.pak` files, taken from the Linux package of the same build (cooked packs are the same bytes on every system) by `packages/tooling/package/android_packs.sh`. The launcher on Android unpacks it (skipping the top folder) and sends each entry into the game's `files/packs`. It has no launcher bundle: `latest.json` does not name it. |
| `game-manifest.json` | Semantic version, commit, `extractor_version` and, per computer (and `android-aarch64`), the package's name, size, SHA-256 and signature. |
| `latest.json`, `*.AppImage`, `*.deb`, `*-setup.exe`, `*.app.tar.gz` and their `.sig` | The launcher itself, for the Tauri updater; plus the `.dmg` to install it by hand. `latest.json` names the AppImage with `linux-x86_64` and `linux-x86_64-appimage`, and the `.deb` with `linux-x86_64-deb`: the updater looks first for the key of its install form, so a launcher installed from the `.deb` updates with another `.deb` (with the AppImage it would fail with "invalid updater binary format"). |
| `dwe-launcher_<launcher version>_android-arm64.apk`, `..._android-x86_64.apk` and their `.sig` | The Android app, one APK per ABI (`android.yml`), signed with the release keystore so each one installs over the previous one (apps/docs/architecture/android.md). Installed by hand; `latest.json` does not name them. |

The launcher asks `GET <server>/repos/<repo>/releases` and takes, according to the **update channel** (below), the
newest version whose `game-manifest.json` has a package for its computer, using the `<system>-<processor>` key of
`latest.json` (`manifest::platform_key`: macOS is called `darwin`); a version made only for other computers is
skipped, and so is one still being completed: one whose manifest is not uploaded yet, or names this computer while
its package is not there yet. The launcher then stays on the newest version that has its package
([Test release](#test-release-every-merge-into-main): each computer joins a release when it is ready).
It compares it with the installed one (semver) and never installs an older one. To update:

1. It downloads the package by its URL on the gateway (`Accept: application/octet-stream`; the gateway answers with a
   302 to a signed GitHub link), to `<data>/downloads/*.part`.
2. It checks the size, the SHA-256 and the minisign signature with the launcher's public key. If anything does not
   match, it deletes it and the game stays as it was.
3. It unpacks it into `<data>/game/versions/.staging-<version>`, checks that it has `bin/dwe-game` and `bin/dwx`
   (`.exe` on Windows; on macOS inside `dwe-game.app/Contents/MacOS/`),
   renames it to `versions/<version>` and rewrites `<data>/game/state.json` (current and previous) with a single `rename`.
   Only the current and the previous version are kept; "Go back to the previous version" swaps them.
4. If the new game's `ExtractorVersion` is different (the package's `EXTRACTOR_VERSION` file or the manifest),
   it reads the remembered disc again without asking. If the disc is gone, it says so and asks to pick it again.
   Going back to the previous version does the same.

The launcher updates itself with the Tauri updater (`latest.json`, the same signing key); on Linux
it only works when it runs as an AppImage, on Windows with the NSIS installer and on macOS with the app. The updater asks the gateway for `latest.json` and the AppImage with the beta key
in the header (never in the URL); the gateway points the `latest.json` URL to itself and the launcher
refuses to download one that is on another server.

### Update channel

In Settings, "Update channel" picks which versions the game and launcher updates come from (its `latest.json` is
the one of the same version):

| Channel | What it receives |
|---|---|
| Stable | Only stable versions (the promoted ones, [Stable version](#stable-version-promoting-a-prerelease)): the newest in the list with a package for this computer or, if none is among the 20 newest, `releases/latest`. While there is no stable one, it receives the same as "Testing". |
| Testing | The newest version of any kind: every change that lands in `main`. |

A new install starts on "Stable"; a launcher that was already installed before the channel existed stays
on "Testing", so those who were already testing do not lose versions. Going from "Testing" to "Stable" does not downgrade the game: the
installed version stays until a newer stable one comes out. The beta gateway already answers `releases/latest` (404
while there is no stable one), so the channel needs nothing else from the server.

The launcher keeps the version list from the last check for the update that follows. If a download using that
list fails in a way that may come from an old list (network, "not found", `latest.json` with no update), it
reads the list again once and retries before showing the error: a file uploaded again has another address.

### Automatic updates

In Settings → Updates there are three switches, saved in `settings.json`:

| Option | Default | What it does |
|---|---|---|
| Check for updates on open (`check_updates`) | yes | Checks when the launcher opens. "Check now" checks at any time. |
| Update the launcher automatically (`auto_update_launcher`) | yes | Downloads the new launcher, checks its signature and installs it without asking. The notice "The launcher was updated to X.Y.Z" appears with "Restart now" and "When I close it": the new version opens on restart, now or the next time. |
| Update the game automatically (`auto_update_game`) | yes | Downloads, checks and installs the new game (the atomic swap above) and reads the disc again if the `ExtractorVersion` changes. |

What each check does with what it finds is decided by `src-tauri/src/auto_update.rs` (`plan`), separately for the
launcher and for the game:

- Nothing new: nothing.
- With the option off, or if this copy cannot install it by itself (a build without a signing key, a launcher
  that was not opened from its AppImage, a game that has not yet been installed from the disc): it is offered with the usual
  button ("Update the launcher", "Update (n MB)").
- With the option on, if the game is running (or there is another task): it waits for it to finish and then installs it.
  It never interrupts a game or restarts the launcher while playing.
- Otherwise: it installs it.
- A launcher already installed in this session is not downloaded again: the restart notice stays.

If an update fails (network, signature, SHA-256, space), the current version stays: the game only changes with the
final `rename` and the launcher is only replaced after checking the signature. An automatic failure opens no dialog:
a short notice appears and the "Update" button stays there to retry. The tab shows the time of the last
check and its result ("Up to date", "There is a new version", "Updated to…" or the error with "Retry"); it is saved
in `settings.json` (`last_check`).

Tested end to end on Linux (AppImage): a launcher 0.1.0 finds 0.1.1 on the fake server, downloads it,
checks the signature, replaces its AppImage and, with "Restart now", starts as 0.1.1. To repeat it
you need a disposable signing key (`tauri signer generate`), two AppImages signed with it
(`packages/tooling/launcher.sh bundle --bundles appimage` with `DWE_LAUNCHER_PUBKEY` and `TAURI_SIGNING_PRIVATE_KEY`) and, only in
that test build, `--config '{"plugins":{"updater":{"dangerousInsecureTransportProtocol":true}}}'`, because the
Tauri updater asks for `https` and the fake server is `http`. The repository's configuration does not carry it.

On Windows the launcher's installer closes the program when it runs, so the launcher downloads and checks it
right away and runs it on restart or on close.

The server is the gateway URL the launcher was built with (`DWE_LAUNCHER_GATEWAY` at build time; in the
release flow, the repository variable `DWE_BETA_GATEWAY`). Without it, it points to
`https://beta-gateway.invalid`, which does not exist. `DWE_LAUNCHER_API` changes it for one run (tests); it is not saved
in `settings.json`. Only `https` is accepted, or `http` to this same computer (for tests). The key is never
sent to any address other than the server's: a file whose URL points elsewhere is rejected, and when redirecting a
download to another server `reqwest` strips the `Authorization` header (`tests/fake_release/` tests it).

### The beta key

Testers do not need a GitHub account or to type anything: the launcher carries the single shared beta key
**inside** and sends it to the gateway (how to create and change it:
[beta gateway](https://github.com/Indie-Modding-Games/dw-engine/blob/main/apps/beta-gateway/README.md)). There is no
field, notice or tab to paste it. The key only opens the releases: it gives no permission on the repository.

**It is a light barrier, not a secret.** The repository and its releases are public and the key ships in the program that
is distributed: anyone with the launcher can extract it. It is there so the gateway does not answer just anyone, nothing more.

- **Where it comes from:** `release.yml` builds it in from the repository secret `DWE_BETA_KEY`, which has the
  **same value** as the gateway's `BETA_KEY` secret (24 characters or more, no spaces). The plan's check
  step fails if it is missing or shorter, and each launcher checks that its program carries it; neither
  writes it to the log. By hand: `DWE_LAUNCHER_BETA_KEY=<key> packages/tooling/launcher.sh build` (the container
  receives it by name, never on the command line) or `packages/tooling/release_local.sh` with that variable set.
- **Which one it sends**, the first that exists: `DWE_LAUNCHER_BETA_KEY` in the environment when run (tests, like
  `DWE_LAUNCHER_API`), the one built in and, only in a manual build without a key, the one an old launcher
  saved in the system keyring (service `dwe-launcher`, account `beta-key`). A launcher with the key inside
  deletes that keyring entry once, without notice (`old_beta_key_removed` in `settings.json`).
- **It is never shown:** it does not reach the page, it is not written to the log and, if it appeared in an error message,
  it is replaced by `[beta key]`.
- **If the gateway answers `401`** (the key changed and this launcher is older), the launcher says "The beta server no longer accepts this launcher. Update the launcher or reinstall it from the latest release." and
  does not ask for any key. To keep that from happening, when the key changes the previous one stays valid for a while
  (`BETA_KEY_PREVIOUS` on the gateway), while the launchers update themselves.
- **Changing it:** see "Changing the key" in the gateway's README. In short: new key in `DWE_BETA_KEY` and in
  `BETA_KEY`, the old one in `BETA_KEY_PREVIOUS`, publish a release and, once the testers have the new
  launcher, delete `BETA_KEY_PREVIOUS`.

### The signing key

The repository has **no** secret key; `tauri.conf.json` carries a placeholder and a build without a public
key rejects all updates (it says so in the settings). To create the real key, once and outside the
repository:

```bash
packages/tooling/launcher.sh shell "tauri signer generate -w /path/outside/the/repo/dwe.key"
```

It asks for a password. Keep `dwe.key` and the password in a password manager: if they are lost, the launchers already
distributed will not accept more updates. Then:

- on GitHub, the secret `DWE_SIGNING_KEY` with the text of `dwe.key`, `DWE_SIGNING_KEY_PASSWORD` with the password and the
  variable `DWE_SIGNING_PUBKEY` with the text of `dwe.key.pub`;
- to build by hand, `DWE_LAUNCHER_PUBKEY="$(cat dwe.key.pub)" packages/tooling/launcher.sh build` and, to sign,
  `TAURI_SIGNING_PRIVATE_KEY="$(cat dwe.key)" TAURI_SIGNING_PRIVATE_KEY_PASSWORD=...` (the text, not the path: the
  container only sees the repository).

The tests create their own throwaway key on each run.

## Playing

"Play" runs `bin/dwe-game --content <data>/content` from the installed version's folder (the game finds
its packs in `packs/` next to `bin/`), with the output in `<data>/logs/game.log`, and hides the launcher. On Windows
it starts it without a console window. If the player chose another data folder, it adds
`--saves <data>/saves --reports <data>/reports`; with the default one the saves stay in the game's folder. When the game
ends, the launcher comes back; if it ended with an error, it shows the last 30 lines of its log.
Two exit codes get their own message. Exit 113 (from 0.1.0-beta.1133, or a build that is not a version) means the
graphics card stopped responding: it asks to update the driver and, when they apply, suggests Vulkan 1.2 mode (off and
known by that game) and the package's software driver (not used in that run). An older game's 113 gets the generic
message, since it never returned it on purpose. Exit 0xCFFFFFFF means Windows closed the game because it hung.
Exit 114 means no Vulkan path of the card could make the device ([rhi](../engine/rhi.md)). The dialog shows a plain
explanation; the log's end sits under "Show technical details", closed by default, and "Copy details" copies it either
way for a report. No Vulkan code is part of the message itself; every exit dialog with a log works this way.

**Graphics steps.** In the automatic launch mode a start that fails on the graphics moves the next one down a step
without asking (`graphics_step.rs`): the card as the game picks (1.4 or 1.3), the card on 1.3 (`--vulkan13`, only when
the card offers 1.4 and the game knows the flag, from 0.1.0-beta.1136), the card in the 1.2 compatible mode
(`--compatible`), then the package's software driver. A start fails on the graphics when it exits with 114, or with
113 or a Windows hang in its first 90 s; a device lost after that is a crash during play and keeps the step. The
dialog says which step the next start uses and where to go back. The step is saved in `settings.json`
(`graphics_step`, with the card and driver it happened on, `graphics_step_gpu`); Settings › General › Computer
requirements shows it with "Use the graphics card again", and a check that finds another card or driver (an update)
puts it back on the card by itself. The manual launch modes ignore it.

## Computer requirements

The player installs nothing: the game package carries what it needs and the launcher checks the computer before it
is needed (`src-tauri/src/system_check/`). It looks when it opens, after each task (install, update, going back to
the previous version), before reading the disc and before playing, and when the player presses "Check again" in
Settings › General › Computer requirements.

| What | How it is checked | What the player sees |
|---|---|---|
| Free space | That of the disk where `<data>` is (the nearest existing folder): `statvfs` on Linux and macOS, `GetDiskFreeSpaceExW` on Windows. Reading the disc needs about 3 GB (the partial copy, the unpacked archive and the game download); playing, about 200 MB. | If it is short, "Not enough disk space" on the home screen with how much is needed, where and how much there is, and the buttons "Check again" and "Pick another folder". Reading the disc and "Play" refuse with `no-space` instead of failing halfway. |
| Graphics card | `dwe-game --check-system` of the installed game (below), first with the computer's drivers. | If it works, the card, its driver and the Vulkan version it reports (`api`); the game itself picks the 1.3 or 1.4 path when it starts. If the card works only in the 1.2 compatible mode (an old driver), the game uses that mode on its own: a "Compatible graphics mode" notice that says nothing needs changing and offers the maker's driver page, and a "Compatible graphics" label at the top. If no card works, the game starts anyway **without a graphics card** (below): a notice that closes with "Got it", a "No graphics card" label at the top and the maker's driver button. |
| Nothing can run the game | Neither the computer's cards nor the package's software driver (or the package does not carry it: macOS for now). | "Your graphics card cannot run the game": what to do, the button to the maker's driver page (NVIDIA, AMD or Intel, according to the card's `vendor`; all three if unknown), on Windows also "Open Windows Update", and "Check again". Pressing "Play" still tries to start: the game writes the reason to its log and the launcher shows the end. |

**Why, in the player's words.** Every graphics notice, the requirements page and the dialog after a failed start
show the [graphics diagnosis](../../architecture/graphics-diagnosis.md) instead of a general text: the exact reason
with the real names (card, driver installed and required, the overlay in the way, the unused dedicated card of a
laptop), whether a driver fixes it or the card cannot, numbered steps with buttons to the right page (the maker's
drivers, Windows Update, Windows graphics settings), what the game does meanwhile, the other reasons found, and the
technical details behind "Show technical details" with "Copy details" for a ready report. A card that works but is
integrated, short of memory or not the laptop's dedicated one gets a "Your graphics card works, with a tip" notice
once per card. The probe's line `diagnosis=<json>` and the game's log line `dwe-diagnosis 1 <json>` carry it;
`DWE_GRAPHICS_REASON` passes the first reason to the game's own notice.

**Weak or old cards.** With a graphics card the game needs Vulkan 1.3, or Vulkan 1.2 with dynamic rendering and
synchronization2 (the compatible mode, most drivers from 2020 on). An integrated card or one in the compatible mode
starts on the Balanced preset with automatic quality on, and steps down to Performance by itself when frames stay
slow; Options › Graphics shows the mode, the card and why the level was picked
([software mode](../../architecture/software-mode.md#weak-graphics-cards-and-presets)). A strong card starts as
before. Without a card, the minimum is a 64-bit processor with 4 threads at 3 GHz and AVX2 and 4 GB of memory.

**`dwe-game --check-system`** (`packages/engine/rhi/src/SystemCheck.hpp`) creates a Vulkan instance and picks a
GPU with the same version (1.3) and the same features as `Device::create` (`renderer_requirements.hpp`), with no window,
no content and without creating the device; it takes less than a second with a normal driver. It writes to standard
output `key=value` lines under the header `dwe-check-system 1`: `result` (`ok`, `no-vulkan`, `no-device`,
`unsuitable`), `detail`, `devices` and, if there is a GPU, `gpu`, `vendor` (PCI id), `kind` (`discrete`, `integrated`,
`virtual`, `software`, `other`), `api` and `driver`; it exits with 0 only if it is `ok`. When none works it names the best of
those there are, to know which maker the driver is from. The branch that limits the options of the
distribution builds has to let `--check-system` through. The launcher gives it 20 s; with no answer (a game older than the
option, which says "bad argument") it plays as before. With `--compatible` it accepts Vulkan 1.2 when the driver has the
dynamic rendering and synchronization2 extensions. Without it, a GPU that fails the 1.3 floor is checked again on that
one, as the game itself falls back to it: `result=ok` with `floor=1.2` (and the 1.3 failure in `detail`) means the
card works in the compatible mode. For a game older than that fallback the launcher probes `--compatible` itself and,
when it passes, adds the flag to Play: the card in the 1.2 mode comes before the software driver.

**Without a graphics card.** The package carries the Vulkan loader (on Linux, `lib/libvulkan.so.1`, which the game
looks for first; on Windows, `bin/vulkan-1.dll`) and Mesa's software Vulkan driver, lavapipe, in
`lib/lavapipe/` ([Linux beta guide](../../guides/beta-linux.md), [Windows and macOS
guide](../../guides/beta-windows-macos.md)). If the first check finds no GPU that works, the launcher repeats
`--check-system` with `VK_DRIVER_FILES` (and `VK_ICD_FILENAMES`) pointing to lavapipe's manifest:
`lvp_icd.json` on Linux, `lvp_icd.x86_64.json` on Windows. On Linux it also adds `LD_LIBRARY_PATH` with that
folder; on Windows, `PATH`. If it works that way, it starts the game with that same environment. It is slower (the
processor draws it), but the game starts on a virtual machine or with an old or missing driver. The package's
scripts (`dwe` on Linux, `dwe.cmd` on Windows) do the same for those who play without the launcher. A computer
whose only Vulkan is a system software one (llvmpipe) also sees the notice, without switching drivers. Inside the
game, [software mode](../../architecture/software-mode.md) takes over from there: a cheap preset, automatic quality,
its own notice and the minimum requirements measured on lavapipe.

**Graphics switches.** Settings › General › Computer requirements has two switches, off by default, that add a
game flag to every start:

| Switch | Flag | What it does |
|---|---|---|
| Vulkan 1.2 mode | `--compatible` | Forces the 1.2 compatible mode on every start, even on a card that runs 1.3. It is no longer needed for an old card: the game and the launcher pick that mode on their own when only it works. |
| Low-performance mode | `--low-performance` | Every start begins from the lightest graphics preset; the game's options can still change each one during the run. |

A game older than a flag refuses the whole command line ("bad argument"), so the launcher only passes each flag to
games that know it: both from 0.1.0-beta.1127 (a development build gets them). Going back to a previous version
keeps Play working. Older launchers may still pass `--rdna2-safe`, which the game accepts and ignores; this launcher
no longer has that switch, and a `rdna2_safe_mode` left in `settings.json` is kept but unused.

**Manual launch options.** In Settings › Advanced › Starting the game you can stop relying on that check: "Launch
mode" picks Automatic (the one above), Without checking (start with the system's driver, no probe and no driver
change) or the package's software driver (use lavapipe without probing, to try it even when detection says
otherwise; a package without lavapipe, such as the macOS one, starts with the system's driver). You can also write
extra game arguments and environment variables (`NAME=value`, one per line, up to 32 of each); the player's ones are
applied after the software driver's, so they can correct a wrongly detected `VK_DRIVER_FILES`. Lines that are not
understood are ignored, never keep you from playing, and none of this is passed to the probe: it only changes how
the game starts. It is saved in `settings.json`, which keeps the fields a newer launcher wrote, and an unknown launch
mode there reads as Automatic.

**AppImage.** The AppImage's startup puts its folders ahead of `XDG_DATA_DIRS`, where the Vulkan loader
looks for the computer's drivers; the launcher removes them from the environment of `--check-system` and of the game
(`outside_appimage`).

**.deb.** It recommends `mesa-vulkan-drivers | vulkan-icd`, which apt installs by default: on a computer with an AMD or
Intel card without Mesa's Vulkan driver, this way the game plays with the card and not without it. The AppImage cannot
install anything and relies on playing without a graphics card.

**Windows.** The installer brings WebView2 and the game package `vulkan-1.dll`; card drivers cannot be installed
safely from the launcher. The package carries lavapipe in `lib/lavapipe/`, so without a card that works the game
plays without a graphics card (slower) and the notice above is shown. Updating the card's driver (or Windows) brings
the performance back. `dzn` is not shipped: the available build does not offer `descriptorIndexing` or
`bufferDeviceAddress`, which the game requires even in that mode.

`DWE_LAUNCHER_FREE_BYTES=<bytes>` fakes the free space, to see the space screens without filling a disk; with
`VK_DRIVER_FILES=/does/not/exist.json` in the launcher's environment the first check finds no GPU (no graphics card mode
if the game carries `lib/lavapipe`; if not, notice and start attempt, or a direct start with the manual "Without
checking" mode).

## Folders

| Path | What it is |
|---|---|
| `~/.config/indie-modding-games/dwe-launcher/settings.json` | The launcher's settings (data folder, language, remembered disc). Never the key or the server. On Windows `%APPDATA%\indie-modding-games\dwe-launcher\`, on macOS `~/Library/Application Support/indie-modding-games/dwe-launcher/`. |
| `<data>` | By default the game's, `~/.local/share/indie-modding-games/dwe` (`$XDG_DATA_HOME`; on macOS `~/Library/Application Support/indie-modding-games/dwe`), so the game started without the launcher sees the same. On Windows, `%LOCALAPPDATA%\indie-modding-games\dwe`: what is installed does not go to the roaming profile, and saves stay in the game's folder (`%APPDATA%\indie-modding-games\dwe`). |
| `<data>/game/versions/`, `state.json` | The installed versions of the game. |
| `<data>/content/` | What was read from the disc, as the first-run screen leaves it: `base.pak`, `ui_original/` and `install.yaml`. |
| `<data>/content.partial/`, `content.convert/` | Work area of a disc read and of the conversion of a loose base pack; they are deleted when done. |
| `<data>/logs/launcher.log`, `game.log` | The launcher's log and the output of the last game. |
| `<data>/addons/<id>/`, `addons.json` | The installed add-ons and their state (active, accepted permissions). |
| `<data>/addon-storage/<id>.json` | Each add-on's store (256 KB at most). |
| `<data>/custom-images/originals/`, `originals.stamp` | The images from the disc written by `dwx export-images`, and which game version and disc read they come from. |
| `<data>/custom-images/pack/`, `state.json` | The player's image pack (`user` layer) and whether it is on. `incoming/` is the staging folder when copying. |
| `<data>/species/<author.name>/`, `load_order.yaml`, `load_report.yaml` | The installed species, the ones on in load order (written by the launcher) and what the game left out (written by the game). `.staging/` is the staging folder when installing. |

`DWE_LAUNCHER_GAME_DIR=<folder>` uses an already unpacked package (for example the one from `package_linux.sh`) instead of
the installed versions: it is for testing without publishing anything.

## Building and testing

Everything runs in the `dwe-launcher-dev` image (`.devcontainer/launcher.Dockerfile`: stable Rust, Node LTS with the Tauri
CLI, WebKitGTK 4.1 and libsoup 3); the host only runs the result.

```bash
packages/tooling/launcher.sh image    # the image
packages/tooling/launcher.sh test     # cargo test (unit and fake server) and clippy
packages/tooling/launcher.sh build    # build/launcher/release/dwe-launcher
packages/tooling/launcher.sh bundle   # AppImage, .deb and their signatures (needs the private key)
packages/tooling/launcher.sh bundle-windows   # the Windows installer (NSIS) and its signature, built from Linux
```

The macOS `.dmg` is only built on a Mac (the release flow).

With `DWE_BUILD_SLOTS=<lock folder>` each build waits for one of the machine's two build slots, shared with the other heavy
builds. The fonts are copied from the game package (`packages/content/packs/game/ui/fonts`) at build time.

Each launcher package carries `LICENSE` (the project's MIT license) and `THIRD_PARTY_NOTICES.txt`: the licenses
of the Rust crates it is built with (those from `cargo metadata` for that system, with their `LICENSE*`,
`COPYING*` and `NOTICE*` files) and the font's. `packages/tooling/launcher.sh` writes them to `src-tauri/notices/` (outside git)
before building, with `packages/tooling/package/third_party_notices.py`, and Tauri copies them into the package
(`bundle.resources`: next to the program on Windows and Linux, in `Contents/Resources` on macOS). The interface uses no
npm packages. The release flow fails if a package does not carry them.

The interface is not minified: its HTML, CSS and JavaScript take about 200 KB (55 KB gzipped), Tauri puts them in the
program compressed with brotli and serves them from memory, so minifying would save a few KB of an installer
of several MB and would force adding npm and a bundler, and debugging unreadable code in the browser
tools. It will be reviewed if the interface grows a lot.

The Rust tests cover the manifest, version comparison, the SHA-256 and the signature, installation with an
atomic swap and rollback, unpacking `.zip` and `.7z`, the CUE sheet, the `install.yaml` record (with the
game's format) and an extraction with a fake `dwx`; `tests/fake_release/` starts a server that answers like
the gateway and tests the download without a key, with a key, with a tampered file, with another signature and redirected to another
server (which does not receive the key); `through_the_beta_gateway` does the same through the real gateway
(`apps/beta-gateway` with node) in front of `fake_release_server.py` acting as GitHub. `tests/addons_bridge.rs` tests
that an add-on reaches no privileged command and not the key. The gateway has its own tests
(`node --test apps/beta-gateway/`).

To test by hand, `apps/launcher/tools/fake_release_server.py <folder> --port 8765` serves the subfolders of `<folder>`
as releases (their files and `notes.md`); start the launcher with
`DWE_LAUNCHER_API=http://127.0.0.1:8765`, or put the gateway in front (see its README, "Testing locally").

## Publishing a release

Nobody picks versions or starts workflows for a test release: every change that lands in `main` (a merged pull
request) is built and published on its own as a **prerelease**, the "Testing" channel. A pull request brings together a batch of
features and fixes, so each test release is a batch
([Workflow](../../contributing.md#workflow)). A test release that has been tried becomes the
**stable** one by hand, without building anything again. The pieces:
`packages/tooling/package_release.sh --platform <computer> --out <repository folder>` builds the package (or takes one with
`--tarball`), signs it and adds it to `game-manifest.json` (one per version, with all the computers);
`--platform android-aarch64 --packs-from <the Linux package>` builds, signs and adds the phone's packs the same way
(`release_manifest.py check` takes it as `--packs-only android-aarch64`, so it is in the game manifest but not in `latest.json`);
`packages/tooling/package/release_manifest.py launcher` writes `latest.json`. The repository is public, so the Actions
minutes (macOS ones too) cost nothing. If Actions is not available, `packages/tooling/release_local.sh` is the
fallback for Linux and Windows ([Publishing from this PC](#publishing-from-this-pc)).

### The versions

- The game's version is `<CMakeLists.txt version>-beta.<N>`, with `N` the number of commits on `main`
  (`packages/tooling/ci/release.py version`). Each merged pull request adds one commit (*squash* merge), so each
  version from `main` has a greater `N` than the previous one. The tag is `v<version>`, for example `v0.1.0-beta.1031`.
- The `CMakeLists.txt` version (`project(dwe VERSION 0.1.0 ...)`) only changes by hand, in a pull request, to
  start another series (`0.2.0-beta.<N>` comes after all the `0.1.0-beta.*`).
- The programs do not carry the channel inside: the stable version is the same prerelease already tried, with the same
  files, signatures and manifests. That is why a player on the "Testing" channel does not download anything again when that version
  becomes stable, and one on the "Stable" channel receives exactly what was tried.
- The launcher has its own version (`tauri.conf.json`), which is bumped by hand when the launcher changes (see below).

### Test release: every merge into `main`

`.github/workflows/release.yml` runs on every push to `main` that touches more than documentation, tests or CI
(`paths-ignore`), and also by hand (*Actions → Release → Run workflow*). Every merge gets its own run: a newer merge
no longer cancels an older one. Their publish jobs go one at a time, and an older run that reaches its publish after
a newer release is out does not publish (a launcher takes the newest release it lists).

**It is built once, in the merge queue.** Pull requests go into `main` through the merge queue
([Workflow](../../contributing.md#workflow)), which squashes each one onto the newest `main` and runs `ci.yml` on that
commit before merging it. There the `package (<computer>)` jobs build the real game packages, Linux and Windows always
and Apple silicon macOS when the change touches the macOS build (the same steps as the `game` job of `release.yml`,
`.github/actions/game-package`), unsigned. The commit that lands on `main` has **the same tree**
(`git rev-parse <commit>^{tree}`) as the one the queue tested. That is why the packages are identified by the tree:
each artifact is called `package-<computer>-<tree>` and carries a `source.json` with the tree, the pull request
number, the commit it was built from and the package's SHA-256 (`packages/tooling/ci/packages.py`). They are kept 14
days. A pull request from a fork gets them too: the queue runs in this repository. An ordinary pull request run
builds no packages.

**Each computer joins the release when it is ready.** Linux and Windows publish the release; the Macs and the
Android APKs are added to it as soon as they are built and checked. A computer that fails or is slow never holds the
others back: the release goes out without it, and a launcher on that computer stays on the newest release that has
its package until it joins.

What `release.yml` does, in order:

1. **Plan** (about a minute): checks that the secret `DWE_SIGNING_KEY`, the variable `DWE_SIGNING_PUBKEY`,
   `DWE_BETA_GATEWAY` with an `https` URL, the secret `DWE_BETA_KEY` with 24 characters or more and the Android
   secrets `DWE_ANDROID_KEYSTORE` and `DWE_ANDROID_KEYSTORE_PASSWORD` are there (only whether they are: the keystore
   never reaches this job); computes the version and the tag; refuses if that commit already has a published version,
   if the game's version is not greater than the newest release's, or if the **launcher version** is not valid (see
   below). It then **creates the tag** on the commit, before anything is built: the publish job only uses it
   (`gh release create --verify-tag`). The tag of a run that never publishes is deleted by a later publish
   (`packages/tooling/ci/release_files.py orphan-tags`). Then it decides:
   - **Game packages.** It looks in the GitHub API for the merge queue's `ci.yml` run with packages of `main`'s tree
     whose `package` jobs finished successfully (`packages/tooling/ci/packages.py plan`). Those packages are
     **promoted**, and the computers without one (macOS when the change did not touch it, a failed job, expired
     artifacts, the GitHub API fails) are **built**. The release ships Linux, Windows and Apple silicon macOS; the
     Intel Mac only in a full build and when the release is promoted to stable
     ([Stable version](#stable-version-promoting-a-prerelease)).
   - **Launcher.** It is built only if something that makes it up changed since the newest published version
     (`apps/launcher` without its tests, `packages/tooling/launcher.sh`, its image, the fonts, `LICENSE`, the notices script or
     `release.yml`), if that version does not have all its signed files or `latest.json` has another version, or if its
     program does not carry this run's gateway, public key, beta key and links
     (`packages/tooling/ci/launcher_reuse.sh`; changing one of those variables or secrets rebuilds the launcher on the next
     merge). If not, the launcher files of that version are published again, with the same version and the
     signatures they already had, so installed launchers see nothing new.
   - **Android APKs.** The same with `packages/tooling/ci/launcher_reuse.sh --android`, whose inputs are also `dwx`'s and the
     Java the APK carries (apps/docs/architecture/android.md, "In the releases"). The content packs and the
     documentation are not among them: the phone takes its packs from the release's own Linux package, so new pack
     data never rebuilds the APKs.

   The run summary says which path it took and which computers join later.
2. **Build** (only if needed): one `game` job per Linux or Windows package plan did not promote, one `game-mac` job
   per Mac one (the Intel one built on an Apple silicon runner and tested with Rosetta) and, if the launcher changed,
   one `launcher` job per system (Linux, Windows and macOS), in parallel and independent: if one fails, the others
   finish anyway. None signs anything: the launcher is built without the signed Tauri update files
   (`DWE_LAUNCHER_UNSIGNED=1`; on macOS the `.app.tar.gz` is packaged separately, as Tauri does). Each launcher
   checks that its program carries the gateway, the public key and the beta key inside. If the APKs changed, the
   `android` job (`android.yml`, called as a reusable workflow) builds them on ubuntu beside the others, signed with
   the debug key; it does not wait for the Macs. When merges pile up, a Mac or Android job waiting for a runner is
   replaced by the newer merge's, so those computers skip the releases in between.
3. **Publish** Linux and Windows, as soon as their packages and launchers are there (it never waits for the Macs or
   the APKs). Only the publish jobs have the signing key and the Android keystore. If Linux or Windows is missing,
   the summary marks it as `MISSING` and nothing is published; *Re-run failed jobs* repeats only what failed (on its
   own, up to two times, when the only cause is a runner GitHub never started: [Workflow](../../contributing.md#workflow)).
   If both are there: it checks that each package is from `main`'s tree and is the file that was built
   (`packages/tooling/ci/packages.py verify`); it tests that the key signs and that the public key verifies that
   signature (`.github/actions/release-signer`); it signs the game packages and the launcher files that have no
   signature; it writes `game-manifest.json` with `main`'s commit; it checks each signature, the sizes, the computers,
   the commit and that no package carries disc data; it writes the notes (the titles of the pull requests since the
   previous version, with a header in Spanish); it creates the release as a draft, uploads the files (several at
   once), then `latest.json` and `game-manifest.json`, and only then publishes it as a prerelease. A launcher never
   sees a half-uploaded release (the gateway does not show drafts); the draft of a canceled run is deleted by the
   next one. When the APKs were reused, they and the phone's packs go out here too.
4. **Join**: `publish-mac` adds the Macs and `publish-android` the new APKs and the phone's packs
   (`packages/tooling/ci/join_release.sh`), each when its build is done, one at a time. Each fetches the release's
   manifests, signs and adds its files, checks the whole release again (the files already published by name,
   `release_manifest.py check --released`) and uploads with `packages/tooling/ci/release_join.py`: first the new
   files, then `latest.json`, and `game-manifest.json` last, so a launcher only sees a computer once its files are
   there. A manifest is replaced by uploading it under a temporary name, deleting the old one and renaming the new
   one: a launcher that asks in between finds no manifest and keeps to an older release. A join that fails leaves
   the release as it was; re-running its failed jobs adds the computer later, and a computer already in the release
   is left as it is.

With the merge queue's packages, Linux and Windows are out in about 3–5 min; the Apple silicon Mac joins about
10–15 min later when `game-mac` builds it, and new APKs about 20 min after the merge. The full build, with full
caches, about 10–12 min for Linux and Windows (the Mac jobs are the longest); cold (empty caches, or after changing
`vcpkg.json`, the triplets or the images), about 25 min. The game for Intel Mac is built on the Apple silicon runner
(`macos-15`), about 2.5 times faster than `macos-15-intel`. To force a full build by hand: *Run workflow* with
**full build** checked (it also builds the launcher and the Intel Mac). Every Monday `release.yml` does the full
build of the game and the launcher without publishing, so that path does not break unseen and the caches the
`package` jobs start from are up to date.

**Which commit a package names.** `main`'s commit only exists at merge time, after building. That is why, in CI,
the package (its `VERSION` file, its folder name and the F12 failure reports) names the **tree** it was
built from, `tree-<12 digits>` (`DWE_PACKAGE_SOURCE`, read by `package_linux.sh`, `package_windows.sh` and
`package_macos.sh`; on a PC they keep using `git describe`), and `game-manifest.json` names `main`'s commit
(`package_release.sh --commit`). To go from a tree in a report to its commit:
`git log --format='%h %T' origin/main | grep ' <tree>'`. Rewriting `VERSION` when publishing would force unpacking and
repacking each package and would not change what the game carries compiled inside, so it is not done.

### Stable version: promoting a prerelease

When a test release has been tried: *Actions → Promote → Run workflow* with its tag
(`.github/workflows/promote.yml`). In a couple of minutes, plus the Intel Mac build when it is missing:

1. It checks that it is a published prerelease, newer than the current stable one, with Linux, Windows, Apple
   silicon macOS and Android in it (if a computer is missing, re-run the failed jobs of its `Release` run first).
2. If it has no Intel Mac package (merges do not build it), it builds it from the release's commit and adds it to
   the release the way the Macs join a test release (`join_release.sh`), about 15–25 min; the launcher's universal
   macOS bundle already serves Intel Macs. So every stable release has every computer.
3. It downloads its files and checks, as a launcher would, each signature, `game-manifest.json` and the URLs of
   `latest.json`.
4. It marks it as a normal release and as the repository's latest (`releases/latest`), gives it the title
   `<tag> (estable)` and notes with the changes since the previous stable one.

Apart from the Intel Mac package it builds and signs nothing: the files, signatures and manifests are the same ones
that were tried. A tester with an Intel Mac on "Testing" gets new versions from the full builds and the stable ones. An
urgent fix follows the same path: a pull request to `main`, its test release, and promoting it.

**Caches.** Each `main` job saves to the Actions cache what the next run can reuse, and
pull requests read them. A pull request saves only the compiler cache entries it compiled itself, on top of `main`'s
(`.github/actions/pr-ccache`, `packages/tooling/ci/ccache_delta.sh`): GitHub keeps them in the pull request's scope, where
`main` and other pull requests never see them, one copy per job, and `cleanup.yml` deletes them when it closes (and once a day, for a fork's). The package ones (vcpkg, ccache and xwin for each computer) are saved by the `game` job, which with
promotion runs in the full builds and every Monday:

| Cache | Key | What it saves |
|---|---|---|
| vcpkg dependencies, per computer | `vcpkg.json`, `vendors/vcpkg-ports/`, `packages/tooling/triplets/`, toolchains and the image (on macOS, also the pinned LLVM) | 6–8 min per computer; it is saved even if packaging fails. Before saving it, `packages/tooling/ci/prune_vcpkg_cache.sh` deletes the packages the build no longer uses, so it does not grow with each dependency change, and the sources' downloads over 20 MB. The Windows one is also read by the pull requests' `windows` check |
| vcpkg dependencies and xwin of the Linux and Windows packages, again after eviction | those of their rows | `release-caches` saves them on each merge when their exact key is missing, instead of waiting for the next full build; while they were missing, each pull request built them from source (6–8 min more, and the `windows` check all of Windows'). `pr-caches` saves only the `linux` check's. Before saving a new vcpkg cache the earlier copies of its prefix are deleted (`.github/actions/trim-caches`), so two copies for one computer do not coexist |
| vcpkg dependencies of the `linux` check (`vcpkg-ci-linux-x86_64`) | the same | its triplet (`x64-linux-libcxx-release`) is not the package's: `pr-caches` saves it so each pull request does not build the 44 dependencies. The Android builds restore it too: their host tools (Slang) and the host's `dwx` are the same packages, so the Android caches (`vcpkg-android-<abi>`) keep only what it lacks, without the big downloads |
| Game objects (ccache), per computer | one per run; the earlier ones are deleted before saving it, and it only saves the objects that run built or reused (those from earlier commits filled the limit and evicted the vcpkg ones) | 12–20 min of building, except the files that changed. The package's tree (`DWE_BUILD_COMMIT`) is received only by `bug_reporter.cpp`, so it does not invalidate the rest of the game. The pull requests' `package` jobs start from it |
| MSVC libraries and Windows SDK (xwin) | the image's Dockerfile | ~1 min of download |
| libc++ and Intel MoltenVK for the Intel Mac package (`macos-cross-x64`) | the LLVM version and `packages/tooling/package/macos_cross_libs.sh` | building Intel's libc++ on every run; `.github/actions/macos-tools` saves it on `main`, the `package` jobs only read it |
| Objects of the pull requests' checks (`ccache-ci-linux`, `ccache-ci-windows`) | one per run; the `pr-caches` job saves them, only with the objects that run used. Its size limit (4 GB) leaves room for a whole build: at 1 GB ccache evicted, while building, entries the build still needed | so that `linux` and `windows` build only what the pull request changed |
| Game objects of a promoted merge (`ccache-release-linux-x86_64`, `-windows-x86_64`) | as the game objects; `release-caches` builds those two packages again when the merge was promoted, as the `game` job does not run | without it the `package` jobs started from the last full build's objects and compiled more of the game with every merge |
| A pull request's own objects (`ccache-pr-<job>-<number>-`) | one per job; only the entries its build wrote or hit that `main`'s copy lacks | the next push compiles only what changed since the previous one |
| Cargo downloads and cargo-xwin Windows files of the launcher, per system | `Cargo.lock` and the launcher's Dockerfile | the downloads. The compiled dependencies (`build/launcher`, ~600 MB per system) are not saved: the launcher is only built when it changed, and they took the place of the game's vcpkg caches |

**Cache budget.** GitHub keeps 10 GB of caches per repository and past that evicts the least recently used, whatever
they hold: a merge's Android caches, saved last, once evicted the `linux` check's and every pull request's `linux` job
ran out of time. So every cache is saved through `.github/actions/save-cache`, and `packages/tooling/ci/cache_budget.py`
lets it in only if it fits in 9 GB, first deleting the caches that matter less: the `linux` and `windows` checks' come
first, then `perf`'s and the Linux and Windows packages', the pull requests' own, the launcher's, and last the Mac and
Android ones (these only up to 7 GB, as several jobs save them at once). A missing cache of the first two groups keeps
its space free until it is saved again. The APK job keeps no Gradle or Rust cache, as their actions save past the
budget. `cleanup.yml` sweeps once a day and lists the caches in its summary.

When the vcpkg cache is missing (the 10 GB limit evicts it), the job downloads the dependency sources again from their
servers. vcpkg downloads them with `packages/tooling/ci/fetch_source.sh` (`X_VCPKG_ASSET_SOURCES`, set by
`packages/tooling/dev.sh` and by the vcpkg installs on macOS): it retries on any error and, for kernel.org, also tries
its other servers, because `mirrors.edge.kernel.org` went down twice in November 2026 and the Linux package
failed because of it. If everything fails, vcpkg still tries the port's addresses.

*Publish* signs with npm's `tauri` (pinned version, from the npm cache) instead of building the launcher's
image (2–3 min less). The Docker images
(the development one and the launcher's) are stored in GitHub's container registry
(`ghcr.io/indie-modding-games/dwe-dev` and `dwe-launcher-dev`, tagged with the hash of `.devcontainer/`):
`packages/tooling/ci/image.sh` pulls them instead of building them, and builds and pushes them when `.devcontainer/` changes.

**The launcher version.** An installed launcher only updates to a version **greater** than its own (the one in
`apps/launcher/src-tauri/tauri.conf.json`, which goes in `latest.json`). That is why, if anything changed in `apps/launcher/ui` or
`apps/launcher/src-tauri` (not counting `tests/`) since the newest published version, the version must be bumped in
`tauri.conf.json`, `Cargo.toml` and `Cargo.lock` in the same pull request. `packages/tooling/ci/launcher_version.sh` checks it
on every pull request (the `launcher-version` check) and again before publishing: it fails if the launcher changed and
its version is the same as the `latest.json` of that release, if it is lower, or if the three files do not match.
`packages/tooling/release_local.sh` does not check it: it must be looked at by hand.

## Publishing from this PC

The flow's fallback. `packages/tooling/release_local.sh` does on the PC the same as `release.yml` for Linux and Windows (macOS
needs a Mac), with the same scripts and Docker images: the game packages (`package_linux.sh`,
`package_windows.sh`) signed with `package_release.sh` into a single `game-manifest.json`; the launcher's AppImage, `.deb` and
Windows installer (`launcher.sh bundle` and `bundle-windows`) with the gateway and the public key
inside, and their signatures; and `latest.json`. It needs Docker, `gh` signed in and, once, the Windows
libraries (`packages/tooling/dev.sh windows-sdk`, which asks to accept their license).

From a clean copy of `origin/main`:

```bash
git fetch origin && git switch --detach origin/main
packages/tooling/release_local.sh --tag v0.1.0-beta.1 --notes-file notas.md --upload
```

- It asks **once** for the key's password, in the terminal and without showing it. The private key
  (`~/.dwe-signing/dwe-signing.key` by default, `--key` for another) and the password only reach the containers
  that sign, through the variables `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: never on a
  command line, in a file or in the log, and they are deleted when finished.
- Before building it checks that the key signs and that its `.pub` (`--pubkey`, by default `<key>.pub`) is the
  repository's `DWE_SIGNING_PUBKEY` variable: a wrong password fails in seconds, not after the build.
  The gateway is the `DWE_BETA_GATEWAY` variable (`--gateway` for another) and the main screen's links are the
  optional variable `DWE_LAUNCHER_LINKS` (`--links` for others; without it, none), as in the flow. The beta
  key comes from `DWE_LAUNCHER_BETA_KEY` in the environment (the value of `BETA_KEY`; a GitHub secret cannot be
  read): without it, it does not build.
- Everything goes to `build/release-local/<tag>/` (`--out`, always inside `build/`): what is uploaded in `dist/`, the
  log with the timings in `logs/`.
- Before uploading it checks that each file has its `.sig` and that the public key verifies it (the `.deb` too),
  reasonable sizes, that the two manifests read and name only `linux-x86_64` and
  `windows-x86_64`, that no package carries disc data (the same check as the packagers) and that the
  two launchers carry the gateway and the public key.
- With `--upload` it creates the **draft** release and prerelease `<tag>` in `Indie-Modding-Games/dw-engine` on the commit
  of `origin/main` (it refuses if the copy has changes or is not on `origin/main`), uploads all of `dist/` (game
  packages and their `.sig`, `game-manifest.json`, AppImage and its `.sig`, `.deb` and its `.sig`, Windows installer and its
  `.sig`) and lastly `latest.json`, with the files' download URLs by version and name, as the flow does (the
  gateway swaps them for its own). Unlike a file's number, that URL stays valid if the file is
  uploaded again. Nothing is published: the owner reviews the draft and publishes it by hand.
- If the tag already exists, or there is a published release with that name, it always refuses; a draft with that name
  is only deleted with `--replace-draft`. Without `--upload` it only builds and checks (`latest.preview.json` carries example
  URLs); `--upload --no-build` uploads, after checking again, what an earlier run left.

Measured on this PC with the test key (2026-11-04, fresh copy with the vcpkg and ccache caches already full):
33 min in total; images 12 min (the development one was rebuilt entirely; with cache, seconds), Linux game 3 min,
Windows game 11 min, Linux launcher 4 min, Windows launcher 3 min, signatures and checks 7 s. It takes about 10 GB
in `build/`. `--dry-run-key <folder>` is only for testing the script: it creates a throwaway key there and builds
with it without asking anything (it never uploads).

## Interface mount points

The interface is organized into four named slots (`ui/js/slots.js`): `sidebar` (the sidebar), `tabs` (the
pages that take the center: today, the add-ons'), `news` (the cards of the news panel) and `settings` (the settings sections). The launcher's pieces
register there just as an add-on will. The privileged commands (disc, downloads, extraction,
starting programs) are only in `ui/js/api.js` and in the Rust commands (`src-tauri/src/commands/`); what a
piece receives to paint itself (`slotContext()`) carries neither the beta key nor the disc path.

## Add-ons

Community add-ons use those same slots. How to make one, the v1 API and its limits are in the
guide [Launcher add-ons](../../guides/launcher-addons.md); here, how the launcher hosts them:

- **Backend** (`src-tauri/src/addons/`): the manifest (`manifest.rs`), the safe unpacking of folders and `.zip`
  (`package.rs`: paths that escape, links, size and number of files), the two-step install with the permissions
  notice (`mod.rs`, with the commands in `src/addon_commands.rs`: `addon_inspect` prepares and shows,
  `addon_install` installs only if the player accepts), the
  store (`storage.rs`), `net.fetch` (`net.rs`, a separate client with no key or cookies) and the bridge (`bridge.rs`),
  which only knows the v1 API calls and checks again on each one that the add-on is active and has
  the permission.
- **Own scheme** `dweaddon` (`protocol.rs`): it serves only the folder of each active add-on, with a strict
  per-add-on CSP. The launcher's CSP only allows loading frames from that scheme.
- **Interface** (`ui/js/addons.js`): each add-on runs in an `<iframe sandbox="allow-scripts">` (opaque origin, no Tauri
  IPC, which only exists in the main page). Its messages are recognized by the frame that sends them, are
  limited to 40 per second and only the API calls pass to the backend. The frames are never moved in the DOM (that would
  reload them): tabs and sections are hidden and shown.
- **Safe mode:** `--safe-mode`, Settings → Advanced or the notice that appears if the launcher did not close properly the last
  time with active add-ons (detected by a `running` file in the settings folder that is deleted on exit).
- The examples: `apps/launcher/addons/example-notes/` ("Notes") and `apps/launcher/addons/test-fetch/` (a test of
  `net.fetch` and of isolation against the fake server). The bridge client is in `apps/launcher/addons/sdk/`.

## Custom images

The Images section (`src-tauri/src/custom_images/`, `src/image_commands.rs`, `ui/js/custom-images.js`) manages a
single `user`-layer pack in `<data>/custom-images/pack`. While it is on and has images, "Play"
starts the game with `--mods` pointing to it. The rules, the names and how the game draws them are in the guide
[Custom images](../../guides/custom-images.md).

- **Prepare:** the first time the section is opened, or when the game version or the disc read change,
  `images_prepare` runs `dwx export-images` on the content (with the team's packs, for the names in
  the launcher's language) into `originals/`. It needs 400 MB free.
- **Check:** each file is recognized by its path from the first `map/` or `texture/` folder (case-insensitive,
  `\` counts as `/`) and must be one of the originals. Only the PNG header is read: the same
  aspect ratio, from 1 to 8 times, and a single scale per map. Anything that is not a PNG is ignored in the bulk load; what is
  equal to the original is skipped. Paths that escape the folder are rejected.
- **Load:** `images_inspect` shows the summary without writing anything; `images_apply` copies through `incoming/`. A folder
  is walked up to 16 levels and 20000 files; a `.zip` only with names that do not escape it; 256 MB per file.
- **The list:** `images_overview` groups the maps by the letters of their id (the game has no zone data) with the
  most repeated name of the group, and the images by folder. The thumbnails are `data:` URLs from `images_thumbnail`.
- **Export:** it copies `originals/` into a new folder `dwe-images` (or `-2`, `-3`...) with `README.txt`
  (`src-tauri/src/custom_images/readme_es.txt` in Spanish, `readme_en.txt` in any other language) and `maps.tsv`.

The tests: `custom_images/tests.rs` and `the_players_images_are_mounted_while_they_are_on` in `launch.rs`.

## Species

The Species section (`src-tauri/src/species/`, `src/species_commands.rs`, `ui/js/species/`) manages the species folders
in `<data>/species/`. When that folder exists, "Play" adds `--species <data>/species` when the game takes it: before
playing the launcher asks the game with `--launcher-flags`, which lists the options it takes (`src-tauri/src/game_flags.rs`,
`LauncherFlags` in `apps/game/src/options.hpp`). An older game refuses the question and gets no `--species`; a build that
is not a version and the game bundled on Android take every option.

- **Install:** `species_install` takes a `.zip` with the species folder at its root or as its only folder. It is
  unpacked into `.staging/` with the add-ons' limits and checks (`src/safe_zip.rs`: no path that leaves the folder, no
  links or backslashes) plus the game's: only `.yaml`, `.glb`, `.png` and `.ogg`, 64 MB and 256 files at most. Then
  `species.yaml` must have `format: 1`, an `author.name` id equal to the folder's name and a level from 0 to 6, and
  `model.glb` (binary glTF), `contract.yaml` and `text/en.yaml` must be there. A PNG in `model.glb` larger than
  2048 × 2048 is refused with `species-texture-too-big` and its size (`src/species/glb.rs` reads the PNG headers). The
  folder replaces an older one with the same id and the id goes last in `load_order.yaml`.
- **Load order:** `load_order.yaml` (`format: 1`, `enabled: [...]`) lists the species that are on, in order; a folder
  it leaves out is installed but off. Without the file the game loads every folder by name, so the first write keeps
  them all on. `species_set_enabled`, `species_move` and `species_remove` change it.
- **The list:** `species_list` gives each species' name in the launcher's language (`text/<lang>.yaml`, else English),
  level, place in the order, `requires`, what it requires that is off or missing and which installed species need it;
  removing or turning off one that others need asks first and names them.
- **Load report:** the launcher starts the game with `--load-report <data>/load_report.yaml` next to `--species`; the
  game writes it each time it starts (format 2: `notes` with reference, kind, what, why and plan B, and `essentials`,
  [Optional content](../../architecture/optional-content.md)). The section shows the notes with their plan B; a species
  the report lists as essential has a "Needed by the game" chip and can be neither removed nor turned off
  (`species-essential`). A report in `<data>/species/` from an older game is still read.
- **Guide:** "Step-by-step guide", next to the install button, opens [a new species, step by step](../../modding/new-species.md)
  in the browser, in Spanish when the launcher is in Spanish and in English otherwise. When the game closes the section
  reads the list and the report again (`forgetSpecies`), so the report of the game just played is there.
- **Android:** the file picker gives a `content://` address; `species_install` copies it into the species folder
  first (`android::open_picked`) and removes the copy after the install.

The tests: `species/tests/` and `the_species_folder_is_mounted_with_its_load_report_when_there_is_one_and_the_game_knows_the_flags` in
`launch.rs`.

## Expansions

The Expansions section (`src-tauri/src/expansions/`, `src/expansion_commands.rs`, `ui/js/expansions/`) manages the
[expansions](../../modding/expansions.md) in `<data>/expansions/<id>/`, each one a pack of the `mods` layer.

- **Install:** `expansion_install` takes a `.zip` with the pack folder, named as its id, as its only folder (or its
  files at the zip's root). It is staged and moved in place like a species (`safe_zip::install_staged`), with larger
  limits: 1 GB and 20000 files, 10 folders deep, only the file types the game loads. `pack.yaml` must have a pack id,
  a `MAJOR.MINOR.PATCH` version and `layer: mods`; every file outside `species/` must give an asset id, every folder
  in `species/` must be named `author.name`, and the `license` file it names must be there. A new expansion is off; a
  reinstall keeps its place.
- **Load order:** `load_order.yaml` (`format: 1`, `enabled: [...]`) like the species one, but without the file none
  is on (`LoadOrder::opt_in`). `expansion_set_enabled`, `expansion_move` and `expansion_remove` change it; removing
  asks first.
- **The list:** `expansions_list` gives each expansion's `name`, `description` and `credits` in the launcher's
  language (else English), its version, the first line of its `license` file, how many species folders it carries and
  its place in the order. The ↑/↓ buttons that change the order show only while more than one expansion is on.
  Each row's mark is the Expansions icon in the theme's colours (an expansion brings no icon of its own), with its
  place in the order on a badge while it is on (`css/components/expansions.css`).
- **Launch:** "Play" adds one `--mods <data>/expansions/<id>` per expansion that is on, in order, before the custom
  images' `--mods`. Every game takes `--mods`; a game older than the species in packs refuses an expansion with a
  `species/` folder and leaves it out with the reason in its log.
- **Android:** a picked `content://` address is copied into the expansions folder first, as for the species
  (`species_commands::install_picked`).

The tests: `expansions/tests.rs` and `the_expansions_that_are_on_are_mounted_in_order_before_the_images` in
`launch.rs`.

## To do

- Test the launcher on a real Windows and everything on a Mac (the keyring, paths and each system's installer).
- Test the add-ons on Windows (there the scheme is `http://dweaddon.localhost/`) and macOS.


## Platform capabilities

The launcher is one program for every platform. The official features (updates, update channel, check now, rolling back, logs,
disc, add-ons, language, computer requirements, bug reports) exist everywhere and each platform does them in its own way; only
what exists solely for a computer is absent on Android. Where the ways differ there is **one table**,
`capabilities_for(platform)` in `src-tauri/src/capabilities/` (tested for Windows, Linux, macOS and Android), which `status`
sends as `status.capabilities`. The page asks `can(name)` (`ui/js/platform/capabilities.js`) instead of asking which platform it runs on;
`isAndroid()` stays only for sections that exist only on a phone (Graphics quality, Automatic start, Bug reports, the first-run
and About texts). Windows, Linux and macOS share one row: they differ in how a thing is done, not in whether it is offered.
The table is picked by the first part of the platform key (`manifest::platform_key`: `windows-x86_64`, `linux-x86_64`,
`darwin-aarch64`; a bare `macos` or `windows` works too): `android` gets the Android row, anything else is a computer.

| Capability | Windows, Linux, macOS | Android | What the page does with it |
|---|---|---|---|
| `drag_drop_disc` | yes | no | Drop hints, drop overlay and the "drop your disc here" text; otherwise "Tap to pick your disc". |
| `disc_from_documents` | no | yes | The disc comes from the system's document picker (content URIs) instead of a file dialog. |
| `launcher_self_replace` | yes | no | The "Update the launcher automatically" switch and its note. An APK cannot replace itself: the update check and the channel stay visible. |
| `game_package_update` | yes | no | The game package check, "Update the game automatically" and going back to the previous game. |
| `team_packs` | no | yes | The updates are the team's packs (check now, download when notified, news card) and "go back" returns to the previous set. |
| `desktop_requirements` | yes | no | The graphics diagnosis steps, the maker's driver pages, Windows Update, the 1.2 rescue and the graphics-step reset. The Graphics row (the phone's GPU and Vulkan) stays. |
| `data_folder_change` | yes | no | The change and reset buttons of the data folder; on Android the path is shown only. |
| `open_logs_folder` | yes | no | "Logs" opens the folder; on Android it shares a zip of the logs. |
| `custom_images` | yes | no | The Images view; on Android a notice says it is not available yet. |

`game_package_update` and `team_packs` are always opposite: a game is either a package in the data folder or part of the app.
The commands behind a feature a platform does not have keep answering `unsupported` (the default bodies of the platform traits, see [Backend modules](#backend-modules)), as a second guard.

## Android (Tauri 2 mobile, experimental)

On Android the launcher and the engine are **one app** (package `org.indiemoddinggames.dwe`, decision of 2026-11-30, ADR 0027): the
launcher is the Activity the home screen opens and the game (`DweActivity`, process `:game`) is a second Activity of the same
APK (apps/docs/architecture/android-launcher-bridge.md). `packages/tooling/android.sh all` compiles the engine, stages it with the team's packs
(`packages/tooling/stage_android_game.sh`), builds the arm64 debug APK with this project's Gradle build, installs it over the app on the
phone (same package and key: `files/content`, saves and packs stay; the package changed with the merge of ADR 0027, so the first install is a new app) and starts it; `package`, `install`, `run`, `log` do each
step; `doctor` checks the tools. Differences from the desktop:

- Play starts the game's Activity inside the app (`GamePlugin.kt`, the `PLAY` action and the `ARGS` array of ADR 0027, with the graphics preset written first); it refuses with `game-unavailable` when the APK has no engine (a by-hand CI run whose game build failed); it answers `missing-file` when there is no content, and the
  game itself goes back to the launcher when its content is missing. Leaving the game (or Restart) brings the launcher back.
  `game_running` is the game's real state: a lock file of the game's process, watched by the launcher.
- Install from disc, reading the disc again, deleting the content, the team's packs and the requirements work on the launcher's
  own `dwx` (`libdwx.so` in its package) (apps/docs/architecture/android-launcher-bridge.md, "Flows implemented on the launcher
  side"): the disc comes from the system's file picker (`.bin`, `.iso`, `.zip`, `.7z`, or a `.cue` picked together with its `.bin` files: `install_documents`), is copied to the app's folder, extracted and cooked there and then moved into `files/content` and `files/packs` by the storage
  layer (`android_content::ContentStorage`, `DirectStorage`: SHA-256 before and after, atomic renames with a retired folder and a
  write-ahead journal: if the process dies in the middle, the next start of the launcher puts the old content back and removes
  the orphan `stage/` and `tmp/disc/`; the retired folder is deleted only when the content is consistent, and kept if it cannot
  be restored). A long install has no foreground service: it must be started again if Android kills the app meanwhile (see
  the bridge's "Known limit").
  The data folder on Android is the app's `files/`, the game's own. New commands: `delete_content`, `check_packs`, `update_packs` (`no-android-pack` for a
  release without the `android-aarch64` package; releases published from this change on carry
  `dwe-game-<version>-android-aarch64.tar.xz`, built and signed by `release.yml` like the other packages). `update_game`, `convert_content` and the custom images still answer `unsupported`; the add-ons are not gated by the platform (not tried on the phone). There is no second APK to install: a new game is a new version of this app.
- Requirements: free space of the launcher's data folder and, instead of the game's probe, the Vulkan version the phone declares
  (1.3 needed) with the GPU's name from the driver (Graphics row); see "Android: graphics preset and automatic start" below.
- No updater plugin; the beta key lives in a file in the private folder (no keyring), a documented sandbox compromise.
- Touch: every interactive control is at least 48 css px (dp) at `pointer: coarse` whatever the root font size (the last
  `@media (pointer: coarse)` block of `css/platform-touch.css` uses pixels, because the rem sizes shrink on the short viewport). Layouts:
  a `max-height: 460px` block fits the folded outer screen (about 800×345 css px: Settings fills the screen and scrolls, the
  games grid shrinks), the interior folded (about 840×700) uses the desktop layout, and under 640 px wide (portrait) the
  sidebar becomes a bottom bar with names and Settings is one column with its tabs in a row. The page uses the theme picked in
  Settings › Appearance (by default the system's light or dark one). What is not available on Android yet (custom images, preparing older content and downloading a whole game
  package) is shown in place with its reason instead of failing, and every other `unsupported` answer opens a dialog «Not available on Android yet»
  (`android.*` keys of `ui/js/i18n`). The failure code `no-android-pack` has its own text. Updates, the channel, check now, Rollback and Logs work
  (decision of 2026-11-30), in their own way: see "Platform capabilities" and "Android: rollback and logs".

### Android: bug reports

The game writes its bug reports (F12, or Select + Start held for one second) into the game's user data folder, which on
Android is the app's `files/`: `files/reports/<YYYYMMDD-HHMMSS>-<map>/` (the saves are in `files/saves`; same folder as the
launcher's data, `DWE_ANDROID_FILES`). A player cannot reach that folder, so Settings › General has a **Bug reports** card
(Android only, `ui/js/settings/sections/bug-reports.js`): it says how many reports exist and the newest one's date and size, what a
report holds (a save of the game at that moment, a screenshot, the end of the log and the route; nothing is sent by itself), and
a **Share the latest report** button (48 px target; disabled while there is no report, while it prepares and while the game
runs). With no report it says "No reports yet. In a game, hold Select + Start for one second."; a failure shows under the
button with its `failure.*` text (`no-reports`, `io`).

Two commands (`src-tauri/src/commands/reports.rs` over `platform/android/sharing.rs` and `reports/`, Android only; they answer `unsupported` elsewhere): `list_reports` (newest first: name,
date read from the name, bytes, files) and `share_report` (`name` optional, the newest by default; a name with a path
separator, `..` or `:` is refused, and the folder must exist under `reports/`). `share_report` zips the folder with the
`zip` crate (deflate; entries `<name>/<file>`) into `<cache>/reports/<name>.<unix ms>.zip` (`DWE_ANDROID_CACHE`, set by
`MainActivity`; a zip older than 10 minutes is deleted before a new one is written and at every start of the launcher, so one that was just shared is not cut) and calls the Kotlin plugin's `shareFile`
(`GamePlugin.kt`): a `FileProvider` URI (authority `${applicationId}.fileprovider`, the provider the manifest already had;
`res/xml/file_paths.xml` now exposes only `cache/reports/`) in an `ACTION_SEND` chooser with `FLAG_GRANT_READ_URI_PERMISSION`.
The plugin refuses any file that is not directly inside `cache/reports/`. The reports stay in `files/reports` after sharing.
Tests: `reports/tests/` (list order and sizes, name validation, the zip's entries, deleting earlier zips, a zip that fails half way).

### Android: rollback and logs

Both are official launcher features (Configure menu and Settings) and work on Android, but neither can be the desktop's
(there is no game folder to swap and no logs folder to open).

**Rollback = the previous set of the team's packs** (`rollback_packs`, `platform/android/packs.rs` over `android_content/`). The engine is inside the APK, so
what changes between versions on a phone is the team's packs; the content read from the player's disc is not part of it. When
`update_packs` writes new packs, `DirectStorage::write(Area::Packs)` first copies the set in place into `files/packs.previous.new`
(hard links, a copy where the file system refuses them: a pack file is only ever replaced by a rename, never written in place)
and, once the new packs are verified, makes it `files/packs.previous` (the one before it goes: only current and previous are
kept, as on desktop). A failed or stopped write keeps the old previous set; with no packs in place no stale set is left.
`rollback_packs` (refuses with `game-running` while the game runs, and with `busy` during another task; `no-previous` when
none is kept) swaps the two sets: it copies the previous set into `files/packs.swap`, moves `packs` to the retired folder
(journaled first, as every move of this storage), renames the copy to `packs`, checks the file list and sizes, commits the
journal and makes the replaced set the new previous one, so going back can be undone. An interruption at any point is undone
at the next start (`tidy` also removes `packs.previous.new` and `packs.swap`). Settings keep the two records
(`packs_applied`, `packs_previous`: game build and packs version each); a set kept for another game build (a new APK brings
its own packs) is not offered, and the release the player went back from is not offered again by `check_packs` until a newer
one appears (`packs_update_needed`). `status.has_previous` is true when a usable previous set exists, so the same Configure
entry and Settings › Updates block (button, text, confirmation dialog) work with Android texts (`android.rollback*`,
`cfg.rollbackPacks`); with none kept the block says "No previous version is kept yet.".

**Logs = share them** (`share_logs`, `platform/android/sharing.rs`). There is no folder to open, so the same entry reads «Share logs»
(`cfg.logsShare`) in the Configure menu and in Settings › Advanced: it zips the files directly inside the logs folder
(`launcher.log`, `launcher.old.log`, the game's output; entries `logs/<file>`) into `<cache>/reports/dwe-logs.<unix ms>.zip`, using the
same share folder as the bug reports (old zips go as above) and the same `shareFile` call; the FileProvider
and the plugin are unchanged (`file_paths.xml` still exposes only `cache/reports/`). No file gives `no-logs`. The logs never hold
the beta key or a token (`log::redact`). Tests: `reports/tests/` (the zip's entries, unique names, the 10-minute retention, no logs) and
`android_content/tests/` (previous set kept and replaced, rollback swap and undo, interruption, records).

### Android: graphics preset and automatic start

Two things the launcher does on a phone that the game's earlier ImGui launcher did (or could not): it reads the phone's GPU and
screen and sets the game's graphics options for them, and it can start the game by itself.

**The GPU and the screen: how they are read (decision of 2026-11-30).** The launcher needs the GPU's name before the game has
ever run, so the game's own probe (`dwe-game --check-system`, `system_check.cpp`) cannot be the source: there is no game
process in the launcher's life cycle on a phone, and starting one just to ask would cost a Vulkan instance and a process for a
label. Options weighed:

| Option | Verdict |
|---|---|
| A Vulkan instance from Rust (`ash`, `ndk`) | Gives the device name and driver, but adds a dependency and a loader loaded into the launcher's process; the name Vulkan gives is the same the driver gives GLES. Not needed. |
| `PackageManager` feature `android.hardware.vulkan.version` | No GPU name, only the declared Vulkan version. Kept for the version and the 1.3 requirement (it was already there). |
| The game writes its detected GPU to a file the launcher reads | Only works after the first run, and the first run is when the preset is needed. |
| **An off-screen OpenGL ES context in the Kotlin plugin (`GamePlugin.kt`, `gpuInfo`) and `GL_RENDERER`** | **Chosen.** No new dependency, no permission, no game process, a few milliseconds; the driver reports the same name for GLES and Vulkan (on the Pixel Fold, `Mali-G710`). The 1×1 pbuffer context is made and dropped at once; the shared EGL display is not terminated (the WebView uses it). |

`gpuInfo` also returns `GL_VENDOR`, the screen the window is on now (pixels, density, smallest width in dp, refresh rate) and
whether the phone has a hinge sensor (`android.hardware.sensor.hinge_angle`, a foldable). `src-tauri/src/graphics_preset/` turns it into the
**family** (`mali`, `adreno`, `other`, `unknown`), the model and the **screen kind**: `inner` (a foldable open, smallest width
≥ 600 dp, where Android starts calling a screen a tablet's), `outer` (a foldable closed), `phone` and `tablet`. The family comes
from `GL_RENDERER` and `GL_VENDOR` together: `mali` or `immortalis` is `mali`, `adreno` or `qualcomm` is `adreno`, no name at all
is `unknown`, anything else `other`. The model is `GL_RENDERER` without the `(TM)` some drivers add. For the Graphics row the
family becomes the Vulkan vendor id (`0x13b5` ARM, `0x5143` Qualcomm, 0 otherwise), so the maker reads as on a computer. The Graphics row of Settings › General › Computer requirements
shows `Mali-G710 · ARM Mali · Vulkan 1.4`; `check_system` answers it in `graphics.gpu` and, more fully, in `phone`.

**The preset.** The game has **no resolution or render-scale option**: what it reads in `settings.yaml` and the launcher can
set is its graphics options (`packages/field_scene/src/GraphicsOptions.hpp`), `hd_scenery`, `fps_limit` and `low_power`
(`apps/game/src/core/settings/UserSettings.hpp`). A preset is a fixed set of those nine keys:

| Key | High | Balanced | Light |
|---|---|---|---|
| `shadows` | `sun` | `round` | `round` |
| `enhanced_lighting`, `vivid_colors` | on | on | off |
| `scenery_quality`, `texture_filter` | `upscaled` | `smooth` | `smooth`, `nearest` |
| `antialiasing` | on | off | off |
| `hd_scenery` | on | on | off |
| `fps_limit` | 0 (none) | 60 | 30 |
| `low_power` | off | off | on |

*High* is the game's own defaults. The three option sets are constants (`graphics_preset/constants.rs`) and every key the
launcher may write into the game's `settings.yaml` (these nine plus `launcher_auto_start` and `launcher_download_on_notice`)
is named once in `game_settings::keys`. The selection (`graphics_preset::choose`, one match keyed by *verified GPU*, *GPU named*
and *bigger screen than 2208×1840*) is deliberately small, because the only evidence is one phone:

- **Evidence.** The game has been run and played on one GPU, the Mali-G710 of the Pixel Fold (Tensor G2), at its inner screen
  (2208×1840) with everything on, which is *High*. Nothing else was measured: no frame times, no other GPU.
- `Mali-G710` at a screen of no more pixels than 2208×1840 (the inner and the outer screen of the Fold) → *High*, **not**
  provisional. At a bigger screen → *Balanced*, provisional.
- Any other GPU (another Mali, an Adreno, anything else, or none named) → *Balanced*, **provisional**; *Light* when the screen
  has more pixels than 2208×1840, since the sharpness options cost more the more pixels they cover. These are cautious guesses,
  not results, and the page says so ("Provisional: …") next to the choice. No performance is claimed for them.
- The page words the reason it gets with the suggestion: `verified-gpu`, `verified-gpu-big-screen`, `untested-gpu`,
  `untested-gpu-big-screen` or `unknown-gpu` (no GPU name, whatever the screen).

**When it is written.** The launcher reads the phone when it opens (`check_system`) and again right before Play, and writes the
preset into the game's `settings.yaml` (the data folder's, the game's own `files/`) only when `graphics_preset::needs_write`
says so: the first run, another GPU or screen in "auto" (the fingerprint is family, model, Vulkan version, screen kind and size,
whatever the orientation), or another choice of the player. Anything the player changes inside the game afterwards stays until
one of those happens. The merge keeps every other line of the file (`game_settings::merge_settings`): the game's file is flat
(`key: value`), so it is not parsed as YAML; a key counts only at the start of a line (an indented one belongs to another key), a
key already there is replaced in place, the others are added at the end, and a file with CRLF line ends keeps them. Writing the
same values twice changes nothing. The first time, the file is copied to `settings.yaml.launcher-backup`. It is never written while the game runs (the game saves that file). The choice
(`graphics_mode`: `auto`, `high`, `balanced`, `light`, read with the same serde names the page sends) and what was last written (`graphics_applied`) live in the launcher's
`settings.json`. Settings › General › Graphics quality changes the mode (`set_graphics_mode`); "Back to automatic" returns to
the phone's choice and writes it at once.

**Automatic start** (`src-tauri/src/autostart/`, `commands::auto_start`, `ui/js/autostart/`; Settings › Updates ›
"Automatic start", off until the player turns it on, as `AppSettings::launcherAutoStart` of the game's earlier launcher, which
the launcher also writes to `settings.yaml` as `launcher_auto_start`, with `launcher_download_on_notice`). When the app opens:

1. The rules (`autostart::plan`) say whether it runs: the switch is on, the game's content is installed, the game is not
   running, no task is running, it has not already run in this process (once per opening of the app), and the page was **not**
   opened by the game handing the player back (`RestartActivity` brings the launcher forward with
   `FLAG_ACTIVITY_REORDER_TO_FRONT`, which `GamePlugin.openedByGame` reads): the player is never sent straight back into the game
   they just left. The checks are one ordered table and the first that applies is the reason the page shows, in this order:
   off, already ran, returned from the game, game running, busy, no content (so with the switch off the page names the switch).
   A run and a return from the game both count as having run (`Plan::marks_ran`): the launcher stays until the app opens again.
2. A full-screen page shows the three steps (search, download, enter the game) and a **Cancel and open the launcher** button of
   48 px, focused, which also answers Esc and the controller's B.
   The screen stays up at least 2.5 s (`MIN_SCREEN`) before *Enter*, so a fast or failed search still leaves time to read it and to
   press Cancel. The page is a loading screen: it stays up through *Enter* until the game takes the screen (and goes away when the game ends,
   or when the launcher is shown again), so the launcher's home never flashes between the two. Cancel works up to the moment the game is asked for (the 2.5 s
   above); after it the game is already starting and the page just goes away when the game ends.
3. *Search*: `check_packs`, at most 10 s. *Download*: only when there are newer team packs, `update_packs` (size, SHA-256 and
   signature checked as for a game package). *Enter*: `play`.
4. **The network never blocks the game.** No answer, a server error, a release without packs for the phone (`no-android-pack`, the
   case today), a timeout or a failed download all end in entering the game with the packs it already has. Only Cancel stops it,
   and it leaves the player in the launcher; a download that was cancelled is stopped by its own cancel flag, never dropped in
   the middle of writing the game's packs.
5. The steps are a small state machine (`autostart/machine.rs`): `Step::next(event)` gives the next step, or none to stop at the
   launcher, plus a note for the log. *Search* goes to *Download* only for newer packs and to *Enter* for up to date, no answer
   or a timeout; *Download* goes to *Enter* when done or failed and stops when cancelled; a Cancel at any step stops. The times
   (`SEARCH_TIMEOUT` 10 s, `MIN_SCREEN` 2.5 s, and the 100 ms `CANCEL_POLL` at which a step that only reads checks for Cancel) are
   in `autostart/constants.rs`.

**Download when notified** (default on): when the launcher is open and `check_packs` finds newer packs, it downloads them by
itself unless the game is running or a task is (`autostart::download_on_notice`); off, the news panel offers a Download
button. The **channel** (Stable or Testing) is the one of the other platforms (`set_update_channel`); on Android it picks the
release the packs come from. The sketch's "Check now" button looks for packs.

`play` answers `busy` while a task is running (an install or a download of packs is writing the game's files).

**Tested (2026-11-30, Pixel Fold, Mali-G710, Android, debug build).** The Graphics row shows `Mali-G710 · ARM Mali · Vulkan 1.4`;
on the first run the launcher wrote *High* into the game's `settings.yaml` (the nine keys, every other line kept, the original
copied to `settings.yaml.launcher-backup`) and `graphics_applied` (`Mali|Mali-G710|vk1.4|Inner|2208x1840`) into the launcher's
`settings.json`; the page says "Inner screen, 2208×1840 · 60 Hz", "In use: High" and "Tested". With Automatic start on and the
version server unreachable ("error sending request"), the launcher logged `automatic start: no answer (network: ...), entering the
game` and the game started within a second. **Not tested:** any GPU other than the Mali-G710 (Adreno, other Mali, the outer
screen, a tablet), so those presets stay provisional; the Cancel button on a real device (the failed search ends before it can be
tapped); a search that really takes time; a real pack download (`no-android-pack` today); the return from the game
(`openedByGame`) beyond the log line `launcher intent flags 0x10000000` of a plain launch; light theme and controller focus on
the device.

## Backend modules

The Rust side (`apps/launcher/src-tauri/src/`) keeps one folder per feature: `mod.rs` only declares and re-exports,
`types.rs` and `constants.rs` hold the data, and the tests sit beside the code (`tests.rs` or `tests/` with a
`test_support.rs`). Everything that touches the disc, the network or other programs is a command; the page only shows state
and asks for them.

**Commands and platforms.** `commands/` has one file per feature (`status`, `install`, `updates`, `launcher_update`, `play`,
`requirements`, `settings`, `packs`, `phone_graphics`, `autostart`, `reports`, `tasks`) and `types.rs` with what they answer
(`Status`, `UpdateInfo`, `Requirements`, `PacksInfo`, `PhoneGraphics`...). A command is a thin adapter: it calls
`platform::current()` and builds the answer. `platform/` is a strategy chosen at build time: `DesktopPlatform` (Windows, Linux,
macOS) or `AndroidPlatform`, each implementing small traits (`Install`, `Play`, `AutoStart`, `GamePackage`, `LauncherUpdate`,
`TeamPacks`, `PhoneGraphicsPreset`, `Sharing`, `Startup`). A feature that exists on one platform only has a default body that
answers `unsupported` with the feature's detail (`failure::Feature`: `android` for the game package, `launcher update`,
`packs`, `graphics`, `reports`, `logs`), so the other platform simply does not override it. `Play` lists the checks made before
a start (`PLAY_CHECKS`: running, busy, game, content, space); `commands/play.rs` walks that list for both. Android's automatic
start is a loop over `autostart::Step` that asks the state machine for the next step after each event.

| Module | What it holds |
|---|---|
| `state/` | `AppState` (settings, busy flag, cancel flag, kept release, beta key, add-on runtime, kept GPU check) and its helpers: `begin()` (one task at a time), `change_settings`, `require_space`, the release lookups and the build's signing key. |
| `failure/` | `Failure` (`code: detail`), every code the page knows (`code.rs`), the named details (`detail.rs`) and `Feature`. |
| `settings/` | `settings.json`: the model, its lenient reading (an unknown key is kept, a wrong value falls back), the Android group (`AndroidSettings`, flattened so the file keeps its old keys), languages, launch options and the data folder. |
| `appearance/`, `commands/appearance.rs` | The look (see Appearance): the `appearance` group of `settings.json`, checked by shape, and the wallpaper's copy (PNG, JPEG or WebP by their first bytes, at most 20 MB, a content address on Android). |
| `content.rs`, `content/` | The player's content (`record.rs` the install record, `dwx.rs` the runs of dwx, `packs.rs` the pack moves): `dwx identify`, `dwx extract --progress` into `<data>/content.partial`, `dwx cook-pak` into `base.pak`, then the packs move into `<data>/content` with an `install.yaml` record, as the game's own first-run screen does. `convert()` cooks the loose base folder of an older install without reading the disc again (ADR 0017). |
| `disc.rs` | What the player picks: a disc image `dwx` reads (`.cue` with its `.bin`, `.bin`, `.iso`), an archive holding one (`.zip`, `.7z`, unpacked first), or a format `dwx` does not read, which is named. |
| `store.rs` | The installed game: each version in `<data>/game/versions/<version>/` and `state.json` naming the current and the previous one; an update replaces the state file in one rename, so the game is always the old or the new one. |
| `releases.rs`, `manifest.rs`, `updates.rs`, `verify.rs` | The releases through the beta gateway (the key only ever goes to the gateway: `reqwest` drops it on a redirect to another host), `game-manifest.json`, the download, checked by size, SHA-256 and minisign signature (the Tauri updater's key format, so one key signs the launcher and the game) before anything is unpacked. |
| `auto_update.rs`, `beta_key.rs` | What the launcher does by itself when a check finds something (never while the game or another task runs) and the last check's result; the beta key (environment, built in, or an older launcher's keyring entry, removed once), never logged or sent to the page. |
| `launch.rs`, `graphics_step.rs`, `diagnosis.rs`, `system_check/` | Starting `dwe-game` with its output in `<data>/logs/game.log`; the graphics step an early failure moves down; the game's graphics diagnosis as the page's steps; free space, the GPU probe and the makers' driver pages. |
| `game_flags.rs`, `program_answer.rs` | The options the installed game takes (`--launcher-flags`), asked before playing; the short run of a package program for its answer, shared with the system check. |
| `android/`, `android_content/` | The Kotlin plugin bridge (only built for Android: environment, picked documents, device, share sheet, starting the game's Activity) and the game's storage (`DirectStorage`, journaled moves, packs rollback). |
| `graphics_preset/`, `game_settings/`, `autostart/`, `capabilities/` | The phone's preset, the keys of the game's `settings.yaml`, the automatic start's rules and state machine, and the capability table. |
| `reports/` | The game's bug reports and the launcher's logs zipped for the share sheet (`cache/reports/`, kept 10 minutes). |
| `addons/`, `addon_commands.rs` | Community add-ons (apps/docs/guides/launcher-addons.md): `addon.json`, safe unpacking, storage, `net.fetch` only to declared hosts, the `dweaddon` scheme with a strict CSP and the versioned bridge. Add-ons never reach a command: their iframes are sandboxed on another origin. |
| `custom_images/`, `image_commands.rs`, `pak.rs` | The player's own images (apps/docs/guides/custom-images.md) and the one-file `.pak` reader the background uses. |
| `expansions/`, `expansion_commands.rs` | The installed expansions ([Expansions](#expansions)): install from a `.zip`, `load_order.yaml` and the list. |
| `species/`, `species_commands.rs`, `safe_zip.rs` | The installed species ([Species](#species)): install from a `.zip`, `load_order.yaml`, the list with its dependencies, the game's `load_report.yaml`; `safe_zip.rs` is the safe unpacking the add-ons share. |
| `log.rs`, `links.rs`, `events/`, `layout.rs`, `blocking.rs` | The launcher's log (never a token), the built-in links (`DWE_LAUNCHER_LINKS`), the events sent to the page, the folder names and `blocking()`, which runs disk work off the async runtime. |

## Page modules

The page (`apps/launcher/ui/`) is plain ES modules with no bundler, one folder per feature. Each folder keeps its constants in
`constants.js`, apart from state and logic. `ui/js/app.js` is only the entry: it registers the built-in slot items, mounts the
slots, wires the controls, starts the input and the backend listeners, then runs `boot-sequence.js` (status, requirements,
automatic start, add-ons, loose content, then the update and pack checks).

| Folder or file | What it holds |
|---|---|
| `contract/` | The names shared with the Rust side: `FAILURE` (every code of `failure/code.rs`), `EVENT`, `TASK`, `TASK_STEP`, `AUTOSTART_STEP`, `GRAPHICS_MODE` and `CAPABILITY`. One entry per line, so a new backend code is a one-line diff. |
| `platform/` | `can(name)` over `status.capabilities`, `isAndroid()`, and the facade helpers `byCapability(cap, {on, off})`, `byDevice({android, other})` and `ifCan(cap, build)`. Code that differs per platform picks a table entry instead of branching (for example `ROLLBACK` in `rollback/`, `LOGS` in `logs/`, `UPDATES` in Settings). |
| `state/` | The page's single `state` object and the selectors that read it (`isBusy`, `isReady`, `discNeeded`, `slotContext`...). `slotContext()` is the public copy a slot item paints from: never the disc path or anything secret. |
| `appearance-boot.js`, `appearance/` | The theme, accent and wallpaper lists and the before-first-paint step (a classic script in `<head>`, `window.dweAppearance`); `sync.js` applies `status.appearance`, loads the player's image and keeps its small copy. The picker is `settings/sections/theme.js` and `wallpaper.js`. |
| `rules.js` | `firstMatch(rules, ...args)`: the chain of responsibility behind every rule table (`{when, build}` or `{when, run}`, first match wins, `always` closes the chain). |
| `redraw.js` | `redraw()`, a mediator so features can ask for a full redraw without importing the views. |
| `controls.js`, `dom.js` | Shared building blocks (`button`, `row`, `chip`, `switchRow`, `labeledRow`, `statusLine`, `pathLine`; `el`, `add`, `reconcile`, `toast`, `ask`, `topDialog`). `reconcile` keeps one child per key and never moves an existing one, so an add-on's iframe is not reloaded. |
| `messages/` | The message dialog and the failure tables: `onCode(code, run)`, `otherwise(run)`, `handleFailure(rules, failure)` and `showFailureUnless(...codes)`. |
| `status/` | `refresh()` and `settingCall()`, which saves a setting and redraws. |
| `tasks/` | Disc install and re-read, loose content conversion, `play` and `runTask` with its failure table. |
| `updates/`, `packs/`, `reports/`, `rollback/`, `logs/` | One feature each; the last-check line and the packs line are rule tables. |
| `requirements/` | The system check, the GPU texts, the driver buttons, the advice block (overlays, fixes) and `REQUIREMENT_NOTICES`, the requirement part of the home notice chain. |
| `game-exit/` | `exitText(exit)`: a rule table for the message after the game ends (advice, next step, graphics start, device lost, Windows hang, crash code). |
| `autostart/` | Android's automatic start: the overlay, the run and the remembered flag. The flag's storage key is defined once, as `data-storage-key` on `#autostart` in `index.html`; `boot.js` reads it before the modules load so the overlay shows on the first frame. |
| `input/` | `mode.js` (touch, pointer or pad, mirrored on `<html data-input>`), `keyboard.js`, `spatial-nav.js` (nearest control in a direction: forward distance plus 3x the sideways one, at least 2 px ahead; scrolls 140 px when nothing is further), `gamepad.js` (polling with a 0.55 dead zone, first repeat 380 ms, then 130 ms), `pad-actions.js` (the `PRESS` table: A, B, LB/RB, Y, X and the directions), `touch-hold.js` (a 500 ms hold shows an icon's label for 2.2 s) and `hints.js`. |
| `views/` | `home/` (notice chain, main action table, action bar, pills, drop zone), `popups/` (a registry: configure menu, add-ons popover, news panel; outside click and Esc close them), `news/`, `community.js` (the Discord invite and its button), the sidebar, the games and add-on pages, `navigation.js` (`selectView`, `renderViews`), `drag-drop.js` (a drop target table: Settings › Add-ons, Images, Species, Expansions, the disc) and `render-all.js`. |
| `settings/sections/` | One file per Settings card (`{id, tab, order, title, fill, available?}`); `index.js` registers them in order. `settings.js` owns the dialog, the tab list and its keys. |
| `species/` | The Species view: the install box, the rows (switch, order, remove with the species that need it) and the load report. |
| `expansions/` | The Expansions view: the install box and the rows (switch, order, remove, credits and license). |
| `api.js`, `addons.js`, `addon-library.js`, `custom-images.js`, `slots.js`, `i18n.js` | The privileged calls, the add-on host and bridge, the add-on library, the Images view, the slots and the texts. A slot item is `{id, order, label?(), render(container, context), disabled?}`: the sidebar uses `label()` and `icon()`, a tab or a Settings section fills its panel, a news item fills one card (returning `false` hides it). |

The styles are split the same way and linked from `index.html` in the cascade order the old single sheet had:
`css/base.css` (the fonts, the tokens every theme shares, the root size that scales with the window), `css/themes/*.css`
(one file per theme, the accents and the wallpapers; see Appearance), `css/layout.css`
(backdrop, sidebar, tooltips, the stage and its pills), `css/components/*.css` (one file per part of the page),
`css/layout-compact.css` (short and narrow windows) and `css/platform-touch.css` (touch targets, the folded and portrait
phone layouts and the automatic start screen) last. The text font is the game's Noto Sans, copied from the game pack at build
time (Latin and Cyrillic); Chinese, Korean and Japanese use the system's CJK fonts (`--cjk-fonts`, chosen per `lang`), so
nothing is downloaded. Components use only the tokens.

The notice above the main button, the main button, the pills, the task texts, the drop targets and the exit message are
tables walked by `firstMatch`, so a new case is one entry. Release notes are rendered as DOM (`notes.js`), never parsed as
HTML. The add-on frames are posted to with target `"*"` because their origin is opaque; nothing secret is ever sent.

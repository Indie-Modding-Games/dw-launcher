# Android: one app, the launcher and the engine

Status (2026-11-30): **built; the test results on the phone are in "Tested on the phone".** The client's decision of
2026-11-30 is ONE app and ONE APK: the package `org.indiemoddinggames.dwe` holds the Tauri launcher (the Activity the
home screen opens) and the SDL engine (a second Activity). The file keeps its old name because the links to it exist; it
used to describe the two-app design, whose ContentProvider ("the bridge") is gone. What it replaced is listed in
"What the one app removed".

## The shape

| Piece | Where | What it is |
|---|---|---|
| `MainActivity` (Kotlin, Tauri) | `apps/launcher/src-tauri/gen/android/app/src/main/java/org/indiemoddinggames/dwe` | The app's home (`LAUNCHER`). The launcher's page in a WebView, the Rust library `libdwe_launcher_lib.so`, the plugin `GamePlugin.kt`. Free orientation (portrait, landscape, folded, unfolded) |
| `DweActivity` (Java, SDL) | [dw-android](https://github.com/Indie-Modding-Games/dw-android)'s `java/game/org/indiemoddinggames/dwe`, with SDL's own Java in `java/sdl`; here they arrive in the game bundle as `game-java/game` and `game-java/sdl` | The game. Not exported: only the launcher starts it. Process `:game` |
| `RestartActivity` | same folder | Brings the launcher back to the front from a game that ends (process `:restart`) |
| `libdwe-game.so`, `libdwx.so` | `jniLibs/arm64-v8a` (staged, not versioned) | The engine (SDL inside, as on every platform) and the phone's `dwx`, which the launcher runs on the player's disc |
| The team's packs | `assets/packs/*.pak` (staged, cooked at build time) | `DweActivity.installPacks` copies them to `files/packs` when the APK is newer than the copy |

The Gradle project of the launcher is the only build of the APK: `app/build.gradle.kts` sets `applicationId` and
`namespace` to `org.indiemoddinggames.dwe` (ADR 0027: the Kotlin of the launcher, the Java of the game and the JNI names of the
Rust library are all in that one package) and adds the game bundle's `src/main/game-java/game` and `src/main/game-java/sdl`
as Java source folders (its `checkGameJava` task stops the build with a clear message when they are missing). The
manifest of that module declares both Activities (`.MainActivity`, `.DweActivity` with the `PLAY` intent filter) and
`RestartActivity`.

### Where the game comes from

The game's side of the APK is built in [dw-android](https://github.com/Indie-Modding-Games/dw-android) (its
`docs/en/android.md`): each dw-android release carries `dwe-android-game-<version>.tar.xz` and `SHA256SUMS`, tagged with
the dw-engine release the bundle was built from. The bundle unpacks into the Gradle project's `src/main`:

| Path | What |
|---|---|
| `jniLibs/<abi>/libdwe-game.so`, `jniLibs/<abi>/libdwx.so` | The game and the phone's `dwx`, stripped (`arm64-v8a`, `x86_64`) |
| `assets/EXTRACTOR_VERSION` | The extractor version of that engine |
| `assets/UI_ADDONS` | The interfaces that game can open, one id per line; with `modern` in it the launcher offers [the new interface](launcher.md#the-games-interface). A bundle without the file has only the classic one |
| `assets/packs/*.pak` | The team's packs and the classic UI, cooked |
| `game-java/game/`, `game-java/sdl/` | The game's activities and SDL's Java, which must match the libraries |

None of it is versioned here (`app/.gitignore`). The release workflow downloads the newest dw-android release that has a
bundle (or the one of the dw-engine tag given to the run), checks it against `SHA256SUMS` and unpacks it; for a local
build, dw-android's `tools/stage_game.sh` stages the same files into a dw-launcher checkout beside it. CI's contract
tests only need the Java: `packages/tooling/ci/game_java.sh [<dw-android ref>]` fetches it into `src/main/game-java`.

A release goes out in this order: a dw-engine release; dw-android's release for that tag (its submodule moved to the tag
first); this repository's release (**Actions > Release**), whose APKs carry that bundle; then the launcher's version in
dw-engine (`packages/tooling/package/launcher-version`), whose next release signs and ships it.

### Why this build and not the other (decision 2026-11-30)

Before, the game was packaged by hand (`scripts/package_android.sh`: aapt2, javac, d8, zipalign, apksigner) and the
launcher by Gradle. Merging the two into one APK had two directions: (1) the Gradle project takes the engine's pieces as
source folder, jniLibs and assets; (2) the hand-made script also learns to carry the launcher's dex, resources and
Rust library. (1) was chosen because the launcher's side is the one with real machinery that is not ours to
reproduce (Tauri's generated Kotlin and Rust glue, the Rust build task, AndroidX and Material dependencies, the manifest
merger, resource linking of a dozen libraries) and the engine's side is only three inputs: one `.so`, a folder of
`.pak` files and ~25 plain Java files. `packages/tooling/stage_android_game.sh` stages those inputs (stripped library, packs cooked
with a host `dwx`; today dw-android's `tools/stage_game.sh`) and `packages/tooling/android.sh package` (today dw-android's `android.sh package`) runs the Tauri CLI (`tauri android build`), which runs Gradle. The
hand-made packager and the game's own manifest and resources were removed (the game's resources were one theme and the
icon; the theme moved to `values/dwe_theme.xml`, the launcher's icon is the app's).

### The game in its own process (`:game`)

`DweActivity` has `android:process=":game"`. Evidence and reasons:

- The two halves are two native runtimes that were never built to share an address space: the launcher is a Rust
  library with its own allocator, threads and a WebView; the engine is a C++ library with SDL statically linked, its own
  JNI registration (`SDLActivity`, `main()` on an SDL thread) and the Vulkan device. A process per runtime keeps a crash,
  an abort or an `exit()` of one from taking the other.
- A game process that ends, ends alone: `DweActivity.onDestroy` kills its own process when the activity is finishing
  (SDL leaves its statics and the native thread state behind; a cached process would start the next game on top of them),
  and `RestartActivity` (process `:restart`) does the same for a game that does not end by itself within 4 s, then brings
  the launcher to the front. The launcher's process, its page and its state stay as the player left them.
- Memory: the launcher's WebView does not count against the engine's process while the game runs, and Android can reclaim it
  independently.
- `RestartActivity` needs a pid that is not the launcher's: it kills the game's, and the launcher must not be that one.
- Cost: two processes load the app's `Application` and AndroidX initialisers; nothing else is duplicated (the launcher's
  library is loaded only by `MainActivity`, the engine's only by `DweActivity`).
- The launcher's Rust code runs only in the main process: `MainActivity` sets `DWE_ANDROID_FILES`, `DWE_ANDROID_LIBS` and
  `DWE_ANDROID_GAME` there (`android/app_env.rs`), and the game process needs none of them.

Tested on the phone, see "Tested on the phone" (`dumpsys activity` shows both Activities in one task, `pidof` two
processes).

### The task, Play, quit and restart

`launchGame` (`GamePlugin.kt`) starts `DweActivity` through the contract of ADR 0027 (the action `org.indiemoddinggames.dwe.action.PLAY` of this package, the command line in the string-array extra `org.indiemoddinggames.dwe.extra.ARGS`, which `DweActivity.getArguments()` hands to the game), inside the app, in the launcher's task. The game
starts, copies the packs if the APK is newer, and **if the content is missing or of another extractor version it asks
`restartToLauncher` and ends** (`platform/PlatformShell.cpp`, `needsFirstRun`): the ImGui first-run screen (`first_run_screen`) is
not reached on Android, only on the desktop, and the game has no launcher screen of its own. Quitting from the
pause menu calls `restartToLauncher` as before. `RestartActivity` waits for the `:game` process to be gone and starts the
app's launch intent with `FLAG_ACTIVITY_NEW_TASK | FLAG_ACTIVITY_REORDER_TO_FRONT` (not `CLEAR_TASK`: the launcher's
`singleTask` Activity is below the game in the task and is brought to the front, so Tauri's page is not rebuilt).

## Where the data lives (one folder)

The launcher's data folder on Android is the app's own `files/` (`settings::default_data_folder`), so the launcher and the
game see the same layout:

| Path under `files/` | Owner | |
|---|---|---|
| `content/` | the player's disc, cooked (`base.pak`, `ui_original/`, `install.yaml`) | written by the launcher, read by the game |
| `packs/` | the team's packs | copied by `DweActivity` from the APK's assets; newer ones written by the launcher |
| `packs.previous/` | the set of the team's packs before the last write | kept by the launcher (hard links) for the rollback; never read by the game |
| `saves/`, `custom-images/`, `disc-import/`, `cache/` | the game | never touched by the launcher |
| `settings.yaml` | the game | the launcher writes only its own list of keys (`game_settings::keys`: the graphics preset, the automatic start and the interface), never while the game runs |
| `logs/` | both (`launcher.log` is the launcher's) | |
| `config/indie-modding-games/dwe-launcher/` | the launcher's `settings.json`, add-on and beta-key state | |
| `stage/`, `tmp/disc/`, `retired/` | the launcher's work | removed after every flow; what a flow that died left is settled at the next start (`DirectStorage::tidy`, see "Writing the content") |
| `game.running` | the game's lock file | see below |

**Migration.** Two earlier packages existed: the launcher's own (`org.indie_modding_games.dwe_launcher`) and the one-app build
of this work, which used the game's `com.indiemoddinggames.dwe`. The app now has the id of ADR 0027, `org.indiemoddinggames.dwe`, a
package the phone has not seen: it installs next to the others (not over them), starts empty (the player reads the disc again) and
its `settings.json` starts from the defaults. The older packages stay installed and orphaned (they do nothing useful; only the
user removes them, dw-android's `android.sh` never does). The folder `files/bridge` the old provider used for its staging is removed
on start (`DirectStorage::tidy`: never `content`, `packs` or `saves`).

## Writing the content (`DirectStorage`)

The pipeline (pick the disc, copy, `dwx identify`/`extract`/`cook-pak`, progress, Stop, the packs' download and checks,
requirements, delete) talks only to the trait `android_content::ContentStorage`; its implementation in this build is
`DirectStorage` (`android_content/direct_storage.rs`), the same pattern the provider used, without any IPC:

1. The launcher cooks into `files/stage/content` (`content::extract` with the stage as data folder).
2. `write(area, folder, ...)` refuses while the game runs (`game-running`), hashes every staged file (SHA-256, honouring
   Stop), then for each top-level entry of the folder, in name order with `install.yaml` last: renames the entry that is in
   the area into `files/retired/<n>` and renames the new one into place (stage and area are both under `files/`, so each
   rename is atomic; the other form of the base pack leaves too: `base.pak` replaces a loose `base/` and the reverse),
   and hashes the files again where they landed. A failed rename or a hash that differs puts back what was moved,
   newest first (`roll_back` answers whether everything is back). Only when everything is in place (and the journal says
   so) are the retired entries and the stage deleted; if the rollback cannot put an entry back, `files/retired` is
   **kept**, the failure says so and the log has the line: it holds the only copy of the old content.
3. **The journal (`files/retired/.journal`).** Before each rename the storage appends one line to it (`<retired entry or
   "-">`, a tab, `<entry's place>`; both paths relative) and syncs the file, so a process that dies half way leaves exactly the
   list of moves it may have made. When all the new files are verified it appends `committed`. A line cut off while it was
   written (no newline) is ignored: its move was not made.
4. **Recovery (`recover`)**, run at every start of the launcher (`tidy`) and at the start of every `write` and
   `delete_content`, before anything is touched: with a `committed` journal (or no journal: the process died before moving
   anything) the retired folder is garbage and is deleted; otherwise every journaled move is undone newest first (an entry
   whose retired copy is not there was never moved and stays; an entry with no previous one is removed), and the folder is
   deleted only when everything is back. If one entry cannot be put back, `retired` is kept, `tidy` logs it and a new write
   refuses to start over it (`io`). `install.yaml` still goes last, so a recovered or interrupted install never describes a
   base pack that is not there. A new install after the recovery starts from the restored content.
5. `delete_content` renames `files/content` into `files/retired/content` in one step (journaled the same way, `committed`
   afterwards) and deletes it, also refused while the game runs.
6. `tidy` also removes the orphans of an install that died: `files/stage` and `files/tmp/disc` (never `content`, `packs` or
   `saves`).
7. **One unit of moves.** A write, a delete and a rollback of the packs share the same unit of work (`Moves`,
   `android_content/moves.rs`): `begin` recovers, then opens a fresh retired folder and its journal; each move is journaled
   before it is made (`vacate` retires the entry in the way under `retired/<n>`, or journals `-` when there is none;
   `retire_as` gives the retired entry a name); then either `commit` and `finish` (the retired folder goes) or `abort`. `abort`
   is the one failure path of all three flows: it puts back what was moved, newest first, and deletes the retired folder only
   when everything is back; otherwise it keeps it, logs it and answers `io` ("rollback incomplete, old packages/content/packs kept in
   retired").
8. Folder trees are walked without following links: `files_of` and the hard-link copy skip symbolic links and special files,
   and deleting a tree removes a link itself, never what it points to.

The same trait carries the team's packs (area `packs`) and the installed state (`has_base_pack`, `install.yaml`).

### "The game is running", for real

The old flag lived in the provider's process memory. Now `DweActivity` writes `files/game.running` (its pid) as the first thing of
`onCreate` (before `installPacks` rewrites `files/packs`, so the launcher never writes packs under it) and removes it in `onDestroy`; the launcher's `game_running(files)` is true only if the file exists **and** `/proc/<pid>/cmdline`
is `org.indiemoddinggames.dwe:game`, so a lock left by a process the system killed does not count and a recycled pid does
not either. `DirectStorage` checks it before every write, and a thread of the launcher (`watch_game`, 0.7 s) keeps
`AppState::game_running` up to date and emits `game-exited` when it turns false, so the page shows the launcher as it was
left. The game, for its part, only starts from the launcher.

### Known limit: a long install has no foreground service

Reading and cooking a disc takes minutes and runs in the launcher's process as a plain thread of the Tauri app, with no
foreground service. While the launcher is on screen this is fine; if the player leaves the app, Android may freeze or kill the
process (and the system's Doze/standby rules apply). The effects are contained: a killed install leaves only `stage/`,
`tmp/disc/` (removed at the next start) and, if it died during the final moves, a journaled `retired/` that the next start
restores, so the installed content is never half replaced. The install has to be started again. A foreground service
(with its notification and `FOREGROUND_SERVICE_DATA_SYNC` permission) would remove the limit and is not implemented: it is its
own piece (service, permission, notification channel, Tauri bridge) and the safe failure above is enough for now.

## How the launcher runs `dwx`

Unchanged from the two-app design, now in the app that is also the game: an app may only run programs from its
`nativeLibraryDir`, so the phone's `dwx` is `jniLibs/arm64-v8a/libdwx.so` (stripped; `useLegacyPackaging = true` and
`extractNativeLibs="true"` make Android extract it), the directory is `DWE_ANDROID_LIBS` (set by `MainActivity`) and `GamePlugin.environment` gives Rust the extractor version (`assets/EXTRACTOR_VERSION`) and the declared interfaces (`assets/UI_ADDONS`). The game bundle carries both (dw-android's `tools/stage_game.sh` stages them). The engine's own use of `libdwx.so`
(`dev_disc.cpp`) finds the same file. The disc comes from the system's file picker as a `content://` address: it is copied
into `files/tmp/disc` (a second copy of the disc while it is read) and deleted afterwards.

## The team's packs and their updates

The packs are cooked at build time into `.pak` archives and carried as the APK's assets; `DweActivity.installPacks` copies
them to `files/packs` whenever the APK's `lastUpdateTime` differs from `packs/.installed`. A new APK always brings its own
packs. For packs newer than the installed APK the launcher (`check_packs`, `update_packs`) downloads the archive from the
gateway (`android-aarch64`), checks size, SHA-256 and minisign signature (`updates::fetch_verified`), unpacks it into
`files/stage/packs` and writes it with `DirectStorage` (area `packs`). No release carries that package yet, so both answer
`no-android-pack`.

**The previous set (rollback).** The engine is in the APK, so going back on a phone means the team's previous packs
(`rollback_packs`; the player's content is not part of it). Writing the `packs` area first copies the set in place into
`files/packs.previous.new` (hard links; a plain copy where they are refused: a pack is only ever replaced by a rename) and,
once the new packs are verified, makes it `files/packs.previous`, dropping the older one: only current and previous are kept.
`DirectStorage::rollback_packs` swaps the two with the same journal as a write (copy of the previous set into `packs.swap`,
`packs` to the retired folder, rename, verify the file list, commit, the replaced set becomes the previous one); `tidy` removes
`packs.previous.new` and `packs.swap` and undoes an interrupted swap. It refuses while the game runs. Details of the order:

- A write of packs turns the snapshot into `packs.previous` only after the journal's commit: a death before it would have the
  next start put the old packs back while the previous set already was a copy of them. Keeping it is best effort: the new
  packs are already in place, so a failure there only means there is nothing to go back to.
- A rollback whose commit fails is undone in the same call (the journal is not committed, so the next start would put the newer
  packs back anyway): the disk and the answer agree. Once committed, the set rolled back from becomes the previous one without a
  moment with none: the old previous set is renamed to `packs.previous.old`, the new one renamed in, and only then the old one
  deleted. If there was no set in place before the rollback, the old previous set stays. A failure in these renames is logged;
  the packs in place are right either way.
- At every start, after the settings are loaded, `drop_unusable_previous_packs` removes a previous set recorded for another game
  build (`previous_packs_usable`). An unknown build (the plugin did not answer) proves nothing, so the set stays until a start
  that knows it.
- The records follow the sets (`android_content/packs_records.rs`): after a send the applied record is the release and the kept
  one is what was applied before for this build (the build's own packs when the launcher never sent any); a rollback swaps
  both records.

The launcher's settings keep which version each set is (`packs_applied`, `packs_previous`); a set kept for another game build is never offered, since
a new APK overwrites `files/packs` with its own. Logs, on the same bridge: the launcher shares a zip of `files/logs` through
`shareFile` (the same `cache/reports/` folder as the bug reports). Details: docs/launcher.md, "Android: rollback and logs".

## Flows implemented on the launcher side

- **Install from a disc** (`install_disc`, `reextract` with a path): the file picker's `content://` address, opened with
  `GamePlugin.pickedOpen`, is copied into `files/tmp/disc/` (progress, Stop; the commands are `install_disc` with one address and `install_documents` with several). Several files may be picked: a `.cue` comes with its `.bin` files (all copied by name, the missing ones are named in the error), a `.bin`, `.iso` or a `.zip`/`.7z` (unpacked) alone works too. Then `identify`, `extract` and `cook-pak` with
  `libdwx.so` into the stage, the disc copy is deleted, and `DirectStorage::write(Content)` moves the result in. A stop or an
  error removes the work folders and leaves the content as it was. `reextract` with no path answers `disc-moved`. Task events:
  `unpack`, `identify`, `extract` (0-85 % reading and cooking, 85-100 % with the step `transfer`: now the SHA-256 passes and the
  moves).
- **Play** (`play`): refuses with `missing-file` if there is no base pack; otherwise it writes the graphics preset for this GPU and screen, and `launchGame` starts the game with the `PLAY` action and the command line of the PC launcher; `game-unavailable` when the APK carries no engine.
- **Delete data** (`delete_content`): `DirectStorage::delete_content`, plus the stage. Refused while the game runs.
- **Status**: `content_installed`/`content_outdated` come from `files/content` (`DirectStorage::installed`) against the launcher's
  `dwx` extractor version; `game` is this app's version.
- **Requirements** (`check_system`): the engine's own answer about this GPU. `libdwe-probe.so`, a small program that travels
  beside `libdwe-game.so`, runs its `--check-system` as on a computer. The refusal tells "your GPU cannot" (`fix: hardware`)
  from "your driver is old, look for a system update" (`fix: driver`), with the driver's version in sight and in the copied
  details. A phone never gets driver pages: there the driver comes with Android. When the package has no probe or it does not
  answer, only the Vulkan the phone declares (`PackageManager`) is left: older than 1.2 is refused without saying which of the
  two it is, and anything newer is accepted, because the game checks the rest when it starts.
- **Still `unsupported` on Android:**  `update_game` (a new game is a new APK of this app; the system
  installs it), `convert_content`, custom images (`images_*`; with one app the content and packs are plain files of `files/`, so the
  section can be enabled next) and the launcher's background image.

## What the one app removed

- The second package `org.indie_modding_games.dwe_launcher`, its `<queries>` for the game, `GamePlugin.bridgeCall/bridgeOpen`.
- `DweContentProvider.java`, the permission `CONTENT_BRIDGE` (signature) and the check of the caller's key.
- `bridge.rs` (`BridgeStorage`, the `bridge_status` and `bridge_selftest` commands and the debug `bridge-selftest.request` hook).
- Installing or updating the game's APK from the launcher (there is no second APK).
- `scripts/package_android.sh`, `android/AndroidManifest.xml`, `android/res`: replaced by `packages/tooling/stage_android_game.sh` (now
  dw-android's `tools/stage_game.sh`) and the launcher's Gradle project. `packages/tooling/android.sh` keeps its commands (`doctor`, `build`, `package`, `install`, `run`, `log`,
  `all`); the aliases of the two-app days and the no-op `--release` are gone.
- `minSdk` is 33 now (the game's), instead of 24.
- The launcher's `FileProvider` (`res/xml/file_paths.xml`, Tauri's template) no longer exposes `external-path "."` and
  `cache-path "."` (the whole external storage and the whole cache); nothing calls `getUriForFile`, so it only lists
  `cache/shared/`.

## Merge with upstream (PR #474, ADR 0027, merged on 2026-11-30)

The upstream launcher for Android (PR #474, ADR 0027) and this work met. The client's rule: upstream's model and id, with the
parts of this work that go beyond it.

| Topic | Result |
|---|---|
| Package | `org.indiemoddinggames.dwe` for `applicationId`, `namespace` and the Kotlin and Java packages (ours was `com.indiemoddinggames.dwe`); AGP 9.3.1 |
| Game contract | `DweActivity` answers `org.indiemoddinggames.dwe.action.PLAY`; the launcher starts it with that action and the `ARGS` string array (`GamePlugin.launchGame`), no explicit class name |
| Folders and `dwx` | `DWE_ANDROID_FILES` / `LIBS` / `GAME` set by `MainActivity` (upstream's), `libdwx.so` in `nativeLibraryDir` with legacy packaging (same technique in both) |
| Activity calls and picked files | The Tauri plugin `GamePlugin.kt` (ours), not JNI (upstream's `jni` crate was dropped): one mechanism for `gameInfo`, `pickedOpen`, `gpuInfo`, `openedByGame` and the launch |
| Disc intake | Upstream's several-files pick (a CUE with its BIN files, `install_documents`) on top of our `DirectStorage` write |
| Data | Ours: `files/` is the data folder (content at `files/content`, settings under `files/config/indie-modding-games/dwe-launcher/`), not upstream's `files/dwe/`, so the game and the launcher share the layout of the game's existing data |
| Minimum Android | 33 (the game needs Vulkan 1.3), upstream's launcher alone had 29 |
| Game available | `DWE_ANDROID_GAME` is `1` only when the PLAY activity resolves and `libdwe-game.so` is present; an APK without the game (launcher and `dwx` only) shows *Not available on this device yet* |
| Launcher UI | Ours (touch layout, graphics preset, automatic start, loading screen) with upstream's graphics advice, several-files picker and failure texts; the keys of both sets are in the nine languages |

Findings for the next person: ADR 0027 and `apps/docs/architecture/android.md` say `files/dwe/` and API 29; the code and these pages say
`files/` and API 33 for the reasons above. Upstream's CI builds no game library, so its APK cannot play.

## Tested on the phone

These tests were made before the merge with upstream, with the package `com.indiemoddinggames.dwe` (now `org.indiemoddinggames.dwe`); after the merge the app has not been installed on the phone again.

Pixel Fold, 2026-11-30, `packages/tooling/android.sh package` then `install --no-run`:

- **Update in place:** `adb install -r` over the installed app (same package and key): before and after, `files/content` 273837 KB,
  `files/saves` 36 KB, `files/packs` 24212 KB and the same md5 of `settings.yaml`.
- **Launcher:** starts (`dwe-launcher 0.1.8 starting` in logcat, WebView).
- **Play:** `starting the game's activity`; `dumpsys activity` shows MainActivity and `.DweActivity` in one task (t2634) of
  `com.indiemoddinggames.dwe`; two processes, `com.indiemoddinggames.dwe` and `com.indiemoddinggames.dwe:game`;
  `files/game.running` holds the `:game` pid and the launcher logged `the game is running`.
- **Game with the existing content:** opening movie, title, a saved game loaded and played (field, battle).
- **Leaving the game (second round, logcat 02:12):** quitting from the game worked: `RestartActivity` (process `:restart`)
  waited for `:game` to be gone and brought `MainActivity` to the front, and the launcher logged `the game ended`. `RestartActivity` is not exported, so it cannot be started by
  `adb` (Permission Denial): the exit has to be made from the game's UI.
- **Benign warnings around the handover:** the system logs warnings while the transparent `RestartActivity` starts the launcher
  and its process is killed right after `finish()` (and `RestartActivity` itself logs `the game's process N did not end,
  stopping it` only when `:game` outlives its 4 s grace). They were judged benign (the handover works); they are not a defect.
- **If the game process crashes** (a native abort, the system's kill): nothing runs `RestartActivity`. Android removes the dead
  `DweActivity` from the task, which leaves the launcher's `MainActivity` as the top Activity, and the system may show its
  "has stopped" dialog. `files/game.running` stays but its pid is no longer the `:game` process (`/proc/<pid>/cmdline`),
  so `game_running` is false within 0.7 s, `watch_game` emits `game-exited`, and writes are allowed again. The next start of the game
  overwrites the file. The game's saves are the last the game wrote (it saves at its own moments); this path was derived from the
  design and the lock's check, not provoked on the phone.
- **Pause menu label:** the raw `gamepad:back` / `gamepad right_shoulder` text of the touch menu came from the missing
  `prompt.family.touch.*` texts (`controlLabel` asks for the family's text first). They exist now in the nine languages and the
  label falls back to `prompt.family.generic.<button>` and, with no text at all, to the button's name in words, never the raw
  id (apps/docs/architecture/ui.md, "Button prompts"). Not yet seen on the phone.
- **Not tested:** the game's own return when content is missing; installing a disc through the SAF picker; killing the launcher
  in the middle of an install (covered only by the desktop tests of the journal: `an_interrupted_write_is_undone_at_the_next_start`
  and its companions in `android_content/tests/`); the old package (`org.indie_modding_games.dwe_launcher`) is left installed
  and orphaned, to be removed only by the user.

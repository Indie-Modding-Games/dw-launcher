# launcher

The `dwe` desktop launcher: it reads the player's disc, keeps the game up to date with the published releases and opens
it. It is a desktop app in Rust (`src-tauri/`) with the web interface in `ui/`, apart from CMake; it depends on no CMake
package, and its end-to-end tests use `apps/beta-gateway`. Read
[modules/apps/launcher](https://indie-modding-games.github.io/dw-engine/modules/apps/launcher).

## Public files

- `src-tauri/src/lib.rs`: the entry; `run()` builds the window, the add-on protocol and the command list
- `src-tauri/src/commands/`: the commands the interface calls (status, install, updates, play, settings...)
- `src-tauri/src/platform/`: what differs on the desktop and on Android (play, content, updates)
- `src-tauri/src/content.rs`: the disc install through `dwx` (`content/record.rs`, `dwx.rs`, `packs.rs`)
- `ui/index.html`, `ui/js/app.js`: the interface and its entry; the views are in `ui/js/views/`
- `addons/sdk/dwe-addons.js`: the add-on client that add-ons copy; `addons/example-notes` uses it
- `tools/`: the fake release server of the tests and the interface's text check (`i18n_check.mjs`)

## Diagram

```mermaid
graph LR
  UI[ui/js app.js + views] -->|invoke| Commands[src-tauri commands]
  Commands --> Platform[platform desktop / android]
  Commands --> Content[content: dwx identify, extract, cook-pak]
  Commands --> Releases[releases, updates] -->|beta key| Gateway[apps/beta-gateway]
  Platform -->|start| Game[dwe-game]
  UI --> Addons[add-on frames, addons/sdk]
```

Build and test only the launcher (in its own image, `packages/tooling/launcher.sh`):

```sh
packages/tooling/dev.sh build --filter launcher
packages/tooling/dev.sh test --filter launcher
```

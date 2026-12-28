# dw-launcher

**To play, go to [project-folder.com](https://project-folder.com/): it says what to download and how to start.**
(También en español.) This page is about the launcher itself.

<p align="center">
  <img src="docs/images/launcher.webp" alt="The launcher's home screen: the Play button, the news and the sections on the left" width="760">
</p>

The launcher is the window you open to play. It reads your own disc on your computer (nothing is uploaded), installs
the game, and keeps the game and itself up to date. It runs on Linux, Windows and macOS, and on Android 13 or later (on
a phone you update the launcher yourself; the game's content updates from inside).

<img src="docs/images/launcher-phone.webp" alt="The same home screen on a phone" width="220" align="right">

- **Play** and update from one button, and go back to the previous version if the new one gives you trouble.
- **Expansions, species and add-ons** made by the community: install them from a zip, turn them on and off.
- **Your own pictures** in place of the game's, one by one or a whole folder.
- **29 languages**, several themes, and a home picture that follows the time of day.
- **Keyboard, controller or touch**, on a big screen or a small one.

Something wrong, or an idea? Tell us on the [Discord](https://discord.gg/MyJ2tMvZym) or open an
[issue](https://github.com/Indie-Modding-Games/dw-launcher/issues).

No game data comes with it: every player brings their own disc. This is an independent project, not affiliated with or
endorsed by the original rights holders.

<br clear="right">

## For developers

The launcher is a Tauri 2 program: Rust behind, plain HTML, CSS and JavaScript in front.

| Folder | What it is |
| --- | --- |
| `apps/launcher` | The launcher: `src-tauri` (Rust), `ui` (the interface), `tests` and `tools` |
| `apps/beta-gateway` | The small Cloudflare Worker the launcher downloads the game through |
| `apps/crash-reports` | The small Cloudflare Worker that turns crash reports into GitHub issues |
| `packages/tooling` | `launcher.sh`, which builds and tests everything, and what the CI uses |
| `engine` | [dw-engine](https://github.com/Indie-Modding-Games/dw-engine) as a submodule: the fonts and the license notices |
| `docs` | The documentation, in English; [`docs/es`](docs/es) has it in Spanish |

You need Git, Docker and, for the interface tests, Node and Chrome:

```sh
git clone --recurse-submodules https://github.com/Indie-Modding-Games/dw-launcher.git
cd dw-launcher
packages/tooling/ci/game_java.sh     # the game's Android side, from dw-android; the tests compare with it
packages/tooling/launcher.sh test    # Rust tests and clippy
packages/tooling/launcher.sh build   # the launcher for this computer
node --test 'apps/launcher/tests/ui/*.test.mjs'   # the interface, in a headless Chrome
(cd apps/beta-gateway && node --test)
(cd apps/crash-reports && node --test)
```

`packages/tooling/launcher.sh --help` lists the rest: bundles, the Windows installer, signing.

What to read next:

- [How the launcher works](docs/launcher.md) ([español](docs/es/launcher.md))
- [Making an add-on](docs/guides/launcher-addons.md) ([español](docs/es/guides/launcher-addons.md))
- [The gateway](docs/beta-gateway.md) and [the Android side](docs/android-bridge.md)
- [How a new version reaches the launchers already installed](MIGRATION.md)

## License

[MIT](LICENSE).

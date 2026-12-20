# dw-launcher

The desktop and Android launcher of [dw-engine](https://github.com/Indie-Modding-Games/dw-engine): it reads your disc,
downloads the game and keeps it (and itself) up to date, and runs community add-ons. It also holds the beta gateway, the
small Worker the launcher talks to.

| Path | What it is |
| --- | --- |
| `apps/launcher` | The launcher (Tauri 2: Rust in `src-tauri`, plain HTML/JS in `ui`) |
| `apps/beta-gateway` | The beta gateway (a Cloudflare Worker in front of dw-engine's releases) |
| `engine` | dw-engine, pinned as a submodule: the fonts, the third-party notices tool and the game's Android files |
| `packages/tooling` | `launcher.sh` (build and test) and the CI version check |
| `docs` | The launcher, the gateway, the Android bridge and the beta guides (English, `docs/es` Spanish) |

## Build and test

```sh
git clone --recurse-submodules git@github.com:Indie-Modding-Games/dw-launcher.git
cd dw-launcher
packages/tooling/launcher.sh test    # tests and clippy, in the image of .devcontainer/launcher.Dockerfile
packages/tooling/launcher.sh build   # the launcher for this computer
(cd apps/beta-gateway && node --test)
```

`packages/tooling/launcher.sh --help` lists the rest (bundles, the Windows installer, signing). [docs/launcher.md](docs/launcher.md)
explains how the launcher works and [MIGRATION.md](MIGRATION.md) how its releases reach installed launchers.

## License

MIT, see [LICENSE](LICENSE).

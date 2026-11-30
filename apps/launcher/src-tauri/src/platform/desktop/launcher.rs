use tauri::AppHandle;
use tauri_plugin_updater::{Error as UpdaterError, Update, UpdaterExt};

use super::DesktopPlatform;
use crate::events::{self, Task};
use crate::failure::{code, Failure, Result};
use crate::log_line;
use crate::manifest::LAUNCHER_MANIFEST_ASSET;
use crate::platform::LauncherUpdate;
use crate::releases::Release;
use crate::state::signing::public_key_text;
use crate::verify;
use crate::AppState;

const ACCEPT_HEADER: &str = "Accept";
const OCTET_STREAM: &str = "application/octet-stream";

impl LauncherUpdate for DesktopPlatform {
    // The download checks the signature against the build's key before returning the bytes. On Windows the installer
    // closes the launcher, so it waits for the restart or the exit.
    async fn download_launcher(&self, app: &AppHandle, state: &AppState) -> Result<String> {
        let key = public_key_text(app).filter(|k| verify::public_key(k).is_some()).ok_or_else(|| Failure::new(code::NO_SIGNING_KEY, ""))?;
        let (release, cached) = state.cached_or_latest().await?;
        let update = match find_launcher(app, state, &release, &key).await {
            Err(failure) if cached && crate::releases::worth_reading_again(&failure) => {
                let fresh = state.read_releases_again(&failure).await?;
                find_launcher(app, state, &fresh, &key).await?
            }
            other => other?,
        };
        log_line!("downloading the launcher {}", update.version);
        let handle = app.clone();
        let mut done = 0u64;
        let bytes = update
            .download(
                move |chunk, total| {
                    done += chunk as u64;
                    events::emit_task(&handle, Task::Launcher, None, None, done, total.unwrap_or(0));
                },
                || {},
            )
            .await
            .map_err(download_failure)?;
        let version = update.version.clone();
        if cfg!(windows) {
            *state.launcher_pending.lock().unwrap() = Some((update, bytes));
        } else {
            update.install(&bytes).map_err(updater_failure)?;
        }
        log_line!("the launcher {version} is installed; it runs from the next start");
        Ok(version)
    }

    fn install_pending_launcher(&self, state: &AppState) {
        let pending = state.launcher_pending.lock().unwrap().take();
        if let Some((update, bytes)) = pending {
            if let Err(error) = update.install(&bytes) {
                log_line!("the launcher {} was not installed: {error}", update.version);
            }
        }
    }
}

fn download_failure(error: UpdaterError) -> Failure {
    match error {
        UpdaterError::Minisign(_)
        | UpdaterError::SignatureUtf8(_)
        | UpdaterError::Base64(_)
        | UpdaterError::SignedVersionMismatch { .. }
        | UpdaterError::MissingSignedVersion => Failure::new(code::BAD_SIGNATURE, error.to_string()),
        other => updater_failure(other),
    }
}

fn updater_failure(error: UpdaterError) -> Failure {
    Failure::new(code::NETWORK, crate::log::redact(&error.to_string()))
}

// The updater sends the key with the download too: only to the release server, which the gateway points every file
// of latest.json at.
async fn find_launcher(app: &AppHandle, state: &AppState, release: &Release, key: &str) -> Result<Update> {
    let asset = release.launcher_manifest().ok_or_else(|| Failure::new(code::NO_RELEASE, LAUNCHER_MANIFEST_ASSET))?;
    let url = asset.url.parse().map_err(|_| Failure::new(code::BAD_MANIFEST, asset.url.clone()))?;
    let mut builder = app.updater_builder().pubkey(key).endpoints(vec![url]).map_err(updater_failure)?;
    builder = builder.header(ACCEPT_HEADER, OCTET_STREAM).map_err(updater_failure)?;
    for (name, value) in state.client()?.auth_headers() {
        builder = builder.header(name, value).map_err(updater_failure)?;
    }
    let update = builder.build().map_err(updater_failure)?.check().await.map_err(updater_failure)?;
    let update = update.ok_or_else(|| Failure::new(code::NO_RELEASE, LAUNCHER_MANIFEST_ASSET))?;
    if !state.client()?.serves(update.download_url.as_str()) {
        return Err(Failure::new(code::BAD_MANIFEST, format!("{} is not on the release server", update.download_url)));
    }
    Ok(update)
}

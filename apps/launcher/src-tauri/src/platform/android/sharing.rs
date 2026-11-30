use std::path::PathBuf;

use tauri::AppHandle;

use super::AndroidPlatform;
use crate::android;
use crate::android_content;
use crate::blocking::blocking;
use crate::failure::{code, Failure, Result};
use crate::layout::REPORTS_FOLDER;
use crate::platform::Sharing;
use crate::reports::{self, Report, ZIP_MIME};
use crate::AppState;

fn reports_folder() -> PathBuf {
    android_content::files_folder().join(REPORTS_FOLDER)
}

// Old share zips go when the launcher starts; no cache folder, nothing to do.
pub(super) fn clear_shared_cache() {
    if let Ok(cache) = android::cache_dir() {
        reports::clear_shared(&cache);
    }
}

impl Sharing for AndroidPlatform {
    async fn list_reports(&self) -> Result<Vec<Report>> {
        blocking(|| Ok(reports::list(&reports_folder()))).await
    }

    async fn share_report(&self, app: &AppHandle, name: Option<String>, title: Option<String>) -> Result<Report> {
        let (zip, report) = blocking(move || {
            let folder = reports_folder();
            let (stem, zip) = reports::zip_report(&folder, &android::cache_dir()?, name.as_deref())?;
            Ok((zip, reports::list(&folder).into_iter().find(|r| r.name == stem)))
        })
        .await?;
        android::share_file(app, &zip, ZIP_MIME, title.as_deref())?;
        report.ok_or_else(|| Failure::new(code::NO_REPORTS, ""))
    }

    async fn share_logs(&self, app: &AppHandle, state: &AppState, title: Option<String>) -> Result<()> {
        let logs = crate::log::logs_folder(&state.data_folder());
        let zip = blocking(move || reports::zip_logs(&logs, &android::cache_dir()?)).await?;
        android::share_file(app, &zip, ZIP_MIME, title.as_deref())
    }
}

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use tauri::AppHandle;

use super::constants::{COPY_SHARE, UNPACKED_FOLDER, WORK_SHARE};
use super::content_storage::ContentStorage;
use super::direct_storage::DirectStorage;
use super::fs_ops::remove_tree;
use super::picked::{choose_image, copy_picked, copy_share, picked_extension, picked_file_name, share};
use super::types::Area;
use crate::android::{self, PickedFile};
use crate::content::{self, DiscGame};
use crate::disc;
use crate::events::{self, Task, READ_STEP, TRANSFER_STEP};
use crate::failure::{code, stop_if_cancelled, Failure, Result};
use crate::layout::{self, STAGE_FOLDER};

pub fn files_folder() -> PathBuf {
    android::files_dir().unwrap_or_else(crate::settings::default_data_folder)
}

pub fn storage(app: &AppHandle) -> DirectStorage {
    DirectStorage::new(files_folder(), android::game_app(app).version_name)
}

pub fn install_picked(app: &AppHandle, data: &Path, cancel: &AtomicBool, uris: &[String]) -> Result<()> {
    let environment = android::environment(app)?;
    let install = DiscInstall {
        app,
        cancel,
        dwx: android::dwx_path()?,
        disc: layout::unpacked_disc(data),
        stage: data.join(STAGE_FOLDER),
    };
    install.clean();
    let outcome = install.run(uris, environment.extractor_version);
    install.clean();
    match &outcome {
        Ok(()) => crate::log_line!("the disc is installed in the game's content"),
        Err(failure) => crate::log_line!("the disc was not installed: {failure}"),
    }
    outcome
}

pub fn send_packs(app: &AppHandle, folder: &Path, cancel: &AtomicBool) -> Result<()> {
    storage(app).write(Area::Packs, folder, cancel, &mut |done, total| {
        events::emit_task(app, Task::Install, Some(share(done, total, 0, 100)), None, done, total);
    })
}

struct DiscInstall<'a> {
    app: &'a AppHandle,
    cancel: &'a AtomicBool,
    dwx: PathBuf,
    disc: PathBuf,
    stage: PathBuf,
}

impl DiscInstall<'_> {
    fn run(&self, uris: &[String], extractor_version: Option<i32>) -> Result<()> {
        self.emit(Task::Unpack, Some(0.0), None, 0, 0);
        let copies = self.copy_all_picked(uris)?;
        let chosen = choose_image(&copies).ok_or_else(Failure::cancelled)?;
        let image = disc::unpack(&disc::classify(chosen)?, &self.disc.join(UNPACKED_FOLDER), &mut |done, total| {
            stop_if_cancelled(self.cancel)?;
            self.emit(Task::Unpack, (total > 0).then(|| share(done, total, COPY_SHARE, 100)), None, done, total);
            Ok(())
        })?;
        if let Some(missing) = disc::missing_cue_files(&image).into_iter().next() {
            return Err(Failure::new(code::MISSING_FILE, missing));
        }
        let game = self.identify_supported(&image)?;
        let source = Path::new(uris.first().map_or("", String::as_str));
        self.extract_and_transfer(&image, game, source, extractor_version)
    }

    // A CUE sheet names its BIN files, so each picked file is copied under its own name.
    fn copy_all_picked(&self, uris: &[String]) -> Result<Vec<PathBuf>> {
        let pickeds = uris.iter().map(|uri| self.open_supported(uri)).collect::<Result<Vec<_>>>()?;
        let all: u64 = pickeds.iter().map(|picked| picked.size.unwrap_or(0)).sum();
        let copy_end = copy_share(pickeds.iter().map(|picked| picked.name.as_str()));
        let mut before = 0u64;
        let mut copies = Vec::new();
        for picked in pickeds {
            let name = picked_file_name(&picked.name);
            let copy = self.disc.join(&name);
            crate::log_line!("copying the picked file ({name}, {:?} bytes) into the launcher's folder", picked.size);
            let size = picked.size.unwrap_or(0);
            copy_picked(picked.file, size, &copy, self.cancel, &mut |done, _| {
                self.emit(Task::Unpack, (all > 0).then(|| share(before + done, all, 0, copy_end)), None, before + done, all);
            })?;
            before += size;
            copies.push(copy);
        }
        Ok(copies)
    }

    fn open_supported(&self, uri: &str) -> Result<PickedFile> {
        let picked = android::open_picked(self.app, uri)?;
        picked_extension(&picked.name)?;
        Ok(picked)
    }

    fn identify_supported(&self, image: &Path) -> Result<DiscGame> {
        self.emit(Task::Identify, None, None, 0, 0);
        content::identify_supported(&self.dwx, image, self.cancel)
    }

    fn extract_and_transfer(&self, image: &Path, game: DiscGame, source: &Path, extractor_version: Option<i32>) -> Result<()> {
        self.emit(Task::Extract, Some(0.0), Some(READ_STEP), 0, 0);
        content::extract(&self.dwx, image, game, source, extractor_version, &self.stage, self.cancel, |p| {
            self.emit(Task::Extract, Some(share(u64::from(p.percent), 100, 0, WORK_SHARE)), Some(p.step.as_str()), 0, 0);
        })?;
        remove_tree(&self.disc);
        storage(self.app).write(Area::Content, &content::content_folder(&self.stage), self.cancel, &mut |done, total| {
            self.emit(Task::Extract, Some(share(done, total, WORK_SHARE, 100)), Some(TRANSFER_STEP), done, total);
        })
    }

    fn emit(&self, task: Task, percent: Option<f64>, step: Option<&str>, done: u64, total: u64) {
        events::emit_task(self.app, task, percent, step.map(str::to_string), done, total);
    }

    fn clean(&self) {
        remove_tree(&self.disc);
        remove_tree(&self.stage);
    }
}

use std::path::PathBuf;

use super::contract::{CACHE_ENV, FILES_ENV, GAME_AVAILABLE, GAME_ENV, LIBS_ENV};
use crate::failure::{code, detail, Failure, Result};

pub fn files_dir() -> Option<PathBuf> {
    std::env::var_os(FILES_ENV).map(PathBuf::from)
}

pub fn cache_dir() -> Result<PathBuf> {
    std::env::var_os(CACHE_ENV).map(PathBuf::from).ok_or_else(|| Failure::io(detail::NO_CACHE_FOLDER))
}

fn libs_dir() -> Option<PathBuf> {
    std::env::var_os(LIBS_ENV).map(PathBuf::from)
}

pub fn game_available() -> bool {
    std::env::var_os(GAME_ENV).is_some_and(|value| value == GAME_AVAILABLE)
}

// Android runs programs only from the app's library folder, where the APK's lib<name>.so files are extracted.
pub fn program(name: &str) -> PathBuf {
    libs_dir().unwrap_or_default().join(format!("lib{name}.so"))
}

pub fn dwx_path() -> Result<PathBuf> {
    let dwx = program("dwx");
    if dwx.is_file() {
        Ok(dwx)
    } else {
        Err(Failure::new(code::NO_GAME, format!("{} is not in the launcher's package", dwx.display())))
    }
}

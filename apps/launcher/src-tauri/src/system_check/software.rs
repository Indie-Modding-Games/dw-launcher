use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::constants::{SOFTWARE_DRIVER, SOFTWARE_MANIFESTS};
use crate::store::Game;

pub fn software_manifest(game: &Game) -> Option<PathBuf> {
    let folder = game.dir.join(SOFTWARE_DRIVER);
    SOFTWARE_MANIFESTS.iter().map(|name| folder.join(name)).find(|manifest| manifest.is_file())
}

pub fn software_env_for(game: &Game) -> Vec<(OsString, OsString)> {
    software_manifest(game).as_deref().map(software_env).unwrap_or_default()
}

// The loader reads VK_DRIVER_FILES (VK_ICD_FILENAMES before 1.3.207); the driver's folder goes first in the library
// search path so the loader finds the library the manifest names.
pub fn software_env(manifest: &Path) -> Vec<(OsString, OsString)> {
    let folder = manifest.parent().unwrap_or(manifest);
    let mut env: Vec<(OsString, OsString)> = vec![
        ("VK_DRIVER_FILES".into(), manifest.as_os_str().to_owned()),
        ("VK_ICD_FILENAMES".into(), manifest.as_os_str().to_owned()),
    ];
    #[cfg(unix)]
    env.push(("LD_LIBRARY_PATH".into(), first_in_path_list(folder, "LD_LIBRARY_PATH", ":")));
    #[cfg(windows)]
    env.push(("PATH".into(), first_in_path_list(folder, "PATH", ";")));
    env
}

fn first_in_path_list(folder: &Path, variable: &str, separator: &str) -> OsString {
    let mut list = OsString::from(folder.as_os_str());
    if let Some(previous) = std::env::var_os(variable).filter(|p| !p.is_empty()) {
        list.push(separator);
        list.push(previous);
    }
    list
}

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::log::logs_folder;
use crate::system_check::Gpu;

/// The game that is running, on disk while it runs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub game: String,
    pub os: String,
    pub gpu: String,
    pub driver: String,
    pub pid: u32,
    /// Unix seconds.
    pub started: i64,
}

// The distribution's own name on Linux.
fn system_name() -> String {
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let name = release.lines().find_map(|line| line.strip_prefix("PRETTY_NAME=")).map(|name| name.trim_matches('"').to_string());
    name.unwrap_or_else(|| std::env::consts::OS.into())
}

fn file(data: &Path) -> PathBuf {
    logs_folder(data).join("session.json")
}

impl Session {
    pub fn new(game: &str, gpu: Option<&Gpu>, pid: u32) -> Self {
        let gpu = gpu.cloned();
        Self {
            game: game.into(),
            os: format!("{} {}", system_name(), std::env::consts::ARCH),
            driver: gpu.as_ref().map(|gpu| gpu.driver.clone()).unwrap_or_default(),
            gpu: gpu.map(|gpu| gpu.name).unwrap_or_default(),
            pid,
            started: time::OffsetDateTime::now_utc().unix_timestamp(),
        }
    }

    pub fn begin(&self, data: &Path) {
        let _ = fs::create_dir_all(logs_folder(data));
        let _ = crate::store::write_atomically(&file(data), &serde_json::to_vec(self).expect("a session serializes"));
    }

    pub fn end(data: &Path) {
        let _ = fs::remove_file(file(data));
    }

    pub fn left(data: &Path) -> Option<Session> {
        serde_json::from_str(&fs::read_to_string(file(data)).ok()?).ok()
    }
}

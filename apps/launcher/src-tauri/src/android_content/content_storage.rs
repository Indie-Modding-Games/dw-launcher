use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::types::{Area, InstalledContent};
use crate::failure::Result;

pub trait ContentStorage {
    fn installed(&self) -> Option<InstalledContent>;
    fn write(&self, area: Area, folder: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(u64, u64)) -> Result<()>;
    fn delete_content(&self) -> Result<()>;
    fn game_version(&self) -> Option<String>;
}

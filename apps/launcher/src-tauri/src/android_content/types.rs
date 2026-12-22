use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::content::InstallRecord;
use crate::layout::{CONTENT_FOLDER, PACKS_FOLDER};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PacksApplied {
    pub game_version: String,
    pub packs_version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Content,
    Packs,
}

impl Area {
    pub fn name(self) -> &'static str {
        match self {
            Area::Content => CONTENT_FOLDER,
            Area::Packs => PACKS_FOLDER,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstalledContent {
    pub has_base: bool,
    pub has_cards: bool,
    pub record: Option<InstallRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub away: Option<PathBuf>,
    pub entry: PathBuf,
}

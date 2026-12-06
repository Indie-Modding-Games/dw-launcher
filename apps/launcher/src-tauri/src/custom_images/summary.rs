use super::*;

/// Why a file the player brought is not used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Problem {
    /// Its name is no image of the game.
    UnknownName,
    /// Another file already gave this image.
    Duplicate,
    NotPng,
    /// Not the original's aspect ratio, or not a whole number of times its size.
    WrongSize { width: u32, height: u32, expected_width: u32, expected_height: u32 },
    TooLarge { scale: u32 },
    /// A map's backgrounds share one scale (the engine draws them mixed).
    MixedScale { scale: u32, other: u32 },
    /// The same bytes as the original: nothing to use.
    Unchanged,
}

pub type Checked = std::result::Result<u32, Problem>;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Matched {
    pub name: String,
    pub target: String,
    pub scale: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Rejected {
    pub name: String,
    pub problem: Problem,
}

/// What a folder or .zip holds for the pack, before (or after) it is applied.
#[derive(Debug, Default, Serialize)]
pub struct BulkSummary {
    pub matched: Vec<Matched>,
    pub rejected: Vec<Rejected>,
    pub unchanged: usize,
    /// Files that are no PNG (a guide, the map list): not looked at.
    pub ignored: usize,
    pub applied: bool,
}

#[derive(Debug, Serialize)]
pub struct FileRow {
    pub target: String,
    /// day, dusk, night or paletteN for a background; the palette number for an image.
    pub variant: String,
    pub width: u32,
    pub height: u32,
    pub custom: bool,
    pub custom_scale: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct Entry {
    /// The map's id (mayo01) or the image's path (texture/etcdat/fi_info).
    pub id: String,
    pub name: String,
    pub files: Vec<FileRow>,
}

/// Maps grouped by the letters their id starts with (the game has no zones the launcher can read),
/// named by the name most of them share; images grouped by folder.
#[derive(Debug, Serialize)]
pub struct Group {
    pub key: String,
    pub kind: &'static str,
    pub name: String,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Serialize)]
pub struct Overview {
    pub prepared: bool,
    pub enabled: bool,
    pub custom_count: usize,
    pub groups: Vec<Group>,
}


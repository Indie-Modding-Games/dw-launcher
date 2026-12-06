use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::Serialize;

use super::yaml;

/// One thing the game left out, turned off, replaced or kept when it loaded, and why (kind: pruned,
/// disabled, fallback, kept or conflict), with the kind of reference and its written plan B.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LoadNote {
    pub kind: String,
    pub what: String,
    pub why: String,
    pub reference: String,
    pub fallback: String,
}

/// load_report.yaml, which the game writes each time it starts (format 2 adds the reference, the
/// plan B and the essentials).
#[derive(Debug, Clone, Serialize, PartialEq, Eq, Default)]
pub struct LoadReport {
    /// When the game wrote it, in seconds since 1970.
    pub written: Option<u64>,
    pub notes: Vec<LoadNote>,
    /// What the base game needs, by id: never removable.
    pub essentials: Vec<String>,
}

pub fn parse(text: &str) -> LoadReport {
    let root = yaml::parse(text);
    let field = |node: &yaml::Node, key: &str| node.text_of(key).unwrap_or_default().to_string();
    let list = |key: &str| root.get(key).map_or(&[][..], yaml::Node::items);
    let notes = list("notes")
        .iter()
        .map(|note| LoadNote {
            kind: field(note, "kind"),
            what: field(note, "what"),
            why: field(note, "why"),
            reference: field(note, "reference"),
            fallback: field(note, "fallback"),
        })
        .collect();
    let essentials = list("essentials").iter().map(|item| field(item, "what")).collect();
    LoadReport { written: None, notes, essentials }
}

pub fn read(file: &Path) -> Option<LoadReport> {
    let text = fs::read_to_string(file).ok()?;
    let written = fs::metadata(file).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs());
    Some(LoadReport { written, ..parse(&text) })
}

/// The game names a species `author:name`; its folder is `author.name`.
pub fn species_folder_id(id: &str) -> String {
    id.replacen(':', ".", 1)
}

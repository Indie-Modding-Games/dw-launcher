use std::fs;
use std::path::Path;

use serde::Serialize;

use super::zip_import::{is_asset_path, SPECIES_FOLDER};
use super::{is_pack_id, PACK_FILE};
use crate::species::{installed_ids, is_species_id, yaml};

const FALLBACK_LANGUAGE: &str = "en";

/// One installed expansion, as the Expansions view shows it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Expansion {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub enabled: bool,
    /// Its place in the load order, from 0; none while it is off.
    pub order: Option<usize>,
    pub credits: Option<String>,
    /// The first line of its license file (pack.yaml's `license`).
    pub license: Option<String>,
    /// How many species folders it carries.
    pub species: usize,
}

/// A text for people from pack.yaml: one text, or one per language with English among them.
fn localized(manifest: &yaml::Node, key: &str, language: &str) -> Option<String> {
    let node = manifest.get(key)?;
    node.text().or_else(|| node.text_of(language)).or_else(|| node.text_of(FALLBACK_LANGUAGE)).filter(|t| !t.is_empty()).map(str::to_string)
}

fn first_line(file: &Path) -> Option<String> {
    let text = fs::read_to_string(file).ok()?;
    text.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_string)
}

fn read_one(folder: &Path, id: &str, language: &str, order: &[String]) -> Expansion {
    let manifest = fs::read_to_string(folder.join(PACK_FILE)).map(|text| yaml::parse(&text)).unwrap_or(yaml::Node::Map(Vec::new()));
    let position = order.iter().position(|e| e == id);
    let license = manifest.text_of("license").filter(|file| is_asset_path(file)).and_then(|file| first_line(&folder.join(file)));
    Expansion {
        id: id.to_string(),
        name: localized(&manifest, "name", language).unwrap_or_else(|| id.to_string()),
        description: localized(&manifest, "description", language).unwrap_or_default(),
        version: manifest.text_of("version").unwrap_or_default().to_string(),
        enabled: position.is_some(),
        order: position,
        credits: localized(&manifest, "credits", language),
        license,
        species: installed_ids(&folder.join(SPECIES_FOLDER), is_species_id).len(),
    }
}

/// The installed expansions: the ones on in load order, then the ones off by id.
pub fn list(folder: &Path, order: &[String], language: &str) -> Vec<Expansion> {
    let mut all: Vec<Expansion> = installed_ids(folder, is_pack_id).iter().map(|id| read_one(&folder.join(id), id, language, order)).collect();
    all.sort_by_key(|e| (e.order.is_none(), e.order, e.id.clone()));
    all
}

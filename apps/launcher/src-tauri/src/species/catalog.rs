use std::fs;
use std::path::Path;

use serde::Serialize;

use super::load_order::installed_ids;
use super::{is_species_id, yaml, SPECIES_FILE};

const TEXT_FOLDER: &str = "text";
const FALLBACK_LANGUAGE: &str = "en";

/// One installed species, as the Species view shows it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Species {
    pub id: String,
    pub name: String,
    pub level: Option<u32>,
    pub enabled: bool,
    /// Its place in the load order, from 0; none while it is off.
    pub order: Option<usize>,
    pub requires: Vec<String>,
    /// The installed species whose `requires` names this one.
    pub needed_by: Vec<String>,
    /// What it requires that is not installed or is off.
    pub missing: Vec<String>,
    /// The game's load report lists it as essential: it can be neither removed nor turned off.
    pub essential: bool,
}

fn text_file(folder: &Path, language: &str) -> Option<yaml::Node> {
    let language = if !language.is_empty() && language.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') { language } else { FALLBACK_LANGUAGE };
    let read = |code: &str| fs::read_to_string(folder.join(TEXT_FOLDER).join(format!("{code}.yaml"))).ok();
    read(language).or_else(|| read(FALLBACK_LANGUAGE)).map(|text| yaml::parse(&text))
}

fn read_one(folder: &Path, id: &str, language: &str, order: &[String]) -> Species {
    let definition = fs::read_to_string(folder.join(SPECIES_FILE)).map(|text| yaml::parse(&text)).ok();
    let name = text_file(folder, language).and_then(|text| text.text_of("name").map(str::to_string)).filter(|n| !n.is_empty());
    let position = order.iter().position(|e| e == id);
    Species {
        id: id.to_string(),
        name: name.unwrap_or_else(|| id.to_string()),
        level: definition.as_ref().and_then(|d| d.text_of("level")).and_then(|l| l.parse().ok()),
        enabled: position.is_some(),
        order: position,
        requires: definition.map(|d| d.texts_of("requires")).unwrap_or_default(),
        needed_by: Vec::new(),
        missing: Vec::new(),
        essential: false,
    }
}

/// The installed species: the ones on in load order, then the ones off by id.
pub fn list(folder: &Path, order: &[String], language: &str) -> Vec<Species> {
    let mut all: Vec<Species> = installed_ids(folder, is_species_id).iter().map(|id| read_one(&folder.join(id), id, language, order)).collect();
    let requires: Vec<(String, Vec<String>, bool)> = all.iter().map(|s| (s.id.clone(), s.requires.clone(), s.enabled)).collect();
    for species in &mut all {
        species.needed_by = requires.iter().filter(|(_, needs, _)| needs.contains(&species.id)).map(|(id, _, _)| id.clone()).collect();
        species.missing = species.requires.iter().filter(|r| !requires.iter().any(|(id, _, on)| id == *r && *on)).cloned().collect();
    }
    all.sort_by_key(|s| (s.order.is_none(), s.order, s.id.clone()));
    all
}

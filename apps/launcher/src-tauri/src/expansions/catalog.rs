use std::fs;
use std::path::Path;

use serde::Serialize;

use super::order::{leaving, Needs, Parts};
use super::zip_import::{is_asset_path, parse_version, SPECIES_FOLDER};
use super::{is_pack_id, PACK_FILE};
use crate::species::{installed_ids, is_species_id, yaml};

const FALLBACK_LANGUAGE: &str = "en";
/// The packs every game has: they are no expansions.
const GAME_PACKS: [&str; 2] = ["base", "game"];

/// One installed expansion, as the Expansions view shows it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Expansion {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub enabled: bool,
    /// Its place among the ones on that the player sees, from 0; none while it is off.
    pub order: Option<usize>,
    pub credits: Option<String>,
    /// The first line of its license file (pack.yaml's `license`).
    pub license: Option<String>,
    /// How many species folders it carries.
    pub species: usize,
    /// What it needs and is not installed, or is too old: the game leaves it out.
    pub missing: Vec<String>,
    /// The expansions that need it, or need one that does.
    pub needed_by: Vec<NeededBy>,
    /// The names of the packs that came as part of it.
    pub includes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NeededBy {
    pub name: String,
    pub enabled: bool,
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

fn manifest_of(folder: &Path) -> yaml::Node {
    fs::read_to_string(folder.join(PACK_FILE)).map(|text| yaml::parse(&text)).unwrap_or(yaml::Node::Map(Vec::new()))
}

/// The other expansions a pack.yaml says it needs, with the oldest version of each that will do.
fn dependencies(manifest: &yaml::Node) -> Vec<(String, String)> {
    let items = manifest.get("dependencies").map_or(&[][..], yaml::Node::items);
    let named = items.iter().filter_map(|item| Some((item.text_of("id")?.to_string(), item.text_of("min_version").unwrap_or_default().to_string())));
    named.filter(|(id, _)| !GAME_PACKS.contains(&id.as_str())).collect()
}

/// What each of the `installed` expansions needs of the others.
pub fn needs(folder: &Path, installed: &[String]) -> Needs {
    let of = |id: &String| dependencies(&manifest_of(&folder.join(id))).into_iter().map(|(need, _)| need).filter(|need| installed.contains(need)).collect();
    installed.iter().map(|id| (id.clone(), of(id))).collect()
}

struct Read {
    id: String,
    manifest: yaml::Node,
    name: String,
}

fn missing(one: &Read, all: &[Read]) -> Vec<String> {
    let there = |id: &str, oldest: &str| all.iter().any(|other| other.id == id && parse_version(other.manifest.text_of("version").unwrap_or_default()) >= parse_version(oldest));
    dependencies(&one.manifest).into_iter().filter(|(id, oldest)| !there(id, oldest)).map(|(id, oldest)| format!("{id} {oldest}").trim_end().to_string()).collect()
}

/// The installed expansions the player sees: the ones on in load order, then the ones off by id. A
/// part is told by its main one.
pub fn list(folder: &Path, on: &[String], parts: &Parts, language: &str) -> Vec<Expansion> {
    let read = |id: String| {
        let manifest = manifest_of(&folder.join(&id));
        let name = localized(&manifest, "name", language).unwrap_or_else(|| id.clone());
        Read { id, manifest, name }
    };
    let all: Vec<Read> = installed_ids(folder, is_pack_id).into_iter().map(read).collect();
    let ids: Vec<String> = all.iter().map(|one| one.id.clone()).collect();
    let needs = needs(folder, &ids);
    let is_part = |id: &str| parts.get(id).is_some_and(|main| all.iter().any(|one| one.id == *main));
    let seen: Vec<&String> = on.iter().filter(|id| !is_part(id)).collect();
    let mut shown: Vec<Expansion> = all.iter().filter(|one| !is_part(&one.id)).map(|one| {
        let (manifest, own) = (&one.manifest, folder.join(&one.id));
        let order = seen.iter().position(|id| **id == one.id);
        let license = manifest.text_of("license").filter(|file| is_asset_path(file)).and_then(|file| first_line(&own.join(file)));
        let with_it = leaving(&one.id, &ids, &needs, &Parts::new());
        Expansion {
            id: one.id.clone(),
            name: one.name.clone(),
            description: localized(manifest, "description", language).unwrap_or_default(),
            version: manifest.text_of("version").unwrap_or_default().to_string(),
            enabled: order.is_some(),
            order,
            credits: localized(manifest, "credits", language),
            license,
            species: installed_ids(&own.join(SPECIES_FOLDER), is_species_id).len(),
            missing: missing(one, &all),
            needed_by: all.iter().filter(|other| other.id != one.id && with_it.contains(&other.id)).map(|other| NeededBy { name: other.name.clone(), enabled: on.contains(&other.id) }).collect(),
            includes: all.iter().filter(|part| parts.get(&part.id) == Some(&one.id)).map(|part| part.name.clone()).collect(),
        }
    }).collect();
    shown.sort_by_key(|e| (e.order.is_none(), e.order, e.id.clone()));
    shown
}

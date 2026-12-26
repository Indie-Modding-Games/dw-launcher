use std::fs;
use std::path::{Path, PathBuf};

use super::{ExpansionStore, Parts, PACK_FILE};
use crate::failure::code;
use crate::species::LOAD_ORDER_FILE;

const MANIFEST: &str = "id: voyage\nversion: 1.2.0\nlayer: mods\napi: \"1.x\"\n\
name:\n  en: \"Voyage\"\n  es: \"Viaje\"\n\
description: { en: New maps to visit, es: Mapas nuevos }\n\
credits: \"Made by a made-up team\"\nlicense: license.txt\n";

fn files(id: &str, manifest: &str) -> Vec<(String, Vec<u8>)> {
    [
        (PACK_FILE, manifest),
        ("license.txt", "\nMade-up license 1.0\nmore\n"),
        ("map/voyage/shore/data.yaml", "a: 1\n"),
        ("map/voyage/shore/background.png", "png"),
        ("map/voyage/shore/background_night.webp", "webp"),
        ("species/sample.pebble/species.yaml", "format: 1\n"),
        ("species/sample.stone/species.yaml", "format: 1\n"),
    ]
    .into_iter()
    .map(|(name, data)| (format!("{id}/{name}"), data.as_bytes().to_vec()))
    .collect()
}

fn zip_files(dir: &Path, name: &str, files: &[(String, Vec<u8>)]) -> PathBuf {
    let path = dir.join(format!("{name}.zip"));
    crate::species::tests::zip_files(&path, files);
    path
}

fn expansion_zip(dir: &Path, id: &str) -> PathBuf {
    zip_files(dir, id, &files(id, &MANIFEST.replace("voyage", id)))
}

fn refused(dir: &Path, files: &[(String, Vec<u8>)]) -> (&'static str, String) {
    let failure = ExpansionStore::new(dir).install(&zip_files(dir, "bad", files)).unwrap_err();
    assert!(!dir.join("expansions/.staging").exists(), "the staging folder is removed");
    (failure.code, failure.detail)
}

fn enabled(store: &ExpansionStore) -> Vec<String> {
    store.list("en").into_iter().filter(|e| e.enabled).map(|e| e.id).collect()
}

#[test]
fn an_installed_expansion_is_listed_off_with_its_texts() {
    let dir = tempfile::tempdir().unwrap();
    let store = ExpansionStore::new(dir.path());
    assert_eq!(store.install(&expansion_zip(dir.path(), "voyage")).unwrap(), ["voyage"]);
    let listed = store.list("es");
    assert_eq!(listed.len(), 1);
    let voyage = &listed[0];
    assert_eq!((voyage.name.as_str(), voyage.description.as_str(), voyage.version.as_str()), ("Viaje", "Mapas nuevos", "1.2.0"));
    assert_eq!(voyage.credits.as_deref(), Some("Made by a made-up team"));
    assert_eq!(voyage.license.as_deref(), Some("Made-up license 1.0"));
    assert_eq!(voyage.species, 2);
    assert!(!voyage.enabled, "an expansion is opt-in");
    assert_eq!(store.list("fr")[0].name, "Voyage", "English when the language is missing");
    assert!(store.mounted().is_empty());
    assert!(!store.folder().join(LOAD_ORDER_FILE).exists());
}

#[test]
fn an_expansion_brings_its_part_of_the_world_map() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = files("voyage", MANIFEST);
    let layer = ["world_map/chart.yaml", "world_map/world.ktx2", "world_map/world_sea.png", "localization/es/voyage_map.yaml"];
    all.extend(layer.iter().map(|name| (format!("voyage/{name}"), b"x".to_vec())));
    let store = ExpansionStore::new(dir.path());
    store.install(&zip_files(dir.path(), "voyage", &all)).unwrap();
    for name in layer {
        assert!(dir.path().join("expansions/voyage").join(name).is_file(), "{name}");
    }
}

#[test]
fn a_reinstall_replaces_the_folder_and_keeps_its_place() {
    let dir = tempfile::tempdir().unwrap();
    let store = ExpansionStore::new(dir.path());
    store.install(&expansion_zip(dir.path(), "voyage")).unwrap();
    store.set_enabled("voyage", true).unwrap();
    let stale = store.folder().join("voyage/map/voyage/old.yaml");
    fs::write(&stale, "old").unwrap();
    store.install(&expansion_zip(dir.path(), "voyage")).unwrap();
    assert!(!stale.exists());
    assert_eq!(enabled(&store), ["voyage"]);
}

#[test]
fn the_load_order_turns_expansions_on_orders_and_removes_them() {
    let dir = tempfile::tempdir().unwrap();
    let store = ExpansionStore::new(dir.path());
    for id in ["first", "second", "third"] {
        store.install(&expansion_zip(dir.path(), id)).unwrap();
    }
    for id in ["third", "first", "second"] {
        store.set_enabled(id, true).unwrap();
    }
    assert_eq!(fs::read_to_string(store.folder().join(LOAD_ORDER_FILE)).unwrap(), "format: 1\nenabled:\n- third\n- first\n- second\n");
    store.move_by("second", -2).unwrap();
    assert_eq!(enabled(&store), ["second", "third", "first"]);
    assert_eq!(store.mounted(), [store.folder().join("second"), store.folder().join("third"), store.folder().join("first")]);
    store.set_enabled("third", false).unwrap();
    store.remove("first").unwrap();
    assert!(!store.folder().join("first").exists());
    assert_eq!(enabled(&store), ["second"]);
    assert_eq!(store.list("en").iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["second", "third"], "the ones on first, then the rest by id");
    assert_eq!(store.set_enabled("gone", true).unwrap_err().code, code::EXPANSION_NOT_FOUND);
    assert_eq!(store.remove("../x").unwrap_err().code, code::EXPANSION_NOT_FOUND);
}

#[test]
fn a_package_that_is_no_mods_pack_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let with_manifest = |manifest: &str| files("voyage", manifest);
    let detail = |files: &[(String, Vec<u8>)]| refused(dir.path(), files).1;
    assert_eq!(detail(&with_manifest(&MANIFEST.replace("layer: mods", "layer: base"))), "layer:not-mods");
    assert_eq!(detail(&with_manifest(&MANIFEST.replace("version: 1.2.0\n", ""))), "version:bad-shape");
    assert_eq!(detail(&with_manifest(&MANIFEST.replace("version: 1.2.0", "version: 1.2"))), "version:bad-shape");
    assert_eq!(detail(&files("Voyage", &MANIFEST.replace("id: voyage", "id: Voyage"))), "id:bad-shape");
    assert_eq!(detail(&files("other", MANIFEST)), "folder:not-the-id");
    assert_eq!(detail(&with_manifest(&MANIFEST.replace("license.txt", "notes.txt"))), "license:no-file");
    let without_manifest: Vec<_> = with_manifest(MANIFEST).into_iter().filter(|(n, _)| !n.ends_with(PACK_FILE)).collect();
    assert_eq!(detail(&without_manifest), "pack.yaml:missing");
}

#[test]
fn files_the_game_cannot_mount_and_unsafe_paths_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let plus = |name: &str| {
        let mut all = files("voyage", MANIFEST);
        all.push((name.to_string(), b"x".to_vec()));
        all
    };
    assert_eq!(refused(dir.path(), &plus("voyage/map/Shore.png")), (code::EXPANSION_INVALID, "map/Shore.png:bad-name".to_string()));
    assert_eq!(refused(dir.path(), &plus("voyage/LICENSE.txt")).1, "LICENSE.txt:bad-name");
    assert_eq!(refused(dir.path(), &plus("voyage/map/a.b.png")).1, "map/a.b.png:bad-name");
    assert_eq!(refused(dir.path(), &plus("voyage/species/pebble/species.yaml")).1, "species/pebble:not-a-species");
    assert_eq!(refused(dir.path(), &plus("voyage/species/sample.stone/Species.yaml")).0, code::EXPANSION_UNSAFE);
    assert_eq!(refused(dir.path(), &plus("voyage/run.exe")).0, code::EXPANSION_UNSAFE);
    assert_eq!(refused(dir.path(), &plus("voyage/../../evil.yaml")).0, code::EXPANSION_UNSAFE);
    assert!(!dir.path().join("evil.yaml").exists());
    let ordered = plus("voyage/species/load_order.yaml");
    assert_eq!(ExpansionStore::new(dir.path()).install(&zip_files(dir.path(), "ordered", &ordered)).unwrap(), ["voyage"]);
}

fn needing(id: &str, needs: &str) -> Vec<(String, Vec<u8>)> {
    let dependencies = format!("dependencies:\n  - id: base\n    min_version: 0.1.0\n  - {{ id: {needs} }}\n");
    files(id, &(MANIFEST.replace("id: voyage", &format!("id: {id}")).replace("Voyage", &format!("The {id}")) + &dependencies))
}

fn two_packs(dir: &Path) -> ExpansionStore {
    let store = ExpansionStore::new(dir);
    let both = [needing("maps", "places, min_version: 1.2.0"), files("places", &MANIFEST.replace("voyage", "places"))].concat();
    assert_eq!(store.install(&zip_files(dir, "both", &both)).unwrap(), ["maps", "places"]);
    store
}

#[test]
fn what_an_expansion_needs_is_turned_on_and_off_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = two_packs(dir.path());
    store.set_enabled("maps", true).unwrap();
    assert_eq!(enabled(&store), ["places", "maps"]);
    let places = &store.list("en")[0];
    assert_eq!(places.needed_by.iter().map(|one| (one.name.as_str(), one.enabled)).collect::<Vec<_>>(), [("The maps", true)]);
    store.move_by("maps", -1).unwrap();
    assert_eq!(enabled(&store), ["places", "maps"], "what it needs stays under it");
    store.set_enabled("places", false).unwrap();
    assert!(enabled(&store).is_empty());
    // A load order from before: the game would leave it out.
    fs::write(store.folder().join(LOAD_ORDER_FILE), "format: 1\nenabled:\n- maps\n").unwrap();
    assert_eq!(store.mounted(), [store.folder().join("places"), store.folder().join("maps")]);
    store.remove("places").unwrap();
    assert_eq!(store.list("en")[0].missing, ["places 1.2.0"]);
    assert!(!store.list("en")[0].enabled);
}

#[test]
fn an_older_pack_than_the_one_needed_is_told() {
    let dir = tempfile::tempdir().unwrap();
    let store = ExpansionStore::new(dir.path());
    store.install(&zip_files(dir.path(), "maps", &needing("maps", "places, min_version: 1.10.0"))).unwrap();
    store.install(&expansion_zip(dir.path(), "places")).unwrap();
    assert_eq!(store.list("en").iter().find(|one| one.id == "maps").unwrap().missing, ["places 1.10.0"]);
}

#[test]
fn a_part_is_one_row_with_its_main_one() {
    let dir = tempfile::tempdir().unwrap();
    two_packs(dir.path());
    let store = ExpansionStore::new(dir.path()).with_parts(Parts::from([("places".to_string(), "maps".to_string())]));
    store.install(&expansion_zip(dir.path(), "other")).unwrap();
    store.set_enabled("maps", true).unwrap();
    store.set_enabled("other", true).unwrap();
    let listed = store.list("en");
    assert_eq!(listed.iter().map(|one| (one.id.as_str(), one.order)).collect::<Vec<_>>(), [("maps", Some(0)), ("other", Some(1))]);
    assert_eq!(listed[0].includes, ["Voyage"]);
    store.move_by("other", -1).unwrap();
    assert_eq!(enabled(&store), ["other", "maps"]);
    assert_eq!(store.mounted().len(), 3);
    store.set_enabled("maps", false).unwrap();
    assert_eq!(store.mounted(), [store.folder().join("other")]);
    store.remove("maps").unwrap();
    assert!(!store.folder().join("places").exists());
}

#[test]
fn a_zip_of_several_packs_holds_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let mut both = [files("places", &MANIFEST.replace("voyage", "places")), files("maps", MANIFEST)].concat();
    assert_eq!(refused(dir.path(), &both).1, "folder:not-the-id");
    both.truncate(files("places", MANIFEST).len());
    both.push(("notes/readme.txt".into(), b"x".to_vec()));
    assert_eq!(refused(dir.path(), &both).1, "pack.yaml:missing");
}

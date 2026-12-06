use std::fs;

use super::species_zip;
use crate::failure::code;
use crate::species::{LoadOrder, SpeciesStore, LOAD_ORDER_FILE, LOAD_REPORT_FILE};

fn enabled(store: &SpeciesStore) -> Vec<String> {
    LoadOrder::new(store.folder()).read()
}

#[test]
fn installs_append_and_disabling_keeps_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    for id in ["b.two", "a.one", "c.three"] {
        store.install(&species_zip(dir.path(), id, &[])).unwrap();
    }
    assert_eq!(enabled(&store), ["b.two", "a.one", "c.three"], "in install order");
    store.set_enabled("a.one", false).unwrap();
    assert_eq!(enabled(&store), ["b.two", "c.three"]);
    assert!(store.folder().join("a.one/species.yaml").is_file(), "off, not removed");
    store.set_enabled("a.one", true).unwrap();
    store.set_enabled("a.one", true).unwrap();
    assert_eq!(enabled(&store), ["b.two", "c.three", "a.one"], "on again goes last, once");
    store.move_by("a.one", -2).unwrap();
    store.move_by("b.two", 5).unwrap();
    assert_eq!(enabled(&store), ["a.one", "c.three", "b.two"]);
    store.install(&species_zip(dir.path(), "c.three", &[])).unwrap();
    assert_eq!(enabled(&store), ["a.one", "c.three", "b.two"], "a reinstall keeps its place");
}

#[test]
fn without_the_file_every_folder_is_on_and_the_first_write_keeps_them() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    store.install(&species_zip(dir.path(), "z.last", &[])).unwrap();
    store.install(&species_zip(dir.path(), "m.mid", &[])).unwrap();
    fs::remove_file(store.folder().join(LOAD_ORDER_FILE)).unwrap();
    fs::create_dir_all(store.folder().join("not_an_id")).unwrap();
    assert_eq!(enabled(&store), ["m.mid", "z.last"], "by name, as the game loads them");
    store.set_enabled("z.last", false).unwrap();
    assert_eq!(enabled(&store), ["m.mid"]);
}

#[test]
fn remove_deletes_the_folder_and_its_place() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    store.install(&species_zip(dir.path(), "a.one", &[])).unwrap();
    store.install(&species_zip(dir.path(), "b.two", &[])).unwrap();
    store.remove("a.one").unwrap();
    assert!(!store.folder().join("a.one").exists());
    assert_eq!(enabled(&store), ["b.two"]);
    assert_eq!(store.remove("a.one").unwrap_err().code, code::SPECIES_NOT_FOUND);
    assert_eq!(store.set_enabled("../evil", true).unwrap_err().code, code::SPECIES_NOT_FOUND);
    assert_eq!(store.remove("..").unwrap_err().code, code::SPECIES_NOT_FOUND);
}

#[test]
fn a_species_the_load_report_lists_as_essential_stays_on_and_installed() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    store.install(&species_zip(dir.path(), "fan.core", &[])).unwrap();
    store.install(&species_zip(dir.path(), "fan.extra", &[])).unwrap();
    fs::write(dir.path().join(LOAD_REPORT_FILE), "format: 2\nnotes: []\nessentials:\n- what: \"fan:core\"\n  why: \"rules original\"\n").unwrap();
    assert_eq!(store.remove("fan.core").unwrap_err().code, code::SPECIES_ESSENTIAL);
    assert_eq!(store.set_enabled("fan.core", false).unwrap_err().code, code::SPECIES_ESSENTIAL);
    assert!(store.folder().join("fan.core/species.yaml").is_file());
    store.set_enabled("fan.core", true).unwrap();
    store.remove("fan.extra").unwrap();
    assert_eq!(enabled(&store), ["fan.core"]);
}

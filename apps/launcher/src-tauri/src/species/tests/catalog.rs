use std::fs;

use super::{species_zip, SAMPLE_ID};
use crate::species::{SpeciesStore, LOAD_REPORT_FILE};

#[test]
fn the_list_names_each_species_in_the_language_and_who_needs_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    store.install(&species_zip(dir.path(), SAMPLE_ID, &[])).unwrap();
    store.install(&species_zip(dir.path(), "fan.rockmon", &[SAMPLE_ID, "fan.gone"])).unwrap();
    store.install(&species_zip(dir.path(), "fan.duskmon", &[SAMPLE_ID])).unwrap();
    store.set_enabled("fan.duskmon", false).unwrap();
    fs::remove_file(store.folder().join("fan.rockmon/text/ja.yaml")).unwrap();

    let list = store.list("ja");
    let ids: Vec<&str> = list.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, [SAMPLE_ID, "fan.rockmon", "fan.duskmon"], "on in load order, then off");
    let sample = &list[0];
    assert_ne!(sample.name, "Pebblemon", "the Japanese name");
    assert_eq!((sample.level, sample.enabled, sample.order), (Some(4), true, Some(0)));
    assert_eq!(sample.needed_by, ["fan.duskmon", "fan.rockmon"]);
    assert_eq!(list[1].name, "Pebblemon", "falls back to English");
    assert_eq!(list[1].requires, [SAMPLE_ID, "fan.gone"]);
    assert_eq!(list[1].missing, ["fan.gone"]);
    assert_eq!((list[2].enabled, list[2].order), (false, None));
    assert_eq!(store.list("../../x")[0].name, "Pebblemon", "an odd language reads English");
    fs::write(store.folder().join(format!("{SAMPLE_ID}/text/zh_hant.yaml")), "name: \"卵石獸\"\n").unwrap();
    assert_eq!(store.list("zh_hant")[0].name, "卵石獸", "a code with an underscore reads its own file");

    store.set_enabled(SAMPLE_ID, false).unwrap();
    assert_eq!(store.list("en").iter().find(|s| s.id == "fan.rockmon").unwrap().missing, [SAMPLE_ID, "fan.gone"]);
}

#[test]
fn the_load_report_is_read_when_the_game_wrote_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    assert!(store.load_report().is_none());
    fs::create_dir_all(store.folder()).unwrap();
    fs::write(store.folder().join(LOAD_REPORT_FILE), "format: 1\nnotes:\n- kind: disabled\n  what: \"fan.rockmon\"\n  why: \"model.glb: no binary glTF\"\n").unwrap();
    let report = store.load_report().unwrap();
    assert!(report.written.is_some());
    assert_eq!(report.notes.len(), 1);
    assert_eq!((report.notes[0].kind.as_str(), report.notes[0].why.as_str()), ("disabled", "model.glb: no binary glTF"));
    fs::write(dir.path().join(LOAD_REPORT_FILE), "format: 2\nnotes: []\nessentials: []\n").unwrap();
    assert!(store.load_report().unwrap().notes.is_empty(), "the data folder's report (--load-report) wins");
}

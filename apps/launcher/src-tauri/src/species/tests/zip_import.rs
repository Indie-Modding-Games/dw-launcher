use std::fs;
use std::path::Path;

use super::{sample_files, species_zip, zip_files, SAMPLE_ID};
use crate::failure::code;
use crate::species::{SpeciesStore, LOAD_ORDER_FILE};

fn refused(data: &Path, files: &[(String, Vec<u8>)]) -> (&'static str, String) {
    let package = data.join("bad.zip");
    zip_files(&package, files);
    let failure = SpeciesStore::new(data).install(&package).unwrap_err();
    assert!(!data.join("species/.staging").exists(), "the staging folder is removed");
    (failure.code, failure.detail)
}

fn with(mut files: Vec<(String, Vec<u8>)>, name: &str, data: &[u8]) -> Vec<(String, Vec<u8>)> {
    files.push((name.to_string(), data.to_vec()));
    files
}

#[test]
fn a_zip_of_the_folder_or_of_its_files_installs() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    let nested = species_zip(dir.path(), SAMPLE_ID, &[]);
    assert_eq!(store.install(&nested).unwrap(), SAMPLE_ID);
    let installed = store.folder().join(SAMPLE_ID);
    assert!(installed.join("model.glb").is_file() && installed.join("text/es.yaml").is_file());
    assert_eq!(fs::read_to_string(store.folder().join(LOAD_ORDER_FILE)).unwrap(), format!("format: 1\nenabled:\n- {SAMPLE_ID}\n"));

    fs::write(installed.join("stale.png"), b"old").unwrap();
    let flat = dir.path().join("flat.zip");
    zip_files(&flat, &sample_files(""));
    assert_eq!(store.install(&flat).unwrap(), SAMPLE_ID);
    assert!(!installed.join("stale.png").exists(), "a new install replaces the old folder");
    assert_eq!(store.list("en").len(), 1);
}

#[test]
fn unsafe_paths_and_other_file_types_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let sample = || sample_files("");
    assert_eq!(refused(dir.path(), &with(sample(), "../../evil.yaml", b"x")).0, code::SPECIES_UNSAFE);
    assert!(!dir.path().join("evil.yaml").exists());
    assert_eq!(refused(dir.path(), &with(sample(), "/tmp/evil.yaml", b"x")).0, code::SPECIES_UNSAFE);
    assert_eq!(refused(dir.path(), &with(sample(), "text\\evil.yaml", b"x")).0, code::SPECIES_UNSAFE);
    assert_eq!(refused(dir.path(), &with(sample(), "run.sh", b"x")), (code::SPECIES_UNSAFE, "run.sh".to_string()));
    assert_eq!(refused(dir.path(), &with(sample(), "model.GLB.exe", b"x")).0, code::SPECIES_UNSAFE);
}

#[test]
fn a_broken_species_folder_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let without = |name: &str| sample_files("").into_iter().filter(|(n, _)| n != name).collect::<Vec<_>>();
    assert_eq!(refused(dir.path(), &without("model.glb")).1, "model.glb:missing");
    assert_eq!(refused(dir.path(), &without("text/en.yaml")).1, "text/en.yaml:missing");
    assert_eq!(refused(dir.path(), &without("species.yaml")).1, "species.yaml:missing");
    let fake_model = with(without("model.glb"), "model.glb", b"PNG not a model");
    assert_eq!(refused(dir.path(), &fake_model), (code::SPECIES_INVALID, "model.glb:not-gltf".to_string()));

    let renamed: Vec<_> = sample_files("").into_iter().map(|(n, d)| (format!("other.name/{n}"), d)).collect();
    assert_eq!(refused(dir.path(), &renamed).1, "folder:not-the-id");
    let edited = |from: &str, to: &str| -> Vec<(String, Vec<u8>)> {
        let files = without("species.yaml");
        let text = fs::read_to_string(super::sample_folder().join("species.yaml")).unwrap().replace(from, to);
        with(files, "species.yaml", text.as_bytes())
    };
    assert_eq!(refused(dir.path(), &edited("id: sample.pebblemon", "id: Sample.Pebble")).1, "id:bad-shape");
    assert_eq!(refused(dir.path(), &edited("format: 1", "format: 2")).1, "format:unsupported");
    assert_eq!(refused(dir.path(), &edited("level: 4", "level: 9")).1, "level:out-of-range");
    assert!(!dir.path().join("species").join(SAMPLE_ID).exists());
}

#[test]
fn only_a_zip_is_a_species_package() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    let not_zip = dir.path().join("broken.zip");
    fs::write(&not_zip, "not a zip").unwrap();
    assert_eq!(store.install(&not_zip).unwrap_err().detail, "package:not-zip");
    assert_eq!(store.install(&dir.path().join("species.yaml")).unwrap_err().detail, "package:not-zip");
    assert_eq!(store.install(&dir.path().join("gone.zip")).unwrap_err().code, code::MISSING_FILE);
}

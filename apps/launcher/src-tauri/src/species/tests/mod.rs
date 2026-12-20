mod catalog;
mod load_order;
mod yaml;
mod zip_import;

use std::fs;
use std::path::{Path, PathBuf};

use crate::addons::package::tests::zip_of;

pub const SAMPLE_ID: &str = "sample.pebblemon";

fn sample_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../engine/packages/content/examples/species").join(SAMPLE_ID)
}

fn files_in(folder: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) {
    for entry in fs::read_dir(folder).unwrap().flatten() {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type().unwrap().is_dir() {
            files_in(&entry.path(), &format!("{name}/"), out);
        } else {
            out.push((name, fs::read(entry.path()).unwrap()));
        }
    }
}

/// The sample species' files, named under `prefix` ("" or "folder/").
pub fn sample_files(prefix: &str) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    files_in(&sample_folder(), prefix, &mut files);
    files
}

pub fn zip_files(path: &Path, files: &[(String, Vec<u8>)]) {
    let borrowed: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
    zip_of(path, &borrowed);
}

/// A species package like the sample, with `id` and `requires` in its species.yaml.
pub fn species_zip(dir: &Path, id: &str, requires: &[&str]) -> PathBuf {
    let mut files = sample_files(&format!("{id}/"));
    let definition = files.iter_mut().find(|(n, _)| n.ends_with("/species.yaml")).unwrap();
    let text = String::from_utf8(definition.1.clone()).unwrap().replace(SAMPLE_ID, id);
    definition.1 = format!("{text}requires: [{}]\n", requires.join(", ")).into_bytes();
    let path = dir.join(format!("{id}.zip"));
    zip_files(&path, &files);
    path
}

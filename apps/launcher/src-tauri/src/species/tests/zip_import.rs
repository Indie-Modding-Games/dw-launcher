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
    assert_eq!(refused(dir.path(), &edited("level: 4", "level: 7")).1, "level:out-of-range");
    assert!(!dir.path().join("species").join(SAMPLE_ID).exists());
}

#[test]
fn a_mega_species_installs() {
    let dir = tempfile::tempdir().unwrap();
    let text = fs::read_to_string(super::sample_folder().join("species.yaml")).unwrap().replace("level: 4", "level: 6");
    let files: Vec<_> = sample_files("").into_iter().filter(|(name, _)| name != "species.yaml").collect();
    let package = dir.path().join("mega.zip");
    zip_files(&package, &with(files, "species.yaml", text.as_bytes()));
    assert_eq!(SpeciesStore::new(dir.path()).install(&package).unwrap(), SAMPLE_ID);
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

/// A .glb whose one image is a PNG header saying `width` x `height`.
fn glb_with_texture(width: u32, height: u32) -> Vec<u8> {
    let mut png = png_header(width, height);
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{0}}}],"bufferViews":[{{"buffer":0,"byteLength":{0}}}],"images":[{{"bufferView":0,"mimeType":"image/png"}}]}}"#,
        png.len()
    );
    let mut json = json.into_bytes();
    json.resize(json.len().next_multiple_of(4), b' ');
    png.resize(png.len().next_multiple_of(4), 0);
    let mut glb = b"glTF".to_vec();
    glb.extend(2u32.to_le_bytes());
    glb.extend(u32::try_from(12 + 8 + json.len() + 8 + png.len()).unwrap().to_le_bytes());
    glb.extend(u32::try_from(json.len()).unwrap().to_le_bytes());
    glb.extend(b"JSON");
    glb.extend(&json);
    glb.extend(u32::try_from(png.len()).unwrap().to_le_bytes());
    glb.extend(b"BIN\0");
    glb.extend(&png);
    glb
}

#[test]
fn a_model_texture_over_2048_is_refused_with_its_size() {
    let dir = tempfile::tempdir().unwrap();
    let with_model = |glb: Vec<u8>| -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = sample_files("").into_iter().filter(|(n, _)| n != "model.glb").collect();
        files.push(("model.glb".to_string(), glb));
        files
    };
    let large = with_model(glb_with_texture(4096, 4096));
    assert_eq!(refused(dir.path(), &large), (code::SPECIES_TEXTURE_TOO_BIG, "4096x4096".to_string()));
    assert_eq!(refused(dir.path(), &with_model(glb_with_texture(2048, 2049))).1, "2048x2049");
    assert!(!dir.path().join("species").join(SAMPLE_ID).exists());

    let package = dir.path().join("largest.zip");
    zip_files(&package, &with_model(glb_with_texture(2048, 2048)));
    assert_eq!(SpeciesStore::new(dir.path()).install(&package).unwrap(), SAMPLE_ID);
}

#[test]
fn the_texture_sizes_come_from_the_png_headers_in_the_model() {
    let sample = fs::read(super::sample_folder().join("model.glb")).unwrap();
    assert_eq!(crate::species::glb::png_sizes(&sample), vec![(8, 8)]);
    assert_eq!(crate::species::glb::png_sizes(&glb_with_texture(300, 200)), vec![(300, 200)]);
    assert!(crate::species::glb::png_sizes(b"glTF broken").is_empty());
}

fn egg_files(species: &str, evolution: Option<&str>) -> Vec<(String, Vec<u8>)> {
    let mut files = vec![
        ("sample.pebbleegg/species.yaml".to_string(), species.as_bytes().to_vec()),
        ("sample.pebbleegg/text/en.yaml".to_string(), b"name: \"Pebble egg\"\n".to_vec()),
    ];
    if let Some(edges) = evolution {
        files.push(("sample.pebbleegg/evolution.yaml".to_string(), edges.as_bytes().to_vec()));
    }
    files
}

const EGG: &str = "format: 1\nid: sample.pebbleegg\nlevel: 0\nshell: 2\nstats: { hp: 90 }\n";
const HATCH: &str = "to:\n  - species: sample.pebblemon\n";

/// The first bytes of a PNG as far as its size.
fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    png
}

#[test]
fn an_egg_has_no_model_one_hatch_and_maybe_a_skin() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpeciesStore::new(dir.path());
    let package = dir.path().join("egg.zip");
    zip_files(&package, &egg_files(EGG, Some(HATCH)));
    assert_eq!(store.install(&package).unwrap(), "sample.pebbleegg");

    let skinned = with(egg_files(EGG, Some(HATCH)), "sample.pebbleegg/egg.png", &png_header(128, 64));
    zip_files(&package, &skinned);
    assert_eq!(store.install(&package).unwrap(), "sample.pebbleegg");
    let wide = with(egg_files(EGG, Some(HATCH)), "sample.pebbleegg/egg.png", &png_header(256, 64));
    assert_eq!(refused(dir.path(), &wide).1, "egg.png:size");
    let fake = with(egg_files(EGG, Some(HATCH)), "sample.pebbleegg/egg.png", b"not a png at all, only text");
    assert_eq!(refused(dir.path(), &fake).1, "egg.png:not-png");

    let model = sample_files("").into_iter().find(|(n, _)| n == "model.glb").unwrap().1;
    let modelled = with(egg_files(EGG, Some(HATCH)), "sample.pebbleegg/model.glb", &model);
    assert_eq!(refused(dir.path(), &modelled), (code::SPECIES_INVALID, "model.glb:egg".to_string()));

    assert_eq!(refused(dir.path(), &egg_files(EGG, None)).1, "evolution.yaml:missing");
    let two = "to:\n  - species: sample.pebblemon\n  - species: agum\n";
    assert_eq!(refused(dir.path(), &egg_files(EGG, Some(two))).1, "evolution.yaml:not-one-hatch");
    let from = "from:\n  - species: agum\nto:\n  - species: sample.pebblemon\n";
    assert_eq!(refused(dir.path(), &egg_files(EGG, Some(from))).1, "evolution.yaml:not-one-hatch");
    let asks = "to:\n  - species: sample.pebblemon\n    requires: { weight: 5 }\n";
    assert_eq!(refused(dir.path(), &egg_files(EGG, Some(asks))).1, "evolution.yaml:not-one-hatch");
    let shell = EGG.replace("shell: 2", "shell: 4");
    assert_eq!(refused(dir.path(), &egg_files(&shell, Some(HATCH))).1, "shell:out-of-range");
    let rookie = EGG.replace("level: 0", "level: 3");
    assert_eq!(refused(dir.path(), &egg_files(&rookie, Some(HATCH))).1, "shell:not-an-egg");
    let unshelled = EGG.replace("shell: 2\n", "").replace("level: 0", "level: 1");
    assert_eq!(refused(dir.path(), &egg_files(&unshelled, Some(HATCH))).1, "model.glb:missing");
}

#[test]
fn its_sounds_must_be_known_keys_and_ogg_opus_files_within_the_limits() {
    let dir = tempfile::tempdir().unwrap();
    let edited = |files: Vec<(String, Vec<u8>)>, from: &str, to: &str| -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = files.into_iter().filter(|(n, _)| n != "species.yaml").collect();
        let text = fs::read_to_string(super::sample_folder().join("species.yaml")).unwrap().replace(from, to);
        files.push(("species.yaml".to_string(), text.into_bytes()));
        files
    };
    let replaced = |name: &str, data: &[u8]| with(sample_files("").into_iter().filter(|(n, _)| n != name).collect(), name, data);
    assert_eq!(refused(dir.path(), &edited(sample_files(""), "  happy:", "  stomp:")).1, "sounds.stomp:unknown");
    assert_eq!(refused(dir.path(), &edited(sample_files(""), "like: grey", "like: other.grey")).1, "sounds.like:bad-shape");
    assert_eq!(refused(dir.path(), &edited(sample_files(""), "sounds/happy.ogg", "sounds/cry.ogg")).1, "sounds.happy:missing");
    assert_eq!(refused(dir.path(), &edited(sample_files(""), "sounds/happy.ogg", "sounds/Happy.ogg")).1, "sounds.happy:bad-name");
    assert_eq!(refused(dir.path(), &edited(sample_files(""), "sounds/happy.ogg", "icon.png")).1, "sounds.happy:not-ogg");
    assert_eq!(refused(dir.path(), &replaced("sounds/happy.ogg", b"OggS but no Opus in it")).1, "sounds.happy:not-opus");
    let big = vec![0u8; usize::try_from(crate::species::sounds::MAX_SOUND_BYTES).unwrap() + 1];
    assert_eq!(refused(dir.path(), &replaced("sounds/happy.ogg", &big)).1, "sounds.happy:too-big");
    let mut long = fs::read(super::sample_folder().join("sounds/happy.ogg")).unwrap();
    let last = long.windows(4).rposition(|w| w == b"OggS").unwrap();
    long[last + 6..last + 14].copy_from_slice(&(48_000u64 * 11).to_le_bytes());
    assert_eq!(refused(dir.path(), &replaced("sounds/happy.ogg", &long)).1, "sounds.happy:too-long");
}

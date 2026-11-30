use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::content_storage::ContentStorage;
use super::direct_storage::DirectStorage;
use super::moves::Moves;
use super::types::Area;

pub(super) fn write_file(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

pub(super) fn read(files: &Path, relative: &str) -> String {
    fs::read_to_string(files.join(relative)).unwrap()
}

/// A stage folder with a content as the launcher cooks it: base.pak, a folder and the record.
pub(super) fn staged(root: &Path, base: &[u8]) -> PathBuf {
    let stage = root.join("stage").join("content");
    write_file(&stage.join("base.pak"), base);
    write_file(&stage.join("ui_original/menu.png"), b"menu");
    write_file(&stage.join("install.yaml"), b"extractor_version: 16\ndisc_image: \"content://a\"\n");
    stage
}

pub(super) fn staged_packs(root: &Path, files: &[(&str, &str)]) -> PathBuf {
    let stage = root.join("stage").join("packs");
    for (name, text) in files {
        write_file(&stage.join(name), text.as_bytes());
    }
    stage
}

pub(super) fn send(storage: &DirectStorage, root: &Path, files: &[(&str, &str)]) {
    storage.write(Area::Packs, &staged_packs(root, files), &AtomicBool::new(false), &mut |_, _| {}).unwrap();
}

/// A write the process died in: the old `base.pak` and `ui_original` are in retired/, new ones are in content/,
/// install.yaml is still the old one; the journal has the moves.
pub(super) fn interrupted_write(files: &Path, journal: &str) {
    write_file(&files.join("content/base.pak"), b"new base");
    write_file(&files.join("content/ui_original/menu.png"), b"new menu");
    write_file(&files.join("content/install.yaml"), b"old record");
    write_file(&files.join("retired/0"), b"old base");
    write_file(&files.join("retired/1/menu.png"), b"old menu");
    write_file(&files.join("retired/.journal"), journal.as_bytes());
}

/// The disk as a rollback leaves it right before its commit: the newer packs went to retired/0 (journaled as
/// `0\tpacks`), the kept set is in place.
pub(super) fn rollback_before_commit(files: &Path) -> Moves {
    write_file(&files.join("packs/game.pak"), b"v1");
    write_file(&files.join("packs.previous/game.pak"), b"v0");
    let mut moves = Moves::begin(files).unwrap();
    moves.vacate(&files.join("packs")).unwrap();
    write_file(&files.join("packs/game.pak"), b"v0");
    moves
}

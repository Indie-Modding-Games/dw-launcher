use super::*;
use crate::android_content::direct_storage::DirectStorage;
use crate::android_content::moves::Moves;
use crate::android_content::test_support::*;

#[test]
fn an_interrupted_write_is_undone_at_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("saves/slot1.sav"), b"save");
    write_file(&files.join("stage/content/base.pak"), b"half");
    interrupted_write(&files, "0\tcontent/base.pak\n1\tcontent/ui_original\n-\tcontent/extra.txt\n");
    let storage = DirectStorage::new(files.clone(), None);
    storage.tidy();
    assert_eq!(fs::read(files.join("content/base.pak")).unwrap(), b"old base");
    assert_eq!(fs::read(files.join("content/ui_original/menu.png")).unwrap(), b"old menu");
    assert_eq!(fs::read(files.join("content/install.yaml")).unwrap(), b"old record");
    assert!(!files.join("content/extra.txt").exists());
    assert!(!files.join("retired").exists() && !files.join("stage").exists(), "the work folders go once consistent");
    assert_eq!(fs::read(files.join("saves/slot1.sav")).unwrap(), b"save");
}

#[test]
fn a_move_cut_off_before_its_rename_leaves_the_old_entry_alone() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("content/base.pak"), b"old base");
    // The journal line was written, the process died before the rename: retired/0 does not exist. The last line
    // has no newline (cut off while written) and is ignored.
    write_file(&files.join("retired/.journal"), b"0\tcontent/base.pak\n1\tcontent/ui_ori");
    DirectStorage::new(files.clone(), None).tidy();
    assert_eq!(fs::read(files.join("content/base.pak")).unwrap(), b"old base");
    assert!(!files.join("retired").exists());
}

#[test]
fn a_committed_journal_only_deletes_the_retired_entries() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    interrupted_write(&files, "0\tcontent/base.pak\n1\tcontent/ui_original\ncommitted\n");
    DirectStorage::new(files.clone(), None).tidy();
    assert_eq!(fs::read(files.join("content/base.pak")).unwrap(), b"new base");
    assert!(!files.join("retired").exists());
}

#[test]
fn a_rollback_that_fails_keeps_the_retired_folder() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    // The old entry cannot be put back: the place's parent is a file.
    write_file(&files.join("content"), b"a file where the folder should be");
    write_file(&files.join("retired/0/deep.png"), b"old");
    write_file(&files.join("retired/.journal"), b"0\tcontent/sub/deep\n");
    assert!(!roll_back(&[Moved { away: Some(files.join("retired/0")), entry: files.join("content/sub/deep") }]));
    assert!(recover(&files).is_err());
    assert!(files.join("retired/0/deep.png").is_file(), "the only copy stays");
    // And tidy neither deletes it nor fails.
    DirectStorage::new(files.clone(), None).tidy();
    assert!(files.join("retired/0/deep.png").is_file());
    // A write refuses to start over it.
    let failure = Moves::begin(&files).err().unwrap();
    assert_eq!(failure.code, code::IO);
    assert!(files.join("retired/0/deep.png").is_file());
}

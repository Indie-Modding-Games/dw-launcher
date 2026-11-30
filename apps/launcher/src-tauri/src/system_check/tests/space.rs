use std::path::Path;

use crate::system_check::*;

#[test]
fn free_space_decides_install_and_play() {
    assert!(enough(None, INSTALL_BYTES));
    assert!(enough(Some(INSTALL_BYTES), INSTALL_BYTES));
    assert!(!enough(Some(INSTALL_BYTES - 1), INSTALL_BYTES));
    let tight = space(Path::new("/d"), Some(PLAY_BYTES + 1));
    assert!(tight.play_ok && !tight.install_ok);
    let full = space(Path::new("/d"), Some(1));
    assert!(!full.play_ok && !full.install_ok);
}

#[test]
fn free_space_is_read_from_the_nearest_folder() {
    let dir = tempfile::tempdir().unwrap();
    let free = free_bytes(&dir.path().join("not/yet/there")).expect("free space");
    assert!(free > 0);
}

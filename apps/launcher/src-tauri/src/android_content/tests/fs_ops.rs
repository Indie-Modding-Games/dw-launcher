use super::*;
use crate::android_content::test_support::*;

#[test]
fn the_files_of_a_folder_end_with_the_record() {
    let dir = tempfile::tempdir().unwrap();
    let stage = staged(dir.path(), b"b");
    let names: Vec<String> = files_of(&stage).unwrap().into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["base.pak", "ui_original/menu.png", "install.yaml"]);
}

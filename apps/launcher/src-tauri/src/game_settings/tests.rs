use super::*;

#[test]
fn values_are_written_as_yaml_text() {
    let entries = yaml_entries(vec![("a", Value::Bool(true)), ("b", Value::Int(30)), ("c", Value::Text("round"))]);
    assert_eq!(entries, [("a", "true".to_string()), ("b", "30".to_string()), ("c", "round".to_string())]);
}

#[test]
fn a_new_key_goes_at_the_end_and_an_existing_one_is_replaced_in_place() {
    assert_eq!(merge_settings("", &[("a", "1".into())]), "a: 1\n");
    assert_eq!(merge_settings("x: 1", &[("a", "1".into())]), "x: 1\na: 1\n");
    assert_eq!(merge_settings("a: 0\nx: 1\n", &[("a", "1".into())]), "a: 1\nx: 1\n");
    assert_eq!(merge_settings("x: 1\r\na: 0\r\n", &[("a", "1".into())]), "x: 1\r\na: 1\r\n");
}

#[test]
fn a_key_only_counts_at_the_start_of_a_line() {
    assert_eq!(merge_settings("p:\n  a: 0\n", &[("a", "1".into())]), "p:\n  a: 0\na: 1\n");
    assert_eq!(merge_settings("ab: 0\n", &[("a", "1".into())]), "ab: 0\na: 1\n");
}

#[test]
fn the_launcher_options_mirrored_into_the_game_keep_their_names() {
    assert_eq!(keys::LAUNCHER_AUTO_START, "launcher_auto_start");
    assert_eq!(keys::LAUNCHER_DOWNLOAD_ON_NOTICE, "launcher_download_on_notice");
}

#[test]
fn a_setting_is_read_from_its_own_line() {
    let text = "ab: no\r\np:\n  a: no\na: yes\r\nq: \"two words\" # note\nr: plain # note\nempty:\nquoted: ''\n";
    let read = |key| read_setting(text, key);
    assert_eq!(read("a").as_deref(), Some("yes"));
    assert_eq!(read("q").as_deref(), Some("two words"));
    assert_eq!(read("r").as_deref(), Some("plain"));
    for missing in ["empty", "quoted", "none"] {
        assert_eq!(read(missing), None, "{missing}");
    }
}

#[test]
fn a_write_keeps_a_copy_of_what_the_player_had() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.yaml");
    let backup = dir.path().join("settings.yaml.launcher-backup");
    assert_eq!(read_file(&file).unwrap(), "");
    write_file(&file, &[("a", "1".into())]).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "a: 1\n");
    assert!(!backup.exists());

    std::fs::write(&file, "x: 1\n").unwrap();
    write_file(&file, &[("a", "1".into())]).unwrap();
    write_file(&file, &[("a", "2".into())]).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "x: 1\na: 2\n");
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), "x: 1\n");
}

#[test]
fn settings_that_do_not_read_are_never_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.yaml");
    std::fs::write(&file, b"online_name: \xff\xfe\n").unwrap();
    assert!(write_file(&file, &[("a", "1".into())]).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), b"online_name: \xff\xfe\n");
}

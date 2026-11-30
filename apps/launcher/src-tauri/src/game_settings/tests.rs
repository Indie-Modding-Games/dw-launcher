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

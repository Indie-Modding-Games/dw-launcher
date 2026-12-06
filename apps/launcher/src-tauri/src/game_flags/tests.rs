use super::*;

#[test]
fn the_answer_lists_the_options_after_its_header() {
    let flags = GameFlags::parse("dwe-launcher-flags 1\r\n--content\n--species\n");
    assert!(flags.takes("--species"));
    assert!(flags.takes("--content"));
    assert!(!flags.takes("--vulkan13"));
}

#[test]
fn anything_else_takes_nothing_and_every_takes_all() {
    assert!(!GameFlags::parse("bad argument '--launcher-flags'\n--species\n").takes("--species"));
    assert!(!GameFlags::parse("").takes("--species"));
    assert!(GameFlags::every().takes("--anything"));
}

#[cfg(unix)]
#[test]
fn the_installed_game_is_asked_and_an_older_one_takes_nothing_new() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("bin").join("dwe-game");
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    let game = |version: &str| Game { dir: dir.path().into(), version: version.into(), commit: String::new(), extractor_version: None };
    let answers = "[ \"$1\" = --launcher-flags ] && printf 'dwe-launcher-flags 1\\n--species\\n'";
    crate::test_programs::write_script(&program, &format!("#!/bin/sh\n{answers}\n"));
    assert!(ask(&game("0.1.0-beta.2000")).takes("--species"));
    crate::test_programs::write_script(&program, "#!/bin/sh\necho \"bad argument '$1'\" >&2; exit 1\n");
    assert!(!ask(&game("0.1.0-beta.1150")).takes("--species"));
    assert!(ask(&game("dev")).takes("--species"), "a development build is not asked");
}

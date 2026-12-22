use super::*;

#[test]
fn records_round_trip_with_the_games_format() {
    let dir = tempfile::tempdir().unwrap();
    let record = InstallRecord { extractor_version: 12, image: PathBuf::from("/discs/My \"Game\" (USA).cue") };
    write_record(dir.path(), &record).unwrap();
    assert_eq!(read_record(dir.path()), Some(record));
    // As the game writes it (core::emitYaml, quoted scalar).
    fs::write(dir.path().join(INSTALL_RECORD), "# Written by the game\nextractor_version: 9\ndisc_image: \"/a/b c.cue\"\n").unwrap();
    assert_eq!(read_record(dir.path()).unwrap().image, PathBuf::from("/a/b c.cue"));
    assert_eq!(read_record(dir.path()).unwrap().extractor_version, 9);
}

#[test]
fn a_base_archive_is_a_base_pack() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE_ARCHIVE), "x").unwrap();
    assert!(has_base_pack(dir.path()));
    assert!(!has_loose_base(dir.path()));
    assert!(is_outdated(dir.path(), Some(12)));
    assert_eq!(scaled(50, 20, 100), 60);
    assert_eq!(scaled(100, 0, 20), 20);
}

#[test]
fn the_provider_s_install_yaml_reads_like_the_file() {
    let text = "# Written by the game\nextractor_version: 16\ndisc_image: \"content://x/y%20z\"\n";
    let record = parse_record(text).unwrap();
    assert_eq!(record.extractor_version, 16);
    assert_eq!(record.image, PathBuf::from("content://x/y%20z"));
    assert!(parse_record("disc_image: \"a\"\n").is_none());
    assert!(record_is_outdated(true, Some(record.clone()), Some(17)));
    assert!(!record_is_outdated(true, Some(record.clone()), Some(16)));
    assert!(record_is_outdated(true, None, Some(16)));
    assert!(!record_is_outdated(false, None, Some(16)));
    // A picked disc has no path: its address is recorded as it is, a path is made absolute.
    assert_eq!(recorded_path(Path::new("content://x/y")), PathBuf::from("content://x/y"));
    assert!(recorded_path(Path::new("disc.cue")).is_absolute());
}

#[test]
fn removing_the_installed_content_leaves_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path();
    assert!(remove_installed(data).is_ok());
    fs::create_dir_all(data.join("content/ui_original")).unwrap();
    fs::write(data.join("content/base.pak"), "x").unwrap();
    fs::create_dir_all(data.join("game")).unwrap();
    fs::write(data.join("game/state.json"), "{}").unwrap();
    remove_installed(data).unwrap();
    assert!(!data.join("content").exists());
    assert!(!data.join("content.retired").exists());
    assert!(data.join("game/state.json").exists());
}

#[test]
fn outdated_content_is_seen() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!is_outdated(dir.path(), Some(12)));
    fs::create_dir_all(dir.path().join("base")).unwrap();
    fs::write(dir.path().join("base/pack.yaml"), "id: base\n").unwrap();
    assert!(is_outdated(dir.path(), Some(12)));
    write_record(dir.path(), &InstallRecord { extractor_version: 12, image: "/d.cue".into() }).unwrap();
    assert!(!is_outdated(dir.path(), Some(12)));
    assert!(is_outdated(dir.path(), Some(13)));
    assert!(!is_outdated(dir.path(), None));
}

#[test]
fn progress_lines_and_identify_answers_are_read() {
    assert_eq!(parse_progress("progress 42 extract"), Some(Progress { percent: 42, step: "extract".into() }));
    assert_eq!(parse_progress("progress 101 x"), None);
    assert_eq!(parse_progress("progress 5"), None);
    assert_eq!(parse_progress("dwx: no"), None);
    let lines = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(read_identity(Some(0), &lines(&["supported us"])).unwrap(), Identity::Supported("us".into(), DiscGame::Base));
    // The card game's disc says its game in a third word; a word this launcher does not know is no disc it reads.
    assert_eq!(read_identity(Some(0), &lines(&["supported us duel"])).unwrap(), Identity::Supported("us".into(), DiscGame::Cards));
    assert_eq!(read_identity(Some(3), &lines(&["other-version jp duel"])).unwrap(), Identity::OtherVersion("jp".into()));
    assert_eq!(read_identity(Some(0), &lines(&["supported us later"])).unwrap(), Identity::Unknown);
    assert_eq!(read_identity(Some(3), &lines(&["other-version eu"])).unwrap(), Identity::OtherVersion("eu".into()));
    assert_eq!(read_identity(Some(1), &lines(&["unknown -"])).unwrap(), Identity::Unknown);
    let failure = read_identity(Some(2), &lines(&["dwx: cannot open the image"])).unwrap_err();
    assert_eq!(failure, Failure::new(code::CANNOT_READ, "cannot open the image"));
}

#[test]
fn dwx_errors_keep_their_problem_lines() {
    let lines = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let output = lines(&[
        "progress 90 check",
        "dwx: warning: a.png opened only when read again alone: cannot open 'a.png'",
        "dwx: engine check failed: the engine cannot open 2 of its assets:",
        "  base/b.png: cannot open 'base/b.png': permission denied",
        "Disc: SLUS, 1 files",
        "  base/c.yaml: not UTF-8",
    ]);
    assert_eq!(
        dwx_error(&output),
        "engine check failed: the engine cannot open 2 of its assets:\n  base/b.png: cannot open 'base/b.png': permission denied\n  base/c.yaml: not UTF-8"
    );
    // A long list is cut, saying how much was left out.
    let mut long = vec!["dwx: the engine cannot open 30 of its assets:".to_string()];
    long.extend((0..30).map(|i| format!("  f{i}: bad")));
    let text = dwx_error(&long);
    assert_eq!(text.lines().count(), ERROR_LINES + 1);
    assert!(text.ends_with("… 11 more"));
    // A dwx that crashed says no "dwx: " line: its last lines that are not progress stand in.
    let crashed = lines(&["progress 10 read", "Disc: SLUS, 1 files", "", "progress 12 read", "Assertion failed: x"]);
    assert_eq!(dwx_error(&crashed), "Disc: SLUS, 1 files\nAssertion failed: x");
    assert_eq!(dwx_error(&lines(&["progress 1 read"])), "");
}

/// A stand-in for dwx: without a command it prints its usage (naming cook-pak when `cooks`);
/// extract writes <out>/pack.yaml and a ui_original pack beside it, like the real one; cook-pak
/// writes the archive (a fake one) after leaving its cooked folder, or fails with `cook_exit`.
#[cfg(unix)]
fn fake_dwx(dir: &Path, cooks: bool, cook_exit: i32) -> PathBuf {
    let dwx = dir.join("dwx");
    let usage = if cooks { "  dwx cook-pak <pack folder> -o <file.pak> [--progress]" } else { "  dwx pack <pack folder> -o <file.pak>" };
    let script = format!(
        "#!/bin/sh\n\
         case \"$1\" in\n\
         extract) out=\"$3\"; echo 'progress 10 read' >&2; mkdir -p \"$out\" \"$out/../ui_original\"; \
           echo \"id: $(basename \"$out\")\" > \"$out/pack.yaml\"; echo 'id: ui_original' > \"$out/../ui_original/pack.yaml\"; \
           echo 'progress 100 done' >&2;;\n\
         cook-pak) [ -f \"$2/pack.yaml\" ] || exit 2; echo 'progress 50 cook' >&2; mkdir -p \"$4.cook\"; \
           echo 'id: base' > \"$4.cook/pack.yaml\"; \
           [ {cook_exit} -eq 0 ] || {{ echo 'dwx: the cook failed' >&2; exit {cook_exit}; }}; \
           echo 'archive' > \"$4\"; rm -rf \"$4.cook\"; echo 'progress 100 done' >&2;;\n\
         *) echo 'Usage:' >&2; echo '{usage}' >&2; exit 2;;\n\
         esac\n"
    );
    crate::test_programs::write_script(&dwx, &script);
    dwx
}

/// The names in a folder, sorted.
#[cfg(unix)]
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// The data folder, whose content already holds a file of the player's, and an empty disc image (the fake dwx never
/// reads it).
#[cfg(unix)]
fn data_and_disc(dir: &Path) -> (PathBuf, PathBuf) {
    let data = dir.join("data");
    fs::create_dir_all(data.join("content")).unwrap();
    fs::write(data.join("content/keep.txt"), "mine").unwrap();
    let image = dir.join("disc.cue");
    fs::write(&image, "").unwrap();
    (data, image)
}

/// Extracts the disc as extractor version 12, never stopped.
#[cfg(unix)]
fn extract_disc(dwx: &Path, image: &Path, data: &Path, on_progress: impl FnMut(Progress)) -> Result<()> {
    extract(dwx, image, DiscGame::Base, image, Some(12), data, &AtomicBool::new(false), on_progress)
}

#[cfg(unix)]
#[test]
fn a_fresh_install_ends_with_base_pak_alone() {
    let dir = tempfile::tempdir().unwrap();
    let dwx = fake_dwx(dir.path(), true, 0);
    assert!(dwx_cooks_archives(&dwx));
    let (data, image) = data_and_disc(dir.path());
    let mut seen = Vec::new();
    extract_disc(&dwx, &image, &data, |p| seen.push((p.percent, p.step))).unwrap();
    // The extraction takes the first fifth of the bar, the cook the rest.
    let percents: Vec<u8> = seen.iter().map(|(p, _)| *p).collect();
    assert_eq!(percents, vec![2, 20, 60, 100]);
    assert_eq!(seen[2].1, "cook");
    let content = data.join("content");
    assert_eq!(names(&content), vec!["base.pak", "install.yaml", "keep.txt", "ui_original"]);
    assert!(has_base_pack(&content));
    assert!(!has_loose_base(&content));
    assert!(!data.join(PARTIAL_FOLDER).exists());
    assert_eq!(read_record(&content).unwrap().extractor_version, 12);

    // Reading the disc again replaces the archive; a failed cook leaves the install as it was.
    let failing = fake_dwx(dir.path(), true, 2);
    let failure = extract_disc(&failing, &image, &data, |_| {}).unwrap_err();
    assert_eq!(failure, Failure::new(code::EXTRACT_FAILED, "the cook failed"));
    assert_eq!(names(&content), vec!["base.pak", "install.yaml", "keep.txt", "ui_original"]);
    assert!(!data.join(PARTIAL_FOLDER).exists());
}

#[cfg(unix)]
#[test]
fn the_card_disc_installs_its_own_pack_beside_the_first_game() {
    let dir = tempfile::tempdir().unwrap();
    let dwx = fake_dwx(dir.path(), true, 0);
    let (data, image) = data_and_disc(dir.path());
    extract_disc(&dwx, &image, &data, |_| {}).unwrap();
    let content = data.join("content");
    assert!(!has_card_pack(&content));
    extract(&dwx, &image, DiscGame::Cards, &image, Some(13), &data, &AtomicBool::new(false), |_| {}).unwrap();
    assert_eq!(names(&content), vec!["base.pak", "duel_base.pak", "install.yaml", "keep.txt", "ui_original"]);
    assert!(has_card_pack(&content) && has_base_pack(&content));
    assert_eq!(read_record(&content).unwrap().extractor_version, 12, "the record stays the first game's");
    // A loose card pack counts too, as the game finds packs.
    fs::remove_file(content.join(CARD_ARCHIVE)).unwrap();
    fs::create_dir_all(content.join(CARD_PACK)).unwrap();
    fs::write(content.join(CARD_PACK).join("pack.yaml"), "id: duel_base\n").unwrap();
    assert!(has_card_pack(&content));
}

#[cfg(unix)]
#[test]
fn a_fake_dwx_extracts_into_place() {
    // A game whose dwx cannot cook base.pak installs the loose base pack, as before.
    let dir = tempfile::tempdir().unwrap();
    let dwx = fake_dwx(dir.path(), false, 0);
    assert!(!dwx_cooks_archives(&dwx));
    let (data, image) = data_and_disc(dir.path());
    fs::create_dir_all(data.join("content/base")).unwrap();
    fs::write(data.join("content/base/old.txt"), "old").unwrap();
    fs::write(data.join("content/base.pak"), "a newer game's").unwrap();
    let mut seen = Vec::new();
    extract_disc(&dwx, &image, &data, |p| seen.push(p.percent)).unwrap();
    assert_eq!(seen, vec![10, 100]);
    let content = data.join("content");
    assert!(has_loose_base(&content));
    assert!(content.join("ui_original").is_dir());
    assert!(!content.join("base/old.txt").exists());
    assert!(!content.join(BASE_ARCHIVE).exists());
    assert!(content.join("keep.txt").exists());
    assert!(!data.join(PARTIAL_FOLDER).exists());
    assert_eq!(read_record(&content).unwrap().extractor_version, 12);

    fs::write(&dwx, "#!/bin/sh\necho 'dwx: the disc is scratched' >&2\nexit 1\n").unwrap();
    let failure = extract_disc(&dwx, &image, &data, |_| {}).unwrap_err();
    assert_eq!(failure, Failure::new(code::EXTRACT_FAILED, "the disc is scratched"));
    // A failed extraction leaves the installed content as it was.
    assert!(has_base_pack(&content));
}

#[cfg(unix)]
#[test]
fn a_loose_install_converts_to_base_pak_and_a_stop_keeps_it_whole() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let content = data.join("content");
    fs::create_dir_all(content.join("base/map")).unwrap();
    fs::write(content.join("base/pack.yaml"), "id: base\n").unwrap();
    fs::write(content.join("base/map/a.png"), "png").unwrap();
    write_record(&content, &InstallRecord { extractor_version: 12, image: "/d.cue".into() }).unwrap();
    let record = fs::read(content.join(INSTALL_RECORD)).unwrap();

    // A cook that fails, or a player who stops it, leaves the loose pack as it was.
    let failing = fake_dwx(dir.path(), true, 2);
    let failure = convert(&failing, &data, &AtomicBool::new(false), |_| {}).unwrap_err();
    assert_eq!(failure, Failure::new(code::CONVERT_FAILED, "the cook failed"));
    assert!(has_loose_base(&content));
    assert!(!content.join(BASE_ARCHIVE).exists());
    let stopped = convert(&failing, &data, &AtomicBool::new(true), |_| {}).unwrap_err();
    assert_eq!(stopped.code, code::CANCELLED);
    assert_eq!(names(&content), vec!["base", "install.yaml"]);

    // A game too old to cook one leaves it loose too.
    assert_eq!(convert(&fake_dwx(dir.path(), false, 0), &data, &AtomicBool::new(false), |_| {}).unwrap(), Conversion::Unsupported);
    assert!(has_loose_base(&content));

    let dwx = fake_dwx(dir.path(), true, 0);
    let mut seen = Vec::new();
    assert_eq!(convert(&dwx, &data, &AtomicBool::new(false), |p| seen.push(p.step)).unwrap(), Conversion::Converted);
    assert_eq!(seen, vec!["cook", "done"]);
    // Without reading the disc again: the record stays, only the base pack changed form.
    assert_eq!(names(&content), vec!["base.pak", "install.yaml"]);
    assert_eq!(fs::read(content.join(INSTALL_RECORD)).unwrap(), record);
    assert!(!data.join(CONVERT_FOLDER).exists());
    assert_eq!(convert(&dwx, &data, &AtomicBool::new(false), |_| {}).unwrap(), Conversion::NothingToDo);

    // A conversion that stopped once the archive was in place finishes on the next start.
    fs::create_dir_all(content.join("base")).unwrap();
    fs::write(content.join("base/pack.yaml"), "id: base\n").unwrap();
    fs::create_dir_all(data.join(CONVERT_FOLDER)).unwrap();
    assert_eq!(convert(&dwx, &data, &AtomicBool::new(false), |_| {}).unwrap(), Conversion::NothingToDo);
    assert_eq!(names(&content), vec!["base.pak", "install.yaml"]);
    assert!(!data.join(CONVERT_FOLDER).exists());
}


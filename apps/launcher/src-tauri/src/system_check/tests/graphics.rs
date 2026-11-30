use std::path::Path;

use super::{probe, NVIDIA};
use crate::store::Game;
use crate::system_check::constants::SOFTWARE_MANIFESTS;
use crate::system_check::*;

#[test]
fn the_decision_falls_back_to_the_software_driver() {
    let gpu = probe(NVIDIA);
    let software = probe("dwe-check-system 1\nresult=ok\ndetail=\ndevices=1\ngpu=llvmpipe\nvendor=0x10005\nkind=software\napi=1.4.318\ndriver=Mesa\n");
    let none = probe("dwe-check-system 1\nresult=no-device\ndetail=\ndevices=0\n");
    let old = probe("dwe-check-system 1\nresult=ok\ndetail=\ndevices=1\nfloor=1.2\ngpu=Old\nvendor=0x1002\nkind=discrete\napi=1.2.170\ndriver=AMD\n");
    assert_eq!(decide(Some(&gpu), false, None), Graphics::Hardware);
    assert_eq!(decide(Some(&software), false, None), Graphics::Software);
    assert_eq!(decide(Some(&old), false, None), Graphics::Compatible);
    assert_eq!(decide(Some(&none), true, Some(&software)), Graphics::Compatible, "the card in 1.2 before the software driver");
    assert_eq!(decide(Some(&none), false, Some(&software)), Graphics::Fallback);
    assert_eq!(decide(Some(&none), false, None), Graphics::Blocked);
    assert_eq!(decide(Some(&none), false, Some(&none)), Graphics::Blocked);
    assert_eq!(decide(None, false, None), Graphics::Unknown);
}

#[cfg(unix)]
#[test]
fn a_card_that_passes_only_with_compatible_plays_on_it() {
    let answer = |result: &str| format!("printf 'dwe-check-system 1\\nresult={result}\\ndetail=\\ndevices=1\\n'");
    let fake = |dir: &Path, knows_compatible: bool| {
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let program = bin.join("dwe-game");
        let refuses = if knows_compatible { "" } else { "[ -n \"$2\" ] && { echo \"bad argument '$2'\" >&2; exit 1; }\n" };
        let body = format!(
            "#!/bin/sh\n{refuses}[ \"$2\" = --compatible ] || [ -n \"$VK_DRIVER_FILES\" ] && {{ {}; exit 0; }}\n{}\nexit 1\n",
            answer("ok"),
            answer("unsuitable")
        );
        crate::test_programs::write_script(&program, &body);
        let lavapipe = dir.join(SOFTWARE_DRIVER);
        std::fs::create_dir_all(&lavapipe).unwrap();
        std::fs::write(lavapipe.join(SOFTWARE_MANIFESTS[0]), "{}").unwrap();
    };
    let game = |dir: &Path, version: &str| Game { dir: dir.into(), version: version.into(), commit: String::new(), extractor_version: None };

    let new = tempfile::tempdir().unwrap();
    fake(new.path(), true);
    let strict = check_graphics(&game(new.path(), "dev"), false);
    assert_eq!(strict.graphics, Graphics::Compatible);
    assert!(strict.compat_rescues);
    assert!(strict.env.is_empty(), "the card, not the software driver");
    let relaxed = check_graphics(&game(new.path(), "dev"), true);
    assert_eq!(relaxed.graphics, Graphics::Hardware);
    assert!(!relaxed.compat_rescues);

    let old = tempfile::tempdir().unwrap();
    fake(old.path(), false);
    let older = check_graphics(&game(old.path(), "0.1.0-beta.1100"), true);
    assert_eq!(older.graphics, Graphics::Fallback, "a game without --compatible is probed without it");
    assert!(!older.compat_rescues);
}

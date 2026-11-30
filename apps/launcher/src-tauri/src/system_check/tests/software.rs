use crate::store::Game;
use crate::system_check::constants::SOFTWARE_MANIFESTS;
use crate::system_check::*;

#[test]
fn the_software_driver_is_found_in_the_package() {
    let dir = tempfile::tempdir().unwrap();
    let game = Game { dir: dir.path().into(), version: "1.0.0".into(), commit: String::new(), extractor_version: None };
    assert!(software_manifest(&game).is_none());
    let folder = dir.path().join(SOFTWARE_DRIVER);
    std::fs::create_dir_all(&folder).unwrap();
    let linux = folder.join(SOFTWARE_MANIFESTS[0]);
    std::fs::write(&linux, "{}").unwrap();
    let manifest = software_manifest(&game).unwrap();
    assert_eq!(manifest, linux);
    let env = software_env(&manifest);
    assert_eq!(env[0], ("VK_DRIVER_FILES".into(), manifest.clone().into_os_string()));
    assert_eq!(env[1].1, manifest.into_os_string());
    #[cfg(unix)]
    assert_eq!(env[2].0, "LD_LIBRARY_PATH");
    #[cfg(windows)]
    assert_eq!(env[2].0, "PATH");
    assert!(env[2].1.to_string_lossy().starts_with(&*folder.to_string_lossy()));

    // Windows packages use Mesa's x86_64 manifest name instead.
    std::fs::remove_file(&linux).unwrap();
    let windows = folder.join(SOFTWARE_MANIFESTS[1]);
    std::fs::write(&windows, "{}").unwrap();
    assert_eq!(software_manifest(&game), Some(windows));
}

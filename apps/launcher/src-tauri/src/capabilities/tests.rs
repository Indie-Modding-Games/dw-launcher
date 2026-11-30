use super::*;

#[test]
fn every_computer_has_the_desktop_table() {
    for platform in ["windows-x86_64", "linux-x86_64", "linux-aarch64", "darwin-aarch64", "darwin-x86_64", "macos", "windows"] {
        assert_eq!(capabilities_for(platform), DESKTOP, "{platform}");
    }
}

#[test]
fn desktop_keeps_everything_it_had() {
    let c = capabilities_for("windows-x86_64");
    assert!(c.drag_drop_disc && c.launcher_self_replace && c.game_package_update);
    assert!(c.desktop_requirements && c.data_folder_change && c.open_logs_folder && c.custom_images);
    assert!(!c.disc_from_documents && !c.team_packs);
}

#[test]
fn android_drops_only_what_exists_for_computers() {
    let c = capabilities_for("android-aarch64");
    assert_eq!(c, ANDROID);
    assert!(!c.drag_drop_disc && !c.launcher_self_replace && !c.game_package_update);
    assert!(!c.desktop_requirements && !c.data_folder_change && !c.open_logs_folder && !c.custom_images);
    assert!(c.disc_from_documents && c.team_packs);
}

#[test]
fn game_package_update_and_team_packs_are_never_both_or_neither() {
    for platform in ["windows-x86_64", "linux-x86_64", "darwin-aarch64", "android-aarch64"] {
        let c = capabilities_for(platform);
        assert_ne!(c.game_package_update, c.team_packs, "{platform}");
    }
}

#[test]
fn serialises_with_the_names_the_page_reads() {
    let json = serde_json::to_value(capabilities_for("android-aarch64")).unwrap();
    for name in [
        "drag_drop_disc", "disc_from_documents", "launcher_self_replace", "game_package_update", "team_packs",
        "desktop_requirements", "data_folder_change", "open_logs_folder", "custom_images",
    ] {
        assert!(json.get(name).is_some_and(|v| v.is_boolean()), "{name}");
    }
    assert_eq!(json.as_object().unwrap().len(), 9);
}

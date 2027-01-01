use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use dwe_launcher::android::contract::{self, command};
use dwe_launcher::game_interface::UI_ADDONS_FILE;
use dwe_launcher::store::EXTRACTOR_VERSION_FILE;

const ANDROID_SOURCES: &str = "gen/android/app/src/main";
const KOTLIN_PACKAGE_DIR: &str = "java/org/indiemoddinggames/dwe";

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_dir() -> PathBuf {
    crate_dir().join("../../..")
}

const GAME_ACTIVITY: &str = "game/org/indiemoddinggames/dwe/DweActivity.java";

// The game's Java comes in dw-android's game bundle, unpacked or staged into the Gradle project's game-java
// (packages/tooling/ci/game_java.sh fetches it for CI); engines before the Android split still carry it.
fn game_activity() -> String {
    let staged = crate_dir().join(ANDROID_SOURCES).join("game-java").join(GAME_ACTIVITY);
    let old_engine = repo_dir().join("engine/apps/game/android/org/indiemoddinggames/dwe/DweActivity.java");
    let found = [&staged, &old_engine].into_iter().find(|path| path.is_file()).unwrap_or_else(|| {
        panic!(
            "{} is missing: run packages/tooling/ci/game_java.sh, or dw-android's tools/stage_game.sh",
            staged.display()
        )
    });
    read(found)
}

fn android_file(relative: &str) -> String {
    read(&crate_dir().join(ANDROID_SOURCES).join(relative))
}

fn kotlin_file(name: &str) -> String {
    android_file(&format!("{KOTLIN_PACKAGE_DIR}/{name}"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn quoted_constants(text: &str, prefix: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix(prefix))
        .filter_map(|rest| {
            let (name, value) = rest.split_once('=')?;
            let value = value.trim().trim_end_matches([';', ',']).trim();
            let value = value.strip_prefix('"')?.strip_suffix('"')?;
            let name = name.split(':').next()?.trim();
            Some((name.to_string(), value.to_string()))
        })
        .collect()
}

fn kotlin_contract() -> BTreeMap<String, String> {
    quoted_constants(&kotlin_file("Contract.kt"), "const val ")
}

#[test]
fn the_kotlin_contract_mirrors_the_rust_one() {
    let kotlin = kotlin_contract();
    let rust = [
        ("FILES_ENV", contract::FILES_ENV),
        ("CACHE_ENV", contract::CACHE_ENV),
        ("LIBS_ENV", contract::LIBS_ENV),
        ("GAME_ENV", contract::GAME_ENV),
        ("GAME_AVAILABLE", contract::GAME_AVAILABLE),
        ("SHARE_FOLDER", contract::SHARE_FOLDER),
        ("EXTRACTOR_VERSION_ASSET", EXTRACTOR_VERSION_FILE),
        ("UI_ADDONS_ASSET", UI_ADDONS_FILE),
    ];
    for (name, value) in rust {
        assert_eq!(kotlin.get(name).map(String::as_str), Some(value), "Contract.kt {name}");
    }
}

#[test]
fn every_plugin_command_is_a_kotlin_command() {
    let plugin = kotlin_file(&format!("{}.kt", contract::PLUGIN_CLASS));
    assert!(plugin.contains(&format!("class {}(", contract::PLUGIN_CLASS)));
    assert!(plugin.contains(&format!("package {}", contract::GAME_PACKAGE)));
    for name in command::ALL {
        assert!(plugin.contains(&format!("fun {name}(invoke: Invoke)")), "GamePlugin.kt has no command {name}");
    }
    assert_eq!(plugin.matches("@Command").count(), command::ALL.len(), "a Kotlin command the Rust contract does not name");
}

#[test]
fn the_manifest_and_the_share_paths_use_the_contract() {
    let kotlin = kotlin_contract();
    let manifest = android_file("AndroidManifest.xml");
    assert!(manifest.contains(&format!("android:process=\"{}\"", contract::GAME_PROCESS_SUFFIX)));
    assert!(manifest.contains(&format!("${{applicationId}}{}", kotlin["FILE_PROVIDER_SUFFIX"])));
    assert!(manifest.contains(&format!("<action android:name=\"{}\" />", kotlin["ACTION_PLAY"])));
    let paths = android_file("res/xml/file_paths.xml");
    assert!(paths.contains(&format!("path=\"{}/\"", contract::SHARE_FOLDER)));
}

#[test]
fn a_new_text_size_restarts_no_activity() {
    let manifest = android_file("AndroidManifest.xml");
    let kept: Vec<&str> = manifest.lines().filter(|line| line.contains("android:configChanges=")).collect();
    assert_eq!(kept.len(), 2);
    assert!(kept.iter().all(|line| line.contains("fontScale")));
}

#[test]
fn the_game_activity_answers_the_same_play_contract() {
    let kotlin = kotlin_contract();
    let game = quoted_constants(&game_activity(), "public static final String ");
    assert_eq!(game.get("EXTRA_ARGS"), kotlin.get("EXTRA_ARGS"), "DweActivity.java EXTRA_ARGS");
    // The release refuses a game bundle without the asset the launcher reads.
    let release = read(&repo_dir().join(".github/workflows/release.yml"));
    assert!(release.contains(&format!("assets/{}", kotlin["EXTRACTOR_VERSION_ASSET"])));
}

const PAGE_CONTRACT_DIR: &str = "../ui/js/contract";

fn page_contract(file: &str, export: &str) -> BTreeMap<String, String> {
    let text = read(&crate_dir().join(PAGE_CONTRACT_DIR).join(file));
    let start = format!("export const {export} = Object.freeze({{");
    let block = text.split_once(&start).unwrap_or_else(|| panic!("{file} has no {export}")).1;
    let block = block.split_once("});").expect("a closed block").0;
    quoted_constants(&block.replace(':', " ="), "")
}

fn serialized<T: serde::Serialize>(values: &[T]) -> BTreeSet<String> {
    values.iter().map(|value| serde_json::to_value(value).unwrap().as_str().unwrap().to_string()).collect()
}

fn values(map: &BTreeMap<String, String>) -> BTreeSet<String> {
    map.values().cloned().collect()
}

#[test]
fn the_page_knows_every_failure_code_by_the_same_name() {
    let rust = quoted_constants(&read(&crate_dir().join("src/failure/code.rs")), "pub const ");
    assert_eq!(page_contract("failure-codes.js", "FAILURE"), rust);
}

#[test]
fn the_page_listens_to_the_events_the_backend_emits() {
    use dwe_launcher::events::{Task, AUTOSTART_EVENT, COOK_STEP, EXTRAS_EVENT, GAME_EXITED_EVENT, READ_STEP, TASK_EVENT, TRANSFER_STEP};
    let events = page_contract("events.js", "EVENT");
    assert_eq!(values(&events), [TASK_EVENT, AUTOSTART_EVENT, EXTRAS_EVENT, GAME_EXITED_EVENT].map(String::from).into());
    let steps = page_contract("events.js", "TASK_STEP");
    assert_eq!(values(&steps), [READ_STEP, TRANSFER_STEP, COOK_STEP].map(String::from).into());
    let tasks = [Task::Unpack, Task::Identify, Task::Extract, Task::Convert, Task::Download, Task::Verify, Task::Install, Task::Launcher];
    assert_eq!(values(&page_contract("events.js", "TASK")), serialized(&tasks));
    use dwe_launcher::autostart::Step;
    assert_eq!(values(&page_contract("events.js", "AUTOSTART_STEP")), serialized(&[Step::Search, Step::Download, Step::Enter]));
}

#[test]
fn the_page_names_the_graphics_modes_and_capabilities_of_the_backend() {
    use dwe_launcher::graphics_preset::GraphicsMode;
    let modes = [GraphicsMode::Auto, GraphicsMode::High, GraphicsMode::Balanced, GraphicsMode::Light];
    assert_eq!(values(&page_contract("graphics-modes.js", "GRAPHICS_MODE")), serialized(&modes));
    let flags = serde_json::to_value(dwe_launcher::capabilities::capabilities_for("android")).unwrap();
    let rust: BTreeSet<String> = flags.as_object().unwrap().keys().cloned().collect();
    assert_eq!(values(&page_contract("capabilities.js", "CAPABILITY")), rust);
}

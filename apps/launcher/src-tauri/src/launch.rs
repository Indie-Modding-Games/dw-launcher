use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use semver::Version;
use serde::Serialize;

use crate::content::content_folder;
use crate::layout;
use crate::custom_images::CustomImages;
use crate::expansions::ExpansionStore;
use crate::extras;
use crate::failure::{code, Failure, Result};
use crate::game_flags::{self, GameFlags};
use crate::games::MODE_FLAG;
use crate::graphics_step::GraphicsStep;
use crate::log::logs_folder;
use crate::species::{species_folder, LOAD_REPORT_FILE};
use crate::store::Game;

pub fn game_log(data: &Path) -> PathBuf {
    logs_folder(data).join("game.log")
}

/// The graphics switches from the launcher's settings, as game flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GraphicsFlags {
    pub compatibility: bool,
    pub low_performance: bool,
    /// Keeps the game off Vulkan 1.4 (graphics_step.rs).
    pub vulkan13: bool,
}

pub const COMPATIBLE_FLAG: &str = "--compatible";
pub const LOW_PERFORMANCE_FLAG: &str = "--low-performance";
pub const VULKAN13_FLAG: &str = "--vulkan13";
pub const MODS_FLAG: &str = "--mods";
pub const SPECIES_FLAG: &str = "--species";
pub const LOAD_REPORT_FLAG: &str = "--load-report";
/// The first releases whose game knows each flag; an older game refuses the whole command line. A newer
/// flag goes only to a game that lists it on --launcher-flags (game_flags.rs).
const FIRST_WITH_MODES: &str = "0.1.0-beta.1127";
const FIRST_WITH_VULKAN13: &str = "0.1.0-beta.1136";

/// A development build ("dev", or anything that is not a version) knows every flag.
fn knows(game: &Game, since: &str) -> bool {
    match (Version::parse(&game.version), Version::parse(since)) {
        (Ok(version), Ok(since)) => version >= since,
        _ => true,
    }
}

pub fn knows_modes(game: &Game) -> bool {
    knows(game, FIRST_WITH_MODES)
}

pub fn knows_vulkan13(game: &Game) -> bool {
    knows(game, FIRST_WITH_VULKAN13)
}

/// DeviceLostExitCode in the game's common.hpp.
pub const DEVICE_LOST_EXIT_CODE: i32 = 113;
/// GraphicsStartExitCode in the game's common.hpp: no GPU path could make the device. No older
/// game exits with it.
pub const GRAPHICS_START_EXIT_CODE: i32 = 114;
/// Windows closes a program that stopped responding with 0xCFFFFFFF.
pub const WINDOWS_HANG_EXIT_CODE: i32 = 0xCFFF_FFFF_u32 as i32;
/// An older game never returned it on purpose.
const FIRST_WITH_DEVICE_LOST_CODE: &str = "0.1.0-beta.1133";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExitReason {
    DeviceLost,
    WindowsHang,
    GraphicsStart,
}

pub fn exit_reason(game: &Game, code: Option<i32>) -> Option<ExitReason> {
    match code? {
        DEVICE_LOST_EXIT_CODE if knows(game, FIRST_WITH_DEVICE_LOST_CODE) => Some(ExitReason::DeviceLost),
        WINDOWS_HANG_EXIT_CODE => Some(ExitReason::WindowsHang),
        GRAPHICS_START_EXIT_CODE => Some(ExitReason::GraphicsStart),
        _ => None,
    }
}

impl GraphicsFlags {
    /// The switches plus what the graphics step adds (graphics_step.rs); the software step changes
    /// the driver, not the flags.
    pub fn with_step(self, step: GraphicsStep) -> Self {
        Self {
            compatibility: self.compatibility || step == GraphicsStep::Compatible,
            vulkan13: self.vulkan13 || step == GraphicsStep::Vulkan13,
            ..self
        }
    }

    /// The flags that are on and that this game knows.
    pub fn args(&self, game: &Game) -> Vec<&'static str> {
        [
            (self.compatibility, COMPATIBLE_FLAG, FIRST_WITH_MODES),
            (self.low_performance, LOW_PERFORMANCE_FLAG, FIRST_WITH_MODES),
            (self.vulkan13, VULKAN13_FLAG, FIRST_WITH_VULKAN13),
        ]
        .into_iter()
        .filter(|&(on, _, since)| on && knows(game, since))
        .map(|(_, flag, _)| flag)
        .collect()
    }
}

/// The game's command line: the content, the team's own packs, one --mods per expansion that is on,
/// in order, and the player's images and species. A data folder the player picked also gets the saves
/// and the reports there, so everything the player chose to move stays together; the default one leaves
/// them in the game's own folder (settings::default_data_folder). The player's own arguments go last.
pub fn command(game: &Game, data: &Path, own_data_folder: bool, graphics: GraphicsFlags, flags: &GameFlags, extra: &[String]) -> Command {
    let mut command = Command::new(game.game_program());
    command.arg("--content").arg(content_folder(data));
    command.args(graphics.args(game));
    command.args(extra);
    if !own_data_folder {
        command.arg("--saves").arg(data.join(layout::SAVES_FOLDER)).arg("--reports").arg(data.join(layout::REPORTS_FOLDER));
    }
    // The Android launcher carries its own version, not the game's: what is installed was made for it.
    let version = (!cfg!(target_os = "android")).then_some(game.version.as_str());
    for pack in extras::mounted(data, version) {
        command.arg(MODS_FLAG).arg(pack);
    }
    for expansion in ExpansionStore::new(data).mounted() {
        command.arg(MODS_FLAG).arg(expansion);
    }
    if let Some(pack) = CustomImages::new(data).active_pack() {
        command.arg(MODS_FLAG).arg(pack);
    }
    let species = species_folder(data);
    if species.is_dir() && flags.takes(SPECIES_FLAG) {
        command.arg(SPECIES_FLAG).arg(species);
        command.arg(LOAD_REPORT_FLAG).arg(data.join(LOAD_REPORT_FILE));
    }
    command.current_dir(&game.dir);
    command
}

/// `env`: what the game starts with besides the launcher's own environment (the software Vulkan
/// driver's, system_check/, then the player's own variables).
/// The game's own arguments: the ones that pick which game it starts (games::start_args), then the player's. A game
/// without the --mode switch can only start the first game.
pub fn game_args(flags: &GameFlags, picks: &[String], player: &[String]) -> Result<Vec<String>> {
    if picks.iter().any(|arg| arg == MODE_FLAG) && !flags.takes(MODE_FLAG) {
        return Err(Failure::new(code::MODE_UNSUPPORTED, ""));
    }
    Ok(picks.iter().chain(player).cloned().collect())
}

pub fn start(game: &Game, data: &Path, own_data_folder: bool, env: &[(OsString, OsString)], graphics: GraphicsFlags, picks: &[String], extra_args: &[String]) -> Result<Child> {
    let flags = game_flags::ask(game);
    let args = game_args(&flags, picks, extra_args)?;
    let log = game_log(data);
    fs::create_dir_all(logs_folder(data))?;
    if log.exists() {
        let _ = fs::rename(&log, log.with_extension("prev.log"));
    }
    let out = File::create(&log)?;
    let err = out.try_clone()?;
    let mut command = command(game, data, own_data_folder, graphics, &flags, &args);
    crate::system_check::outside_appimage(&mut command);
    command.envs(env.iter().map(|(k, v)| (k, v)));
    // No console window next to the game on Windows: its output goes to the log.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .spawn()
        .map_err(|e| Failure::new(code::GAME_FAILED, format!("{}: {e}", game.game_program().display())))
}

/// The last lines of a log.
pub fn tail(path: &Path, lines: usize) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].iter().map(|l| l.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_mounts_the_content() {
        let game = Game { dir: "/g".into(), version: "1.0.0".into(), commit: String::new(), extractor_version: None };
        let data = Path::new("/d");
        let at = |name: &str| data.join(name).to_string_lossy().into_owned();
        let own = command(&game, data, true, GraphicsFlags::default(), &GameFlags::every(), &[]);
        let args: Vec<_> = own.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args, ["--content".into(), at("content")]);
        let moved = command(&game, data, false, GraphicsFlags::default(), &GameFlags::every(), &[]);
        let args: Vec<_> = moved.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args, ["--content".into(), at("content"), "--saves".into(), at("saves"), "--reports".into(), at("reports")]);
        let program = own.get_program().to_string_lossy().into_owned();
        assert!(program.ends_with(&format!("dwe-game{}", std::env::consts::EXE_SUFFIX)));
    }

    #[test]
    fn the_graphics_switches_add_their_flags() {
        let game = Game { dir: "/g".into(), version: "1.0.0".into(), commit: String::new(), extractor_version: None };
        let data = Path::new("/d");
        let args = |graphics: GraphicsFlags| -> Vec<String> {
            command(&game, data, true, graphics, &GameFlags::every(), &[]).get_args().map(|a| a.to_string_lossy().into_owned()).collect()
        };
        assert!(args(GraphicsFlags { compatibility: true, ..Default::default() }).contains(&"--compatible".to_string()));
        assert!(args(GraphicsFlags { low_performance: true, ..Default::default() }).contains(&"--low-performance".to_string()));
        assert_eq!(args(GraphicsFlags { compatibility: true, low_performance: true, vulkan13: false }).len(), 4, "both flags, next to --content");
        assert!(args(GraphicsFlags { vulkan13: true, ..Default::default() }).contains(&"--vulkan13".to_string()));
    }

    #[test]
    fn the_graphics_step_adds_its_flag() {
        let switches = GraphicsFlags { low_performance: true, ..Default::default() };
        assert_eq!(switches.with_step(GraphicsStep::Card), switches);
        assert!(switches.with_step(GraphicsStep::Vulkan13).vulkan13);
        let compatible = switches.with_step(GraphicsStep::Compatible);
        assert!(compatible.compatibility && compatible.low_performance && !compatible.vulkan13);
        assert_eq!(switches.with_step(GraphicsStep::Software), switches);
    }

    #[test]
    fn an_older_game_gets_only_the_flags_it_knows() {
        let all = GraphicsFlags { compatibility: true, low_performance: true, vulkan13: true };
        let game = |version: &str| Game { dir: "/g".into(), version: version.into(), commit: String::new(), extractor_version: None };
        assert!(all.args(&game("0.1.0-beta.1126")).is_empty());
        assert_eq!(all.args(&game("0.1.0-beta.1127")), ["--compatible", "--low-performance"]);
        assert_eq!(all.args(&game("0.1.0-beta.1136")), ["--compatible", "--low-performance", "--vulkan13"]);
        assert_eq!(all.args(&game("0.2.0")).len(), 3);
        assert_eq!(all.args(&game("dev")).len(), 3);
        assert!(GraphicsFlags::default().args(&game("dev")).is_empty());
    }

    #[test]
    fn the_exit_code_names_a_lost_gpu_or_a_windows_hang() {
        let game = |version: &str| Game { dir: "/g".into(), version: version.into(), commit: String::new(), extractor_version: None };
        for new in ["0.1.0-beta.1133", "0.2.0", "dev"] {
            assert_eq!(exit_reason(&game(new), Some(113)), Some(ExitReason::DeviceLost), "{new}");
        }
        assert_eq!(exit_reason(&game("0.1.0-beta.1132"), Some(113)), None, "an older game's 113 is no promise");
        assert_eq!(exit_reason(&game("dev"), Some(3)), None, "3 is what raise(SIGABRT) gives on Windows");
        assert_eq!(exit_reason(&game("0.1.0-beta.1100"), Some(-805_306_369)), Some(ExitReason::WindowsHang));
        assert_eq!(exit_reason(&game("dev"), Some(1)), None);
        assert_eq!(exit_reason(&game("dev"), Some(2)), None);
        assert_eq!(exit_reason(&game("dev"), None), None, "a signal is no exit code");
        assert_eq!(serde_json::to_string(&ExitReason::DeviceLost).unwrap(), r#""device-lost""#);
        assert_eq!(exit_reason(&game("0.1.0-beta.1100"), Some(114)), Some(ExitReason::GraphicsStart));
        assert_eq!(serde_json::to_string(&ExitReason::GraphicsStart).unwrap(), r#""graphics-start""#);
    }

    #[test]
    fn the_manual_arguments_go_after_the_launchers() {
        let game = Game { dir: "/g".into(), version: "1.0.0".into(), commit: String::new(), extractor_version: None };
        let data = Path::new("/d");
        let extra = vec!["--manual".to_string(), "with space".to_string()];
        let args: Vec<String> = command(&game, data, true, GraphicsFlags { compatibility: true, ..Default::default() }, &GameFlags::every(), &extra)
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args.last(), Some(&"with space".to_string()), "one argument, not two");
        assert!(args.windows(2).any(|pair| pair == ["--compatible", "--manual"]));
    }

    #[test]
    fn the_card_mode_goes_first_and_only_to_a_game_that_takes_it() {
        let picks = ["--mode".to_string(), "cards".to_string()];
        let player = ["--manual".to_string()];
        assert_eq!(game_args(&GameFlags::every(), &picks, &player).unwrap(), ["--mode", "cards", "--manual"]);
        let older = GameFlags::parse("dwe-launcher-flags 1\n--content\n");
        assert_eq!(game_args(&older, &picks, &player).unwrap_err().code, code::MODE_UNSUPPORTED);
        assert_eq!(game_args(&older, &[], &player).unwrap(), ["--manual"], "the first game needs no switch");
        assert!(game_args(&GameFlags::parse("dwe-launcher-flags 1\n--mode\n"), &picks, &[]).is_ok());
    }

    fn plain_args(flags: &GameFlags, data: &Path) -> Vec<String> {
        let game = Game { dir: "/g".into(), version: "1.0.0".into(), commit: String::new(), extractor_version: None };
        command(&game, data, true, GraphicsFlags::default(), flags, &[]).get_args().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn the_players_images_are_mounted_while_they_are_on() {
        let data = tempfile::tempdir().unwrap();
        let images = CustomImages::new(data.path());
        let args = || plain_args(&GameFlags::every(), data.path());
        assert_eq!(args().len(), 2, "no pack, no --mods");
        let image = images.pack().join("map/mayo01/background_day.png");
        fs::create_dir_all(image.parent().unwrap()).unwrap();
        fs::write(&image, b"png").unwrap();
        assert_eq!(args()[2..], ["--mods".to_string(), images.pack().to_string_lossy().into_owned()]);
        images.set_enabled(false).unwrap();
        assert_eq!(args().len(), 2, "turned off");
    }

    #[test]
    fn the_teams_packs_go_under_the_players_and_only_to_a_game_that_reads_them() {
        let data = tempfile::tempdir().unwrap();
        let extras = extras::extras_folder(data.path());
        for id in ["art", "later"] {
            fs::create_dir_all(extras.join("packs").join(id)).unwrap();
            fs::write(extras.join("packs").join(id).join(crate::expansions::PACK_FILE), "id: x\n").unwrap();
        }
        let package = |min_game: &str| serde_json::json!({ "version": "1", "sha256": "", "min_game": min_game });
        let state = serde_json::json!({ "packages": { "art": package("1.0.0-preview.2"), "gone": package("0.1.0"), "later": package("9.0.0") } });
        fs::write(extras.join("state.json"), state.to_string()).unwrap();
        let store = ExpansionStore::new(data.path());
        fs::create_dir_all(store.folder().join("north")).unwrap();
        fs::write(store.folder().join("north").join(crate::expansions::PACK_FILE), "id: x\n").unwrap();
        store.set_enabled("north", true).unwrap();
        let at = |path: PathBuf| path.to_string_lossy().into_owned();
        let expected = [MODS_FLAG.into(), at(extras.join("packs").join("art")), MODS_FLAG.into(), at(store.folder().join("north"))];
        assert_eq!(plain_args(&GameFlags::every(), data.path())[2..], expected);
    }

    #[test]
    fn the_expansions_that_are_on_are_mounted_in_order_before_the_images() {
        let data = tempfile::tempdir().unwrap();
        let store = ExpansionStore::new(data.path());
        for id in ["north", "south", "west"] {
            fs::create_dir_all(store.folder().join(id)).unwrap();
            fs::write(store.folder().join(id).join(crate::expansions::PACK_FILE), "id: x\n").unwrap();
        }
        let args = || plain_args(&GameFlags::every(), data.path());
        assert_eq!(args().len(), 2, "installed expansions are off until turned on");
        store.set_enabled("south", true).unwrap();
        store.set_enabled("north", true).unwrap();
        let images = CustomImages::new(data.path());
        fs::create_dir_all(images.pack().join("map")).unwrap();
        fs::write(images.pack().join("map/background_day.png"), b"png").unwrap();
        let at = |path: PathBuf| path.to_string_lossy().into_owned();
        assert_eq!(
            args()[2..],
            [MODS_FLAG.into(), at(store.folder().join("south")), MODS_FLAG.into(), at(store.folder().join("north")), MODS_FLAG.into(), at(images.pack())]
        );
        fs::remove_dir_all(store.folder().join("south")).unwrap();
        assert_eq!(args()[2..4], [MODS_FLAG.to_string(), at(store.folder().join("north"))], "a removed folder is not passed");
    }

    #[test]
    fn the_species_folder_is_mounted_with_its_load_report_when_there_is_one_and_the_game_takes_the_flags() {
        let data = tempfile::tempdir().unwrap();
        let takes = GameFlags::parse("dwe-launcher-flags 1\n--species\n--load-report\n");
        let args = |flags: &GameFlags| plain_args(flags, data.path());
        assert_eq!(args(&takes).len(), 2, "no species folder, no --species");
        fs::create_dir_all(species_folder(data.path())).unwrap();
        let report = data.path().join(LOAD_REPORT_FILE).to_string_lossy().into_owned();
        assert_eq!(args(&takes)[2..], [SPECIES_FLAG.to_string(), species_folder(data.path()).to_string_lossy().into_owned(), LOAD_REPORT_FLAG.to_string(), report]);
        assert_eq!(args(&GameFlags::every()).len(), 6);
        assert_eq!(args(&GameFlags::default()).len(), 2, "a game that does not list it refuses the flag");
    }

    #[test]
    fn the_tail_of_a_log() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("game.log");
        fs::write(&log, "a\nb\nc\n").unwrap();
        assert_eq!(tail(&log, 2), ["b", "c"]);
        assert!(tail(&dir.path().join("none"), 2).is_empty());
    }
}

use serde::Serialize;

use crate::appearance::ShownAppearance;
use crate::auto_update::{Action, LastCheck};
use crate::autostart::Skip;
use crate::capabilities::Capabilities;
use crate::game_interface::Shown;
use crate::graphics_preset::{Applied, GpuFamily, GraphicsMode, Preset, ScreenKind, Suggestion};
use crate::graphics_step::GraphicsStep;
use crate::links::Link;
use crate::settings::LaunchMode;
use crate::store::Game;
use crate::system_check::{GraphicsCheck, Space};

#[derive(Serialize)]
pub struct Formats {
    pub images: &'static [&'static str],
    pub archives: &'static [&'static str],
    pub unsupported: &'static [&'static str],
}

#[derive(Serialize)]
pub struct Status {
    // Empty when none was chosen yet: the interface picks one.
    pub language: String,
    pub appearance: ShownAppearance,
    pub launcher_version: String,
    pub platform: String,
    pub capabilities: Capabilities,
    pub data_folder: String,
    pub own_data_folder: bool,
    pub check_updates: bool,
    pub auto_update_launcher: bool,
    pub auto_update_game: bool,
    pub last_check: Option<LastCheck>,
    pub compatibility_mode: bool,
    pub low_performance_mode: bool,
    pub launch_mode: LaunchMode,
    pub graphics_step: GraphicsStep,
    pub extra_args: String,
    pub extra_env: String,
    // A launcher installed in this session: it runs after a restart.
    pub launcher_ready: Option<String>,
    pub launcher_replaceable: bool,
    pub game: Option<Game>,
    pub has_previous: bool,
    pub content_installed: bool,
    /// The Games page's tiles, each with its state (games.rs).
    pub games: Vec<crate::games::GameTile>,
    pub content_outdated: bool,
    // A loose base pack of an install from before base.pak (convert_content).
    pub content_loose: bool,
    pub content_extractor_version: Option<i32>,
    pub disc_source: Option<String>,
    pub disc_source_exists: bool,
    pub signing_ready: bool,
    // None when this launcher has nowhere to send them.
    pub crash_reports: Option<bool>,
    pub busy: bool,
    pub game_running: bool,
    pub auto_start: bool,
    pub download_on_notice: bool,
    // None when the installed game has only one interface.
    pub game_interface: Option<Shown>,
    // False on an Android device whose APK has no game yet.
    pub game_available: bool,
    pub formats: Formats,
    pub links: Vec<Link>,
}

#[derive(Serialize)]
pub struct UpdateInfo {
    pub release_name: String,
    pub tag: String,
    pub notes: String,
    pub published_at: Option<String>,
    pub game_version: String,
    pub game_update: bool,
    pub download_bytes: Option<u64>,
    // Another extractor version: the update reads the disc again.
    pub reads_disc_again: bool,
    pub launcher_update: Option<String>,
    pub launcher_plan: Action,
    pub game_plan: Action,
}

#[derive(Serialize)]
pub struct Requirements {
    // linux, windows or macos: Windows Update is offered only on Windows.
    pub os: &'static str,
    pub space: Space,
    // None until a game is installed: the check runs the game's own probe.
    pub graphics: Option<GraphicsCheck>,
    pub phone: Option<PhoneGraphics>,
}

#[derive(Serialize)]
pub struct LauncherInstalled {
    pub version: String,
}

#[derive(Serialize)]
pub struct PacksInfo {
    pub version: String,
    pub bytes: u64,
    // Newer than what the game build carries and than what was already sent.
    pub available: bool,
    pub download_now: bool,
}

#[derive(Serialize)]
pub struct PhoneScreen {
    pub kind: ScreenKind,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: f32,
}

#[derive(Serialize)]
pub struct PhoneGraphics {
    pub family: GpuFamily,
    // Empty when the driver gave no name.
    pub gpu: String,
    pub vulkan: Option<String>,
    pub screen: PhoneScreen,
    pub suggestion: Suggestion,
    pub mode: GraphicsMode,
    // The suggestion in "auto", the player's choice otherwise.
    pub preset: Preset,
    pub applied: Option<Applied>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AutoStartOutcome {
    Skipped(Skip),
    Entered,
    Cancelled,
}

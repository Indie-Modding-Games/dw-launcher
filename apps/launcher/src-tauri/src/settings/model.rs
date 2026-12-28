use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use std::path::PathBuf;

use super::constants::{DEFAULT_API_BASE, DEFAULT_REPOSITORY};
use super::{AndroidSettings, LaunchMode};
use crate::appearance::{self, Appearance};
use crate::auto_update::LastCheck;
use crate::graphics_step::GraphicsStep;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub data_folder: Option<PathBuf>,
    pub language: String,
    pub check_updates: bool,
    pub auto_update_launcher: bool,
    pub auto_update_game: bool,
    pub last_check: Option<LastCheck>,
    // Never saved, so a new launcher's gateway always wins over an older one's.
    #[serde(skip, default = "default_api_base")]
    pub api_base: String,
    pub repository: String,
    pub disc_source: Option<PathBuf>,
    pub compatibility_mode: bool,
    pub low_performance_mode: bool,
    #[serde(deserialize_with = "lenient_launch_mode")]
    pub launch_mode: LaunchMode,
    #[serde(deserialize_with = "lenient_graphics_step")]
    pub graphics_step: GraphicsStep,
    pub graphics_step_gpu: String,
    pub extra_args: String,
    pub extra_env: String,
    pub old_beta_key_removed: bool,
    /// Whether crash reports are sent; None until the player answers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crash_reports: Option<bool>,
    /// A random name for this computer in its reports.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub crash_player: String,
    #[serde(deserialize_with = "appearance::lenient", skip_serializing_if = "Appearance::is_default")]
    pub appearance: Appearance,
    #[serde(flatten)]
    pub android: AndroidSettings,
    // Fields a newer launcher wrote, saved back untouched.
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

fn default_api_base() -> String {
    DEFAULT_API_BASE.into()
}

// A hand-edited file with an unknown mode or step keeps every other setting.
fn lenient_launch_mode<'de, D: Deserializer<'de>>(deserializer: D) -> std::result::Result<LaunchMode, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(value.as_str().and_then(LaunchMode::parse).unwrap_or_default())
}

fn lenient_graphics_step<'de, D: Deserializer<'de>>(deserializer: D) -> std::result::Result<GraphicsStep, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            data_folder: None,
            language: String::new(),
            check_updates: true,
            auto_update_launcher: true,
            auto_update_game: true,
            last_check: None,
            api_base: DEFAULT_API_BASE.into(),
            repository: DEFAULT_REPOSITORY.into(),
            disc_source: None,
            compatibility_mode: false,
            low_performance_mode: false,
            launch_mode: LaunchMode::Auto,
            graphics_step: GraphicsStep::Card,
            graphics_step_gpu: String::new(),
            extra_args: String::new(),
            extra_env: String::new(),
            old_beta_key_removed: false,
            crash_reports: None,
            crash_player: String::new(),
            appearance: Appearance::default(),
            android: AndroidSettings::default(),
            unknown: Map::new(),
        }
    }
}

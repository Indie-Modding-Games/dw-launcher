use serde::{Deserialize, Serialize};

use crate::android_content::PacksApplied;
use crate::graphics_preset::{Applied, GraphicsMode};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMode {
    #[default]
    Auto,
    Skip,
    Software,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GraphicsSwitch {
    Compatibility,
    LowPerformance,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AndroidSettings {
    pub packs_applied: Option<PacksApplied>,
    pub packs_previous: Option<PacksApplied>,
    pub auto_start: bool,
    pub download_on_notice: bool,
    pub graphics_mode: GraphicsMode,
    pub graphics_applied: Option<Applied>,
}

impl Default for AndroidSettings {
    fn default() -> Self {
        Self {
            packs_applied: None,
            packs_previous: None,
            auto_start: false,
            download_on_notice: true,
            graphics_mode: GraphicsMode::Auto,
            graphics_applied: None,
        }
    }
}

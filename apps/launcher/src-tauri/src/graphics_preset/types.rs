use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct RawDevice {
    pub renderer: String,
    pub vendor: String,
    pub gl_version: String,
    pub hardware: String,
    pub model: String,
    pub screen: RawScreen,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct RawScreen {
    pub width_px: u32,
    pub height_px: u32,
    pub density_dpi: u32,
    pub smallest_width_dp: u32,
    pub refresh_hz: f32,
    pub foldable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum GpuFamily {
    Mali,
    Adreno,
    Other,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScreenKind {
    Inner,
    Outer,
    Phone,
    Tablet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Preset {
    High,
    Balanced,
    Light,
}

pub struct PresetOptions {
    pub shadows: &'static str,
    pub enhanced_lighting: bool,
    pub vivid_colors: bool,
    pub scenery_quality: &'static str,
    pub antialiasing: bool,
    pub texture_filter: &'static str,
    pub hd_scenery: bool,
    pub fps_limit: i64,
    pub low_power: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    VerifiedGpu,
    VerifiedGpuBigScreen,
    UntestedGpu,
    UntestedGpuBigScreen,
    UnknownGpu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    pub preset: Preset,
    pub provisional: bool,
    pub reason: Reason,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GraphicsMode {
    #[default]
    Auto,
    High,
    Balanced,
    Light,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Applied {
    pub fingerprint: String,
    pub mode: GraphicsMode,
    pub preset: Preset,
}

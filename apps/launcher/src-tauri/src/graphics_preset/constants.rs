use super::{GpuFamily, PresetOptions};

pub const TABLET_DP: u32 = 600;

pub const VERIFIED_GPU_MODEL: &str = "mali-g710";
pub const VERIFIED_PIXELS: u64 = 2208 * 1840;

pub const ARM_VENDOR_ID: u32 = 0x13b5;
pub const QUALCOMM_VENDOR_ID: u32 = 0x5143;
pub const NO_VENDOR_ID: u32 = 0;

pub const TRADEMARK: &str = "(TM)";

pub const KNOWN_FAMILIES: [(GpuFamily, &[&str], u32); 2] = [
    (GpuFamily::Mali, &["mali", "immortalis"], ARM_VENDOR_ID),
    (GpuFamily::Adreno, &["adreno", "qualcomm"], QUALCOMM_VENDOR_ID),
];

const SUN_SHADOWS: &str = "sun";
const ROUND_SHADOWS: &str = "round";
const UPSCALED: &str = "upscaled";
const SMOOTH: &str = "smooth";
const NEAREST: &str = "nearest";
const UNCAPPED_FPS: i64 = 0;

pub const HIGH: PresetOptions = PresetOptions {
    shadows: SUN_SHADOWS,
    enhanced_lighting: true,
    vivid_colors: true,
    scenery_quality: UPSCALED,
    antialiasing: true,
    texture_filter: UPSCALED,
    hd_scenery: true,
    fps_limit: UNCAPPED_FPS,
    low_power: false,
};

pub const BALANCED: PresetOptions = PresetOptions {
    shadows: ROUND_SHADOWS,
    scenery_quality: SMOOTH,
    antialiasing: false,
    texture_filter: SMOOTH,
    fps_limit: 60,
    ..HIGH
};

pub const LIGHT: PresetOptions = PresetOptions {
    enhanced_lighting: false,
    vivid_colors: false,
    texture_filter: NEAREST,
    hd_scenery: false,
    fps_limit: 30,
    low_power: true,
    ..BALANCED
};

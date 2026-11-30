use super::classify::screen_kind;
use super::{Applied, GpuFamily, GraphicsMode, Preset, RawScreen};

pub fn fingerprint(family: GpuFamily, model: &str, vulkan: (u32, u32), screen: &RawScreen) -> String {
    let (long, short) = (screen.width_px.max(screen.height_px), screen.width_px.min(screen.height_px));
    format!("{family:?}|{model}|vk{}.{}|{:?}|{long}x{short}", vulkan.0, vulkan.1, screen_kind(screen))
}

pub fn needs_write(applied: Option<&Applied>, mode: GraphicsMode, preset: Preset, fingerprint: &str) -> bool {
    applied.is_none_or(|done| {
        done.mode != mode || done.preset != preset || (mode == GraphicsMode::Auto && done.fingerprint != fingerprint)
    })
}

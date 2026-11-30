use super::constants::{KNOWN_FAMILIES, NO_VENDOR_ID, TABLET_DP, TRADEMARK, VERIFIED_GPU_MODEL};
use super::{GpuFamily, RawScreen, ScreenKind};

pub fn gpu_family(renderer: &str, vendor: &str) -> GpuFamily {
    let text = format!("{renderer} {vendor}").to_ascii_lowercase();
    if text.trim().is_empty() {
        return GpuFamily::Unknown;
    }
    KNOWN_FAMILIES
        .iter()
        .find(|(_, words, _)| words.iter().any(|word| text.contains(word)))
        .map_or(GpuFamily::Other, |&(family, _, _)| family)
}

pub fn gpu_model(renderer: &str) -> String {
    renderer.replace(TRADEMARK, "").split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn vendor_id(family: GpuFamily) -> u32 {
    KNOWN_FAMILIES.iter().find(|(known, _, _)| *known == family).map_or(NO_VENDOR_ID, |&(_, _, id)| id)
}

pub fn screen_kind(screen: &RawScreen) -> ScreenKind {
    let large = screen.smallest_width_dp >= TABLET_DP;
    match (screen.foldable, large) {
        (true, true) => ScreenKind::Inner,
        (true, false) => ScreenKind::Outer,
        (false, true) => ScreenKind::Tablet,
        (false, false) => ScreenKind::Phone,
    }
}

pub fn pixels(screen: &RawScreen) -> u64 {
    u64::from(screen.width_px) * u64::from(screen.height_px)
}

pub fn is_verified_gpu(family: GpuFamily, model: &str) -> bool {
    family == GpuFamily::Mali && model.to_ascii_lowercase().starts_with(VERIFIED_GPU_MODEL)
}

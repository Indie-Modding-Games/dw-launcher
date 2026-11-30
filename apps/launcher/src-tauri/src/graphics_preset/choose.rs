use super::classify::{is_verified_gpu, pixels};
use super::constants::VERIFIED_PIXELS;
use super::{GpuFamily, Preset, RawScreen, Reason, Suggestion};

pub fn choose(family: GpuFamily, model: &str, screen: &RawScreen) -> Suggestion {
    let verified_gpu = is_verified_gpu(family, model);
    let family_known = family != GpuFamily::Unknown;
    let big_screen = pixels(screen) > VERIFIED_PIXELS;
    let (preset, provisional, reason) = match (verified_gpu, family_known, big_screen) {
        (true, _, false) => (Preset::High, false, Reason::VerifiedGpu),
        (true, _, true) => (Preset::Balanced, true, Reason::VerifiedGpuBigScreen),
        (false, true, false) => (Preset::Balanced, true, Reason::UntestedGpu),
        (false, true, true) => (Preset::Light, true, Reason::UntestedGpuBigScreen),
        (false, false, false) => (Preset::Balanced, true, Reason::UnknownGpu),
        (false, false, true) => (Preset::Light, true, Reason::UnknownGpu),
    };
    Suggestion { preset, provisional, reason }
}

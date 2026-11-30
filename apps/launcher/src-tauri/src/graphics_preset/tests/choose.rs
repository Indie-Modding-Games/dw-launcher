use crate::graphics_preset::classify::is_verified_gpu;
use crate::graphics_preset::test_support::{inner, outer, tablet};
use crate::graphics_preset::*;

fn chosen(family: GpuFamily, model: &str, screen: &RawScreen) -> (Preset, bool, Reason) {
    let suggestion = choose(family, model, screen);
    (suggestion.preset, suggestion.provisional, suggestion.reason)
}

#[test]
fn only_the_gpu_the_game_was_played_on_gets_the_high_preset() {
    assert_eq!(chosen(GpuFamily::Mali, "Mali-G710", &inner()), (Preset::High, false, Reason::VerifiedGpu));
    assert_eq!(chosen(GpuFamily::Mali, "Mali-G710", &outer()), (Preset::High, false, Reason::VerifiedGpu));
    assert_eq!(chosen(GpuFamily::Mali, "Mali-G710", &tablet()), (Preset::Balanced, true, Reason::VerifiedGpuBigScreen));
    assert!(!is_verified_gpu(GpuFamily::Mali, "Mali-G715"));
    assert!(!is_verified_gpu(GpuFamily::Adreno, "Mali-G710"));
}

#[test]
fn any_other_gpu_is_provisional_and_cautious() {
    assert_eq!(chosen(GpuFamily::Adreno, "Adreno 740", &outer()), (Preset::Balanced, true, Reason::UntestedGpu));
    assert_eq!(chosen(GpuFamily::Mali, "Mali-G78", &inner()), (Preset::Balanced, true, Reason::UntestedGpu));
    assert_eq!(chosen(GpuFamily::Adreno, "Adreno 740", &tablet()), (Preset::Light, true, Reason::UntestedGpuBigScreen));
    assert_eq!(chosen(GpuFamily::Unknown, "", &outer()), (Preset::Balanced, true, Reason::UnknownGpu));
    assert_eq!(chosen(GpuFamily::Unknown, "", &tablet()), (Preset::Light, true, Reason::UnknownGpu));
}

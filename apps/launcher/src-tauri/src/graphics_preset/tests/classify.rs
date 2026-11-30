use crate::graphics_preset::test_support::{inner, outer, screen, tablet};
use crate::graphics_preset::*;

#[test]
fn the_driver_s_name_gives_the_family_and_the_model() {
    assert_eq!(gpu_family("Mali-G710", "ARM"), GpuFamily::Mali);
    assert_eq!(gpu_family("Immortalis-G715", "ARM"), GpuFamily::Mali);
    assert_eq!(gpu_family("Adreno (TM) 740", "Qualcomm"), GpuFamily::Adreno);
    assert_eq!(gpu_family("PowerVR Rogue GE8320", "Imagination Technologies"), GpuFamily::Other);
    assert_eq!(gpu_family("", ""), GpuFamily::Unknown);
    assert_eq!(gpu_model("Adreno (TM) 740"), "Adreno 740");
    assert_eq!(gpu_model("  Mali-G710 "), "Mali-G710");
    assert_eq!(vendor_id(GpuFamily::Mali), 0x13b5);
    assert_eq!(vendor_id(GpuFamily::Adreno), 0x5143);
    assert_eq!(vendor_id(GpuFamily::Other), 0);
    assert_eq!(vendor_id(GpuFamily::Unknown), 0);
}

#[test]
fn a_foldable_has_an_inner_and_an_outer_screen() {
    assert_eq!(screen_kind(&inner()), ScreenKind::Inner);
    assert_eq!(screen_kind(&outer()), ScreenKind::Outer);
    assert_eq!(screen_kind(&screen(1080, 2400, 411, false)), ScreenKind::Phone);
    assert_eq!(screen_kind(&tablet()), ScreenKind::Tablet);
}

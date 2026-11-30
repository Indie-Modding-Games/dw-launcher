use crate::system_check::*;

#[test]
fn a_phone_s_declared_vulkan_decides_the_check() {
    let encoded = |major: u32, minor: u32| (major << 22) | (minor << 12);
    assert_eq!(vulkan_parts(encoded(1, 3)), (1, 3));
    assert_eq!(check_declared_vulkan(encoded(1, 3)).graphics, Graphics::Hardware);
    assert_eq!(check_declared_vulkan(encoded(1, 4)).graphics, Graphics::Hardware);
    let old = check_declared_vulkan(encoded(1, 1));
    assert_eq!((old.graphics, old.reason), (Graphics::Blocked, Some(ProbeResult::Unsuitable)));
    assert_eq!(old.detail, "Vulkan 1.1");
    let none = check_declared_vulkan(0);
    assert_eq!((none.graphics, none.reason), (Graphics::Blocked, Some(ProbeResult::NoVulkan)));
}

#[test]
fn the_phone_s_gpu_name_goes_with_what_it_declares() {
    use crate::graphics_preset::{RawDevice, RawScreen};
    let encoded = (1 << 22) | (4 << 12);
    let fold = RawDevice { renderer: "Mali-G710".into(), vendor: "ARM".into(), screen: RawScreen::default(), ..RawDevice::default() };
    let check = check_android(encoded, Some(&fold));
    assert_eq!(check.graphics, Graphics::Hardware);
    let gpu = check.gpu.unwrap();
    assert_eq!((gpu.name.as_str(), gpu.vendor_id, gpu.api.as_str()), ("Mali-G710", 0x13b5, "1.4"));
    // No name from the driver: the declared Vulkan alone, as before.
    assert!(check_android(encoded, Some(&RawDevice::default())).gpu.is_none());
    assert!(check_android(encoded, None).gpu.is_none());
    // The name never makes an old Vulkan acceptable.
    assert_eq!(check_android((1 << 22) | (1 << 12), Some(&fold)).graphics, Graphics::Blocked);
}

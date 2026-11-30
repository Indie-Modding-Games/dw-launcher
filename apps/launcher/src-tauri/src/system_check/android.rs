use super::constants::{PHONE_GPU_KIND, REQUIRED_VULKAN};
use super::{Gpu, Graphics, GraphicsCheck, ProbeResult};
use crate::graphics_preset::{gpu_family, gpu_model, vendor_id, RawDevice};

// Android's `android.hardware.vulkan.version` feature encodes `major << 22 | minor << 12 | patch`; 0 declares none.
pub fn vulkan_parts(encoded: u32) -> (u32, u32) {
    (encoded >> 22, (encoded >> 12) & 0x3ff)
}

// The launcher's early, data-only answer: the game's own start still probes the real device.
pub fn check_declared_vulkan(encoded: u32) -> GraphicsCheck {
    let (major, minor) = vulkan_parts(encoded);
    let (result, graphics, detail) = match (encoded == 0, (major, minor) < REQUIRED_VULKAN) {
        (true, _) => (ProbeResult::NoVulkan, Graphics::Blocked, String::from("no Vulkan")),
        (false, true) => (ProbeResult::Unsuitable, Graphics::Blocked, format!("Vulkan {major}.{minor}")),
        (false, false) => (ProbeResult::Ok, Graphics::Hardware, format!("Vulkan {major}.{minor}")),
    };
    GraphicsCheck { graphics, reason: (result != ProbeResult::Ok).then_some(result), detail, ..GraphicsCheck::unknown() }
}

// The GPU's name and maker are only for the page's Graphics row: the decision stays the declared Vulkan's.
pub fn check_android(encoded: u32, device: Option<&RawDevice>) -> GraphicsCheck {
    let mut check = check_declared_vulkan(encoded);
    let Some(device) = device.filter(|d| !d.renderer.trim().is_empty()) else {
        return check;
    };
    let (major, minor) = vulkan_parts(encoded);
    let family = gpu_family(&device.renderer, &device.vendor);
    check.gpu = Some(Gpu {
        name: gpu_model(&device.renderer),
        vendor_id: vendor_id(family),
        kind: PHONE_GPU_KIND.into(),
        api: if encoded == 0 { String::new() } else { format!("{major}.{minor}") },
        driver: String::new(),
    });
    check
}

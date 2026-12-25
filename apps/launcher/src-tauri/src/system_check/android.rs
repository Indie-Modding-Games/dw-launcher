use std::path::Path;

use super::constants::{DECLARED_VULKAN_FLOOR, PHONE_GPU_KIND};
use super::graphics::{ask, judge, log_check, Answers};
use super::{Gpu, GraphicsCheck, Probe, ProbeResult};
use crate::diagnosis::{self, ANDROID};
use crate::graphics_preset::{gpu_family, gpu_model, vendor_id, RawDevice};
use crate::store::Game;

// Android's `android.hardware.vulkan.version` feature encodes `major << 22 | minor << 12 | patch`; 0 declares none.
pub fn vulkan_parts(encoded: u32) -> (u32, u32) {
    (encoded >> 22, (encoded >> 12) & 0x3ff)
}

/// A phone's check: the engine's own answer about this GPU, asked through the probe that travels with the game.
/// None when there is no probe or it does not answer.
pub fn check_phone(probe: &Path, game: &Game, compatibility: bool, device: Option<&RawDevice>) -> Option<GraphicsCheck> {
    if !probe.is_file() {
        return None;
    }
    let answers = ask(probe, game, compatibility);
    answers.system.as_ref()?;
    Some(phone_check(&answers, device))
}

/// Without the engine's answer, what the phone declares. It only refuses a Vulkan older than any the game takes, and
/// says nothing about the features, which the game checks when it starts.
pub fn check_declared_vulkan(encoded: u32, device: Option<&RawDevice>) -> GraphicsCheck {
    let (major, minor) = vulkan_parts(encoded);
    let device = device.filter(|d| !d.renderer.trim().is_empty());
    let api = if encoded == 0 { String::new() } else { format!("{major}.{minor}") };
    let gpu = device.map(|d| Gpu {
        name: gpu_model(&d.renderer),
        vendor_id: vendor_id(gpu_family(&d.renderer, &d.vendor)),
        kind: PHONE_GPU_KIND.into(),
        api: api.clone(),
        driver: d.gl_version.trim().into(),
    });
    let (result, detail, reasons) = match (encoded == 0, (major, minor) < DECLARED_VULKAN_FLOOR) {
        (true, _) => (ProbeResult::NoVulkan, "no Vulkan".into(), vec![diagnosis::phone_without_vulkan()]),
        (false, true) => (ProbeResult::Unsuitable, format!("Vulkan {api}"), vec![diagnosis::phone_vulkan_too_old(gpu.as_ref(), &api)]),
        (false, false) => (ProbeResult::Ok, format!("Vulkan {api}"), Vec::new()),
    };
    let found = (!reasons.is_empty()).then(|| diagnosis::Diagnosis { version: 1, os: ANDROID.into(), reasons, ..Default::default() });
    let system = Probe { result, detail, devices: u32::from(gpu.is_some()), gpu, compatible: false, diagnosis: found };
    phone_check(&Answers { system: Some(system), ..Default::default() }, device)
}

// The model and the OpenGL driver's text name the exact driver, which Vulkan's own version number does not on every GPU.
fn phone_check(answers: &Answers, device: Option<&RawDevice>) -> GraphicsCheck {
    let mut check = judge(answers, ANDROID);
    if let Some(device) = device.filter(|_| !check.advice.is_empty()) {
        check.report = format!("device: {} ({}), {} {}\n{}", device.model, device.hardware, device.renderer, device.gl_version, check.report);
    }
    log_check(&check);
    check
}

use std::time::Duration;

pub const INSTALL_BYTES: u64 = 3 * 1024 * 1024 * 1024;
pub const PLAY_BYTES: u64 = 200 * 1024 * 1024;
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(20);
pub const PROBE_FLAG: &str = "--check-system";
pub const SOFTWARE_DRIVER: &str = "lib/lavapipe";
pub const FREE_BYTES_ENV: &str = "DWE_LAUNCHER_FREE_BYTES";
pub const NVIDIA_PAGE: &str = "nvidia";
pub const AMD_PAGE: &str = "amd";
pub const INTEL_PAGE: &str = "intel";
pub const WINDOWS_UPDATE_PAGE: &str = "windows-update";
pub const WINDOWS_GRAPHICS_PAGE: &str = "windows-graphics";
pub const WINDOWS_UPDATE: &str = "ms-settings:windowsupdate";
pub const WINDOWS_GRAPHICS: &str = "ms-settings:display-advancedgraphics";
// The oldest Vulkan the game takes (its compatible mode).
pub(super) const DECLARED_VULKAN_FLOOR: (u32, u32) = (1, 2);

pub(super) const SOFTWARE_MANIFESTS: [&str; 2] = ["lvp_icd.json", "lvp_icd.x86_64.json"];
pub(super) const PROBE_HEADER: &str = "dwe-check-system 1";
pub(super) const NO_LOADER_DETAIL: &str = "the Vulkan loader is missing";
pub(super) const COMPATIBLE_FLOOR: &str = "1.2";
pub(super) const SOFTWARE_KIND: &str = "software";
pub(super) const PHONE_GPU_KIND: &str = "integrated";
pub(super) const VULKAN14: (u32, u32) = (1, 4);

pub(super) const NVIDIA_VENDOR_ID: u32 = 0x10de;
pub(super) const AMD_VENDOR_IDS: [u32; 2] = [0x1002, 0x1022];
pub(super) const INTEL_VENDOR_ID: u32 = 0x8086;
pub(super) const NVIDIA_DRIVERS: &str = "https://www.nvidia.com/Download/index.aspx";
pub(super) const AMD_DRIVERS: &str = "https://www.amd.com/en/support/download/drivers.html";
pub(super) const INTEL_DRIVERS: &str = "https://www.intel.com/content/www/us/en/support/detect.html";

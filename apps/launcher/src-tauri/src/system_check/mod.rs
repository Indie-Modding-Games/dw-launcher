mod android;
mod constants;
mod drivers;
mod graphics;
mod probe;
mod software;
mod space;
mod types;

pub use android::{check_android, check_declared_vulkan, vulkan_parts};
pub use constants::{AMD_PAGE, INTEL_PAGE, NVIDIA_PAGE, WINDOWS_GRAPHICS_PAGE, WINDOWS_UPDATE_PAGE, FREE_BYTES_ENV, INSTALL_BYTES, PLAY_BYTES, PROBE_FLAG, PROBE_TIMEOUT, REQUIRED_VULKAN, SOFTWARE_DRIVER, WINDOWS_GRAPHICS, WINDOWS_UPDATE};
pub use drivers::{driver_page, vendor};
pub use graphics::{check_graphics, decide};
pub use probe::{data_dirs_without, outside_appimage, parse, run_probe};
pub use software::{software_env, software_env_for, software_manifest};
pub use space::{enough, free_bytes, space};
pub use types::{Gpu, Graphics, GraphicsCheck, Probe, ProbeResult, Space, Vendor};

#[cfg(test)]
mod tests;

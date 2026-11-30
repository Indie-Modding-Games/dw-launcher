export const EXIT_REASON = Object.freeze({
  GRAPHICS_START: "graphics-start",
  DEVICE_LOST: "device-lost",
  WINDOWS_HANG: "windows-hang",
});

export const LOST_REASONS = new Set([EXIT_REASON.DEVICE_LOST, EXIT_REASON.WINDOWS_HANG]);

export const PATH_SEPARATOR = " › ";

export const REQUIREMENTS_PATH = ["nav.settings", "st.general", "req.title"];

export const LAUNCH_PATH = ["nav.settings", "st.advanced", "s.launchTitle"];

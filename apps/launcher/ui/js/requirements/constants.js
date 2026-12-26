export const GRAPHICS = Object.freeze({
  HARDWARE: "hardware",
  COMPATIBLE: "compatible",
  SOFTWARE: "software",
  FALLBACK: "fallback",
  BLOCKED: "blocked",
  UNKNOWN: "unknown",
});

export const COMPAT_PILL_KINDS = new Set([GRAPHICS.FALLBACK, GRAPHICS.SOFTWARE, GRAPHICS.COMPATIBLE]);

export const DRIVER_HELP_KINDS = new Set([GRAPHICS.FALLBACK, GRAPHICS.SOFTWARE, GRAPHICS.BLOCKED, GRAPHICS.COMPATIBLE]);

export const OS = Object.freeze({ LINUX: "linux", WINDOWS: "windows", ANDROID: "android" });

export const MAKERS = Object.freeze({ nvidia: "NVIDIA", amd: "AMD", intel: "Intel" });

export const DRIVER_PAGE_MAKERS_ON = Object.freeze({ [OS.LINUX]: ["nvidia"], [OS.ANDROID]: [] });

export const WINDOWS_UPDATE_PAGE = "windows-update";

export const MAKER_KEYS = Object.freeze({ mali: "makerMali", adreno: "makerAdreno", other: "makerOther", unknown: "makerUnknown" });

export const UNKNOWN_MAKER_KEY = MAKER_KEYS.unknown;

export const UNKNOWN_VALUE = "?";

export const STEP_MODES = Object.freeze({ vulkan13: "req.stepVulkan13", compatible: "req.stepCompatible", software: "req.stepSoftware" });

export const FIRST_GRAPHICS_STEP = "card";

export const GRAPHICS_SWITCH = Object.freeze({ COMPATIBILITY: "compatibility", LOW_PERFORMANCE: "low-performance" });

export const OVERLAYS = [
  ["VK_LAYER_OBS_HOOK", "OBS"], ["VK_LAYER_OW_", "Overwolf"], ["VK_LAYER_RTSS", "RivaTuner"],
  ["VK_LAYER_bandicam", "Bandicam"], ["VK_LAYER_reshade", "ReShade"], ["VK_LAYER_MANGOHUD", "MangoHud"],
  ["VK_LAYER_EOS", "Epic Games"], ["VK_LAYER_VALVE_steam_overlay", "Steam"], ["VK_LAYER_AMD_switchable", "AMD switchable graphics"],
  ["VK_LAYER_GAMEPP", "GamePP"], ["VK_LAYER_TENCENT", "WeGame"],
];

export const LAYER_SEPARATOR = ", ";

// On a phone without a GPU that can play there is no "until then": the steps say what is left.
export const MEANWHILE_NOTHING = "nothing";

export const FIX_SENTENCE = new Set(["vulkan-too-old", "missing-features", "gpu-unsuitable"]);

export const CARD_FALLBACK_KEYS = ["gpu", "adapter", "dedicated"];

export const GPU_TIP_KEY_PREFIX = "dwe.gpuTip.";

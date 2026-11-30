import { GRAPHICS_MODE } from "../../contract/graphics-modes.js";

export const MODE_LABELS = Object.freeze({
  [GRAPHICS_MODE.AUTO]: "phone.gfxAuto",
  [GRAPHICS_MODE.HIGH]: "phone.gfxHigh",
  [GRAPHICS_MODE.BALANCED]: "phone.gfxBalanced",
  [GRAPHICS_MODE.LIGHT]: "phone.gfxLight",
});

export const PRESET_DESCRIPTIONS = Object.freeze({
  [GRAPHICS_MODE.HIGH]: "phone.gfxDescHigh",
  [GRAPHICS_MODE.BALANCED]: "phone.gfxDescBalanced",
  [GRAPHICS_MODE.LIGHT]: "phone.gfxDescLight",
});

export const SCREEN_KEYS = Object.freeze({ inner: "screenInner", outer: "screenOuter", phone: "screenPhone", tablet: "screenTablet" });

export const DEFAULT_SCREEN_KEY = SCREEN_KEYS.phone;

export const REASON_NOTES = Object.freeze({
  "verified-gpu-big-screen": ["phone.gfxBigScreen"],
  "untested-gpu-big-screen": ["phone.gfxBigScreen"],
  "unknown-gpu": ["phone.gfxUnknownGpu"],
});

import { CAPABILITY } from "../../contract/capabilities.js";
import { byCapability } from "../../platform/platform.js";

export const DISC_IMAGES = ".cue + .bin, .iso";

export const UNSUPPORTED_LISTED = 6;

export const DROP_TITLE = byCapability(CAPABILITY.DRAG_DROP_DISC, { on: "dropTitle", off: "dropTitleTouch" });

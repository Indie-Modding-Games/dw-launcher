import { readFlag, writeFlag } from "../storage.js";
import { GPU_TIP_KEY_PREFIX } from "./constants.js";
import { dismissCompat } from "./check.js";

const tipKey = (graphics) => `${GPU_TIP_KEY_PREFIX}${graphics?.gpu?.name ?? ""}`;

export const tipSeen = (graphics) => readFlag(tipKey(graphics));

export function hideTip(graphics) {
  writeFlag(tipKey(graphics), true);
  dismissCompat();
}

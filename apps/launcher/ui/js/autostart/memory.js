import { $ } from "../dom.js";
import { writeFlag } from "../storage.js";

export const rememberAutoStart = (on) => writeFlag($("autostart").dataset.storageKey, on);

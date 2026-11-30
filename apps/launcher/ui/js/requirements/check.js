import { api } from "../api.js";
import { FAILURE } from "../contract/failure-codes.js";
import { onCode, showFailure } from "../messages/failures.js";
import { redraw } from "../redraw.js";
import { state } from "../state/state.js";
import { settingCall } from "../status/refresh.js";
import { GRAPHICS, GRAPHICS_SWITCH } from "./constants.js";

export async function checkRequirements(again = false) {
  if (state.checkingSystem) return;
  state.checkingSystem = true;
  redraw();
  try {
    state.requirements = await api.checkSystem(again);
    if (again) state.compatSeen = false;
  } catch (failure) {
    showFailure(failure);
  } finally {
    state.checkingSystem = false;
    redraw();
  }
}

export const onNoSpace = onCode(FAILURE.NO_SPACE, () => checkRequirements(true));

// The drivers pass the Vulkan 1.3 check only with --compatible, and nothing has put the game on the card that way yet.
export const compatRescues = (graphics, s) =>
  Boolean(graphics?.compat_rescues && !s?.compatibility_mode && graphics?.graphics !== GRAPHICS.COMPATIBLE);

export async function setCompatibility(on) {
  await settingCall(() => api.setGraphicsSwitch(GRAPHICS_SWITCH.COMPATIBILITY, on));
  await checkRequirements(true);
}

export async function enableCompatibility() {
  if (state.checkingSystem) return;
  state.compatSeen = true;
  await setCompatibility(true);
}

export function dismissCompat() {
  state.compatSeen = true;
  redraw();
}

export function showCompatAgain() {
  state.compatSeen = false;
  redraw();
}

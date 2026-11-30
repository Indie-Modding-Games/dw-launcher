import { api } from "../api.js";
import { showFailure } from "../messages/failures.js";
import { isAndroid } from "../platform/platform.js";
import { state } from "../state/state.js";
import { refresh } from "../status/refresh.js";
import { PACKS_TASKS } from "../tasks/constants.js";
import { ENTERED } from "./constants.js";
import { rememberAutoStart } from "./memory.js";
import { hideAutoStart, wasCancelled } from "./overlay.js";

export async function runAutoStart() {
  const on = isAndroid() && state.status?.auto_start === true;
  rememberAutoStart(on);
  if (!on) {
    hideAutoStart();
    return;
  }
  let entered = false;
  try {
    entered = (await api.autoStart()) === ENTERED && !wasCancelled();
  } catch (failure) {
    showFailure(failure);
  } finally {
    if (!entered) hideAutoStart();
    if (PACKS_TASKS.has(state.task?.task)) state.task = null;
    await refresh();
  }
}

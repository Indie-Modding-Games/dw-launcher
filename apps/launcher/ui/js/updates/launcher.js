import { api } from "../api.js";
import { TASK } from "../contract/events.js";
import { showFailure } from "../messages/failures.js";
import { redraw } from "../redraw.js";
import { state } from "../state/state.js";
import { refresh } from "../status/refresh.js";

export async function installLauncher(restart) {
  if (state.launcherInstalling) return;
  state.launcherInstalling = true;
  state.launcherLater = false;
  redraw();
  try {
    await api.installLauncherUpdate();
    if (restart) await api.restartLauncher();
  } catch (failure) {
    if (restart) showFailure(failure);
  } finally {
    state.launcherInstalling = false;
    if (state.task?.task === TASK.LAUNCHER) state.task = null;
    await refresh();
  }
}

export async function restartLauncher() {
  try {
    await api.restartLauncher();
  } catch (failure) {
    showFailure(failure);
  }
}

export function launcherLater() {
  state.launcherLater = true;
  redraw();
}

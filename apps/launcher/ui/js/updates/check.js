import { api } from "../api.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { syncExtras } from "../extras/sync.js";
import { can } from "../platform/platform.js";
import * as slots from "../slots.js";
import { slotContext } from "../state/selectors.js";
import { state } from "../state/state.js";
import { refresh } from "../status/refresh.js";
import { runTask } from "../tasks/run-task.js";
import { UPDATE_PLAN } from "./constants.js";
import { installLauncher } from "./launcher.js";

export const updateGame = () => runTask(() => api.updateGame());

async function applyUpdates() {
  const update = state.update;
  if (update.launcher_plan === UPDATE_PLAN.INSTALL) await installLauncher(false);
  if (update.game_plan === UPDATE_PLAN.INSTALL && !state.task) await runTask(() => api.updateGame(), { recheck: false, quiet: true });
}

async function checkReleases(apply, record) {
  state.checking = true;
  slots.render("settings", slotContext());
  try {
    state.update = await api.checkUpdates(record);
    state.updateFailure = null;
  } catch (failure) {
    state.update = null;
    state.updateFailure = failure;
  } finally {
    state.checking = false;
    await refresh();
  }
  if (apply && state.update) await applyUpdates();
}

export async function checkUpdates({ apply = true, record = true, asked = false } = {}) {
  if (state.checking) return;
  if (can(CAPABILITY.GAME_PACKAGE_UPDATE)) await checkReleases(apply, record);
  await syncExtras({ asked });
}

export const waitingForGame = (update) => update?.launcher_plan === UPDATE_PLAN.WAIT || update?.game_plan === UPDATE_PLAN.WAIT;

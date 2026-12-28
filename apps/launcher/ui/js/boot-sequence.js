import { reloadAddons } from "./addons.js";
import { runAutoStart } from "./autostart/run.js";
import { showLastSession } from "./crash/crash-notice.js";
import { showFailure } from "./messages/failures.js";
import { checkPacks } from "./packs/packs.js";
import { checkRequirements } from "./requirements/check.js";
import { state } from "./state/state.js";
import { refresh } from "./status/refresh.js";
import { convertLooseContent } from "./tasks/convert.js";
import { checkUpdates } from "./updates/check.js";

export async function boot() {
  await refresh();
  showLastSession().catch(showFailure);
  checkRequirements();
  const autoStarting = runAutoStart();
  await reloadAddons().catch(showFailure);
  await convertLooseContent();
  await autoStarting;
  if (state.status.check_updates) {
    checkUpdates();
    checkPacks();
  }
}

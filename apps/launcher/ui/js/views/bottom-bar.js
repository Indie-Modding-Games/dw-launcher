import { addonsView } from "../addons.js";
import { $ } from "../dom.js";
import { state } from "../state/state.js";
import { UPDATE_PLAN } from "../updates/constants.js";

export function renderAddonsPill() {
  const count = addonsView().addons.length;
  $("addonsCount").textContent = count ? String(count) : "";
  $("addonsCount").hidden = !count;
}

export function renderNewsPill() {
  const update = state.update;
  $("newsVersion").textContent = update?.game_version ?? "";
  $("newsDot").hidden = !(update?.game_update || (update?.launcher_update && update.launcher_plan === UPDATE_PLAN.OFFER));
}

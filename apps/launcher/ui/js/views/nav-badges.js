import { addonsView } from "../addons.js";
import { t } from "../i18n.js";
import { state } from "../state/state.js";
import { UPDATE_PLAN } from "../updates/constants.js";
import { versionText } from "../updates/version-text.js";

export function addonsBadge() {
  const count = addonsView().addons.length;
  return count ? { count: String(count) } : null;
}

export function newsBadge() {
  const update = state.update;
  if (update?.game_update) return { news: t("pill.update", { version: versionText(update.game_version) }) };
  if (update?.launcher_update && update.launcher_plan === UPDATE_PLAN.OFFER) return { news: t("newsLauncher", { version: update.launcher_update }) };
  return null;
}

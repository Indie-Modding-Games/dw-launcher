import { api } from "../api.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { announce } from "../dom.js";
import { t } from "../i18n.js";
import { showFailure } from "../messages/failures.js";
import { byCapability } from "../platform/platform.js";
import { settingCall } from "../status/refresh.js";

const openFolder = () => settingCall(() => api.openLogs().then(api.status));

async function share() {
  try {
    await api.shareLogs(t("cfg.logsShare"));
    announce(t("android.logsReady"));
  } catch (failure) {
    showFailure(failure);
  }
}

export const LOGS = byCapability(CAPABILITY.OPEN_LOGS_FOLDER, {
  on: { menuLabel: "cfg.logs", settingsBody: "s.logsBody", settingsButton: "s.logsOpen", open: openFolder },
  off: { menuLabel: "cfg.logsShare", settingsBody: "android.logsBody", settingsButton: "cfg.logsShare", open: share },
});

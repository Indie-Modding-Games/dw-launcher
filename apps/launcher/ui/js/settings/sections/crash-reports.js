import { api } from "../../api.js";
import { switchRow } from "../../controls.js";
import { add } from "../../dom.js";
import { t } from "../../i18n.js";
import { state } from "../../state/state.js";
import { settingCall } from "../../status/refresh.js";
import { SETTINGS_TAB } from "../constants.js";

const change = (enabled) => settingCall(() => api.setCrashReports(enabled));

function fill(box) {
  add(box, switchRow("crashReports", t("crash.label"), t("crash.hint"), state.status.crash_reports, change));
}

export const crashReportsSection = {
  id: "crashReports",
  tab: SETTINGS_TAB.GENERAL,
  order: 23,
  title: "crash.title",
  fill,
  shown: () => typeof state.status?.crash_reports === "boolean",
};

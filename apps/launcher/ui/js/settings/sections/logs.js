import { button, row } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { LOGS } from "../../logs/logs.js";
import { SETTINGS_TAB } from "../../settings.js";

function fill(box) {
  const logs = LOGS();
  add(box, el("p", { text: t(logs.settingsBody) }), row(button(t(logs.settingsButton), () => logs.open())));
}

export const logsSection = { id: "logs", tab: SETTINGS_TAB.ADVANCED, order: 1, title: "s.logsTitle", fill };

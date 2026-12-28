import { api } from "../api.js";
import { button, row } from "../controls.js";
import { el } from "../dom.js";
import { t } from "../i18n.js";
import { showMessage } from "../messages/message-dialog.js";
import { settingCall } from "../status/refresh.js";

const line = (key) => el("p", { class: "advice-why", role: "status", text: t(key) });

function question(box) {
  const answer = (enabled) => async () => {
    await settingCall(() => api.setCrashReports(enabled));
    box.lastChild.replaceWith(line(enabled ? "crash.sending" : "crash.declined"));
  };
  return el(
    "div",
    { class: "advice" },
    el("p", { class: "advice-what", text: t("crash.ask") }),
    el("p", { class: "advice-why", text: t("crash.hint") }),
    row(button(t("crash.always"), answer(true), { kind: "primary", id: "crashAlways" }), button(t("crash.never"), answer(false), { id: "crashNever" })),
  );
}

export function crashNotice(crash) {
  if (!crash) return null;
  const box = el("div", { class: "advice crash-notice" }, el("p", { class: "advice-meanwhile", text: t("crash.code", { code: crash.code }) }));
  box.append(crash.asks ? question(box) : line("crash.sending"));
  return box;
}

export async function showLastSession() {
  const crash = await api.lastSession();
  if (crash) showMessage(t("crash.offTitle"), t("crash.offBody"), null, null, null, crashNotice(crash));
}

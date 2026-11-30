import { button, row, statusLine, TONE } from "../../controls.js";
import { add, el } from "../../dom.js";
import { failureText, formatBytes, t } from "../../i18n.js";
import { isAndroid } from "../../platform/platform.js";
import { loadReports, reportDate, shareLatestReport } from "../../reports/reports.js";
import { SETTINGS_TAB } from "../../settings.js";
import { gameRunning } from "../../state/selectors.js";
import { state } from "../../state/state.js";

function latestLine(reports) {
  const latest = reports[0];
  if (!latest) return statusLine(TONE.MUTED, t("reports.empty"));
  return el(
    "p",
    { class: `status-line ${TONE.ACCENT}`, role: "status" },
    el("span", { text: t("reports.count", { count: reports.length }) }),
    el("br"),
    el("span", { text: t("reports.newest", { date: reportDate(latest), size: formatBytes(latest.bytes) }) }),
  );
}

const shareButton = (reports) =>
  button(t(state.reportSharing ? "reports.sharing" : "reports.share"), shareLatestReport, {
    kind: "primary",
    id: "shareReport",
    disabled: !reports[0] || state.reportSharing || gameRunning(),
  });

function fill(box) {
  const reports = state.reports;
  if (reports === null) {
    loadReports();
    add(box, el("p", { class: "muted", role: "status", text: t("reports.loading") }));
    return;
  }
  const failure = state.reportFailure;
  add(
    box,
    el("p", { text: t("reports.lead") }),
    latestLine(reports),
    failure ? statusLine(TONE.WARNING, `${t("reports.failed")} ${failureText(failure)}`, "alert") : null,
    el("p", { class: "muted small", text: t("reports.contains") }),
    row(shareButton(reports)),
  );
}

export const bugReportsSection = { id: "bugReports", tab: SETTINGS_TAB.GENERAL, order: 22, title: "reports.title", fill, available: isAndroid };

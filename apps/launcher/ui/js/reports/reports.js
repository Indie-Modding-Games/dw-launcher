import { api } from "../api.js";
import { announce } from "../dom.js";
import { formatDateTime, t } from "../i18n.js";
import { redraw } from "../redraw.js";
import { state } from "../state/state.js";

const REPORT_DATE = /^(\d{4})-(\d{2})-(\d{2}) (\d{2}):(\d{2})/;

export async function loadReports() {
  if (state.reportsLoading) return;
  state.reportsLoading = true;
  try {
    state.reports = await api.listReports();
  } catch (failure) {
    state.reports = [];
    state.reportFailure = failure;
  } finally {
    state.reportsLoading = false;
    redraw();
  }
}

export async function shareLatestReport() {
  if (state.reportSharing) return;
  state.reportSharing = true;
  state.reportFailure = null;
  redraw();
  try {
    await api.shareReport(null, t("reports.share"));
    announce(t("reports.ready"));
  } catch (failure) {
    state.reportFailure = failure;
  } finally {
    state.reportSharing = false;
    await loadReports();
  }
}

export function forgetReports() {
  state.reports = null;
  state.reportFailure = null;
}

export function reportDate(report) {
  const m = REPORT_DATE.exec(report.created);
  if (!m) return report.name;
  const [year, month, day, hour, minute] = m.slice(1).map(Number);
  return formatDateTime(new Date(year, month - 1, day, hour, minute));
}

import { $, el } from "../../dom.js";
import { formatBytes, t } from "../../i18n.js";
import { padConnected } from "../../input/index.js";
import { isTransfer, progressValue, transferPercent, visiblePercent } from "../../progress.js";
import { COMPAT_PILL_KINDS, GRAPHICS } from "../../requirements/constants.js";
import { showCompatAgain } from "../../requirements/check.js";
import { state } from "../../state/state.js";
import { taskText } from "../../tasks/task-text.js";
import { CHANNEL_LABELS } from "../../updates/constants.js";
import { isPreview, versionText } from "../../updates/version-text.js";
import { VIEW } from "../constants.js";
import { selectView } from "../navigation.js";

const statusPill = (kind, ...children) => el("li", { class: `status-pill ${kind}` }, ...children);
const dot = (kind = null) => el("span", { class: kind ? `dot ${kind}` : "dot" });
const text = (value) => el("span", { text: value });
const stageKey = (s) => (isPreview(s.game.version) ? "pill.preview" : CHANNEL_LABELS[s.update_channel]);
const stageTag = (s) => el("span", { class: "pill-tag", text: t(stageKey(s)) });
const pillButton = (onclick, ...children) => el("button", { type: "button", class: "pill-button", onclick }, ...children);

function versionPill(s) {
  if (!s.game) return statusPill("is-version", dot("is-off"), text(t("pill.notInstalled")));
  return statusPill("is-version", dot(), text(t("pill.version", { version: versionText(s.game.version) })), stageTag(s));
}

const runningPill = (s) => (s.game_running ? statusPill("is-running", dot("is-live"), text(t("pill.running"))) : null);

const padPill = () => (padConnected() ? statusPill("is-pad", dot("is-live"), text(t("pad.connected"))) : null);

function compatPill() {
  const graphics = state.requirements?.graphics?.graphics;
  if (!COMPAT_PILL_KINDS.has(graphics)) return null;
  const label = t(graphics === GRAPHICS.COMPATIBLE ? "pill.compatCard" : "pill.compat");
  return statusPill("is-compat", pillButton(showCompatAgain, dot("is-warn"), text(label)));
}

function progressBar(task, label) {
  const known = typeof task.percent === "number" || isTransfer(task);
  const bar = el(
    "span",
    { class: `pill-progress${known ? "" : " is-indeterminate"}`, role: "progressbar", "aria-label": label, "aria-valuemin": "0", "aria-valuemax": "100" },
    el("span", { class: "pill-progress-fill" }),
  );
  if (!known) return bar;
  const percent = typeof task.percent === "number" ? task.percent : transferPercent(task);
  bar.setAttribute("aria-valuenow", progressValue(percent));
  bar.firstChild.style.setProperty("width", `${visiblePercent(percent)}%`);
  return bar;
}

const taskPill = (task) => statusPill("is-task", el("span", { class: "pill-text", text: taskText(task) }), progressBar(task, taskText(task)));

function extrasPill({ done, total }) {
  const label = t("pill.extras", { done: formatBytes(done), total: formatBytes(total) });
  return statusPill("is-task is-extras", el("span", { class: "pill-text", text: label }), progressBar({ percent: transferPercent({ done, total }) }, label));
}

const updatePill = () =>
  statusPill("is-update", pillButton(() => selectView(VIEW.NEWS), dot("is-new"), text(t("pill.update", { version: versionText(state.update.game_version) }))));

function workPill(s) {
  if (state.task) return taskPill(state.task);
  if (state.extras) return extrasPill(state.extras);
  return state.update?.game_update && s.game ? updatePill() : null;
}

const launcherPill = (s) =>
  s.launcher_ready && state.launcherLater ? statusPill("is-launcher", dot("is-new"), text(t("pill.launcherReady", { version: s.launcher_ready }))) : null;

const PILLS = [versionPill, runningPill, padPill, compatPill, workPill, launcherPill];

export function renderPills() {
  const s = state.status;
  if (!s) return;
  $("statusPills").replaceChildren(...PILLS.map((pill) => pill(s)).filter(Boolean));
}

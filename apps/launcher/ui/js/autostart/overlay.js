import { api } from "../api.js";
import { emblem } from "../art.js";
import { AUTOSTART_STEP } from "../contract/events.js";
import { $, el } from "../dom.js";
import { formatBytes, t } from "../i18n.js";
import { isTransfer, progressValue, transferPercent, visiblePercent } from "../progress.js";
import { ART_SIZE, INDETERMINATE, STATUS, STEP_LABEL, STEPS } from "./constants.js";

let step = null;
let cancelling = false;
let sawHidden = false;

const stopBackend = () => api.autoStartCancel().catch(() => {});

function cancel() {
  if (!step) {
    stopBackend();
    hideAutoStart();
    return;
  }
  if (cancelling) return;
  cancelling = true;
  $("autostartCancel").disabled = true;
  stopBackend();
}

export const wasCancelled = () => cancelling;

export function hideAutoStart() {
  step = null;
  $("autostart").hidden = true;
}

function onVisibility() {
  if (document.visibilityState === "hidden") sawHidden = true;
  else if (sawHidden) {
    sawHidden = false;
    if (step === AUTOSTART_STEP.ENTER) hideAutoStart();
  }
}

export function initAutoStart() {
  $("autostartCancel").addEventListener("click", cancel);
  $("autostart").addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      cancel();
    }
  });
  document.addEventListener("visibilitychange", onVisibility);
}

const stepClass = (index, at) => (index < at ? "is-done" : index === at ? "is-now" : "");

function drawSteps() {
  const at = STEPS.indexOf(step);
  $("autostartSteps").replaceChildren(
    ...STEPS.map((id, index) => el("li", { class: stepClass(index, at), "aria-current": index === at ? "step" : null, text: t(STEP_LABEL[id]) })),
  );
}

function openOverlay() {
  cancelling = false;
  $("autostartArt").innerHTML = emblem("base", ART_SIZE);
  $("autostartTitle").textContent = t("phone.autoTitle");
  $("autostartCancel").textContent = t("phone.autoCancel");
  $("autostartCancel").disabled = false;
  $("autostartFoot").textContent = t("phone.autoFooter");
  $("autostart").hidden = false;
  $("autostartCancel").focus();
}

export function showAutoStep(next) {
  const first = step === null;
  step = next;
  if (first) openOverlay();
  const bar = $("autostartBar");
  bar.classList.add(INDETERMINATE);
  bar.removeAttribute("aria-valuenow");
  $("autostartFill").style.removeProperty("width");
  $("autostartStatus").textContent = t(STATUS[next]);
  drawSteps();
}

export function showAutoTask(task) {
  if (step !== AUTOSTART_STEP.DOWNLOAD || !isTransfer(task)) return;
  const percent = visiblePercent(transferPercent(task));
  const bar = $("autostartBar");
  bar.classList.remove(INDETERMINATE);
  bar.setAttribute("aria-valuenow", progressValue(percent));
  $("autostartFill").style.width = `${percent}%`;
  $("autostartStatus").textContent = `${t(STATUS[AUTOSTART_STEP.DOWNLOAD])} ${Math.round(percent)} % · ${formatBytes(task.done ?? 0)} / ${formatBytes(task.total)}`;
}

import { api } from "../../api.js";
import { $ } from "../../dom.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { STOPPABLE_TASKS } from "../../tasks/constants.js";
import { mainAction } from "./main-action.js";
import { renderPills } from "./pills.js";

function renderSecondary(action) {
  const secondary = $("secondaryAction");
  secondary.hidden = !action;
  if (!action) return;
  secondary.textContent = action.label;
  secondary.onclick = action.run;
}

export function renderActionBar() {
  const action = mainAction();
  const button = $("mainAction");
  button.textContent = action.label;
  button.disabled = Boolean(action.disabled);
  button.classList.toggle("is-update", Boolean(action.update));
  button.classList.toggle("is-busy", isBusy());
  button.onclick = action.run ?? null;
  renderSecondary(action.secondary);
  $("stopButton").hidden = !STOPPABLE_TASKS.has(state.task?.task);
  renderPills();
}

export function wireActionBar() {
  $("stopButton").addEventListener("click", () => api.cancel());
}

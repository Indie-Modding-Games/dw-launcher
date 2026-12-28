import { api, listen } from "./api.js";
import { hideAutoStart, showAutoStep, showAutoTask } from "./autostart/overlay.js";
import { EVENT } from "./contract/events.js";
import { crashNotice } from "./crash/crash-notice.js";
import { forgetExpansions } from "./expansions/expansions-view.js";
import { extrasWaitForGame, onExtras, syncExtras } from "./extras/sync.js";
import { exitText } from "./game-exit/exit-text.js";
import { showMessage } from "./messages/message-dialog.js";
import { forgetReports } from "./reports/reports.js";
import { adviceBlock } from "./requirements/advice.js";
import { forgetSpecies } from "./species/species-view.js";
import { state } from "./state/state.js";
import { refresh } from "./status/refresh.js";
import { checkUpdates, waitingForGame } from "./updates/check.js";
import { renderActionBar } from "./views/home/action-bar.js";
import { renderViews } from "./views/navigation.js";

async function onTask(payload) {
  const changed = state.task?.task !== payload.task;
  state.task = payload;
  showAutoTask(payload);
  renderActionBar();
  if (changed) {
    state.status = await api.status();
    renderViews();
  }
}

function showExitFailure(exit) {
  const [title, body] = exitText(exit);
  const advice = adviceBlock(exit, { details: false });
  showMessage(title, body, advice ? exit.report : exit.log.join("\n"), advice, advice ? exit.report : null, crashNotice(exit.crash));
}

async function onGameExited(exit) {
  hideAutoStart();
  forgetReports();
  forgetSpecies();
  forgetExpansions();
  await refresh();
  if (waitingForGame(state.update)) checkUpdates();
  else if (extrasWaitForGame()) syncExtras({ asked: true });
  if (exit.failed) showExitFailure(exit);
}

export async function listenToBackend() {
  await listen(EVENT.TASK, onTask);
  await listen(EVENT.AUTOSTART, (event) => showAutoStep(event.step));
  await listen(EVENT.EXTRAS, onExtras);
  await listen(EVENT.GAME_EXITED, onGameExited);
}

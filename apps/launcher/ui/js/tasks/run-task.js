import { FAILURE } from "../contract/failure-codes.js";
import { announce, toast } from "../dom.js";
import { failureText, t } from "../i18n.js";
import { handleFailure, ignore, onCode, otherwise, showFailure } from "../messages/failures.js";
import { redraw } from "../redraw.js";
import { checkRequirements, onNoSpace } from "../requirements/check.js";
import { state } from "../state/state.js";
import { refresh } from "../status/refresh.js";
import { checkUpdates } from "../updates/check.js";
import { starting } from "./constants.js";

const quietFailure = (failure) =>
  toast({ title: t("autoGameFailedTitle"), text: t("autoGameFailedBody", { reason: failureText(failure) }), kind: "warning" });

const TASK_FAILURES = [
  onCode(FAILURE.DISC_MOVED, (failure) => {
    state.discMoved = failure.detail ?? "";
  }),
  onNoSpace,
  onCode(FAILURE.CANCELLED, ignore),
  { when: (_, quiet) => quiet, run: quietFailure },
  otherwise(showFailure),
];

function checkAfterTask(recheck) {
  if (recheck && state.status.check_updates) checkUpdates();
  else if (!recheck) checkUpdates({ apply: false, record: false });
}

export async function runTask(work, { recheck = true, quiet = false } = {}) {
  if (state.task) return;
  state.task = starting();
  state.discMoved = null;
  redraw();
  try {
    state.status = await work();
    state.update = null;
    announce(t("readyTitle"));
    checkAfterTask(recheck);
  } catch (failure) {
    handleFailure(TASK_FAILURES, failure, quiet);
  } finally {
    state.task = null;
    await refresh();
    checkRequirements();
  }
}

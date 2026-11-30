import { api } from "../api.js";
import { FAILURE } from "../contract/failure-codes.js";
import { handleFailure, showFailureUnless } from "../messages/failures.js";
import { redraw } from "../redraw.js";
import { state } from "../state/state.js";
import { refresh } from "../status/refresh.js";
import { converting } from "./constants.js";

const CONVERT_FAILURES = showFailureUnless(FAILURE.CANCELLED, FAILURE.BUSY);

export async function convertLooseContent() {
  const s = state.status;
  if (!s?.content_loose || !s.game || s.content_outdated || state.task) return;
  state.task = converting();
  redraw();
  try {
    state.status = await api.convertContent();
  } catch (failure) {
    handleFailure(CONVERT_FAILURES, failure);
  } finally {
    state.task = null;
    await refresh();
  }
}

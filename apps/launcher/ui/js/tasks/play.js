import { api } from "../api.js";
import { handleFailure, otherwise, showFailure } from "../messages/failures.js";
import { onNoSpace } from "../requirements/check.js";
import { refresh } from "../status/refresh.js";

const PLAY_FAILURES = [onNoSpace, otherwise(showFailure)];

export async function play() {
  try {
    await api.play();
    await refresh();
  } catch (failure) {
    handleFailure(PLAY_FAILURES, failure);
  }
}

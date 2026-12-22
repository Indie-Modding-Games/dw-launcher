import { api } from "../api.js";
import { handleFailure, otherwise, showFailure } from "../messages/failures.js";
import { onNoSpace } from "../requirements/check.js";
import { refresh } from "../status/refresh.js";

const PLAY_FAILURES = [onNoSpace, otherwise(showFailure)];

// `game`: the Games page's tile (games.rs); none plays the first game.
export async function play(game = null) {
  try {
    await api.play(game);
    await refresh();
  } catch (failure) {
    handleFailure(PLAY_FAILURES, failure);
  }
}

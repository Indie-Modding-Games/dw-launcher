import { api } from "../api.js";
import { reloadExpansions } from "../expansions/expansions-view.js";
import { reloadSpecies } from "../species/species-view.js";
import { state } from "../state/state.js";
import { renderPills } from "../views/home/pills.js";

let syncing = false;
let waiting = false;

// The team's own content comes by itself: no message, and Play does not wait for it. With automatic
// updates off it comes only when the player asks (`asked`).
export async function syncExtras({ asked = false } = {}) {
  if (syncing) return;
  syncing = true;
  try {
    const done = await api.syncExtras(asked);
    waiting = Boolean(done?.waiting);
    if (done?.installed.length) {
      reloadSpecies();
      reloadExpansions();
    }
  } catch {
    // Tried again at the next check.
  } finally {
    syncing = false;
    onExtras({ total: 0 });
  }
}

export const extrasWaitForGame = () => waiting;

export function onExtras(progress) {
  state.extras = progress.total ? progress : null;
  renderPills();
}

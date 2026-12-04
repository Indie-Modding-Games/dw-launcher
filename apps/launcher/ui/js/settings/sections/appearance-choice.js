import { api } from "../../api.js";
import { look } from "../../appearance/sync.js";
import { $ } from "../../dom.js";
import { settingCall } from "../../status/refresh.js";

export const choiceId = (kind, id) => `appearance-${kind}-${id || "default"}`;

// Shown at once, then saved; the control that changed it keeps the focus through the redraw.
export async function choose(change, focusId = null) {
  const next = { ...look.current(), ...change };
  look.apply(next);
  await settingCall(() => api.setAppearance(next));
  if (focusId) $(focusId)?.focus();
}

export const preview = (change) => look.apply({ ...look.current(), ...change });

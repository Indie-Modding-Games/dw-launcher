import { ARROW_KEYS, INPUT_MODE, OWN_ARROW_KEYS, TYPING_FIELDS } from "./constants.js";
import { setMode } from "./mode.js";
import { move } from "./spatial-nav.js";

export function onKey(event) {
  if (event.isTrusted === false) return;
  const direction = ARROW_KEYS[event.key];
  const typing = event.target.matches?.(TYPING_FIELDS);
  if (direction && !typing) {
    setMode(INPUT_MODE.PAD);
    if (!event.target.closest?.(OWN_ARROW_KEYS) && move(direction)) event.preventDefault();
  } else if (event.key === "Tab") setMode(INPUT_MODE.PAD);
}

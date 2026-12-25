import { INPUT_MODE, TOUCH_POINTERS } from "./constants.js";
import { onPadConnected, onPadDisconnected, padConnected } from "./gamepad.js";
import { drawHints } from "./hints.js";
import { onKey } from "./keyboard.js";
import { inputMode, setListener, setMode } from "./mode.js";
import { initSystemBack } from "./system-back.js";
import { holdForLabel } from "./touch-hold.js";

export { padConnected };

export const renderHints = () => drawHints(inputMode());

export function initInput(onChange) {
  setListener(onChange);
  document.documentElement.dataset.input = inputMode();
  document.addEventListener("pointerdown", (e) => setMode(TOUCH_POINTERS.has(e.pointerType) ? INPUT_MODE.TOUCH : INPUT_MODE.POINTER), true);
  document.addEventListener("keydown", onKey, true);
  window.addEventListener("gamepadconnected", onPadConnected);
  window.addEventListener("gamepaddisconnected", onPadDisconnected);
  renderHints();
  holdForLabel();
  initSystemBack();
}

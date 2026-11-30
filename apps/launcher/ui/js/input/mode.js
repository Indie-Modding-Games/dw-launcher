import { INPUT_MODE } from "./constants.js";
import { drawHints } from "./hints.js";

let mode = INPUT_MODE.POINTER;
let listener = null;

export const inputMode = () => mode;

export function setListener(onChange) {
  listener = onChange;
}

export const notify = () => listener?.();

export function setMode(next) {
  if (mode === next) return;
  mode = next;
  document.documentElement.dataset.input = next;
  drawHints(next);
  notify();
}

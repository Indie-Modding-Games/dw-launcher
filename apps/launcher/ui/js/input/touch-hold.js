import { HOLD_LABEL_MS, TIP_OPEN, TIP_TARGET, TIP_VISIBLE_MS } from "./constants.js";

let timer = 0;
let shown = null;

function hide() {
  clearTimeout(timer);
  shown?.classList.remove(TIP_OPEN);
  shown = null;
}

function startHold(event) {
  const target = event.pointerType === "touch" ? event.target.closest?.(TIP_TARGET) : null;
  hide();
  if (!target) return;
  timer = setTimeout(() => {
    shown = target;
    target.classList.add(TIP_OPEN);
    setTimeout(hide, TIP_VISIBLE_MS);
  }, HOLD_LABEL_MS);
}

function swallowTapAfterHold(event) {
  if (!shown || !shown.contains(event.target)) return;
  event.preventDefault();
  event.stopPropagation();
  hide();
}

export function holdForLabel() {
  document.addEventListener("pointerdown", startHold);
  for (const type of ["pointerup", "pointercancel"]) document.addEventListener(type, () => clearTimeout(timer));
  document.addEventListener("click", swallowTapAfterHold, true);
  document.addEventListener("contextmenu", (e) => {
    if (e.target.closest?.(TIP_TARGET)) e.preventDefault();
  });
}

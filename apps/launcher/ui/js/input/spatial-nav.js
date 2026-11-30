import { topDialog } from "../dom.js";
import {
  DIRECTION, FOCUSABLE, FORWARD_EDGE_PX, HIDDEN_NODES, HORIZONTAL, LATERAL_WEIGHT, OVERFLOW_SLACK_PX, POPUP_SCOPE,
  SCROLL_STEP_PX, SCROLLABLE_OVERFLOW, VERTICAL,
} from "./constants.js";

function visible(node) {
  if (node.closest(HIDDEN_NODES)) return false;
  const box = node.getBoundingClientRect();
  return box.width > 0 && box.height > 0;
}

function scope() {
  const dialog = topDialog();
  if (dialog) return dialog;
  const popup = document.activeElement?.closest?.(POPUP_SCOPE);
  return popup && !popup.hidden ? popup : document.body;
}

function scrollParent(node) {
  for (let up = node?.parentElement; up; up = up.parentElement) {
    const style = getComputedStyle(up);
    if (SCROLLABLE_OVERFLOW.test(style.overflowY) && up.scrollHeight > up.clientHeight + OVERFLOW_SLACK_PX) return up;
  }
  return null;
}

const center = (box) => [box.left + box.width / 2, box.top + box.height / 2];

function nearest(from, list, direction) {
  const [ax, ay] = center(from.getBoundingClientRect());
  let best = null;
  let bestScore = Infinity;
  for (const node of list) {
    if (node === from) continue;
    const [bx, by] = center(node.getBoundingClientRect());
    const dx = bx - ax;
    const dy = by - ay;
    const forward = { [DIRECTION.RIGHT]: dx, [DIRECTION.LEFT]: -dx, [DIRECTION.DOWN]: dy, [DIRECTION.UP]: -dy }[direction];
    if (forward <= FORWARD_EDGE_PX) continue;
    const lateral = HORIZONTAL.has(direction) ? Math.abs(dy) : Math.abs(dx);
    const score = forward + LATERAL_WEIGHT * lateral;
    if (score < bestScore) {
      best = node;
      bestScore = score;
    }
  }
  return best;
}

function scrollInstead(from, direction) {
  const scroller = scrollParent(from);
  if (!scroller || !VERTICAL.has(direction)) return false;
  scroller.scrollBy({ top: (direction === DIRECTION.DOWN ? 1 : -1) * SCROLL_STEP_PX, behavior: "smooth" });
  return true;
}

export function move(direction) {
  const root = scope();
  const from = root.contains(document.activeElement) && document.activeElement !== document.body ? document.activeElement : null;
  const list = [...root.querySelectorAll(FOCUSABLE)].filter(visible);
  if (!list.length) return false;
  if (!from) {
    (list.find((n) => n.classList.contains("pill")) ?? list[0]).focus();
    return true;
  }
  const best = nearest(from, list, direction);
  if (!best) return scrollInstead(from, direction);
  best.focus();
  best.scrollIntoView({ block: "nearest", inline: "nearest" });
  return true;
}

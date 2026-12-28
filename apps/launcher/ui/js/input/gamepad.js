import { BUTTON, DEAD_ZONE, DIRECTION, FIRST_REPEAT_MS, INPUT_MODE, REPEAT_MS, VERTICAL, HORIZONTAL } from "./constants.js";
import { inputMode, notify, setMode } from "./mode.js";
import { PRESS } from "./pad-actions.js";
import { gameRunning } from "../state/selectors.js";

const REPEATING = new Set([...VERTICAL, ...HORIZONTAL]);

let padActive = false;
let frame = 0;
const held = new Map();

export const padConnected = () => padActive;

const connectedPads = () => [...(navigator.getGamepads?.() ?? [])].filter(Boolean);

function stickDirections(out, value, negative, positive) {
  if (value > DEAD_ZONE) out.add(positive);
  else if (value < -DEAD_ZONE) out.add(negative);
}

function pressed(pad) {
  const out = new Set();
  for (const [name, index] of Object.entries(BUTTON)) if (pad.buttons[index]?.pressed) out.add(name);
  const [x = 0, y = 0] = pad.axes;
  stickDirections(out, x, DIRECTION.LEFT, DIRECTION.RIGHT);
  stickDirections(out, y, DIRECTION.UP, DIRECTION.DOWN);
  return out;
}

function press(name, now) {
  const next = held.get(name);
  if (next === undefined) {
    held.set(name, now + FIRST_REPEAT_MS);
    PRESS[name]();
  } else if (REPEATING.has(name) && now >= next) {
    held.set(name, now + REPEAT_MS);
    PRESS[name]();
  }
}

// The launcher waits hidden behind the game, where some systems still give it the pad.
const leaveToGame = (down) => down.forEach((name) => held.set(name, Infinity));

function poll(now = performance.now()) {
  const pads = connectedPads();
  padActive = pads.length > 0;
  const down = new Set(pads.flatMap((pad) => [...pressed(pad)]));
  const playing = gameRunning();
  if (down.size && !playing && inputMode() !== INPUT_MODE.PAD) setMode(INPUT_MODE.PAD);
  for (const name of [...held.keys()]) if (!down.has(name)) held.delete(name);
  if (playing) leaveToGame(down);
  else for (const name of down) press(name, now);
  frame = padActive ? requestAnimationFrame(poll) : 0;
}

export function onPadConnected() {
  padActive = true;
  setMode(INPUT_MODE.PAD);
  if (!frame) poll();
  notify();
}

export function onPadDisconnected() {
  padActive = connectedPads().length > 0;
  if (!padActive) setMode(INPUT_MODE.POINTER);
  notify();
}

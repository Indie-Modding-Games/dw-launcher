import { $, el } from "../dom.js";
import { t } from "../i18n.js";
import { INPUT_MODE, PAD_HINTS } from "./constants.js";

const hint = ([key, text]) => el("span", { class: "pad-hint" }, el("kbd", { text: key }), ` ${t(text)}`);

export function drawHints(mode) {
  const bar = $("padHints");
  if (!bar) return;
  bar.replaceChildren(...PAD_HINTS.map(hint));
  bar.hidden = mode !== INPUT_MODE.PAD;
}

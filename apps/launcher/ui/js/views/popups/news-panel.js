import { $ } from "../../dom.js";
import * as slots from "../../slots.js";
import { slotContext } from "../../state/selectors.js";
import { POPUP } from "./constants.js";
import { registerPopup } from "./popups.js";

function renderNewsPanel(focus) {
  slots.render("news", slotContext());
  if (focus) $("newsPanel").querySelector("button")?.focus();
}

export function registerNewsPanel() {
  registerPopup(POPUP.NEWS, { button: "newsPill", panel: "newsPanel", render: renderNewsPanel });
}

import { $ } from "../dom.js";
import { renderSettingCards } from "../setting-cards.js";
import * as slots from "../slots.js";
import { state } from "../state/state.js";
import { VIEW } from "./constants.js";

export function mountAddonsSection() {
  slots.mount("addons", (items) => renderSettingCards($("addonCards"), items, { draw: state.view === VIEW.ADDONS, heading: "h2" }));
}

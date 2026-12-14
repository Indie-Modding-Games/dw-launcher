import { $, el, iconMarkup } from "../dom.js";
import { t } from "../i18n.js";
import { openSettings } from "../settings.js";
import * as slots from "../slots.js";
import { state } from "../state/state.js";
import { VIEW } from "./constants.js";
import { NAV_ICON_PX, NAV_ICONS } from "./icons.js";
import { selectView } from "./navigation.js";

const RAIL_KEYS = { ArrowDown: 1, ArrowUp: -1 };
const ADDON_ICON_PX = "24";

const NAV_ITEMS = [
  ["home", 0, { view: VIEW.HOME }],
  ["games", 10, { view: VIEW.GAMES }],
  ["images", 15, { view: VIEW.IMAGES }],
  ["species", 17, { view: VIEW.SPECIES }],
  ["expansions", 18, { view: VIEW.EXPANSIONS }],
  ["addons", 20, { onSelect: () => openSettings("addons") }],
  ["settings", 30, { onSelect: () => openSettings() }],
];

export function registerSidebar() {
  for (const [id, order, extra] of NAV_ITEMS) {
    slots.register("sidebar", { id, order, label: () => t(`nav.${id}`), icon: () => iconMarkup(NAV_ICONS[id], NAV_ICON_PX, { hidden: true }), ...extra });
  }
}

const isCurrent = (item) => (item.view ? state.view === item.view : item.addon && state.view === item.id);

function itemButton(item) {
  const label = item.label();
  const button = el("button", {
    class: `side-item${item.addon ? " is-addon" : ""}`,
    type: "button",
    "data-tip": label,
    "data-view": item.view ?? false,
    "aria-disabled": item.disabled ? "true" : false,
    "aria-current": isCurrent(item) ? "page" : false,
  });
  if (item.iconUrl) button.append(el("img", { src: item.iconUrl, alt: "", width: ADDON_ICON_PX, height: ADDON_ICON_PX, draggable: "false" }));
  else button.insertAdjacentHTML("afterbegin", item.icon());
  button.append(el("span", { class: "sr-only", text: label }));
  if (item.disabled) button.addEventListener("click", (e) => e.preventDefault());
  else if (item.view) button.addEventListener("click", () => selectView(item.view));
  else if (item.onSelect) button.addEventListener("click", item.onSelect);
  return button;
}

function renderSidebar(items) {
  const list = $("sidebar");
  list.replaceChildren();
  let divided = false;
  for (const item of items) {
    if (item.addon && !divided) {
      divided = true;
      list.append(el("li", { class: "side-sep", "aria-hidden": "true" }));
    }
    list.append(el("li", {}, itemButton(item)));
  }
}

export function mountSidebar() {
  slots.mount("sidebar", renderSidebar);
}

export function wireRail() {
  $("rail").addEventListener("keydown", (e) => {
    const step = RAIL_KEYS[e.key];
    if (!step) return;
    const buttons = [...$("rail").querySelectorAll("button")];
    const at = buttons.indexOf(document.activeElement);
    if (at < 0) return;
    e.preventDefault();
    buttons[(at + step + buttons.length) % buttons.length].focus();
  });
}

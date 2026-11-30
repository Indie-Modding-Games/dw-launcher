import { addonName } from "../../addon-manager.js";
import { addonsView } from "../../addons.js";
import { button } from "../../controls.js";
import { $, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { always, firstMatch } from "../../rules.js";
import { openSettings } from "../../settings.js";
import * as slots from "../../slots.js";
import { selectView } from "../navigation.js";
import { POPUP } from "./constants.js";
import { openPopup, registerPopup, setPopup } from "./popups.js";

const ADDON_STATES = [
  { when: (_, view) => view.safe_mode, build: () => "addons.stateSafe" },
  { when: (listed) => listed.active, build: () => "addons.stateOn" },
  { when: (listed) => listed.problem || !listed.manifest, build: () => "addons.stateBroken" },
  { when: (listed) => listed.ungranted?.length, build: () => "addons.statePermissions" },
  { when: always, build: () => "addons.stateOff" },
];

const addonState = (listed, view) => t(firstMatch(ADDON_STATES, listed, view).build());

function addonRow(listed, view, pages) {
  const name = addonName(listed);
  const page = slots.addonItemId(listed.id);
  return el(
    "li",
    { class: `pop-row${listed.active ? " is-on" : ""}` },
    el("span", { class: "pop-mark", "aria-hidden": "true", text: name.slice(0, 1).toUpperCase() }),
    el("span", { class: "pop-name" }, el("span", { text: name }), el("span", { class: "pop-state", text: addonState(listed, view) })),
    pages.has(page) ? button(t("addonsOpen"), () => selectView(page), { kind: "small-button" }) : null,
  );
}

function manage() {
  setPopup(null);
  openSettings("addons");
}

function renderAddonsPopover(focus) {
  const view = addonsView();
  const pages = new Set(slots.itemsOf("tabs").map((item) => item.id));
  const rows = view.addons.map((listed) => addonRow(listed, view, pages));
  const box = $("addonsPopover");
  box.replaceChildren(
    el("h2", { class: "pop-title", id: "addonsPopoverTitle", text: t("addonsPopover") }),
    rows.length ? el("ul", { class: "pop-list", role: "list" }, ...rows) : el("p", { class: "muted small", text: t("addonsNone") }),
    button(t("addonsManage"), manage, { kind: "pop-manage" }),
  );
  if (focus) box.querySelector("button")?.focus();
}

export function refreshAddonsPopover() {
  if (openPopup() === POPUP.ADDONS) renderAddonsPopover(false);
}

export function registerAddonsPopover() {
  registerPopup(POPUP.ADDONS, { button: "addonsPill", panel: "addonsPopover", render: renderAddonsPopover });
}

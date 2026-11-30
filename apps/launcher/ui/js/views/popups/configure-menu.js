import { $, el, icon } from "../../dom.js";
import { t } from "../../i18n.js";
import { LOGS } from "../../logs/logs.js";
import { ROLLBACK } from "../../rollback/rollback.js";
import { openSettings } from "../../settings.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { readDiscAgain } from "../../tasks/disc.js";
import { MENU_ICON_PX, MENU_ICONS } from "../icons.js";
import { MENU_MARGIN_PX, MENU_MIN_PX, POPUP } from "./constants.js";
import { registerPopup, setPopup } from "./popups.js";

const MENU_KEYS = { ArrowDown: (at) => at + 1, ArrowUp: (at) => at - 1, Home: () => 0, End: (_, count) => count - 1 };

function configureItems() {
  const s = state.status;
  return [
    { id: "settings", label: t("cfg.settings"), run: () => openSettings("general") },
    { id: "reread", label: t("cfg.reread"), disabled: isBusy() || !s.game || s.game_running, run: readDiscAgain },
    { id: "rollback", label: t(ROLLBACK().menuLabel), disabled: isBusy() || !s.has_previous || s.game_running, run: () => ROLLBACK().run() },
    { id: "logs", label: t(LOGS().menuLabel), run: () => LOGS().open() },
  ];
}

function menuButton(item) {
  const button = el(
    "button",
    { class: "menu-item", type: "button", role: "menuitem", tabindex: "-1", disabled: Boolean(item.disabled) },
    icon(MENU_ICONS[item.id], MENU_ICON_PX),
    el("span", { class: "menu-text" }, el("span", { text: item.label })),
  );
  button.addEventListener("click", () => {
    setPopup(null);
    $("configureButton").focus();
    item.run();
  });
  return button;
}

function fitMenu(menu) {
  menu.classList.remove("is-up");
  menu.style.removeProperty("max-height");
  const bottom = $("main").getBoundingClientRect().bottom;
  const anchor = $("configureButton").getBoundingClientRect();
  const below = bottom - anchor.bottom - MENU_MARGIN_PX;
  if (menu.getBoundingClientRect().bottom <= bottom) return;
  const above = anchor.top - $("topbar").getBoundingClientRect().bottom - MENU_MARGIN_PX;
  if (above > below) menu.classList.add("is-up");
  menu.style.setProperty("max-height", `${Math.max(MENU_MIN_PX, Math.max(above, below))}px`);
}

function renderConfigureMenu(focus) {
  const menu = $("configureMenu");
  const buttons = configureItems().map(menuButton);
  menu.replaceChildren(...buttons);
  fitMenu(menu);
  if (focus) buttons.find((b) => !b.disabled)?.focus();
}

function menuKeys(event) {
  if (event.key === "Tab") {
    setPopup(null, false);
    $("configureButton").focus();
    return;
  }
  const items = [...event.currentTarget.querySelectorAll('[role="menuitem"]:not(:disabled)')];
  const to = MENU_KEYS[event.key]?.(items.indexOf(document.activeElement), items.length);
  if (to === undefined || !items.length) return;
  event.preventDefault();
  items[(to + items.length) % items.length].focus();
}

export function registerConfigureMenu() {
  registerPopup(POPUP.CONFIGURE, { button: "configureButton", panel: "configureMenu", render: renderConfigureMenu });
}

export function wireConfigureMenu() {
  $("configureButton").addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      setPopup(POPUP.CONFIGURE);
    }
  });
  $("configureMenu").addEventListener("keydown", menuKeys);
}

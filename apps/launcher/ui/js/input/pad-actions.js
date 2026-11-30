import { $, topDialog } from "../dom.js";
import { DIRECTION } from "./constants.js";
import { move } from "./spatial-nav.js";

const HOME_ITEM = '#sidebar .side-item[data-view="home"]';
const VIEW_ITEMS = "#sidebar .side-item[data-view]";
const OPEN_SETTINGS = "dialog.settings[open]";
const EXPANDED = '[aria-expanded="true"]';
const CURRENT = "page";

const key = (target, init) => target?.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, ...init }));

function back() {
  const dialog = topDialog();
  if (dialog) {
    dialog.close();
    return;
  }
  if (document.querySelector(EXPANDED)) {
    key(document.activeElement, { key: "Escape" });
    return;
  }
  const home = document.querySelector(HOME_ITEM);
  if (home && home.getAttribute("aria-current") !== CURRENT) home.click();
}

function section(delta) {
  const settings = document.querySelector(OPEN_SETTINGS);
  if (settings) {
    key(settings, { key: delta > 0 ? "PageDown" : "PageUp", ctrlKey: true });
    return;
  }
  if (topDialog()) return;
  const items = [...document.querySelectorAll(VIEW_ITEMS)];
  const at = items.findIndex((n) => n.getAttribute("aria-current") === CURRENT);
  items[(at + delta + items.length) % items.length]?.click();
}

function select() {
  const node = document.activeElement;
  if (node && node !== document.body) node.click();
  else move(DIRECTION.DOWN);
}

const outsideDialogs = (id) => () => {
  if (!topDialog()) $(id)?.click();
};

export const PRESS = Object.freeze({
  a: select,
  b: back,
  lb: () => section(-1),
  rb: () => section(1),
  y: outsideDialogs("configureButton"),
  x: outsideDialogs("newsPill"),
  ...Object.fromEntries(Object.values(DIRECTION).map((direction) => [direction, () => move(direction)])),
});

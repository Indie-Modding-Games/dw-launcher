import { $, topDialog } from "../dom.js";
import { stepSettingsTab } from "../settings.js";
import { DIRECTION } from "./constants.js";
import { move } from "./spatial-nav.js";

const HOME_ITEM = '#sidebar .side-item[data-view="home"]';
const NEWS_ITEM = '#sidebar .side-item[data-view="news"]';
const VIEW_ITEMS = "#rail .side-item[data-view]";
const EXPANDED = '[aria-expanded="true"]';
const CURRENT = "page";

const key = (target, init) => target?.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init }));

const awayFromHome = () => document.querySelector(HOME_ITEM)?.getAttribute("aria-current") !== CURRENT;

export const canGoBack = () => Boolean(topDialog() || document.querySelector(EXPANDED) || awayFromHome());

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
  if (awayFromHome()) document.querySelector(HOME_ITEM)?.click();
}

function section(delta) {
  if (topDialog() || stepSettingsTab(delta)) return;
  const items = [...document.querySelectorAll(VIEW_ITEMS)];
  const at = items.findIndex((n) => n.getAttribute("aria-current") === CURRENT);
  const next = items[(at + delta + items.length) % items.length];
  next?.focus();
  next?.click();
}

function select() {
  const node = document.activeElement;
  if (node && node !== document.body) node.click();
  else move(DIRECTION.DOWN);
}

const press = (selector) => document.querySelector(selector)?.click();

function configure() {
  if (topDialog()) return;
  if ($("homeView").hidden) press(HOME_ITEM);
  $("configureButton").click();
}

function news() {
  if (!topDialog()) press(NEWS_ITEM);
}

export const PRESS = Object.freeze({
  a: select,
  b: back,
  lb: () => section(-1),
  rb: () => section(1),
  y: configure,
  x: news,
  ...Object.fromEntries(Object.values(DIRECTION).map((direction) => [direction, () => move(direction)])),
});

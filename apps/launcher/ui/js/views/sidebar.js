import { $, el, icon, reconcile } from "../dom.js";
import { t } from "../i18n.js";
import * as slots from "../slots.js";
import { state } from "../state/state.js";
import { watchBarLabels } from "./bar-labels.js";
import { VIEW } from "./constants.js";
import { NAV_ICON_PX, NAV_ICONS } from "./icons.js";
import { addonsBadge, newsBadge } from "./nav-badges.js";
import { selectView } from "./navigation.js";

const RAIL_KEYS = { ArrowDown: 1, ArrowUp: -1 };
const ROW_KEYS = { ArrowRight: 1, ArrowLeft: -1 };
const ADDON_ICON_PX = "24";

const GROUP = Object.freeze({ PLAY: "play", LIBRARY: "library", LAUNCHER: "launcher", ADDONS: "addons", FOOT: "foot" });

const LIST_GROUPS = [GROUP.PLAY, GROUP.LIBRARY, GROUP.LAUNCHER, GROUP.ADDONS];

// `extra` items leave the phone's bottom bar and wait behind its "More" button.
const NAV_ITEMS = [
  { id: "home", order: 0, view: VIEW.HOME, group: GROUP.PLAY },
  { id: "games", order: 10, view: VIEW.GAMES, group: GROUP.PLAY },
  { id: "images", order: 15, view: VIEW.IMAGES, group: GROUP.LIBRARY, extra: true },
  { id: "species", order: 17, view: VIEW.SPECIES, group: GROUP.LIBRARY, extra: true },
  { id: "expansions", order: 18, view: VIEW.EXPANSIONS, group: GROUP.LIBRARY, extra: true },
  { id: "addons", order: 20, view: VIEW.ADDONS, group: GROUP.LIBRARY, extra: true, badge: addonsBadge },
  { id: "news", order: 30, view: VIEW.NEWS, group: GROUP.LAUNCHER, badge: newsBadge, label: () => t("newsTitle") },
  { id: "settings", order: 40, view: VIEW.SETTINGS, group: GROUP.LAUNCHER },
  { id: "about", order: 50, view: VIEW.ABOUT, group: GROUP.FOOT, extra: true },
];

export function registerSidebar() {
  for (const item of NAV_ITEMS) slots.register("sidebar", { label: () => t(`nav.${item.id}`), paths: NAV_ICONS[item.id], ...item });
}

const groupOf = (item) => item.group ?? GROUP.ADDONS;
const isExtra = (item) => Boolean(item.extra || item.addon);
const isCurrent = (item) => state.view === (item.view ?? item.id);

const extraItems = () => slots.itemsOf("sidebar").filter(isExtra);

const addonIcon = (item) => el("img", { class: "side-icon", src: item.iconUrl, alt: "", width: ADDON_ICON_PX, height: ADDON_ICON_PX, draggable: "false" });

const itemIcon = (item) => (item.iconUrl ? addonIcon(item) : icon(item.paths, NAV_ICON_PX));

function open(item) {
  if (item.disabled) return;
  if (item.view) selectView(item.view);
  else item.onSelect?.();
}

function badgeNodes(badge) {
  if (!badge) return [];
  if (badge.count) return [el("span", { class: "count", text: badge.count })];
  return [el("span", { class: "dot is-new" }), el("span", { class: "sr-only", text: badge.news })];
}

const currentItem = (id) => slots.itemsOf("sidebar").find((item) => item.id === id);

function makeItem(id) {
  const button = el(
    "button",
    { class: "side-item", type: "button", onclick: () => open(currentItem(id)) },
    itemIcon(currentItem(id)),
    el("span", { class: "side-label" }),
    el("span", { class: "side-badge" }),
  );
  return el("li", {}, button);
}

function setOrRemove(node, name, value) {
  if (value) node.setAttribute(name, value);
  else node.removeAttribute(name);
}

// The nodes stay across redraws, so the focus and a click under way survive them.
function updateItem(entry, item) {
  const button = entry.firstElementChild;
  const label = item.label();
  entry.classList.toggle("is-extra", isExtra(item));
  button.classList.toggle("is-addon", Boolean(item.addon));
  button.dataset.tip = label;
  setOrRemove(button, "data-view", item.view);
  setOrRemove(button, "aria-disabled", item.disabled ? "true" : null);
  setOrRemove(button, "aria-current", isCurrent(item) ? "page" : null);
  const text = button.querySelector(".side-label");
  text.textContent = text.dataset.label = label;
  button.querySelector(".side-badge").replaceChildren(...badgeNodes(item.badge?.()));
  const image = button.querySelector("img");
  if (image && image.getAttribute("src") !== item.iconUrl) image.src = item.iconUrl;
}

function renderList(list, items) {
  const entries = reconcile(list, items.map((item) => item.id), makeItem);
  for (const item of items) updateItem(entries.get(item.id), item);
}

function renderSidebar(items) {
  const shown = LIST_GROUPS.filter((group) => items.some((item) => groupOf(item) === group));
  const lists = reconcile($("sidebar"), shown, () => el("ul", { class: "side-list", role: "list" }));
  for (const [group, list] of lists) {
    if (group === GROUP.ADDONS) list.setAttribute("aria-label", t("nav.addonsGroup"));
    renderList(list, items.filter((item) => groupOf(item) === group));
  }
  renderList($("sideFoot"), items.filter((item) => groupOf(item) === GROUP.FOOT));
  $("moreButton").classList.toggle("is-current", extraItems().some(isCurrent));
  watchBarLabels($("rail"));
}

export function mountSidebar() {
  slots.mount("sidebar", renderSidebar);
}

export function moreEntries() {
  return extraItems().map((item) => {
    const button = el(
      "button",
      { class: "menu-item", type: "button", "aria-current": isCurrent(item) ? "page" : false, "aria-disabled": item.disabled ? "true" : false, onclick: () => open(item) },
      itemIcon(item),
      el("span", { class: "menu-text" }, el("span", { text: item.label() })),
      ...badgeNodes(item.badge?.()),
    );
    return el("li", {}, button);
  });
}

export function wireRail() {
  const rail = $("rail");
  rail.addEventListener("keydown", (e) => {
    const isRow = getComputedStyle(rail).flexDirection === "row";
    const step = RAIL_KEYS[e.key] ?? (isRow ? ROW_KEYS[e.key] : undefined);
    if (!step) return;
    const scope = e.target.closest(".popover") ?? rail;
    const buttons = [...scope.querySelectorAll("button")].filter((button) => button.offsetParent);
    const at = buttons.indexOf(document.activeElement);
    if (at < 0) return;
    e.preventDefault();
    buttons[(at + step + buttons.length) % buttons.length].focus();
  });
}

import { $, el, icon, reconcile, topDialog } from "./dom.js";
import { t } from "./i18n.js";
import { renderSettingCards } from "./setting-cards.js";
import { SETTINGS_TAB, SETTINGS_TABS } from "./settings/constants.js";
import * as slots from "./slots.js";
import { state } from "./state/state.js";
import { VIEW } from "./views/constants.js";
import { selectView } from "./views/navigation.js";

const ICONS = {
  general:
    '<path d="M21 4h-7M10 4H3M21 12h-9M8 12H3M21 20h-5M12 20H3M14 2v4M8 10v4M16 18v4"/>',
  appearance:
    '<path d="M12 21a9 9 0 1 1 9-9c0 2.2-1.8 3-3.5 3H15a2 2 0 0 0-1.6 3.2l.3.4A1.5 1.5 0 0 1 12.5 21Z"/><circle cx="7.5" cy="11" r="1"/><circle cx="10.5" cy="7" r="1"/><circle cx="15.5" cy="7.5" r="1"/>',
  updates:
    '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  disc: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="2.5"/><path d="M12 3a9 9 0 0 1 9 9"/>',
  advanced: '<path d="m4 17 6-6-6-6"/><path d="M12 19h8"/>',
};

let active = SETTINGS_TAB.GENERAL;

const onScreen = () => state.view === VIEW.SETTINGS;

function selectSettingsTab(id, focus = true) {
  if (!SETTINGS_TABS.includes(id)) return;
  active = id;
  slots.render("settings", null);
  if (focus) $(`stab-${id}`)?.focus();
}

function step(delta) {
  const index = SETTINGS_TABS.indexOf(active);
  selectSettingsTab(SETTINGS_TABS[(index + delta + SETTINGS_TABS.length) % SETTINGS_TABS.length]);
}

// The controller's shoulder buttons walk the tabs and leave Settings at either end.
export function stepSettingsTab(delta) {
  const next = SETTINGS_TABS[SETTINGS_TABS.indexOf(active) + delta];
  if (!onScreen() || !next) return false;
  selectSettingsTab(next);
  return true;
}

function renderNav() {
  const nav = $("settingsNav");
  const nodes = reconcile(nav, SETTINGS_TABS, (id) =>
    el(
      "button",
      { class: "settings-tab", type: "button", role: "tab", id: `stab-${id}`, "aria-controls": `spanel-${id}`, onclick: () => selectSettingsTab(id) },
      icon(ICONS[id], 20),
      el("span", { class: "settings-tab-label" }),
    ),
  );
  for (const [id, button] of nodes) {
    const selected = id === active;
    button.setAttribute("aria-selected", String(selected));
    button.tabIndex = selected ? 0 : -1;
    button.querySelector(".settings-tab-label").textContent = t(`st.${id}`);
  }
}

const leadOf = (id) => t(id === SETTINGS_TAB.GENERAL && state.status?.game_interface ? "iface.generalLead" : `st.${id}Lead`);

function renderPanels(items) {
  const nodes = reconcile($("settingsPanels"), SETTINGS_TABS, (id) =>
    el(
      "section",
      { class: "settings-panel", role: "tabpanel", id: `spanel-${id}`, "aria-labelledby": `stab-${id}`, tabindex: "0" },
      el("header", { class: "panel-head" }, el("h2", { class: "panel-title" }), el("p", { class: "panel-lead" })),
      el("div", { class: "panel-body" }),
    ),
  );
  for (const [id, panel] of nodes) {
    panel.hidden = id !== active;
    panel.querySelector(".panel-title").textContent = t(`st.${id}`);
    panel.querySelector(".panel-lead").textContent = leadOf(id);
    renderSettingCards(panel.querySelector(".panel-body"), items.filter((item) => item.tab === id && (!item.shown || item.shown())), { draw: id === active && onScreen() });
  }
}

export function mountSettings() {
  slots.mount("settings", (items) => {
    renderNav();
    renderPanels(items);
  });
  $("settingsNav").addEventListener("keydown", (e) => {
    const moves = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 };
    if (moves[e.key]) step(moves[e.key]);
    else if (e.key === "Home") selectSettingsTab(SETTINGS_TABS[0]);
    else if (e.key === "End") selectSettingsTab(SETTINGS_TABS[SETTINGS_TABS.length - 1]);
    else return;
    e.preventDefault();
  });
  document.addEventListener("keydown", (e) => {
    if (!e.ctrlKey || !onScreen() || topDialog()) return;
    if (e.key === "Tab" || e.code === "Tab") step(e.shiftKey ? -1 : 1);
    else if (e.key === "PageDown") step(1);
    else if (e.key === "PageUp") step(-1);
    else return;
    e.preventDefault();
  });
}

export function openSettings(tab = active) {
  active = SETTINGS_TABS.includes(tab) ? tab : SETTINGS_TAB.GENERAL;
  selectView(VIEW.SETTINGS);
  $(`stab-${active}`)?.focus();
}

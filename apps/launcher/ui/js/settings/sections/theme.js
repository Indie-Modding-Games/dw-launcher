import { look } from "../../appearance/sync.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { SETTINGS_TAB } from "../constants.js";
import { choiceId, choose } from "./appearance-choice.js";

const ISLAND = "island";

const miniature = (theme) =>
  el(
    "span",
    { class: "theme-swatch", "data-theme": theme },
    el("span", { class: "swatch-panel" }, el("span", { class: "swatch-line" }), el("span", { class: "swatch-line is-short" })),
    el("span", { class: "swatch-pill" }),
  );

function themeCard(id, chosen) {
  const swatch = id === look.SYSTEM ? el("span", { class: "theme-split" }, miniature("dark"), miniature("light")) : miniature(id);
  const cardId = choiceId("theme", id);
  return el(
    "button",
    { class: "look-card", type: "button", id: cardId, "aria-pressed": String(chosen), onclick: () => choose({ theme: id }, cardId) },
    el("span", { class: "look-preview", "aria-hidden": "true" }, swatch),
    el("span", { class: "look-name", text: t(`appearance.themes.${id}`) }),
  );
}

function accentButton(id, chosen, scheme) {
  const buttonId = choiceId("accent", id);
  const props = { type: "button", id: buttonId, "aria-pressed": String(chosen), onclick: () => choose({ accent: id }, buttonId) };
  if (!id) return el("button", { ...props, class: "accent-default", text: t("appearance.accentDefault") });
  return el("button", { ...props, class: "accent-swatch", "data-scheme": scheme, "data-accent": id, title: t(`appearance.accents.${id}`), "aria-label": t(`appearance.accents.${id}`) });
}

function accents(current) {
  const scheme = look.scheme();
  if (scheme === look.CONTRAST) return el("p", { class: "muted small", text: t("appearance.accentLocked") });
  const ids = ["", ...look.ACCENTS];
  return el("div", { class: "accent-row", role: "group", "aria-labelledby": "appearanceAccentTitle" }, ...ids.map((id) => accentButton(id, current.accent === id, scheme)));
}

function fill(box) {
  const current = look.current();
  add(
    box,
    el("p", { text: t("appearance.themeBody") }),
    el("div", { class: "look-grid", role: "group", "aria-label": t("appearance.themeTitle") }, ...look.THEMES.map(({ id }) => themeCard(id, current.theme === id))),
    current.theme === ISLAND ? el("p", { class: "muted small", text: t("appearance.islandHint") }) : null,
    el("h4", { class: "look-subtitle", id: "appearanceAccentTitle", text: t("appearance.accentTitle") }),
    accents(current),
  );
}

export const themeSection = { id: "theme", tab: SETTINGS_TAB.APPEARANCE, order: 0, title: "appearance.themeTitle", fill };

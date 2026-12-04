import { api, pickFile } from "../../api.js";
import { look } from "../../appearance/sync.js";
import { button, labeledRow, row } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { SETTINGS_TAB } from "../../settings.js";
import { settingCall } from "../../status/refresh.js";
import { choiceId, choose, preview } from "./appearance-choice.js";

const IMAGE_EXTENSIONS = ["png", "jpg", "jpeg", "webp"];
const SLIDERS = [
  { key: "dim", max: 100, step: 5, unit: "%" },
  { key: "blur", max: 40, step: 2, unit: " px" },
];

function wallpaperCard(id, label, chosen) {
  const cardId = choiceId("wallpaper", id);
  return el(
    "button",
    { class: "look-card", type: "button", id: cardId, "aria-pressed": String(chosen), onclick: () => choose({ wallpaper: id }, cardId) },
    el("span", { class: "look-preview", "aria-hidden": "true" }, el("span", { class: "wallpaper-swatch", "data-wallpaper": id || null })),
    el("span", { class: "look-name", text: label }),
  );
}

function cards(current) {
  const shown = [["", t("appearance.wallpaperNone")], ...look.WALLPAPERS.map((id) => [id, t(`appearance.wallpapers.${id}`)])];
  if (look.hasImage()) shown.push([look.CUSTOM, t("appearance.wallpaperCustom")]);
  return el("div", { class: "look-grid", role: "group", "aria-label": t("appearance.wallpaperTitle") }, ...shown.map(([id, label]) => wallpaperCard(id, label, current.wallpaper === id)));
}

function slider({ key, max, step, unit }, current) {
  const id = `appearance-${key}`;
  const value = el("output", { for: id, class: "slider-value", text: `${current[key]}${unit}` });
  const input = el("input", {
    type: "range", id, min: "0", max: String(max), step: String(step), value: String(current[key]),
    oninput: (e) => {
      value.textContent = `${e.target.value}${unit}`;
      preview({ [key]: Number(e.target.value) });
    },
    onchange: (e) => choose({ [key]: Number(e.target.value) }, id),
  });
  return labeledRow(id, t(`appearance.${key}`), null, el("span", { class: "slider" }, input, value));
}

async function pickWallpaper() {
  const path = await pickFile(t("appearance.wallpaperPickTitle"), t("appearance.wallpaperFilter"), IMAGE_EXTENSIONS);
  if (path) await settingCall(() => api.setWallpaperFile(path));
}

function fill(box) {
  const current = look.current();
  add(
    box,
    el("p", { text: t("appearance.wallpaperBody") }),
    cards(current),
    row(button(t("appearance.wallpaperPick"), pickWallpaper), look.hasImage() ? button(t("appearance.wallpaperRemove"), () => settingCall(() => api.removeWallpaper())) : null),
    current.wallpaper ? el("div", { class: "sliders" }, ...SLIDERS.map((s) => slider(s, current))) : null,
    current.wallpaper ? el("p", { class: "muted small", text: t("appearance.readable") }) : null,
  );
}

export const wallpaperSection = { id: "wallpaper", tab: SETTINGS_TAB.APPEARANCE, order: 1, title: "appearance.wallpaperTitle", fill };

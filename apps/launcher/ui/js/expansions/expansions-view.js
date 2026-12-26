import { api, openUrl, pickFile } from "../api.js";
import { $, add, ask, cssId, el, icon, toast } from "../dom.js";
import { failureText, getLanguage, t } from "../i18n.js";
import { button, chip, row } from "../controls.js";
import { syncExtras } from "../extras/sync.js";
import { showMessage } from "../messages/message-dialog.js";
import { NAV_ICONS } from "../views/icons.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { byCapability } from "../platform/platform.js";
import { state } from "../state/state.js";

const DROP_TITLE = byCapability(CAPABILITY.DRAG_DROP_DISC, { on: "expansions.drop", off: "expansions.pickZip" });

const ZIP_EXTENSIONS = ["zip"];
const DOCS_URL = "https://indie-modding-games.github.io/dw-engine/";
const DOCS_LANGUAGES = ["es"];
const GUIDE_PAGE = "modding/expansions";
const UP = -1;
const DOWN = 1;
const MARK_ICON_PX = 24;

const view = { data: null, language: null, busy: false, dragging: false, failure: null };

export async function showExpansions() {
  renderAll();
  if (view.language !== getLanguage() && !view.busy) await run(() => api.expansionsList(getLanguage()));
}

export function forgetExpansions() {
  view.language = null;
}

export function reloadExpansions() {
  forgetExpansions();
  if (!$("expansionsView").hidden) showExpansions();
}

export function wireExpansions() {
  window.addEventListener("focus", reloadExpansions);
}

function openGuide() {
  const language = getLanguage();
  const folder = DOCS_LANGUAGES.includes(language) ? `${language}/` : "";
  openUrl(`${DOCS_URL}${folder}${GUIDE_PAGE}`).catch((failure) => showMessage(t("errorTitle"), String(failure)));
}

export function dropOnExpansions(event) {
  view.dragging = event.type === "enter" || event.type === "over";
  if (event.type === "drop" && event.paths?.[0]) install(event.paths[0]);
  else renderToolbar();
}

async function run(work) {
  if (view.busy) return;
  view.busy = true;
  view.failure = null;
  renderToolbar();
  try {
    view.data = await work();
    view.language = getLanguage();
  } catch (failure) {
    view.failure = failure;
  } finally {
    view.busy = false;
    renderAll();
  }
}

const actions = {
  setEnabled: (id, enabled) => run(() => api.expansionSetEnabled(id, enabled, getLanguage())),
  move: (id, step) => run(() => api.expansionMove(id, step, getLanguage())),
  remove: (id) => run(() => api.expansionRemove(id, getLanguage())),
};

function install(path) {
  view.dragging = false;
  run(async () => {
    const data = await api.expansionInstall(path, getLanguage());
    toast({ title: t("expansions.title"), text: t("expansions.installed"), kind: "success" });
    return data;
  });
}

async function chooseZip() {
  const path = await pickFile(t("expansions.pickZip"), t("expansions.zipFilter"), ZIP_EXTENSIONS);
  if (path) install(path);
}

async function restoreRemoved() {
  await run(async () => {
    await api.expansionsRestore();
    return api.expansionsList(getLanguage());
  });
  syncExtras({ asked: true });
}

function renderAll() {
  renderToolbar();
  renderList();
}

function renderToolbar() {
  const bar = $("expansionsToolbar");
  if (!bar) return;
  bar.replaceChildren();
  add(
    bar,
    el(
      "button",
      { class: `dropzone compact${view.dragging ? " is-dragging" : ""}`, type: "button", disabled: view.busy, onclick: chooseZip },
      el("span", { class: "dropzone-title", text: view.dragging ? t("expansions.dropActive") : t(DROP_TITLE()) }),
      el("span", { class: "dropzone-hint", text: t("expansions.dropHint") }),
    ),
    row(
      button(t("expansions.install"), chooseZip, { kind: "primary", disabled: view.busy }),
      button(t("expansions.guide"), openGuide, { title: t("expansions.guideHint") }),
      view.data?.removed ? button(t("expansions.restore"), restoreRemoved, { disabled: view.busy || Boolean(state.extras) }) : null,
    ),
    view.failure ? el("p", { class: "warning", role: "alert", text: failureText(view.failure) }) : null,
  );
}

const namesOf = (names) => names.join(", ");

function alsoOff(item) {
  const names = item.enabled ? item.needed_by.filter((other) => other.enabled).map((other) => other.name) : [];
  return names.length ? el("p", { text: t("expansions.alsoOff", { names: namesOf(names) }) }) : null;
}

async function toggle(item, enabled) {
  const also = enabled ? null : alsoOff(item);
  const sure =
    !also ||
    (await ask({ title: t("species.disableTitle", { name: item.name }), body: also, ok: t("species.disableOk"), cancel: t("expansions.cancel") }));
  if (sure) actions.setEnabled(item.id, enabled);
  else renderList();
}

async function confirmRemove(item) {
  const sure = await ask({
    title: t("expansions.removeTitle", { name: item.name }),
    body: add(el("div"), el("p", { text: t("expansions.removeBody") }), alsoOff(item)),
    ok: t("expansions.removeOk"),
    cancel: t("expansions.cancel"),
    danger: true,
  });
  if (sure) actions.remove(item.id);
}

function chips(item) {
  return el(
    "div", { class: "chips" },
    item.enabled ? chip("is-on", t("expansions.on")) : chip("is-quiet", t("expansions.off")),
    item.species ? chip("is-quiet", t("expansions.species", { count: item.species })) : null,
  );
}

function controls(item, enabledCount) {
  const movable = item.enabled && enabledCount > 1;
  const switchId = `expansion-switch-${cssId(item.id)}`;
  const input = el("input", { type: "checkbox", role: "switch", class: "switch", id: switchId, disabled: view.busy, onchange: (e) => toggle(item, e.target.checked) });
  input.checked = item.enabled;
  return el(
    "div", { class: "addon-actions species-actions" },
    movable ? button("↑", () => actions.move(item.id, UP), { kind: "subtle", "aria-label": t("expansions.earlier", { name: item.name }), disabled: view.busy || item.order === 0 }) : null,
    movable ? button("↓", () => actions.move(item.id, DOWN), { kind: "subtle", "aria-label": t("expansions.later", { name: item.name }), disabled: view.busy || item.order === enabledCount - 1 }) : null,
    el("label", { class: "switch-label", for: switchId }, el("span", { class: "sr-only", text: t("expansions.toggle", { name: item.name }) }), input),
    button(t("expansions.remove"), () => confirmRemove(item), { kind: "subtle", disabled: view.busy }),
  );
}

function mark(item) {
  return el(
    "span", { class: `addon-mark expansion-mark${item.enabled ? "" : " is-off"}`, "aria-hidden": "true" },
    icon(NAV_ICONS.expansions, MARK_ICON_PX),
    item.enabled ? el("span", { class: "expansion-order", text: String(item.order + 1) }) : null,
  );
}

function expansionRow(item, enabledCount) {
  const meta = (text) => (text ? el("p", { class: "addon-meta muted", text }) : null);
  return el(
    "li", { class: `addon-row species-row${item.enabled ? " is-active" : ""}` },
    mark(item),
    el(
      "div", { class: "addon-info" },
      el("div", { class: "addon-name-line" }, el("strong", { class: "addon-name", text: item.name }), el("code", { class: "addon-version", text: `${item.id} ${item.version}` })),
      meta(item.description),
      meta(item.includes.length && t("expansions.includes", { names: namesOf(item.includes) })),
      item.missing.length ? el("p", { class: "warning", text: t("expansions.missing", { names: namesOf(item.missing) }) }) : null,
      meta(item.needed_by.length && t("expansions.neededBy", { names: namesOf(item.needed_by.map((other) => other.name)) })),
      chips(item),
      meta(item.credits && t("expansions.credits", { text: item.credits })),
      meta(item.license && t("expansions.license", { text: item.license })),
    ),
    controls(item, enabledCount),
  );
}

function renderList() {
  const list = $("expansionsList");
  if (!list) return;
  const expansions = view.data?.expansions ?? [];
  const enabledCount = expansions.filter((e) => e.enabled).length;
  list.replaceChildren(
    expansions.length
      ? el("ul", { class: "addon-list species-list", role: "list" }, ...expansions.map((item) => expansionRow(item, enabledCount)))
      : el("p", { class: "muted", text: view.data ? t("expansions.empty") : t("expansions.loading") }),
  );
}

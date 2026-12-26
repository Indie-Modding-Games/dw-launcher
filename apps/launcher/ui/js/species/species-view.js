import { api, openUrl, pickFile } from "../api.js";
import { $, add, el, toast } from "../dom.js";
import { failureText, getLanguage, t } from "../i18n.js";
import { button, row } from "../controls.js";
import { showMessage } from "../messages/message-dialog.js";
import { renderLoadReport } from "./load-report.js";
import { speciesRows } from "./species-rows.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { byCapability } from "../platform/platform.js";

const DROP_TITLE = byCapability(CAPABILITY.DRAG_DROP_DISC, { on: "species.drop", off: "species.pickZip" });

const ZIP_EXTENSIONS = ["zip"];
const DOCS_URL = "https://indie-modding-games.github.io/dw-engine/";
const DOCS_LANGUAGES = ["es"];
const GUIDE_PAGE = "modding/new-species";

const view = { data: null, language: null, busy: false, dragging: false, failure: null };

export async function showSpecies() {
  renderAll();
  if (view.language !== getLanguage() && !view.busy) await run(() => api.speciesList(getLanguage()));
}

export function forgetSpecies() {
  view.language = null;
}

export function reloadSpecies() {
  forgetSpecies();
  if (!$("speciesView").hidden) showSpecies();
}

export function wireSpecies() {
  window.addEventListener("focus", reloadSpecies);
}

function openGuide() {
  const language = getLanguage();
  const folder = DOCS_LANGUAGES.includes(language) ? `${language}/` : "";
  openUrl(`${DOCS_URL}${folder}${GUIDE_PAGE}`).catch((failure) => showMessage(t("errorTitle"), String(failure)));
}

export function dropOnSpecies(event) {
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
  setEnabled: (id, enabled) => run(() => api.speciesSetEnabled(id, enabled, getLanguage())),
  move: (id, step) => run(() => api.speciesMove(id, step, getLanguage())),
  remove: (id) => run(() => api.speciesRemove(id, getLanguage())),
};

function install(path) {
  view.dragging = false;
  run(async () => {
    const data = await api.speciesInstall(path, getLanguage());
    toast({ title: t("species.title"), text: t("species.installed"), kind: "success" });
    return data;
  });
}

async function chooseZip() {
  const path = await pickFile(t("species.pickZip"), t("species.zipFilter"), ZIP_EXTENSIONS);
  if (path) install(path);
}

function renderAll() {
  renderToolbar();
  renderList();
  renderLoadReport($("speciesReport"), view.data?.report ?? null);
}

function renderToolbar() {
  const bar = $("speciesToolbar");
  if (!bar) return;
  bar.replaceChildren();
  add(
    bar,
    el(
      "button",
      { class: `dropzone compact${view.dragging ? " is-dragging" : ""}`, type: "button", disabled: view.busy, onclick: chooseZip },
      el("span", { class: "dropzone-title", text: view.dragging ? t("species.dropActive") : t(DROP_TITLE()) }),
      el("span", { class: "dropzone-hint", text: t("species.dropHint") }),
    ),
    row(
      button(t("species.install"), chooseZip, { kind: "primary", disabled: view.busy }),
      button(t("species.guide"), openGuide, { title: t("species.guideHint") }),
    ),
    view.failure ? el("p", { class: "warning", role: "alert", text: failureText(view.failure) }) : null,
  );
}

function renderList() {
  const list = $("speciesList");
  if (!list) return;
  const species = view.data?.species ?? [];
  list.replaceChildren(
    species.length
      ? el("ul", { class: "addon-list species-list", role: "list" }, ...speciesRows(species, { busy: view.busy, ...actions }))
      : el("p", { class: "muted", text: view.data ? t("species.empty") : t("species.loading") }),
  );
}

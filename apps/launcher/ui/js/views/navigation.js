import { CAPABILITY } from "../contract/capabilities.js";
import { showImages } from "../custom-images.js";
import { $, cssId } from "../dom.js";
import { forgetExpansions, showExpansions } from "../expansions/expansions-view.js";
import { t } from "../i18n.js";
import { can } from "../platform/platform.js";
import { closeSettings } from "../settings.js";
import * as slots from "../slots.js";
import { isFirstRun, slotContext } from "../state/selectors.js";
import { forgetSpecies, showSpecies } from "../species/species-view.js";
import { state } from "../state/state.js";
import { renderAddonsPill, renderNewsPill } from "./bottom-bar.js";
import { VIEW } from "./constants.js";
import { renderCards } from "./games.js";
import { renderNotice } from "./home/notice.js";
import { renderPills } from "./home/pills.js";
import { setPopup } from "./popups/popups.js";

const VIEW_SECTIONS = [
  ["homeView", (view) => view === VIEW.HOME],
  ["gamesView", (view) => view === VIEW.GAMES],
  ["imagesView", (view) => view === VIEW.IMAGES],
  ["speciesView", (view) => view === VIEW.SPECIES],
  ["expansionsView", (view) => view === VIEW.EXPANSIONS],
  ["addonView", (view) => slots.isAddonItem(view)],
];

const VIEW_DRAWS = {
  [VIEW.GAMES]: () => renderCards(() => selectView(VIEW.HOME)),
  [VIEW.IMAGES]: showImages,
  [VIEW.SPECIES]: showSpecies,
  [VIEW.EXPANSIONS]: showExpansions,
};

function renderHome() {
  const setup = isFirstRun();
  document.body.classList.toggle("is-first-run", setup);
  $("homeTitle").textContent = setup ? t("setupTitle") : t("games.base.name");
  $("homeLead").textContent = setup ? t("setupLead") : t("games.base.blurb");
  $("firstRun").hidden = !setup;
  $("dropHint").hidden = $("dropUnsupported").hidden = !can(CAPABILITY.DRAG_DROP_DISC);
  $("configureWrap").hidden = setup;
}

export function renderViews() {
  if (!state.status) return;
  for (const [id, shows] of VIEW_SECTIONS) $(id).hidden = !shows(state.view);
  $("dropOverlay").hidden = !state.dragging;
  VIEW_DRAWS[state.view]?.();
  renderHome();
  renderNotice();
  renderPills();
  renderAddonsPill();
  renderNewsPill();
}

export function selectView(id) {
  closeSettings();
  setPopup(null, false);
  if (id === VIEW.SPECIES) forgetSpecies();
  if (id === VIEW.EXPANSIONS) forgetExpansions();
  state.view = id;
  $("main").scrollTop = 0;
  renderViews();
  slots.render("tabs", slotContext());
  slots.render("sidebar", slotContext());
  const current = $("sidebar").querySelector('[aria-current="page"]');
  (current ?? $(`panel-${cssId(id)}`))?.focus();
}

import { CAPABILITY } from "../contract/capabilities.js";
import { showImages } from "../custom-images.js";
import { $, announce, topDialog } from "../dom.js";
import { forgetExpansions, showExpansions } from "../expansions/expansions-view.js";
import { t } from "../i18n.js";
import { TYPING_FIELDS } from "../input/constants.js";
import { can } from "../platform/platform.js";
import * as slots from "../slots.js";
import { isFirstRun, slotContext } from "../state/selectors.js";
import { forgetSpecies, showSpecies } from "../species/species-view.js";
import { state } from "../state/state.js";
import { renderAbout } from "./about.js";
import { VIEW } from "./constants.js";
import { renderCards } from "./games.js";
import { renderNotice } from "./home/notice.js";
import { renderPills } from "./home/pills.js";
import { renderHomeNews } from "./news/home-news.js";
import { setPopup } from "./popups/popups.js";

const VIEW_SECTIONS = [
  ["homeView", (view) => view === VIEW.HOME],
  ["gamesView", (view) => view === VIEW.GAMES],
  ["imagesView", (view) => view === VIEW.IMAGES],
  ["speciesView", (view) => view === VIEW.SPECIES],
  ["expansionsView", (view) => view === VIEW.EXPANSIONS],
  ["addonsView", (view) => view === VIEW.ADDONS],
  ["newsView", (view) => view === VIEW.NEWS],
  ["settingsView", (view) => view === VIEW.SETTINGS],
  ["aboutView", (view) => view === VIEW.ABOUT],
  ["addonView", (view) => slots.isAddonItem(view)],
];

const VIEW_DRAWS = {
  [VIEW.GAMES]: () => renderCards(() => selectView(VIEW.HOME)),
  [VIEW.IMAGES]: showImages,
  [VIEW.SPECIES]: showSpecies,
  [VIEW.EXPANSIONS]: showExpansions,
  [VIEW.ABOUT]: renderAbout,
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
  document.body.dataset.view = state.view;
  for (const [id, shows] of VIEW_SECTIONS) $(id).hidden = !shows(state.view);
  $("dropOverlay").hidden = !state.dragging;
  VIEW_DRAWS[state.view]?.();
  renderHome();
  renderNotice();
  renderPills();
  renderHomeNews();
}

// The focus stays on the sidebar while it is being walked; from anywhere else it goes to the section's title.
function focusSection() {
  const title = document.querySelector(".view:not([hidden]) h1");
  const at = document.activeElement;
  if (at?.matches(".side-item") && at.offsetParent) announce(title.textContent);
  else title.focus({ preventScroll: true });
}

export function selectView(id) {
  setPopup(null, false);
  if (id === VIEW.SPECIES) forgetSpecies();
  if (id === VIEW.EXPANSIONS) forgetExpansions();
  state.view = id;
  $("main").scrollTop = 0;
  renderViews();
  slots.renderAll(slotContext());
  focusSection();
}

export function wireHomeKey() {
  document.addEventListener("keydown", (e) => {
    if (e.key !== "Escape" || e.defaultPrevented || topDialog() || e.target.matches?.(TYPING_FIELDS)) return;
    if (state.view === VIEW.HOME || !$("autostart").hidden) return;
    e.preventDefault();
    selectView(VIEW.HOME);
  });
}

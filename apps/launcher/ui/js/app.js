import { initAddonLibrary } from "./addon-library.js";
import { initAddons } from "./addons.js";
import { onDragDrop } from "./api.js";
import { initAutoStart } from "./autostart/overlay.js";
import { listenToBackend } from "./backend-events.js";
import { boot } from "./boot-sequence.js";
import { wireExpansions } from "./expansions/expansions-view.js";
import { getLanguage, t } from "./i18n.js";
import { initInput } from "./input/index.js";
import { showMessage, wireMessageDialog } from "./messages/message-dialog.js";
import { bindCapabilities } from "./platform/capabilities.js";
import { setRedraw } from "./redraw.js";
import { mountSettings } from "./settings.js";
import { wireSpecies } from "./species/species-view.js";
import { registerSettingsSections } from "./settings/sections/index.js";
import { state } from "./state/state.js";
import { wireAbout } from "./views/about.js";
import { wireDiscord } from "./views/community.js";
import { mountAddonPages } from "./views/addon-pages.js";
import { onDrag } from "./views/drag-drop.js";
import { wireActionBar } from "./views/home/action-bar.js";
import { renderPills } from "./views/home/pills.js";
import { selectView } from "./views/navigation.js";
import { mountNewsCards } from "./views/news/news-cards.js";
import { registerNewsItems } from "./views/news/news-items.js";
import { registerAddonsPopover } from "./views/popups/addons-popover.js";
import { registerConfigureMenu, wireConfigureMenu } from "./views/popups/configure-menu.js";
import { registerNewsPanel } from "./views/popups/news-panel.js";
import { wirePopups } from "./views/popups/popups.js";
import { renderAll } from "./views/render-all.js";
import { mountSidebar, registerSidebar, wireRail } from "./views/sidebar.js";

function registerBuiltIns() {
  registerSidebar();
  registerNewsItems();
  registerSettingsSections();
}

function mountSlots() {
  mountSidebar();
  mountAddonPages();
  mountNewsCards();
  mountSettings();
}

function wireControls() {
  wireAbout();
  wireDiscord();
  wireMessageDialog();
  wireActionBar();
  registerConfigureMenu();
  registerAddonsPopover();
  registerNewsPanel();
  wireConfigureMenu();
  wirePopups();
  wireRail();
}

async function start() {
  bindCapabilities(() => state.status?.capabilities);
  setRedraw(renderAll);
  registerBuiltIns();
  mountSlots();
  initAddons({ language: getLanguage, selectTab: selectView, changed: () => renderAll(), t });
  initAddonLibrary({ message: showMessage, redraw: () => renderAll() });
  wireControls();
  initAutoStart();
  wireSpecies();
  wireExpansions();
  initInput(() => renderPills());
  await listenToBackend();
  await onDragDrop(onDrag);
  await boot();
}

start().catch((error) => showMessage(t("errorTitle"), String(error)));

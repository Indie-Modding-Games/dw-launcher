import { installAddonFrom, setAddonDragging } from "../addon-library.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { dropOnImages } from "../custom-images.js";
import { dropOnExpansions } from "../expansions/expansions-view.js";
import { can } from "../platform/platform.js";
import { redraw } from "../redraw.js";
import { always, firstMatch } from "../rules.js";
import { activeSettingsTab, SETTINGS_TAB, settingsOpen } from "../settings.js";
import { discNeeded, isBusy } from "../state/selectors.js";
import { state } from "../state/state.js";
import { dropOnSpecies } from "../species/species-view.js";
import { installFrom } from "../tasks/disc.js";
import { VIEW } from "./constants.js";

const DRAG = Object.freeze({ ENTER: "enter", OVER: "over", LEAVE: "leave", DROP: "drop" });

const hovering = (event) => event.type === DRAG.ENTER || event.type === DRAG.OVER;
const droppedPath = (event) => event.paths?.[0];

function dropAddon(event) {
  if (hovering(event)) setAddonDragging(true);
  else if (event.type === DRAG.LEAVE) setAddonDragging(false);
  else if (event.type === DRAG.DROP) {
    setAddonDragging(false);
    installAddonFrom(droppedPath(event));
  }
}

function dropImages(event) {
  if (event.type === DRAG.DROP) dropOnImages(droppedPath(event));
}

function setDragging(on) {
  state.dragging = on;
  redraw();
}

function dropDisc(event) {
  if (hovering(event)) {
    if (!state.dragging) setDragging(true);
  } else if (event.type === DRAG.LEAVE) {
    setDragging(false);
  } else if (event.type === DRAG.DROP) {
    setDragging(false);
    const path = droppedPath(event);
    if (path) installFrom(path);
  }
}

const acceptsDisc = () => can(CAPABILITY.DRAG_DROP_DISC) && !isBusy() && discNeeded();

const DROP_TARGETS = [
  { when: () => settingsOpen() && activeSettingsTab() === SETTINGS_TAB.ADDONS, handle: dropAddon },
  { when: () => state.view === VIEW.IMAGES, handle: dropImages },
  { when: () => state.view === VIEW.SPECIES, handle: dropOnSpecies },
  { when: () => state.view === VIEW.EXPANSIONS, handle: dropOnExpansions },
  { when: acceptsDisc, handle: dropDisc },
  { when: always, handle: () => {} },
];

export const onDrag = (event) => firstMatch(DROP_TARGETS).handle(event);

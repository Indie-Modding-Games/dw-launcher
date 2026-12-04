import { api } from "../api.js";
import { syncAppearance } from "../appearance/sync.js";
import { $ } from "../dom.js";
import { pickLanguage, setLanguage } from "../i18n.js";
import { showFailure } from "../messages/failures.js";
import { redraw } from "../redraw.js";
import { state } from "../state/state.js";

const STILL_CLASS = "has-still";

async function chooseSystemLanguage() {
  const system = pickLanguage(navigator.languages?.length ? navigator.languages : [navigator.language]);
  try {
    state.status = await api.setLanguage(system);
  } catch {
    state.status = { ...state.status, language: system };
  }
}

async function loadBackground() {
  const still = await api.background();
  if (still) {
    const backdrop = $("backdropArt");
    backdrop.style.setProperty("background-image", `url("${still}")`);
    backdrop.classList.add(STILL_CLASS);
  }
  state.backgroundLoaded = true;
}

function forgetBackground() {
  state.backgroundLoaded = false;
  $("backdropArt").classList.remove(STILL_CLASS);
  $("backdropArt").style.removeProperty("background-image");
}

export async function refresh() {
  state.status = await api.status();
  syncAppearance(state.status);
  if (!state.status.language) await chooseSystemLanguage();
  setLanguage(state.status.language);
  if (state.status.content_installed && !state.backgroundLoaded) await loadBackground();
  redraw();
}

export async function settingCall(work, reloadBackground = false) {
  try {
    state.status = await work();
    if (reloadBackground) {
      forgetBackground();
      state.update = null;
    }
    await refresh();
  } catch (failure) {
    showFailure(failure);
  }
}

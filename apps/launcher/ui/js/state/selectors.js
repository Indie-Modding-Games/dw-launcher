import { getLanguage } from "../i18n.js";
import { state } from "./state.js";

export const isBusy = () => Boolean(state.task);

export const gameRunning = () => Boolean(state.status?.game_running);

export const isFirstRun = () => !state.status?.content_installed;

export const isReady = () => Boolean(state.status?.content_installed && state.status?.game);

export const discNeeded = () =>
  !state.status?.content_installed || state.discMoved !== null || Boolean(state.status?.content_outdated);

export function slotContext() {
  const s = state.status;
  return {
    language: getLanguage(),
    ready: isReady(),
    gameVersion: s?.game?.version ?? null,
    gameRunning: gameRunning(),
    busy: isBusy(),
  };
}

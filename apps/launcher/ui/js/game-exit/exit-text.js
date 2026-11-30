import { t } from "../i18n.js";
import { STEP_MODES } from "../requirements/constants.js";
import { always, firstMatch } from "../rules.js";
import { EXIT_REASON, LAUNCH_PATH, LOST_REASONS, PATH_SEPARATOR, REQUIREMENTS_PATH } from "./constants.js";

const path = (keys) => keys.map((key) => t(key)).join(PATH_SEPARATOR);
const sentences = (...lines) => lines.join(" ");
const nextStep = (exit) => t("gameNextStep", { mode: t(STEP_MODES[exit.next_step]), where: path(REQUIREMENTS_PATH) });
const lost = (exit) => LOST_REASONS.has(exit.reason);

function adviceTitle(exit) {
  if (exit.reason === EXIT_REASON.GRAPHICS_START) return t("gameStartTitle");
  return t(lost(exit) ? "gameLostTitle" : "gameFailedTitle");
}

function deviceLostBody(exit) {
  const lines = [t("gameLostBody")];
  if (exit.offer_compatible) lines.push(t("gameLostCompatible", { mode: t("req.vulkan12Title"), where: path(REQUIREMENTS_PATH) }));
  if (exit.offer_software) lines.push(t("gameLostSoftware", { mode: t("s.launchModeSoftware"), where: path(LAUNCH_PATH) }));
  return sentences(...lines);
}

const EXIT_TEXTS = [
  { when: (exit) => exit.advice?.length, build: (exit) => [adviceTitle(exit), exit.next_step ? nextStep(exit) : ""] },
  {
    when: (exit) => exit.next_step,
    build: (exit) => [t(lost(exit) ? "gameLostTitle" : "gameStartTitle"), sentences(t(lost(exit) ? "gameLostEarlyBody" : "gameStartBody"), nextStep(exit))],
  },
  { when: (exit) => exit.reason === EXIT_REASON.GRAPHICS_START, build: () => [t("gameStartTitle"), sentences(t("gameStartBody"), t("gameStartLast"))] },
  { when: (exit) => exit.reason === EXIT_REASON.DEVICE_LOST, build: (exit) => [t("gameLostTitle"), deviceLostBody(exit)] },
  { when: (exit) => exit.reason === EXIT_REASON.WINDOWS_HANG, build: () => [t("gameHangTitle"), t("gameHangBody")] },
  {
    when: always,
    build: (exit) => [t("gameFailedTitle"), exit.code == null ? t("gameFailedSignal") : t("gameFailedBody", { code: exit.code })],
  },
];

export const exitText = (exit) => firstMatch(EXIT_TEXTS, exit).build(exit);

import { formatBytes, t, textOr } from "../../i18n.js";
import { isAndroid } from "../../platform/platform.js";
import { always, firstMatch } from "../../rules.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { chooseDisc, reextract } from "../../tasks/disc.js";
import { play } from "../../tasks/play.js";
import { updateGame } from "../../updates/check.js";

const LOADING_LABEL = "…";

// A click hands its event: the home page plays the first game.
const playFirstGame = () => play();

const busyAction = () => ({ label: textOr(`busy.${state.task.task}`, t("busy.other")), disabled: true });

function updateAction(s) {
  const size = state.update.download_bytes;
  return {
    label: size ? t("btnUpdate", { size: formatBytes(size) }) : t("btnUpdateNoSize"),
    update: true,
    run: updateGame,
    secondary: s.game ? { label: t("playWithoutUpdate"), run: playFirstGame } : null,
  };
}

const installAction = () => ({ label: t("btnInstall"), run: chooseDisc });

const MAIN_ACTIONS = [
  { when: (s) => !s, build: () => ({ label: LOADING_LABEL, disabled: true }) },
  { when: isBusy, build: busyAction },
  { when: (s) => s.game_running, build: () => ({ label: t("btnPlaying"), disabled: true }) },
  { when: (s) => isAndroid() && !s.game, build: () => ({ label: t("android.getGame"), run: chooseDisc }) },
  { when: (s) => !s.content_installed || state.discMoved !== null, build: installAction },
  { when: (s) => s.content_outdated, build: () => ({ label: t("btnReadAgain"), run: reextract }) },
  { when: (s) => state.update?.game_update && s.signing_ready, build: updateAction },
  { when: (s) => !s.game, build: installAction },
  { when: (s) => s.game_available === false, build: () => ({ label: t("btnUnavailable"), disabled: true }) },
  { when: always, build: () => ({ label: t("btnPlay"), run: playFirstGame }) },
];

export const mainAction = () => firstMatch(MAIN_ACTIONS, state.status).build(state.status);

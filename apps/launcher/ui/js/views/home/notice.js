import { api } from "../../api.js";
import { setView, addonsView } from "../../addons.js";
import { setSafeMode } from "../../addon-library.js";
import { FAILURE } from "../../contract/failure-codes.js";
import { button, row } from "../../controls.js";
import { $, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { redraw } from "../../redraw.js";
import { REQUIREMENT_NOTICES } from "../../requirements/notices.js";
import { firstMatch } from "../../rules.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { launcherLater, restartLauncher } from "../../updates/launcher.js";
import { dropzoneButton } from "./dropzone.js";

async function keepAddons() {
  setView(await api.addonsDismissCrash());
  redraw();
}

function crashNotice() {
  return {
    title: t("crashTitle"),
    body: t("crashBody"),
    actions: row(button(t("crashSafe"), () => setSafeMode(true), { kind: "primary" }), button(t("crashKeep"), keepAddons)),
  };
}

function discMovedNotice() {
  return {
    title: t("discMovedTitle"),
    body: state.discMoved ? t("discMovedBody", { path: state.discMoved }) : t("discMovedNone"),
    content: dropzoneButton(),
  };
}

function launcherReadyNotice() {
  const playing = state.status.game_running;
  return {
    title: t("launcherReadyTitle", { version: state.status.launcher_ready }),
    body: playing ? t("launcherReadyPlaying") : t("launcherReadyBody"),
    actions: row(
      button(t("launcherRestart"), restartLauncher, { kind: "primary", disabled: playing || isBusy() }),
      button(t("launcherLater"), launcherLater),
    ),
  };
}

const crashed = () => {
  const addons = addonsView();
  return addons.crashed_last_time && !addons.safe_mode;
};

const NOTICES = [
  { when: crashed, build: crashNotice },
  { when: () => state.discMoved !== null, build: discMovedNotice },
  ...REQUIREMENT_NOTICES,
  { when: () => state.status.content_outdated, build: () => ({ title: t("outdatedTitle"), body: t("outdatedBody") }) },
  { when: () => state.status.launcher_ready && !state.launcherLater, build: launcherReadyNotice },
  {
    when: () => state.status.content_installed && state.status.game_available === false,
    build: () => ({ title: t("unavailableTitle"), body: t(`failure.${FAILURE.GAME_UNAVAILABLE}`) }),
  },
];

export function renderNotice() {
  const box = $("notice");
  box.replaceChildren();
  const notice = firstMatch(NOTICES)?.build();
  box.hidden = !notice?.title;
  if (!notice?.title) return;
  box.append(el("h2", { text: notice.title }));
  if (notice.body) box.append(el("p", { text: notice.body }));
  if (notice.content) box.append(notice.content);
  if (notice.actions) box.append(notice.actions);
}

import { row } from "../controls.js";
import { $ } from "../dom.js";
import { t } from "../i18n.js";
import { showMessage } from "../messages/message-dialog.js";
import { byDevice } from "../platform/platform.js";
import { UNKNOWN_VALUE } from "../requirements/constants.js";
import { state } from "../state/state.js";
import { discordButton } from "./community.js";

const ABOUT = byDevice({
  android: { body: "android.aboutBody", keys: "android.aboutKeys" },
  other: { body: "about.body", keys: "about.keys" },
});

function showAbout() {
  const s = state.status;
  const texts = ABOUT();
  const values = { launcher: s?.launcher_version ?? UNKNOWN_VALUE, game: s?.game?.version ?? t("s.none"), platform: s?.platform ?? UNKNOWN_VALUE };
  showMessage(t("about.title"), `${t(texts.body, values)}\n\n${t(texts.keys)}`, null, row(discordButton()));
}

export function wireAbout() {
  $("aboutButton").addEventListener("click", showAbout);
}

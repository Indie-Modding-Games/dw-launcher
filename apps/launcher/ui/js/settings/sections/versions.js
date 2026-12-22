import { button, row } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { ROLLBACK } from "../../rollback/rollback.js";
import { gameRunning, isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { VIEW } from "../../views/constants.js";
import { selectView } from "../../views/navigation.js";
import { SETTINGS_TAB } from "../constants.js";
import { versionText } from "../../updates/version-text.js";

const fact = (label, value) => [el("dt", { text: label }), el("dd", { text: value })];

function rollbackFromSettings() {
  selectView(VIEW.HOME);
  ROLLBACK().runFromSettings();
}

function fill(box) {
  const s = state.status;
  const rollback = ROLLBACK();
  add(
    box,
    el(
      "dl",
      { class: "facts" },
      ...fact(t("s.factLauncher"), s.launcher_version),
      ...fact(t("s.factGame"), versionText(s.game?.version) || t("s.none")),
      ...fact(t("s.factExtractor"), String(s.game?.extractor_version ?? t("s.none"))),
      ...fact(t("s.factPlatform"), s.platform),
    ),
    el("p", { text: s.has_previous ? t(rollback.settingsBody) : t("s.rollbackNone") }),
    s.has_previous ? row(button(t(rollback.settingsButton), rollbackFromSettings, { disabled: isBusy() || gameRunning() })) : null,
  );
}

export const versionsSection = { id: "versions", tab: SETTINGS_TAB.UPDATES, order: 10, title: "s.versionsTitle", fill };

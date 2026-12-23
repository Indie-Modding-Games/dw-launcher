import { TONE } from "../controls.js";
import { failureText, formatDateTime, t } from "../i18n.js";
import { always, firstMatch } from "../rules.js";
import { state } from "../state/state.js";
import { CHECK_OUTCOME, MS_PER_SECOND } from "./constants.js";
import { versionText } from "./version-text.js";

const whatChanged = (last) =>
  [
    last.launcher ? t("s.updatesWhatLauncher", { version: last.launcher }) : null,
    last.game ? t("s.updatesWhatGame", { version: versionText(last.game) }) : null,
  ].filter(Boolean).join(", ");

const OUTCOME_LINES = {
  [CHECK_OUTCOME.UPDATED]: (last) => ({ text: t("s.updatesUpdated", { what: whatChanged(last) }), tone: TONE.ACCENT }),
  [CHECK_OUTCOME.AVAILABLE]: (last) => ({ text: t("s.updatesAvailable", { what: whatChanged(last) }), tone: TONE.ACCENT }),
  [CHECK_OUTCOME.FAILED]: (last) => ({
    text: t("s.updatesFailed", { reason: failureText({ code: last.code, detail: last.detail ?? "" }) }),
    tone: TONE.WARNING,
    failed: true,
  }),
};

const latestLine = () => ({ text: t("s.updatesLatest"), tone: TONE.MUTED });

function checkedLine(last) {
  const when = t("s.updatesWhen", { when: formatDateTime(new Date(last.at * MS_PER_SECOND)) });
  return { ...(OUTCOME_LINES[last.outcome] ?? latestLine)(last), when };
}

const LINES = [
  { when: () => state.checking, build: () => ({ text: t("s.updatesChecking"), tone: TONE.MUTED }) },
  { when: () => state.launcherInstalling, build: () => ({ text: t("launcherInstalling"), tone: TONE.ACCENT }) },
  { when: (last) => !last?.at, build: () => ({ text: t("s.updatesNever"), tone: TONE.MUTED }) },
  { when: always, build: checkedLine },
];

export const lastCheckLine = (s) => firstMatch(LINES, s.last_check).build(s.last_check);

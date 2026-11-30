import { api } from "../api.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { ask, el } from "../dom.js";
import { t } from "../i18n.js";
import { checkPacks } from "../packs/packs.js";
import { byCapability } from "../platform/platform.js";
import { runTask } from "../tasks/run-task.js";

const rollbackGame = () => runTask(() => api.rollbackGame());

async function rollbackPacks() {
  await runTask(() => api.rollbackPacks());
  await checkPacks();
}

const confirmed = (texts) =>
  ask({ title: t(texts.askTitle), body: el("p", { text: t(texts.askBody) }), ok: t("cfg.rollbackOk"), cancel: t("cfg.cancel") });

async function askThen(texts, run) {
  if (await confirmed(texts)) await run();
}

const PACKS = {
  menuLabel: "cfg.rollbackPacks",
  settingsBody: "android.rollbackSettings",
  settingsButton: "android.rollbackButton",
  askTitle: "android.rollbackTitle",
  askBody: "android.rollbackBody",
};

const GAME = {
  menuLabel: "cfg.rollback",
  settingsBody: "s.rollbackBody",
  settingsButton: "s.rollback",
  askTitle: "cfg.rollbackTitle",
  askBody: "cfg.rollbackBody",
};

export const ROLLBACK = byCapability(CAPABILITY.TEAM_PACKS, {
  on: { ...PACKS, run: () => askThen(PACKS, rollbackPacks), runFromSettings: () => askThen(PACKS, rollbackPacks) },
  off: { ...GAME, run: () => askThen(GAME, rollbackGame), runFromSettings: rollbackGame },
});

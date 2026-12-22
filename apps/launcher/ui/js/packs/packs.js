import { api } from "../api.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { FAILURE } from "../contract/failure-codes.js";
import { TONE } from "../controls.js";
import { toast } from "../dom.js";
import { failureText, formatBytes, t } from "../i18n.js";
import { handleFailure, showFailureUnless } from "../messages/failures.js";
import { can } from "../platform/platform.js";
import { redraw } from "../redraw.js";
import { always, firstMatch } from "../rules.js";
import { state } from "../state/state.js";
import { runTask } from "../tasks/run-task.js";
import { versionText } from "../updates/version-text.js";

const MANUAL_CHECK_FAILURES = showFailureUnless(FAILURE.NO_ANDROID_PACK);

const failureTone = (failure) => (failure.code === FAILURE.NO_ANDROID_PACK ? TONE.MUTED : TONE.WARNING);

const LINES = [
  { when: () => state.packsChecking, build: () => ({ text: t("s.updatesChecking"), tone: TONE.MUTED }) },
  { when: () => state.packsFailure, build: () => ({ text: failureText(state.packsFailure), tone: failureTone(state.packsFailure) }) },
  { when: () => state.packs?.available, build: () => ({ text: t("phone.packsNew", { version: versionText(state.packs.version), size: formatBytes(state.packs.bytes) }), tone: TONE.ACCENT }) },
  { when: () => state.packs, build: () => ({ text: t("phone.packsLatest"), tone: TONE.MUTED }) },
  { when: always, build: () => ({ text: t("s.updatesNever"), tone: TONE.MUTED }) },
];

export const packsLine = () => firstMatch(LINES).build();

export async function downloadPacks({ quiet = false } = {}) {
  if (state.task) return;
  await runTask(() => api.updatePacks(), { recheck: false, quiet });
  await checkPacks({ download: false });
  if (state.packs && !state.packs.available && !state.packsFailure) toast({ text: t("phone.packsDone"), kind: "success" });
}

export async function checkPacks({ manual = false, download = true } = {}) {
  if (!can(CAPABILITY.TEAM_PACKS) || state.packsChecking) return;
  state.packsChecking = true;
  redraw();
  try {
    state.packs = await api.checkPacks();
    state.packsFailure = null;
    if (download && state.packs.download_now && !state.task) {
      state.packsChecking = false;
      await downloadPacks({ quiet: true });
    }
  } catch (failure) {
    state.packs = null;
    state.packsFailure = failure;
    if (manual) handleFailure(MANUAL_CHECK_FAILURES, failure);
  } finally {
    state.packsChecking = false;
    redraw();
  }
}

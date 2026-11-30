import { api } from "../../api.js";
import { rememberAutoStart } from "../../autostart/memory.js";
import { CAPABILITY } from "../../contract/capabilities.js";
import { button, labeledRow, optionsOf, row, statusLine, switchRow } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { checkPacks, packsLine } from "../../packs/packs.js";
import { byCapability, ifCan } from "../../platform/platform.js";
import { SETTINGS_TAB } from "../../settings.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { settingCall } from "../../status/refresh.js";
import { changeChannel } from "../../updates/channel.js";
import { checkUpdates } from "../../updates/check.js";
import { AUTO_UPDATE, UPDATE_CHANNEL } from "../../updates/constants.js";
import { lastCheckLine } from "../../updates/last-check.js";

const CHANNEL_LABELS = Object.freeze({ [UPDATE_CHANNEL.STABLE]: "s.channelStable", [UPDATE_CHANNEL.TESTING]: "s.channelTesting" });

const toggle = (id, label, hint, checked, change) => switchRow(id, label, hint, checked, (on) => settingCall(() => change(on)));

function channelRow(s) {
  const channel = el("select", { id: "updateChannel", class: "compact", onchange: (e) => changeChannel(e.target.value) }, ...optionsOf(CHANNEL_LABELS));
  channel.value = s.update_channel;
  channel.disabled = state.checking || isBusy() || state.launcherInstalling;
  return labeledRow("updateChannel", t("s.channel"), t("s.channelHint"), channel);
}

async function setAutoStart(on) {
  const status = await api.setAutoStart(on);
  rememberAutoStart(on);
  return status;
}

function phoneUpdates(box, s) {
  const line = packsLine();
  add(
    box,
    toggle("autoStart", t("phone.autoTitle"), t("phone.autoHint"), s.auto_start, setAutoStart),
    toggle("downloadOnNotice", t("phone.noticeTitle"), t("phone.noticeHint"), s.download_on_notice, (on) => api.setDownloadOnNotice(on)),
    channelRow(s),
    row(
      button(t("s.updatesNow"), () => checkPacks({ manual: true }), { disabled: state.packsChecking || isBusy() }),
      statusLine(line.tone, line.text),
    ),
  );
}

const launcherToggle = (s) =>
  toggle("autoLauncher", t("s.autoLauncher"), s.launcher_replaceable ? t("s.autoLauncherHint") : t("s.autoLauncherManual"), s.auto_update_launcher, (on) =>
    api.setAutoUpdate(AUTO_UPDATE.LAUNCHER, on),
  );

const gameToggle = (s) => toggle("autoGame", t("s.autoGame"), t("s.autoGameHint"), s.auto_update_game, (on) => api.setAutoUpdate(AUTO_UPDATE.GAME, on));

function desktopUpdates(box, s) {
  const last = lastCheckLine(s);
  add(
    box,
    toggle("autoUpdates", t("s.updatesAuto"), t("s.updatesAutoHint"), s.check_updates, (on) => api.setCheckUpdates(on)),
    ifCan(CAPABILITY.LAUNCHER_SELF_REPLACE, () => launcherToggle(s)),
    ifCan(CAPABILITY.GAME_PACKAGE_UPDATE, () => gameToggle(s)),
    channelRow(s),
    row(
      button(last.failed ? t("s.updatesRetry") : t("s.updatesNow"), () => checkUpdates(), { disabled: state.checking || isBusy() || state.launcherInstalling }),
      statusLine(last.tone, last.text),
    ),
    last.when ? el("p", { class: "muted small", text: last.when }) : null,
    s.signing_ready ? null : el("p", { class: "warning", text: t("s.updatesNoKey") }),
  );
}

const UPDATES = byCapability(CAPABILITY.TEAM_PACKS, { on: phoneUpdates, off: desktopUpdates });

const fill = (box) => UPDATES()(box, state.status);

export const updatesSection = { id: "updates", tab: SETTINGS_TAB.UPDATES, order: 0, title: "s.updatesTitle", fill };

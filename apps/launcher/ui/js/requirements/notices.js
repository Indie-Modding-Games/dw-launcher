import { button, row } from "../controls.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { formatBytes, t } from "../i18n.js";
import { ifCan, isAndroid } from "../platform/platform.js";
import { openSettings } from "../settings.js";
import { state } from "../state/state.js";
import { adviceBlock } from "./advice.js";
import { againButton, compatButton, compatOkButton, driverButtons } from "./buttons.js";
import { compatRescues } from "./check.js";
import { GRAPHICS, OS } from "./constants.js";
import { gpuName } from "./gpu-text.js";
import { hideTip, tipSeen } from "./gpu-tip.js";
import { phoneTitle, rescueText } from "./phone.js";

const SETTINGS_TAB = "general";

const graphicsOf = () => state.requirements.graphics;
const kind = () => graphicsOf()?.graphics;
const installing = () => !state.status.content_installed || state.status.content_outdated;
const rescues = () => compatRescues(graphicsOf(), state.status);

function lacksSpace() {
  const space = state.requirements.space;
  return (installing() && !space.install_ok) || !space.play_ok;
}

const rescueBody = (text, advice, rescue) => {
  const mode = rescue ? rescueText() : null;
  if (advice) return mode;
  return rescue ? `${text} ${mode}` : text;
};

const driversUnless = (advice) => (advice ? [] : driverButtons(state.requirements));

const installText = () => (isAndroid() ? "phone.spaceInstall" : "req.spaceInstallBody");

function spaceNotice() {
  const space = state.requirements.space;
  const needed = installing() ? space.install_needed : space.play_needed;
  return {
    title: t("req.spaceTitle"),
    body: t(installing() ? installText() : "req.spacePlayBody", { needed: formatBytes(needed), folder: space.folder, free: formatBytes(space.free ?? 0), again: t("req.again") }),
    actions: row(againButton(true), ifCan(CAPABILITY.DATA_FOLDER_CHANGE, () => button(t("req.changeFolder"), () => openSettings(SETTINGS_TAB)))),
  };
}

function blockedText(graphics) {
  if (isAndroid()) return t("phone.gpuWhyUnknown");
  return t(state.requirements.os === OS.LINUX ? "req.blockedBodyLinux" : "req.blockedBody", { gpu: gpuName(graphics) });
}

function blockedNotice() {
  const graphics = graphicsOf();
  const advice = adviceBlock(graphics);
  const rescue = rescues();
  return {
    title: isAndroid() ? phoneTitle(graphics) : t("req.blockedTitle"),
    body: rescueBody(blockedText(graphics), advice, rescue),
    content: advice,
    actions: row(...(rescue ? [compatButton(), againButton()] : [againButton(true)]), ...driversUnless(advice)),
  };
}

function compatibleNotice() {
  const graphics = graphicsOf();
  const advice = adviceBlock(graphics);
  return {
    title: t("req.compatCardTitle"),
    body: advice ? null : t("req.compatCardBody", { gpu: gpuName(graphics) }),
    content: advice,
    actions: row(compatOkButton(), ...driversUnless(advice), againButton()),
  };
}

const FALLBACK_BODY = { [GRAPHICS.FALLBACK]: "req.compatBody", [GRAPHICS.SOFTWARE]: "req.compatSoftwareBody" };

function fallbackNotice() {
  const graphics = graphicsOf();
  const advice = adviceBlock(graphics);
  const rescue = rescues();
  return {
    title: t("req.compatTitle"),
    body: rescueBody(t(FALLBACK_BODY[graphics.graphics], { gpu: gpuName(graphics) }), advice, rescue),
    content: advice,
    actions: row(rescue ? compatButton() : null, compatOkButton(!rescue), ...driversUnless(advice), againButton()),
  };
}

function cardTipNotice() {
  const graphics = graphicsOf();
  return {
    title: t("why.cardTitle"),
    body: null,
    content: adviceBlock(graphics),
    actions: row(compatOkButton(true, () => hideTip(graphics))),
  };
}

const checked = () => Boolean(state.requirements && state.status && !state.task);
const unseen = () => !state.compatSeen;
const requirement = (when, build) => ({ when: () => checked() && when(), build });

export const REQUIREMENT_NOTICES = [
  requirement(lacksSpace, spaceNotice),
  requirement(() => kind() === GRAPHICS.BLOCKED, blockedNotice),
  requirement(() => kind() === GRAPHICS.COMPATIBLE && unseen(), compatibleNotice),
  requirement(() => kind() in FALLBACK_BODY && unseen(), fallbackNotice),
  requirement(() => kind() === GRAPHICS.HARDWARE && graphicsOf().advice?.length > 0 && unseen() && !tipSeen(graphicsOf()), cardTipNotice),
];

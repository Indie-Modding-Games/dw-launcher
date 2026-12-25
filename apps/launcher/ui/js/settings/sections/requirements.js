import { api } from "../../api.js";
import { CAPABILITY } from "../../contract/capabilities.js";
import { button, row, statusLine, switchRow, TONE } from "../../controls.js";
import { add, el } from "../../dom.js";
import { formatBytes, t } from "../../i18n.js";
import { byCapability, isAndroid } from "../../platform/platform.js";
import { adviceBlock } from "../../requirements/advice.js";
import { againButton, compatButton, driverButtons } from "../../requirements/buttons.js";
import { compatRescues, setCompatibility } from "../../requirements/check.js";
import { DRIVER_HELP_KINDS, FIRST_GRAPHICS_STEP, GRAPHICS, GRAPHICS_SWITCH, STEP_MODES } from "../../requirements/constants.js";
import { driverText, gpuName, phoneGpuLine } from "../../requirements/gpu-text.js";
import { checkingText, rescueText } from "../../requirements/phone.js";
import { SETTINGS_TAB } from "../constants.js";
import { state } from "../../state/state.js";
import { settingCall } from "../../status/refresh.js";
import { LAUNCH_MODE } from "./launch-modes.js";

const GPU_LINES = {
  [GRAPHICS.HARDWARE]: (req, g) => (req.phone ? phoneGpuLine(req.phone) : t("req.gpuHardware", { name: g?.gpu?.name ?? "", driver: driverText(g?.gpu) })),
  [GRAPHICS.COMPATIBLE]: (req, g) => t("req.gpuCompatible", { name: g?.gpu?.name ?? "", driver: driverText(g?.gpu) }),
  [GRAPHICS.SOFTWARE]: (req, g) => t("req.gpuSoftware", { gpu: gpuName(g) }),
  [GRAPHICS.FALLBACK]: (req, g) => t("req.gpuFallback", { gpu: gpuName(g) }),
  [GRAPHICS.BLOCKED]: (req, g) => (isAndroid() ? `${t("phone.gpuUnusable")}${gpuName(g)}` : t("req.gpuBlocked", { gpu: gpuName(g) })),
  [GRAPHICS.UNKNOWN]: (req, g) => (g ? t("req.gpuNoAnswer") : t("req.gpuUnknown")),
};

const GPU_TONES = { [GRAPHICS.HARDWARE]: TONE.ACCENT, [GRAPHICS.UNKNOWN]: TONE.MUTED };

function spaceLines(space) {
  const tone = space.install_ok && space.play_ok ? TONE.ACCENT : TONE.WARNING;
  const free = space.free == null ? t("req.spaceUnknown", { folder: space.folder }) : t("req.space", { folder: space.folder, free: formatBytes(space.free) });
  return [
    statusLine(tone, free),
    el("p", { class: "muted small", text: t("req.spaceNeeds", { install: formatBytes(space.install_needed), play: formatBytes(space.play_needed) }) }),
  ];
}

function gpuLine(req) {
  const kind = req.graphics?.graphics ?? GRAPHICS.UNKNOWN;
  return statusLine(GPU_TONES[kind] ?? TONE.WARNING, GPU_LINES[kind]?.(req, req.graphics));
}

function driverHelp(req) {
  const advice = adviceBlock(req.graphics ?? {});
  if (advice) return [advice];
  return DRIVER_HELP_KINDS.has(req.graphics?.graphics ?? GRAPHICS.UNKNOWN) ? [row(...driverButtons(req))] : [];
}

function graphicsHelp(req, s) {
  const graphics = req.graphics;
  const help = driverHelp(req);
  if (compatRescues(graphics, s)) help.push(el("p", { class: "muted small", text: rescueText() }), row(compatButton()));
  return help;
}

function stepHelp(s) {
  if (!s?.graphics_step || s.graphics_step === FIRST_GRAPHICS_STEP || s.launch_mode !== LAUNCH_MODE.AUTO) return [];
  return [
    statusLine(TONE.WARNING, t("req.stepLine", { mode: t(STEP_MODES[s.graphics_step]) })),
    row(button(t("req.stepReset"), () => settingCall(() => api.resetGraphicsStep()))),
  ];
}

const HELP = byCapability(CAPABILITY.DESKTOP_REQUIREMENTS, {
  on: { graphics: graphicsHelp, step: stepHelp },
  off: { graphics: graphicsHelp, step: () => [] },
});

const graphicsSwitch = (what) => (on) => settingCall(() => api.setGraphicsSwitch(what, on));

const switches = (s) => [
  switchRow("compatMode", t("req.vulkan12Title"), t("req.vulkan12Hint"), s.compatibility_mode, setCompatibility),
  switchRow("lowPerfMode", t("req.lowPerfTitle"), t("req.lowPerfHint"), s.low_performance_mode, graphicsSwitch(GRAPHICS_SWITCH.LOW_PERFORMANCE)),
];

function fill(box) {
  const req = state.requirements;
  const s = state.status;
  const help = HELP();
  const found = req ? [...spaceLines(req.space), gpuLine(req), ...help.graphics(req, s)] : [el("p", { class: "muted", text: checkingText() })];
  add(box, el("p", { text: t("req.body") }), ...found, ...help.step(s), ...(s ? switches(s) : []), row(againButton()));
}

export const requirementsSection = { id: "requirements", tab: SETTINGS_TAB.GENERAL, order: 20, title: isAndroid() ? "phone.reqTitle" : "req.title", fill };

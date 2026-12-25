import { api } from "../../api.js";
import { GRAPHICS_MODE } from "../../contract/graphics-modes.js";
import { button, labeledRow, optionsOf, row, statusLine, TONE } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { showFailure } from "../../messages/failures.js";
import { isAndroid } from "../../platform/platform.js";
import { redraw } from "../../redraw.js";
import { phoneGpuLine } from "../../requirements/gpu-text.js";
import { checkingText } from "../../requirements/phone.js";
import { SETTINGS_TAB } from "../constants.js";
import { gameRunning, isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { DEFAULT_SCREEN_KEY, MODE_LABELS, PRESET_DESCRIPTIONS, REASON_NOTES, SCREEN_KEYS } from "./phone-graphics-labels.js";

async function changeGraphics(mode) {
  try {
    const phone = await api.setGraphicsMode(mode);
    if (state.requirements && phone) state.requirements.phone = phone;
  } catch (failure) {
    showFailure(failure);
  }
  redraw();
}

function modeSelect(phone) {
  const select = el("select", { id: "gfxMode", class: "compact", onchange: (e) => changeGraphics(e.target.value) }, ...optionsOf(MODE_LABELS));
  select.value = phone.mode;
  select.disabled = isBusy() || gameRunning();
  return select;
}

function screenLine({ screen }) {
  const size = t(`phone.${SCREEN_KEYS[screen.kind] ?? DEFAULT_SCREEN_KEY}`, { width: screen.width, height: screen.height });
  return el("p", { class: "status-line muted", text: `${size} · ${Math.round(screen.refresh_hz)} Hz` });
}

function suggestionNotes({ suggestion }) {
  const tested = suggestion.provisional
    ? statusLine(TONE.WARNING, t("phone.gfxProvisional"), "note")
    : statusLine(TONE.ACCENT, t("phone.gfxTested"), null);
  return [tested, ...(REASON_NOTES[suggestion.reason] ?? []).map((key) => el("p", { class: "muted small", text: t(key) }))];
}

const waitingText = () => (state.checkingSystem || !state.requirements ? checkingText() : phoneGpuLine({}));

function fill(box) {
  const phone = state.requirements?.phone;
  if (!phone) {
    add(box, el("p", { class: "muted", text: waitingText() }));
    return;
  }
  const select = modeSelect(phone);
  add(
    box,
    el("p", { text: t("phone.gfxLead") }),
    screenLine(phone),
    labeledRow("gfxMode", t("phone.gfxMode"), t("phone.gfxInUse", { preset: t(MODE_LABELS[phone.preset]) }), select),
    el("p", { class: "muted small", text: t(PRESET_DESCRIPTIONS[phone.preset]) }),
    ...suggestionNotes(phone),
    phone.mode === GRAPHICS_MODE.AUTO ? null : row(button(t("phone.gfxBackToAuto"), () => changeGraphics(GRAPHICS_MODE.AUTO), { disabled: select.disabled })),
    el("p", { class: "muted small", text: t("phone.gfxNext") }),
  );
}

export const phoneGraphicsSection = { id: "phoneGraphics", tab: SETTINGS_TAB.GENERAL, order: 21, title: "phone.gfxTitle", fill, available: isAndroid };

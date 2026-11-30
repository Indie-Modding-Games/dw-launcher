import { CAPABILITY } from "../../contract/capabilities.js";
import { $ } from "../../dom.js";
import { t } from "../../i18n.js";
import { renderHints } from "../../input/index.js";
import { byCapability } from "../../platform/platform.js";
import { state } from "../../state/state.js";
import { DISC_IMAGES, UNSUPPORTED_LISTED } from "./drop-texts.js";

const LABELS = [
  ["rail", "aria-label", "nav.label"],
  ["aboutButton", "data-tip", "nav.about"],
  ["statusPills", "aria-label", "pill.label"],
  ["links", "aria-label", "links.label"],
  ["newsPanel", "aria-label", "newsTitle"],
];

const extensionList = (extensions) => extensions.map((e) => `.${e}`).join(", ");

function phoneTexts(s) {
  $("dropTitle").textContent = t(s.game ? "android.discHint" : "android.firstRunHint");
  $("dropHint").textContent = "";
  $("dropUnsupported").textContent = "";
  $("privacyBody").textContent = t("android.firstRunBody");
}

function discTexts({ formats }) {
  if (!formats) return;
  $("dropHint").textContent = t("dropHint", { images: DISC_IMAGES, archives: extensionList(formats.archives) });
  $("dropUnsupported").textContent = t("dropUnsupported", { unsupported: extensionList(formats.unsupported.slice(0, UNSUPPORTED_LISTED)) });
}

const DROP_TEXTS = byCapability(CAPABILITY.DRAG_DROP_DISC, { on: discTexts, off: phoneTexts });

export function renderStaticTexts() {
  for (const node of document.querySelectorAll("[data-text]")) node.textContent = t(node.dataset.text);
  for (const [id, attribute, key] of LABELS) $(id).setAttribute(attribute, t(key));
  $("dropOverlayText").textContent = t("dropActive");
  $("dropTitle").textContent = t("firstRunHint");
  renderHints();
  if (state.status) DROP_TEXTS()(state.status);
}

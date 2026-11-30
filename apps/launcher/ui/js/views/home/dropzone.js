import { el } from "../../dom.js";
import { t } from "../../i18n.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { chooseDisc } from "../../tasks/disc.js";
import { DROP_TITLE } from "./drop-texts.js";

export function dropzoneButton() {
  const button = el(
    "button",
    { class: `dropzone ${state.dragging ? "is-dragging" : ""}`, type: "button", onclick: chooseDisc },
    el("span", { class: "dropzone-title", text: state.dragging ? t("dropActive") : t(DROP_TITLE()) }),
  );
  button.disabled = isBusy();
  return button;
}

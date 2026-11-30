import { button, chip, pathLine, row } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { closeSettings, SETTINGS_TAB } from "../../settings.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { readDiscAgain } from "../../tasks/disc.js";

function readAgain() {
  closeSettings();
  readDiscAgain();
}

const source = (s) =>
  s.disc_source
    ? pathLine(s.disc_source, s.disc_source_exists ? null : chip("is-warning", t("s.discMissing")))
    : el("p", { class: "muted", text: t("s.discNone") });

function fill(box) {
  const s = state.status;
  add(box, el("p", { text: t("s.discLead") }), source(s), row(button(t("s.discAgain"), readAgain, { disabled: isBusy() || !s.game })));
}

export const discSection = { id: "disc", tab: SETTINGS_TAB.DISC, order: 0, title: "s.discTitle", fill };

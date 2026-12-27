import { api } from "../../api.js";
import { GAME_INTERFACE } from "../../contract/game-interface.js";
import { $, add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { gameRunning, isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { settingCall } from "../../status/refresh.js";
import { SETTINGS_TAB } from "../constants.js";

const CHOICES = [GAME_INTERFACE.CLASSIC, GAME_INTERFACE.NEW];

const cardId = (id) => `gameInterface-${id}`;

async function choose(id) {
  await settingCall(() => api.setGameInterface(id));
  $(cardId(id))?.focus();
}

const card = (id, chosen, disabled) =>
  el(
    "button",
    { class: "look-card is-described", type: "button", id: cardId(id), "aria-pressed": String(chosen), disabled, onclick: () => choose(id) },
    el("span", { class: "look-preview interface-preview", "data-interface": id, "aria-hidden": "true" }),
    el("span", { class: "look-name", text: t(`iface.${id}`) }),
    el("span", { class: "look-note", text: t(`iface.${id}Text`) }),
  );

function fill(box) {
  const current = state.status?.game_interface;
  if (!current) return;
  const locked = isBusy() || gameRunning();
  add(
    box,
    el("p", { text: t("iface.lead") }),
    el("div", { class: "look-grid is-pair", role: "group", "aria-label": t("iface.title") }, ...CHOICES.map((id) => card(id, id === current, locked))),
    gameRunning() ? el("p", { class: "muted small", text: t("iface.playing") }) : null,
    current === GAME_INTERFACE.OTHER ? el("p", { class: "muted small", text: t("iface.other") }) : null,
  );
}

// Only while the installed game brings both: an update or a rollback can change that.
const offered = () => Boolean(state.status?.game_interface);

export const gameInterfaceSection = { id: "gameInterface", tab: SETTINGS_TAB.GENERAL, order: 5, title: "iface.title", fill, shown: offered };

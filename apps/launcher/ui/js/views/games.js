import { emblem, GAMES } from "../art.js";
import { $, el } from "../dom.js";
import { t } from "../i18n.js";

const AVAILABLE_GAME = "base";
const CARD_ART_PX = 64;

function cardParts(game, available) {
  const art = el("div", { class: "game-card-art" });
  art.insertAdjacentHTML("afterbegin", emblem(game, CARD_ART_PX));
  return [
    art,
    el("h2", { text: t(`games.${game}.name`) }),
    el("p", { text: t(`games.${game}.blurb`) }),
    el("span", { class: "badge", text: available ? t("available") : t("soon") }),
  ];
}

function gameCard(game, open) {
  const available = game === AVAILABLE_GAME;
  const parts = cardParts(game, available);
  return available
    ? el("button", { class: "game-card is-active", type: "button", onclick: open }, ...parts)
    : el("div", { class: "game-card is-soon", "aria-disabled": "true" }, ...parts);
}

export function renderCards(open) {
  $("gameCards").replaceChildren(...GAMES.map((game) => el("li", {}, gameCard(game, open))));
}

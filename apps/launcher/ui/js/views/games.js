import { emblem, GAMES, picture } from "../art.js";
import { button } from "../controls.js";
import { $, el } from "../dom.js";
import { t } from "../i18n.js";
import { gameRunning, isBusy } from "../state/selectors.js";
import { state } from "../state/state.js";
import { chooseDisc } from "../tasks/disc.js";
import { play } from "../tasks/play.js";

const CARD_ART_PX = 64;
const FIRST_GAME = "base";

export const TILE = Object.freeze({ AVAILABLE: "available", NEEDS_DISC: "needs-disc", SOON: "soon" });

const BADGES = { [TILE.AVAILABLE]: "available", [TILE.NEEDS_DISC]: "needsDisc", [TILE.SOON]: "soon" };
const CLASSES = { [TILE.AVAILABLE]: "is-active", [TILE.NEEDS_DISC]: "is-locked", [TILE.SOON]: "is-soon" };

// The backend says each game's state from the content in place (games.rs); before it answers, only the first game
// counts as there.
export function tileState(game) {
  const tile = state.status?.games?.find((g) => g.id === game);
  if (tile) return tile.state;
  return game === FIRST_GAME ? TILE.AVAILABLE : TILE.SOON;
}

function cardArt(game) {
  const src = picture(game);
  if (src) return el("div", { class: "game-card-art has-picture" }, el("img", { src, alt: "", draggable: "false" }));
  const art = el("div", { class: "game-card-art" });
  art.insertAdjacentHTML("afterbegin", emblem(game, CARD_ART_PX));
  return art;
}

function cardParts(game) {
  return [
    cardArt(game),
    el("h2", { text: t(`games.${game}.name`) }),
    el("p", { text: t(`games.${game}.blurb`) }),
  ];
}

const badge = (tile) => el("span", { class: "badge", text: t(BADGES[tile]) });

// The card expansion plays from its tile, or reads its disc through the same reading as the first game's.
function cardAction(game, tile) {
  const blocked = isBusy() || gameRunning();
  if (tile === TILE.AVAILABLE) return [button(t("btnPlay"), () => play(game), { kind: "primary", disabled: blocked })];
  return [
    el("p", { class: "game-card-hint", text: t(`games.${game}.needsDisc`) }),
    button(t(`games.${game}.readDisc`), chooseDisc, { disabled: blocked }),
  ];
}

function gameCard(game, open) {
  const tile = tileState(game);
  const parts = cardParts(game);
  const classes = `game-card ${CLASSES[tile]}`;
  if (game === FIRST_GAME)
    return el("button", { class: `${classes} is-active`, type: "button", "data-game": game, onclick: open }, ...parts, badge(tile));
  if (tile === TILE.SOON) return el("div", { class: classes, "aria-disabled": "true" }, ...parts, badge(tile));
  return el("div", { class: classes, "data-game": game }, ...parts, ...cardAction(game, tile), badge(tile));
}

export function renderCards(open) {
  $("gameCards").replaceChildren(...GAMES.map((game) => el("li", {}, gameCard(game, open))));
}

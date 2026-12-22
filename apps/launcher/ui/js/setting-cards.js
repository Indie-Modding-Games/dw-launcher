import { add, cssId, el, reconcile } from "./dom.js";
import { t } from "./i18n.js";

const titleOf = (item, heading) => el(heading, { id: `setting-${cssId(item.id)}`, text: item.label() });

// An add-on's card is drawn once, so its iframe stays.
function makeCard(item, heading) {
  const card = el("section", { class: `setting${item.persistent ? " is-addon" : ""}`, "aria-labelledby": `setting-${cssId(item.id)}` });
  if (item.persistent) {
    add(card, titleOf(item, heading), item.byline ? el("p", { class: "addon-byline", text: t("addons.byline", { name: item.byline() }) }) : null);
    item.render(card);
  }
  return card;
}

// `draw` is false while the cards are off screen: they are drawn when their section opens.
export function renderSettingCards(body, items, { draw, heading = "h3" }) {
  const cards = reconcile(body, items.map((item) => item.id), (id) => makeCard(items.find((item) => item.id === id), heading));
  if (!draw) return;
  for (const item of items) {
    if (item.persistent) continue;
    const card = cards.get(item.id);
    card.replaceChildren(titleOf(item, heading));
    item.render(card);
  }
}

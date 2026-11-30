import { $, el } from "../../dom.js";
import * as slots from "../../slots.js";

function renderCards(items, ctx) {
  const container = $("news");
  container.replaceChildren();
  for (const item of items) {
    const card = el("article", { class: "card", "data-item": item.id });
    if (item.render(card, ctx) !== false) container.append(card);
  }
}

export function mountNewsCards() {
  slots.mount("news", renderCards);
}

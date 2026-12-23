import { $, el } from "../../dom.js";
import * as slots from "../../slots.js";

function renderColumn(container, items, ctx) {
  container.replaceChildren();
  for (const item of items) {
    const card = el("article", { class: "card", "data-item": item.id });
    if (item.render(card, ctx) !== false) container.append(card);
  }
}

function renderCards(items, ctx) {
  renderColumn($("newsMain"), items.filter((item) => !item.aside), ctx);
  renderColumn($("newsAside"), items.filter((item) => item.aside), ctx);
}

export function mountNewsCards() {
  slots.mount("news", renderCards);
}

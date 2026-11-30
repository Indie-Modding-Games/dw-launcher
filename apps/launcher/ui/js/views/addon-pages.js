import { $, cssId, el, reconcile } from "../dom.js";
import * as slots from "../slots.js";
import { state } from "../state/state.js";
import { VIEW } from "./constants.js";
import { renderViews } from "./navigation.js";

function leaveRemovedPage(ids) {
  if (!slots.isAddonItem(state.view) || ids.includes(state.view)) return;
  state.view = VIEW.HOME;
  renderViews();
}

function makePanel(item, ctx) {
  const panel = el("div", { class: `tabpanel${item.persistent ? " is-addon" : ""}`, role: "region", id: `panel-${cssId(item.id)}`, "aria-label": item.label(), tabindex: "-1" });
  if (item.persistent) item.render(panel, ctx);
  return panel;
}

function renderPages(items, ctx) {
  const ids = items.map((i) => i.id);
  leaveRemovedPage(ids);
  const panels = reconcile($("tabpanels"), ids, (id) => makePanel(items.find((i) => i.id === id), ctx));
  for (const item of items) {
    const selected = item.id === state.view;
    const panel = panels.get(item.id);
    panel.hidden = !selected;
    if (!selected) continue;
    $("addonTitle").textContent = item.label();
    if (!item.persistent) {
      panel.replaceChildren();
      item.render(panel, ctx);
    }
  }
}

export function mountAddonPages() {
  slots.mount("tabs", renderPages);
}

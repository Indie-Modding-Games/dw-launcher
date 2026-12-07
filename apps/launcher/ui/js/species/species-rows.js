import { ask, cssId, el } from "../dom.js";
import { t, textOr } from "../i18n.js";
import { button, chip } from "../controls.js";

const UP = -1;
const DOWN = 1;

function nameOf(species, id) {
  return species.find((s) => s.id === id)?.name ?? id;
}

function dependentsBody(item, all, key) {
  const names = item.needed_by.map((id) => nameOf(all, id));
  return el(
    "div", {},
    el("p", { text: t(key, { name: item.name }) }),
    names.length ? el("p", { class: "warning", text: t("species.neededBy", { names: names.join(", ") }) }) : null,
  );
}

async function confirmRemove(item, all, actions) {
  const sure = await ask({
    title: t("species.removeTitle", { name: item.name }),
    body: dependentsBody(item, all, "species.removeBody"),
    ok: t("species.removeOk"),
    cancel: t("species.cancel"),
    danger: true,
  });
  if (sure) actions.remove(item.id);
}

async function toggle(item, all, actions, on) {
  const needed = !on && item.needed_by.some((id) => all.find((s) => s.id === id)?.enabled);
  const sure = !needed || (await ask({
    title: t("species.disableTitle", { name: item.name }),
    body: dependentsBody(item, all, "species.disableBody"),
    ok: t("species.disableOk"),
    cancel: t("species.cancel"),
  }));
  actions.setEnabled(item.id, sure ? on : item.enabled);
}

function levelText(level) {
  const name = textOr(`species.levelNames.${level}`, null);
  return name ? t("species.levelNamed", { level, name }) : t("species.level", { level });
}

function chips(item) {
  return el(
    "div", { class: "chips" },
    item.level != null ? chip("is-quiet", levelText(item.level)) : null,
    item.enabled ? chip("is-on", t("species.on")) : chip("is-quiet", t("species.off")),
    item.missing.length ? chip("is-warning", t("species.missing", { ids: item.missing.join(", ") })) : null,
    item.essential ? chip("is-quiet", t("species.essential")) : null,
  );
}

function controls(item, all, { busy, ...actions }) {
  const switchId = `species-switch-${cssId(item.id)}`;
  const locked = item.essential && item.enabled;
  const input = el("input", { type: "checkbox", role: "switch", class: "switch", id: switchId, disabled: busy || locked, onchange: (e) => toggle(item, all, actions, e.target.checked) });
  input.checked = item.enabled;
  const enabled = all.filter((s) => s.enabled);
  return el(
    "div", { class: "addon-actions species-actions" },
    item.enabled ? button("↑", () => actions.move(item.id, UP), { kind: "subtle", "aria-label": t("species.earlier", { name: item.name }), disabled: busy || item.order === 0 }) : null,
    item.enabled ? button("↓", () => actions.move(item.id, DOWN), { kind: "subtle", "aria-label": t("species.later", { name: item.name }), disabled: busy || item.order === enabled.length - 1 }) : null,
    el("label", { class: "switch-label", for: switchId }, el("span", { class: "sr-only", text: t("species.toggle", { name: item.name }) }), input),
    button(t("species.remove"), () => confirmRemove(item, all, actions), { kind: "subtle", disabled: busy || item.essential, title: item.essential ? t("species.essentialHint") : null }),
  );
}

function speciesRow(item, all, options) {
  const needed = item.needed_by.map((id) => nameOf(all, id));
  return el(
    "li", { class: `addon-row species-row${item.enabled ? " is-active" : ""}` },
    el("span", { class: "addon-mark", "aria-hidden": "true", text: item.enabled ? String(item.order + 1) : "–" }),
    el(
      "div", { class: "addon-info" },
      el("div", { class: "addon-name-line" }, el("strong", { class: "addon-name", text: item.name }), el("code", { class: "addon-version", text: item.id })),
      chips(item),
      needed.length ? el("p", { class: "addon-meta muted", text: t("species.neededBy", { names: needed.join(", ") }) }) : null,
    ),
    controls(item, all, options),
  );
}

export const speciesRows = (all, options) => all.map((item) => speciesRow(item, all, options));

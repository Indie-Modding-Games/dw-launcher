import { el } from "./dom.js";
import { t } from "./i18n.js";

export const TONE = Object.freeze({ ACCENT: "accent", MUTED: "muted", WARNING: "warning" });

export const button = (text, onclick, { kind = null, ...props } = {}) =>
  el("button", { class: kind ? `button ${kind}` : "button", type: "button", text, onclick, ...props });

export const row = (...children) => el("div", { class: "row" }, ...children);

export const statusLine = (tone, text, role = "status") => el("p", { class: `status-line ${tone}`, role, text });

export const labeledRow = (id, label, hint, control) =>
  el(
    "div",
    { class: "row between" },
    el("label", { for: id, class: "row-label" }, el("span", { text: label }), hint == null ? null : el("span", { class: "muted small", text: hint })),
    control,
  );

export function switchRow(id, label, hint, checked, onchange, disabled = false) {
  const input = el("input", { type: "checkbox", role: "switch", class: "switch", id, onchange: (e) => onchange(e.target.checked) });
  input.checked = checked;
  input.disabled = disabled;
  return labeledRow(id, label, hint, input);
}

export const chip = (kind, text) => el("span", { class: kind ? `chip ${kind}` : "chip", text });

export const pathLine = (path, badge = null) => el("p", { class: "path" }, el("span", { text: path }), badge);

export const optionsOf = (labels) => Object.entries(labels).map(([value, key]) => el("option", { value, text: t(key) }));

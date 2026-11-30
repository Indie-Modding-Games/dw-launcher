import { $, topDialog } from "../../dom.js";

const popups = new Map();
let open = null;

export function registerPopup(name, { button, panel, render }) {
  popups.set(name, { button, panel, render });
}

export const openPopup = () => open;

export function setPopup(name, focus = true) {
  for (const [key, popup] of popups) {
    const shown = key === name;
    $(popup.panel).hidden = !shown;
    $(popup.button).setAttribute("aria-expanded", String(shown));
  }
  open = name;
  popups.get(name)?.render(focus);
}

export function togglePopup(name) {
  setPopup(open === name ? null : name);
}

function closePopup() {
  if (!open) return false;
  const button = $(popups.get(open).button);
  setPopup(null);
  button.focus();
  return true;
}

export function wirePopups() {
  for (const [name, popup] of popups) $(popup.button).addEventListener("click", () => togglePopup(name));
  document.addEventListener("pointerdown", (e) => {
    if (open && !e.target.closest(".menu-wrap")) setPopup(null, false);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !topDialog() && closePopup()) e.preventDefault();
  });
}

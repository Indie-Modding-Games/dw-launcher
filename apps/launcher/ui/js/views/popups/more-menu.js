import { $, el } from "../../dom.js";
import { moreEntries } from "../sidebar.js";
import { POPUP } from "./constants.js";
import { openPopup, registerPopup } from "./popups.js";

function renderMoreMenu(focus) {
  const list = el("ul", { class: "more-list", role: "list" }, ...moreEntries());
  $("morePanel").replaceChildren(list);
  if (focus) list.querySelector("button")?.focus();
}

export function refreshMoreMenu() {
  if (openPopup() === POPUP.MORE && !$("morePanel").contains(document.activeElement)) renderMoreMenu(false);
}

export function registerMoreMenu() {
  registerPopup(POPUP.MORE, { button: "moreButton", panel: "morePanel", render: renderMoreMenu });
}

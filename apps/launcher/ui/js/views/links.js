import { openUrl } from "../api.js";
import { $, el, icon } from "../dom.js";
import { t } from "../i18n.js";
import { showMessage } from "../messages/message-dialog.js";
import { state } from "../state/state.js";
import { LINK_ICON_PX, LINK_ICONS } from "./icons.js";

const SAFE_SCHEME = "https://";

export const shownLinks = () => (state.status?.links ?? []).filter((link) => LINK_ICONS[link.kind] && link.url.startsWith(SAFE_SCHEME));

export const openLink = (link) => openUrl(link.url).catch((failure) => showMessage(t("errorTitle"), String(failure)));

function linkItem(link) {
  const label = t(`links.${link.kind}`);
  return el(
    "li",
    {},
    el("button", { class: "link-icon", type: "button", "data-tip": label, onclick: () => openLink(link) }, icon(LINK_ICONS[link.kind], LINK_ICON_PX), el("span", { class: "sr-only", text: label })),
  );
}

export function renderLinks() {
  const links = shownLinks();
  $("links").hidden = !links.length;
  $("links").replaceChildren(...links.map(linkItem));
}

import { button } from "../controls.js";
import { $, el } from "../dom.js";
import { t } from "../i18n.js";
import { byDevice } from "../platform/platform.js";
import { UNKNOWN_VALUE } from "../requirements/constants.js";
import { state } from "../state/state.js";
import { versionText } from "../updates/version-text.js";
import { discordButton } from "./community.js";
import { openLink, shownLinks } from "./links.js";

const ABOUT = byDevice({
  android: { body: "android.aboutBody", privacy: "privacyBodyDevice", keysTitle: "android.aboutKeysTitle", keys: "android.aboutKeys" },
  other: { body: "about.body", privacy: "privacyBody", keysTitle: "about.keysTitle", keys: "about.keys" },
});

const APP_NAME = "dwe";
const LOGO_PX = 68;

const card = (title, ...children) => el("section", { class: "card about-card" }, el("h2", { text: title }), ...children);

function whoCard(texts) {
  const links = shownLinks().map((link) => button(t(`links.${link.kind}`), () => openLink(link)));
  return el(
    "section",
    { class: "card about-who" },
    el("img", { src: "art/logo-mark.webp", alt: "", width: LOGO_PX, height: LOGO_PX, draggable: "false" }),
    el("div", { class: "about-name" }, el("h2", { text: APP_NAME }), el("p", { class: "muted", text: t(texts.body) })),
    el("div", { class: "about-actions" }, discordButton("primary"), ...links),
  );
}

function versionsCard() {
  const s = state.status;
  const facts = [
    ["s.factLauncher", s?.launcher_version ?? UNKNOWN_VALUE],
    ["s.factGame", versionText(s?.game?.version) || t("s.none")],
    ["s.factPlatform", s?.platform ?? UNKNOWN_VALUE],
  ];
  return card(t("s.versionsTitle"), el("dl", { class: "facts" }, ...facts.flatMap(([key, value]) => [el("dt", { text: t(key) }), el("dd", { text: value })])));
}

export function renderAbout() {
  const texts = ABOUT();
  $("aboutCards").replaceChildren(
    whoCard(texts),
    versionsCard(),
    card(t("privacyTitle"), el("p", { class: "muted", text: t(texts.privacy) })),
    card(t(texts.keysTitle), el("p", { class: "muted", text: t(texts.keys) })),
  );
}

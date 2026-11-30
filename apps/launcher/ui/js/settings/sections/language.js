import { api } from "../../api.js";
import { row } from "../../controls.js";
import { add, el } from "../../dom.js";
import { getLanguage, LANGUAGES, t } from "../../i18n.js";
import { SETTINGS_TAB } from "../../settings.js";
import { settingCall } from "../../status/refresh.js";

function fill(box) {
  const select = el(
    "select",
    { id: "languageSelect", onchange: (e) => settingCall(() => api.setLanguage(e.target.value)) },
    ...LANGUAGES.map((l) => el("option", { value: l.code, lang: l.html, text: l.name })),
  );
  select.value = getLanguage();
  add(box, el("p", { text: t("s.langBody") }), row(el("label", { for: "languageSelect", class: "sr-only", text: t("s.langTitle") }), select));
}

export const languageSection = { id: "language", tab: SETTINGS_TAB.GENERAL, order: 0, title: "s.langTitle", fill };

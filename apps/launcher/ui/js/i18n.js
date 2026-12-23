import { FAILURE } from "./contract/failure-codes.js";
import ar from "./i18n/ar.js";
import ca from "./i18n/ca.js";
import da from "./i18n/da.js";
import de from "./i18n/de.js";
import el from "./i18n/el.js";
import en from "./i18n/en.js";
import es from "./i18n/es.js";
import fi from "./i18n/fi.js";
import fil from "./i18n/fil.js";
import fr from "./i18n/fr.js";
import id from "./i18n/id.js";
import it from "./i18n/it.js";
import ja from "./i18n/ja.js";
import ko from "./i18n/ko.js";
import ms from "./i18n/ms.js";
import nb from "./i18n/nb.js";
import nl from "./i18n/nl.js";
import pl from "./i18n/pl.js";
import pt from "./i18n/pt.js";
import pt_pt from "./i18n/pt_pt.js";
import ru from "./i18n/ru.js";
import sr from "./i18n/sr.js";
import sv from "./i18n/sv.js";
import th from "./i18n/th.js";
import tr from "./i18n/tr.js";
import uk from "./i18n/uk.js";
import vi from "./i18n/vi.js";
import zh from "./i18n/zh.js";
import zh_hant from "./i18n/zh_hant.js";
import { versionText } from "./updates/version-text.js";

export const LANGUAGES = [
  { code: "en", name: "English", html: "en" },
  { code: "es", name: "Español", html: "es" },
  { code: "pt", name: "Português (Brasil)", html: "pt-BR" },
  { code: "pt_pt", name: "Português (Portugal)", html: "pt-PT" },
  { code: "fr", name: "Français", html: "fr" },
  { code: "de", name: "Deutsch", html: "de" },
  { code: "it", name: "Italiano", html: "it" },
  { code: "ca", name: "Català", html: "ca" },
  { code: "nl", name: "Nederlands", html: "nl" },
  { code: "pl", name: "Polski", html: "pl" },
  { code: "tr", name: "Türkçe", html: "tr" },
  { code: "ru", name: "Русский", html: "ru" },
  { code: "uk", name: "Українська", html: "uk" },
  { code: "zh", name: "简体中文", html: "zh-Hans" },
  { code: "zh_hant", name: "繁體中文", html: "zh-Hant" },
  { code: "ko", name: "한국어", html: "ko" },
  { code: "ja", name: "日本語", html: "ja" },
  { code: "vi", name: "Tiếng Việt", html: "vi" },
  { code: "id", name: "Bahasa Indonesia", html: "id" },
  { code: "ms", name: "Bahasa Melayu", html: "ms" },
  { code: "fil", name: "Filipino", html: "fil" },
  { code: "sv", name: "Svenska", html: "sv" },
  { code: "da", name: "Dansk", html: "da" },
  { code: "nb", name: "Norsk bokmål", html: "nb" },
  { code: "fi", name: "Suomi", html: "fi" },
  { code: "el", name: "Ελληνικά", html: "el" },
  { code: "sr", name: "Srpski", html: "sr-Latn" },
  { code: "th", name: "ไทย", html: "th" },
  { code: "ar", name: "العربية", html: "ar" },
];

const FALLBACK = "en";
const STRINGS = {
  en, es, pt, pt_pt, fr, de, it, ca, nl, pl, tr, ru, uk, zh, zh_hant, ko, ja, vi, id, ms, fil, sv, da, nb, fi, el,
  sr, th, ar,
};
// The system tags that mean Traditional Chinese: the script, or a region that writes it.
const TRADITIONAL_CHINESE = /^zh[-_](hant|tw|hk|mo)\b/i;
const EUROPEAN_PORTUGUESE = /^pt[-_]pt\b/i;
// System codes that mean one of ours: Norwegian, Nynorsk and Tagalog.
const ALIASES = { no: "nb", nn: "nb", tl: "fil" };

let language = FALLBACK;

export function setLanguage(lang) {
  language = STRINGS[lang] ? lang : FALLBACK;
  document.documentElement.lang = LANGUAGES.find((l) => l.code === language).html;
}

export function getLanguage() {
  return language;
}

export function pickLanguage(tags) {
  for (const tag of tags ?? []) {
    if (TRADITIONAL_CHINESE.test(String(tag))) return "zh_hant";
    if (EUROPEAN_PORTUGUESE.test(String(tag))) return "pt_pt";
    const base = String(tag).toLowerCase().split(/[-_]/)[0];
    const code = ALIASES[base] ?? base;
    if (STRINGS[code]) return code;
  }
  return FALLBACK;
}

function lookup(table, path) {
  let node = table;
  for (const key of path.split(".")) node = node?.[key];
  return typeof node === "string" ? node : null;
}

export function textOr(path, fallback, values = {}) {
  const text = lookup(STRINGS[language], path) ?? lookup(STRINGS[FALLBACK], path);
  if (text === null) return fallback;
  return text.replace(/\{(\w+)\}/g, (_, key) => (key in values ? String(values[key]) : ""));
}

export function t(path, values = {}) {
  return textOr(path, path, values);
}

function addonDetail(detail) {
  const at = detail.lastIndexOf(":");
  if (at < 0) return detail;
  const field = detail.slice(0, at);
  const reason = detail.slice(at + 1);
  return `«${field}» ${textOr(`addonReason.${reason}`, reason)}`;
}

export function failureText(failure) {
  const code = failure?.code ?? FAILURE.IO;
  let detail = failure?.detail ?? String(failure ?? "");
  if (code === FAILURE.ADDON_INVALID) detail = addonDetail(detail);
  if (code === FAILURE.UP_TO_DATE) detail = versionText(detail);
  return textOr(`failure.${code}`, null, { detail })?.trim() ?? `${code}: ${detail}`;
}

const locale = () => LANGUAGES.find((l) => l.code === language).html;

export const formatDate = (date) => date.toLocaleDateString(locale());

export const formatDateTime = (date) => date.toLocaleString(locale(), { dateStyle: "medium", timeStyle: "short" });

export function formatBytes(bytes) {
  const mb = bytes / (1024 * 1024);
  if (mb >= 1024) {
    return `${(mb / 1024).toLocaleString(locale(), { maximumFractionDigits: 1, minimumFractionDigits: 1 })} GB`;
  }
  const digits = mb >= 100 ? 0 : 1;
  return `${mb.toLocaleString(locale(), { maximumFractionDigits: digits, minimumFractionDigits: digits })} MB`;
}

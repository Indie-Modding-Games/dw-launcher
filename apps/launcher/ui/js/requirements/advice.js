import { button, row } from "../controls.js";
import { el } from "../dom.js";
import { t } from "../i18n.js";
import { pageButton } from "./buttons.js";
import { CARD_FALLBACK_KEYS, FIX_SENTENCE, LAYER_SEPARATOR, MAKERS, OVERLAYS } from "./constants.js";

function overlayNames(layers) {
  const names = [];
  for (const layer of layers.split(LAYER_SEPARATOR)) {
    const known = OVERLAYS.find(([prefix]) => layer.toLowerCase().startsWith(prefix.toLowerCase()));
    const name = known ? known[1] : layer;
    if (!names.includes(name)) names.push(name);
  }
  return names.join(LAYER_SEPARATOR);
}

function adviceValues(advice) {
  const values = { ...advice.params };
  if (values.layers) values.programs = overlayNames(values.layers);
  for (const key of CARD_FALLBACK_KEYS) values[key] ??= t("why.yourCard");
  values.maker = MAKERS[values.vendor] ?? t("why.yourCardMaker");
  values.dedicatedMaker = MAKERS[values.dedicatedVendor] ?? t("why.yourCardMaker");
  return values;
}

const reasonText = (advice, part) => t(`why.reason.${advice.code}.${part}`, adviceValues(advice));

const linkButton = (link) => pageButton(t(`why.link.${link}`), link);

function whyText(advice) {
  const why = [reasonText(advice, "why")];
  if (FIX_SENTENCE.has(advice.code) && advice.fix) why.push(t(`why.fix.${advice.fix}`));
  return why.join(" ");
}

function otherReasons(rest) {
  return [
    el("p", { class: "advice-label", text: t("why.alsoLabel") }),
    el("ul", { class: "advice-more" }, ...rest.map((a) => el("li", { text: `${reasonText(a, "what")} ${t(`why.step.${a.steps[0]}`, adviceValues(a))}` }))),
  ];
}

function reportDetails(box, report) {
  const copy = button(t("copyDetails"));
  copy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(report);
      copy.textContent = t("copied");
    } catch {
      box.querySelector("details").open = true;
    }
  });
  return [el("details", { class: "message-details" }, el("summary", { text: t("showDetails") }), el("pre", { text: report })), row(copy)];
}

export function adviceBlock({ advice, meanwhile, report }, { details = true, links = true } = {}) {
  if (!advice?.length) return null;
  const [first, ...rest] = advice;
  const values = adviceValues(first);
  const box = el(
    "div",
    { class: "advice" },
    el("p", { class: "advice-what", text: reasonText(first, "what") }),
    el("p", { class: "advice-why", text: whyText(first) }),
    el("p", { class: "advice-label", text: t("why.stepsLabel") }),
    el("ol", { class: "advice-steps" }, ...first.steps.map((step) => el("li", { text: t(`why.step.${step}`, values) }))),
    links && first.links.length ? row(...first.links.map(linkButton)) : null,
    meanwhile ? el("p", { class: "advice-meanwhile", text: t(`why.meanwhile.${meanwhile}`) }) : null,
  );
  if (rest.length) box.append(...otherReasons(rest));
  if (details && report) box.append(...reportDetails(box, report));
  return box;
}

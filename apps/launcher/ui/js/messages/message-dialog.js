import { $ } from "../dom.js";
import { t } from "../i18n.js";

let report = null;

export function showMessage(title, body, log = null, advice = null, fullReport = null, notice = null) {
  $("messageTitle").textContent = title;
  $("messageBody").textContent = body;
  $("messageBody").hidden = !body;
  $("messageAdvice").replaceChildren(...(advice ? [advice] : []));
  $("messageNotice").replaceChildren(...(notice ? [notice] : []));
  report = fullReport;
  $("messageDetails").hidden = !log;
  $("messageDetails").open = false;
  $("messageLog").textContent = log ?? "";
  $("messageCopy").hidden = !log;
  $("messageCopy").textContent = t("copyDetails");
  const dialog = $("messageDialog");
  if (!dialog.open) dialog.showModal();
  $("messageDismiss").focus();
}

function selectText(node) {
  const range = document.createRange();
  range.selectNodeContents(node);
  const selection = window.getSelection();
  selection.removeAllRanges();
  selection.addRange(range);
  document.execCommand("copy");
}

async function copyText(text, node) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    $("messageDetails").open = true;
    selectText(node);
  }
  $("messageCopy").textContent = t("copied");
}

const shownText = () => `${$("messageTitle").textContent}\n${$("messageBody").textContent}\n\n${$("messageLog").textContent}`;

export function wireMessageDialog() {
  $("messageDismiss").addEventListener("click", () => $("messageDialog").close());
  $("messageDetails").addEventListener("toggle", () => {
    if ($("messageDetails").open) $("messageLog").scrollTop = $("messageLog").scrollHeight;
  });
  $("messageCopy").addEventListener("click", () => copyText(report ?? shownText(), $("messageLog")));
}

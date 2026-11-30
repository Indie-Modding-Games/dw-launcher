import { FAILURE } from "../contract/failure-codes.js";
import { failureText, t } from "../i18n.js";
import { always, firstMatch } from "../rules.js";
import { showMessage } from "./message-dialog.js";

export function showFailure(failure) {
  if (failure?.code === FAILURE.UNSUPPORTED) {
    showMessage(t("android.unsupportedTitle"), t("android.bridgeWhy"));
    return;
  }
  const [first, ...rest] = failureText(failure).split("\n");
  showMessage(t("errorTitle"), first, rest.length > 0 ? rest.join("\n") : null);
}

export const onCode = (code, run) => ({ when: (failure) => failure?.code === code, run });

export const otherwise = (run) => ({ when: always, run });

export const ignore = () => {};

export const handleFailure = (rules, failure, ...extra) => firstMatch(rules, failure, ...extra)?.run(failure, ...extra);

export const showFailureUnless = (...quiet) => [...quiet.map((code) => onCode(code, ignore)), otherwise(showFailure)];

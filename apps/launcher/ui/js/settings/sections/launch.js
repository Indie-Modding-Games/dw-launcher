import { api } from "../../api.js";
import { labeledRow, optionsOf } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { SETTINGS_TAB } from "../../settings.js";
import { state } from "../../state/state.js";
import { settingCall } from "../../status/refresh.js";
import { LAUNCH_MODE_LABELS } from "./launch-modes.js";

const ENV_ROWS = "4";

function fill(box) {
  const s = state.status;
  if (!s) return;
  const save = () => settingCall(() => api.setLaunchOptions(mode.value, args.value, env.value));
  const mode = el("select", { id: "launchModeSelect", onchange: save }, ...optionsOf(LAUNCH_MODE_LABELS));
  mode.value = s.launch_mode;
  const args = el("input", { type: "text", id: "extraArgs", value: s.extra_args, spellcheck: "false", placeholder: t("s.launchArgsHint"), onchange: save });
  const env = el("textarea", { id: "extraEnv", rows: ENV_ROWS, spellcheck: "false", placeholder: t("s.launchEnvHint"), onchange: save });
  env.value = s.extra_env;
  add(
    box,
    el("p", { text: t("s.launchBody") }),
    labeledRow("launchModeSelect", t("s.launchMode"), null, mode),
    el("label", { class: "field-label", for: "extraArgs", text: t("s.launchArgs") }),
    args,
    el("label", { class: "field-label", for: "extraEnv", text: t("s.launchEnv") }),
    env,
  );
}

export const launchSection = { id: "launch", tab: SETTINGS_TAB.ADVANCED, order: 0, title: "s.launchTitle", fill };

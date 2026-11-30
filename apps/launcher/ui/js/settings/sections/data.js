import { api, pickFolder } from "../../api.js";
import { CAPABILITY } from "../../contract/capabilities.js";
import { button, chip, pathLine, row } from "../../controls.js";
import { add, el } from "../../dom.js";
import { t } from "../../i18n.js";
import { ifCan } from "../../platform/platform.js";
import { SETTINGS_TAB } from "../../settings.js";
import { isBusy } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { settingCall } from "../../status/refresh.js";

async function changeFolder() {
  const folder = await pickFolder(t("s.dataTitle"));
  if (folder) settingCall(() => api.setDataFolder(folder), true);
}

const resetFolder = () => settingCall(() => api.setDataFolder(null), true);

const folderButtons = (s) =>
  row(
    button(t("s.dataChange"), changeFolder, { disabled: isBusy() }),
    s.own_data_folder ? null : button(t("s.dataReset"), resetFolder, { kind: "subtle" }),
  );

function fill(box) {
  const s = state.status;
  add(
    box,
    el("p", { text: t("s.dataBody") }),
    pathLine(s.data_folder, s.own_data_folder ? chip("is-quiet", t("s.dataOwn")) : null),
    ifCan(CAPABILITY.DATA_FOLDER_CHANGE, () => folderButtons(s)),
  );
}

export const dataSection = { id: "data", tab: SETTINGS_TAB.GENERAL, order: 10, title: "s.dataTitle", fill };

import { t } from "../../i18n.js";
import * as slots from "../../slots.js";
import { bugReportsSection } from "./bug-reports.js";
import { crashReportsSection } from "./crash-reports.js";
import { dataSection } from "./data.js";
import { discSection } from "./disc.js";
import { gameInterfaceSection } from "./game-interface.js";
import { languageSection } from "./language.js";
import { launchSection } from "./launch.js";
import { logsSection } from "./logs.js";
import { phoneGraphicsSection } from "./phone-graphics.js";
import { requirementsSection } from "./requirements.js";
import { themeSection } from "./theme.js";
import { updatesSection } from "./updates.js";
import { versionsSection } from "./versions.js";
import { wallpaperSection } from "./wallpaper.js";

const SECTIONS = [
  languageSection,
  gameInterfaceSection,
  themeSection,
  wallpaperSection,
  dataSection,
  requirementsSection,
  phoneGraphicsSection,
  bugReportsSection,
  crashReportsSection,
  updatesSection,
  versionsSection,
  discSection,
  launchSection,
  logsSection,
];

export function registerSettingsSections() {
  for (const { id, tab, order, title, fill, available, shown } of SECTIONS) {
    if (available && !available()) continue;
    slots.register("settings", { id, tab, order, label: () => t(title), render: fill, shown });
  }
}

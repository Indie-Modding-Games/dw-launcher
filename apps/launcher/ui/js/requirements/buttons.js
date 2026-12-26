import { api } from "../api.js";
import { button } from "../controls.js";
import { t } from "../i18n.js";
import { showFailure } from "../messages/failures.js";
import { state } from "../state/state.js";
import { checkingText } from "./phone.js";
import { checkRequirements, dismissCompat, enableCompatibility } from "./check.js";
import { DRIVER_PAGE_MAKERS_ON, MAKERS, OS, WINDOWS_UPDATE_PAGE } from "./constants.js";

export const pageButton = (text, page) => button(text, () => api.openDriverPage(page).catch(showFailure));

export function driverButtons(req) {
  const vendor = req.graphics?.vendor;
  const known = MAKERS[vendor] ? [vendor] : Object.keys(MAKERS);
  const offered = DRIVER_PAGE_MAKERS_ON[req.os];
  const makers = offered ? known.filter((maker) => offered.includes(maker)) : known;
  const buttons = makers.map((maker) => pageButton(t("req.driverPage", { maker: MAKERS[maker] }), maker));
  if (req.os === OS.WINDOWS) buttons.push(pageButton(t("req.windowsUpdate"), WINDOWS_UPDATE_PAGE));
  return buttons;
}

export const againButton = (primary = false) =>
  button(state.checkingSystem ? checkingText() : t("req.again"), () => checkRequirements(true), {
    kind: primary ? "primary" : null,
    disabled: state.checkingSystem,
  });

export const compatButton = () => button(t("req.vulkan12Enable"), enableCompatibility, { kind: "primary" });

export const compatOkButton = (primary = true, onclick = dismissCompat) => button(t("req.compatOk"), onclick, { kind: primary ? "primary" : null });

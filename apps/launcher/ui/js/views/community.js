import { openUrl } from "../api.js";
import { button } from "../controls.js";
import { $ } from "../dom.js";
import { t } from "../i18n.js";
import { showMessage } from "../messages/message-dialog.js";

export const DISCORD_INVITE = "https://discord.gg/MyJ2tMvZym";

export const openDiscord = () => openUrl(DISCORD_INVITE).catch((failure) => showMessage(t("errorTitle"), String(failure)));

export const discordButton = (kind = null) => button(t("discord.join"), openDiscord, { kind });

export function wireDiscord() {
  $("discordButton").addEventListener("click", openDiscord);
}

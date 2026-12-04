import { CAPABILITY } from "../../contract/capabilities.js";
import { button } from "../../controls.js";
import { $, el } from "../../dom.js";
import { failureText, formatBytes, formatDate, t } from "../../i18n.js";
import { renderNotes } from "../../notes.js";
import { downloadPacks } from "../../packs/packs.js";
import { can, isAndroid } from "../../platform/platform.js";
import { always, firstMatch } from "../../rules.js";
import * as slots from "../../slots.js";
import { gameRunning, isBusy, slotContext } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { UPDATE_PLAN } from "../../updates/constants.js";
import { installLauncher } from "../../updates/launcher.js";
import { discordButton } from "../community.js";

const EXCERPT_BLOCKS = 6;

const cardTitle = (text) => el("div", { class: "card-title" }, el("h2", { text }));

function launcherUpdateCard(card) {
  if (!state.update?.launcher_update || state.update.launcher_plan !== UPDATE_PLAN.OFFER) return false;
  card.append(
    cardTitle(t("newsLauncher", { version: state.update.launcher_update })),
    button(state.launcherInstalling ? t("launcherInstalling") : t("newsLauncherButton"), () => installLauncher(true), {
      disabled: state.launcherInstalling || gameRunning(),
    }),
  );
  return true;
}

function packsCard(card) {
  if (!can(CAPABILITY.TEAM_PACKS) || !state.packs?.available) return false;
  card.append(
    cardTitle(t("phone.newsPacks", { version: state.packs.version })),
    button(`${t("phone.packsDownload")} (${formatBytes(state.packs.bytes)})`, () => downloadPacks(), { disabled: isBusy() || gameRunning() }),
  );
  return true;
}

const NOTES_TEXT = [
  { when: () => state.updateFailure, build: () => `${t("newsOffline")} ${failureText(state.updateFailure)}` },
  { when: isAndroid, build: () => t("android.newsBody") },
  { when: always, build: () => t("newsEmpty") },
];

function releaseTitle() {
  const title = cardTitle(state.update?.release_name ?? t("newsTitle"));
  const published = state.update?.published_at;
  if (published) title.append(el("time", { datetime: published, text: formatDate(new Date(published)) }));
  return title;
}

function toggleFullNotes() {
  state.newsFull = !state.newsFull;
  slots.render("news", slotContext());
  $("newsPanel").querySelector(".news-more")?.focus();
}

function releaseNotesCard(card) {
  const notes = el("div", { class: `notes${state.newsFull ? " full" : ""}` });
  const markdown = state.update?.notes;
  if (markdown) renderNotes(notes, markdown, state.newsFull ? Infinity : EXCERPT_BLOCKS);
  else notes.append(el("p", { text: firstMatch(NOTES_TEXT).build() }));
  card.append(releaseTitle(), notes);
  if (markdown) {
    card.append(el("button", { class: "link-button news-more", type: "button", text: state.newsFull ? t("newsLess") : t("newsMore"), onclick: toggleFullNotes }));
  }
  return true;
}

function communityCard(card) {
  card.append(cardTitle(t("discord.title")), el("p", { class: "muted small", text: t("discord.body") }), discordButton());
  return true;
}

const NEWS_ITEMS = [
  { id: "launcher-update", order: 0, render: launcherUpdateCard },
  { id: "packs", order: 5, render: packsCard },
  { id: "release-notes", order: 10, render: releaseNotesCard },
  { id: "community", order: 20, render: communityCard },
];

export function registerNewsItems() {
  for (const item of NEWS_ITEMS) slots.register("news", item);
}

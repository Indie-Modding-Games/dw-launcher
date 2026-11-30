import { api, pickDisc, pickDocuments } from "../api.js";
import { CAPABILITY } from "../contract/capabilities.js";
import { t } from "../i18n.js";
import { can } from "../platform/platform.js";
import { state } from "../state/state.js";
import { DISC_EXTENSIONS } from "./constants.js";
import { runTask } from "./run-task.js";

export function installFrom(path) {
  const rereading = state.status?.content_installed;
  runTask(() => (rereading ? api.reextract(path) : api.installDisc(path)));
}

async function chooseDocuments() {
  const uris = await pickDocuments(t("pickTitle"));
  if (uris.length) runTask(() => api.installDocuments(uris));
}

async function chooseFile() {
  const f = state.status?.formats;
  const extensions = f ? [...f.images, ...f.archives] : DISC_EXTENSIONS;
  const path = await pickDisc(t("pickTitle"), t("pickFilter"), extensions, t("pickAll"));
  if (path) installFrom(path);
}

export const chooseDisc = () => (can(CAPABILITY.DISC_FROM_DOCUMENTS) ? chooseDocuments() : chooseFile());

export const reextract = () => runTask(() => api.reextract());

export const readDiscAgain = () => (state.status.disc_source_exists ? reextract() : chooseDisc());

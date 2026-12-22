import { $ } from "../../dom.js";
import { formatDate } from "../../i18n.js";
import { renderHighlights } from "../../notes.js";
import { isFirstRun } from "../../state/selectors.js";
import { state } from "../../state/state.js";
import { VIEW } from "../constants.js";
import { selectView } from "../navigation.js";
import { versionText } from "../../updates/version-text.js";

const HIGHLIGHTS = 3;

export function renderHomeNews() {
  const { notes, release_name: name, published_at: published } = state.update ?? {};
  const shown = !isFirstRun() && $("notice").hidden && Boolean(notes) && renderHighlights($("homeNewsLines"), notes, HIGHLIGHTS) > 0;
  $("homeNews").hidden = !shown;
  if (!shown) return;
  $("homeNewsVersion").textContent = versionText(name);
  const date = $("homeNewsDate");
  date.hidden = !published;
  if (!published) return;
  date.dateTime = published;
  date.textContent = formatDate(new Date(published));
}

export function wireHomeNews() {
  $("homeNewsMore").addEventListener("click", () => selectView(VIEW.NEWS));
}

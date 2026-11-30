import { publishStatus } from "../addons.js";
import * as slots from "../slots.js";
import { slotContext } from "../state/selectors.js";
import { renderActionBar } from "./home/action-bar.js";
import { renderStaticTexts } from "./home/static-texts.js";
import { renderLinks } from "./links.js";
import { renderViews } from "./navigation.js";
import { refreshAddonsPopover } from "./popups/addons-popover.js";

export function renderAll() {
  renderStaticTexts();
  renderViews();
  renderLinks();
  const ctx = slotContext();
  slots.renderAll(ctx);
  renderActionBar();
  refreshAddonsPopover();
  publishStatus({ running: ctx.gameRunning, busy: ctx.busy, ready: ctx.ready, gameVersion: ctx.gameVersion, language: ctx.language });
}

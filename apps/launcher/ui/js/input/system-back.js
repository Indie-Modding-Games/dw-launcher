import { isAndroid } from "../platform/platform.js";
import { canGoBack, PRESS } from "./pad-actions.js";

// Android's back button walks the page's history before it leaves the app, so while there is something to close or a
// section to come back from, the history holds one entry more.
let held = false;
let releasing = false;

function follow() {
  if (releasing || held === canGoBack()) return;
  if (held) {
    releasing = true;
    history.back();
  } else {
    held = true;
    history.pushState({ back: true }, "");
  }
}

function onPop() {
  held = false;
  if (releasing) releasing = false;
  else if (canGoBack()) PRESS.b();
  follow();
}

export function initSystemBack() {
  if (!isAndroid()) return;
  window.addEventListener("popstate", onPop);
  new MutationObserver(follow).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["open", "aria-expanded", "aria-current"] });
}

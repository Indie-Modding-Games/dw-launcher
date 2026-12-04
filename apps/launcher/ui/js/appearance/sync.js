import { api } from "../api.js";
import { toast } from "../dom.js";
import { t } from "../i18n.js";

export const look = window.dweAppearance;

// The small copy kept for the next start's first paint.
const PREVIEW_WIDTH = 640;
const PREVIEW_QUALITY = 0.7;

let shownStamp = null;
let warnedStamp;

const choiceOf = ({ theme, accent, wallpaper, dim, blur }) => ({ theme, accent, wallpaper, dim, blur });

function forgetImage() {
  shownStamp = null;
  if (!look.hasImage()) return;
  look.showImage(null);
  look.rememberImage(null);
}

function fallBack(stamp, text) {
  forgetImage();
  look.apply({ ...look.current(), wallpaper: "" });
  if (warnedStamp === stamp) return;
  warnedStamp = stamp;
  toast({ kind: "warning", title: t("appearance.wallpaperTitle"), text });
}

async function decoded(url) {
  const image = new Image();
  image.src = url;
  await image.decode();
  return image;
}

function previewOf(image) {
  const width = Math.min(PREVIEW_WIDTH, image.naturalWidth);
  const canvas = Object.assign(document.createElement("canvas"), { width, height: Math.round((image.naturalHeight * width) / image.naturalWidth) });
  canvas.getContext("2d").drawImage(image, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL("image/jpeg", PREVIEW_QUALITY);
}

async function loadImage(stamp) {
  shownStamp = stamp;
  try {
    const image = await decoded(await api.wallpaperImage());
    if (shownStamp !== stamp) return;
    look.showImage(image.src);
    look.rememberImage(previewOf(image));
  } catch {
    fallBack(stamp, t("appearance.wallpaperBroken"));
  }
}

export function syncAppearance(status) {
  const shown = status?.appearance;
  if (!shown) return;
  look.apply(choiceOf(shown));
  if (shown.wallpaper_missing) fallBack(null, t("appearance.wallpaperMissing"));
  else if (!shown.wallpaper_stamp) forgetImage();
  else if (shown.wallpaper_stamp !== shownStamp) loadImage(shown.wallpaper_stamp);
}

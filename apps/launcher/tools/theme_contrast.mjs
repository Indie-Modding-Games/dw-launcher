// Checks every launcher theme (ui/css/themes, listed in ui/js/appearance-boot.js) and every accent on every theme
// of its scheme: text pairs at WCAG AA (4.5:1), or AAA (7:1) on a contrast theme, focus rings and indicators at
// 3:1, the wallpaper's dim floor against an all-white and an all-black image, and the shade behind the text that a
// theme with a picture lays over it (--picture-floor).
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ui = join(dirname(fileURLToPath(import.meta.url)), "..", "ui");
const themesFolder = join(ui, "css", "themes");
const SHARED_FILES = ["accents.css", "wallpapers.css"];
const AA = 4.5;
const AAA = 7;
const NON_TEXT = 3;
const TEXT_PAIRS = [
  ["text", "bg"], ["text-muted", "bg"], ["text-faint", "bg"],
  ["text", "surface-strong"], ["text-muted", "surface-strong"], ["text-faint", "surface-strong"],
  ["text", "surface"], ["text-muted", "surface"],
  ["text", "btn-bg"], ["text", "btn-hover"], ["text", "input-bg"],
  ["text-muted", "log-bg"], ["danger", "log-bg"],
  ["accent", "bg"], ["accent", "surface-strong"], ["accent-strong", "bg"], ["accent-strong", "surface-strong"],
  ["accent-ink", "accent"], ["accent-ink", "accent-strong"], ["accent-ink", "text"], ["accent-ink", "primary-hover"],
  ["warning", "bg"], ["warning", "surface-strong"], ["danger", "bg"], ["danger", "surface-strong"],
  ["danger-ink", "danger-fill"], ["danger-ink", "danger"], ["neutral-ink", "neutral-fill"],
];
const NON_TEXT_PAIRS = [["focus", "bg"], ["focus", "surface-strong"], ["accent", "btn-bg"], ["accent", "switch-off"]];
const ACCENT_TOKENS = new Set(["accent", "accent-strong", "accent-ink", "focus", "accent-rgb"]);
const WHITE = [255, 255, 255];
const BLACK = [0, 0, 0];

function parseColor(value) {
  const hex = value.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i);
  if (hex) {
    const digits = hex[1].length === 3 ? [...hex[1]].map((d) => d + d).join("") : hex[1];
    return { rgb: [0, 2, 4].map((i) => parseInt(digits.slice(i, i + 2), 16)), alpha: 1 };
  }
  const rgba = value.match(/^rgba?\(([^)]+)\)$/);
  if (!rgba) return null;
  const parts = rgba[1].split(/[\s,/]+/).filter(Boolean).map(Number);
  return { rgb: parts.slice(0, 3), alpha: parts[3] ?? 1 };
}

function tokensOf(block) {
  const tokens = new Map();
  for (const [, name, value] of block.matchAll(/--([\w-]+):\s*([^;]+);/g)) tokens.set(name, value.trim());
  return tokens;
}

const over = (top, alpha, bottom) => top.map((c, i) => c * alpha + bottom[i] * (1 - alpha));

function luminance(rgb) {
  const [r, g, b] = rgb.map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function ratio(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

function solid(tokens, name) {
  const color = parseColor(tokens.get(name) ?? "");
  if (!color) throw new Error(`--${name} is missing or not a colour`);
  if (color.alpha === 1) return color.rgb;
  return over(color.rgb, color.alpha, solid(tokens, "bg"));
}

function check(label, tokens, textMinimum, failures) {
  const pairs = [...TEXT_PAIRS.map((p) => [...p, textMinimum]), ...NON_TEXT_PAIRS.map((p) => [...p, NON_TEXT])];
  for (const [front, back, minimum] of pairs) {
    const value = ratio(solid(tokens, front), solid(tokens, back));
    if (value < minimum) failures.push(`${label}: --${front} on --${back} is ${value.toFixed(2)}:1 (needs ${minimum}:1)`);
  }
}

const channels = (tokens, name) => tokens.get(`${name}-rgb`).split(/\s+/).map(Number);

// The strongest colour each built-in wallpaper lays over the background: rgb(var(--x-rgb) / alpha).
function patternColors(tokens) {
  const css = readFileSync(join(themesFolder, "wallpapers.css"), "utf8");
  const strongest = new Map();
  for (const [, name, alpha] of css.matchAll(/rgb\(var\(--([\w-]+)-rgb\) \/ ([\d.]+)\)/g)) strongest.set(name, Math.max(strongest.get(name) ?? 0, Number(alpha)));
  const bg = solid(tokens, "bg");
  return [...strongest].map(([name, alpha]) => [`--${name}-rgb at ${alpha}`, over(channels(tokens, name), alpha, bg)]);
}

// At slider 0 the dim layer is the theme's base colour at the floor over the wallpaper.
function checkWallpaperFloor(label, tokens, textMinimum, failures) {
  const base = solid(tokens, "bg");
  const backgrounds = [
    ["wallpaper-floor", "a white image", WHITE], ["wallpaper-floor", "a black image", BLACK],
    ...patternColors(tokens).map(([what, color]) => ["pattern-floor", what, color]),
  ];
  for (const [floorToken, what, color] of backgrounds) {
    const floor = Number(tokens.get(floorToken));
    const value = ratio(solid(tokens, "text-muted"), over(base, floor, color));
    if (value < textMinimum) failures.push(`${label}: --text-muted over ${what} at --${floorToken} ${floor} is ${value.toFixed(2)}:1`);
  }
}

// Text straight over a theme's own picture has at least this much of the base colour behind it.
function checkPictureFloor(label, tokens, textMinimum, failures) {
  if (!tokens.has("picture-floor")) return;
  const floor = Number(tokens.get("picture-floor"));
  for (const front of ["text", "text-muted"]) {
    for (const [what, color] of [["white", WHITE], ["black", BLACK]]) {
      const value = ratio(solid(tokens, front), over(channels(tokens, "base"), floor, color));
      if (!(value >= textMinimum)) failures.push(`${label}: --${front} over ${what} at --picture-floor ${floor} is ${value.toFixed(2)}:1`);
    }
  }
}

function themeList() {
  const source = readFileSync(join(ui, "js", "appearance-boot.js"), "utf8");
  const contrast = source.match(/const CONTRAST = "(\w+)"/)[1];
  const entries = source.match(/const THEMES = \[([\s\S]*?)\];/)[1];
  const themes = [...entries.matchAll(/id: "([\w-]+)", scheme: ("[\w-]+"|CONTRAST)/g)].map(([, id, scheme]) => ({
    id,
    scheme: scheme === "CONTRAST" ? contrast : JSON.parse(scheme),
  }));
  const accents = JSON.parse(source.match(/const ACCENTS = (\[[^\]]*\])/)[1]);
  return { themes, contrast, accents };
}

function accentBlocks() {
  const css = readFileSync(join(themesFolder, "accents.css"), "utf8");
  return [...css.matchAll(/\[data-scheme="(\w+)"\]\[data-accent="([\w-]+)"\]\s*\{([^}]*)\}/g)].map((m) => ({ scheme: m[1], id: m[2], tokens: tokensOf(m[3]) }));
}

const base = tokensOf(readFileSync(join(ui, "css", "base.css"), "utf8").match(/:root, \[data-theme\] \{([^}]*)\}/)[1]);
const { themes, contrast, accents } = themeList();
const files = readdirSync(themesFolder).filter((f) => f.endsWith(".css") && !SHARED_FILES.includes(f));
const failures = [];
for (const file of files) if (!themes.some((t) => `${t.id}.css` === file)) failures.push(`${file} is not in THEMES`);
const blocks = accentBlocks();
for (const theme of themes) {
  const tokens = new Map([...base, ...tokensOf(readFileSync(join(themesFolder, `${theme.id}.css`), "utf8"))]);
  const minimum = theme.scheme === contrast ? AAA : AA;
  check(theme.id, tokens, minimum, failures);
  checkWallpaperFloor(theme.id, tokens, minimum, failures);
  checkPictureFloor(theme.id, tokens, minimum, failures);
  if (theme.scheme === contrast) continue;
  for (const accent of accents) {
    const block = blocks.find((b) => b.scheme === theme.scheme && b.id === accent);
    if (!block) {
      failures.push(`accents.css has no ${theme.scheme} shade of ${accent}`);
      continue;
    }
    const accented = new Map([...tokens, ...[...block.tokens].filter(([name]) => ACCENT_TOKENS.has(name))]);
    check(`${theme.id} + ${accent}`, accented, minimum, failures);
    checkWallpaperFloor(`${theme.id} + ${accent}`, accented, minimum, failures);
  }
}
console.log(`${themes.length} themes, ${accents.length} accents: ${failures.length} problems`);
for (const failure of failures) console.log(`  ${failure}`);
process.exit(failures.length ? 1 : 0);

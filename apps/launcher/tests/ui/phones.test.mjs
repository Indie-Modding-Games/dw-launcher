// Every section on phones: nothing off the screen, no target too small to touch, and what blocks the game in sight.
// The sizes are what the system bars leave (MainActivity.kt pads the page by them).
import test from "node:test";
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { startBrowser } from "./browser.mjs";

const PHONES = { "small phone": [360, 568], "phone": [412, 851], "phone on its side": [760, 312], "phone with a short page": [360, 721], "folded cover": [344, 826], "unfolded": [673, 793] };
const VIEWS = ["home", "games", "images", "species", "expansions", "addons", "news", "about", "settings"];
const TOUCH = 44;

const WRONG = `(() => {
  const found = [];
  if (document.documentElement.scrollWidth > innerWidth + 1) found.push("the page scrolls sideways");
  const seen = (node) => node.checkVisibility({ visibilityProperty: true }) && node.getBoundingClientRect().width > 0;
  for (const node of document.querySelectorAll("button, a, select, summary, input:not([type=file])")) {
    if (!seen(node)) continue;
    const box = (node.closest("label, .switch") ?? node).getBoundingClientRect();
    const name = node.id || node.className || node.tagName;
    if (box.left < -1 || box.right > innerWidth + 1) found.push(name + " is off the screen");
    if (!node.matches(".switch, .switch *") && (box.width < ${TOUCH} || box.height < ${TOUCH})) found.push(name + " is " + Math.round(box.width) + "x" + Math.round(box.height));
  }
  return found;
})()`;

const MAIN_ACTION = `(() => {
  const box = document.getElementById("mainAction").getBoundingClientRect();
  const [x0, y0] = [box.left + box.width / 2, box.top + box.height / 2];
  const found = [];
  if (box.bottom > document.getElementById("main").getBoundingClientRect().bottom + 1) found.push("it ends below the page");
  for (const [x, y] of [[box.left + 6, y0], [box.right - 6, y0], [x0, box.top + 4], [x0, box.bottom - 4]]) {
    const over = document.elementFromPoint(x, y);
    if (!over?.closest("#mainAction")) found.push("covered by " + (over?.id || over?.className || over?.tagName));
  }
  for (const item of document.querySelectorAll("#rail button")) {
    const edge = item.getBoundingClientRect();
    if (item.checkVisibility() && (edge.left < -1 || edge.right > innerWidth + 1)) found.push(item.id + " is off the screen");
  }
  return found;
})()`;

// Android's font size setting reaches the page as larger text, not as a larger root.
const largerText = (scale) => `(() => {
  const all = [...document.querySelectorAll("body, body *")];
  const sizes = all.map((node) => parseFloat(getComputedStyle(node).fontSize));
  all.forEach((node, index) => node.style.setProperty("font-size", sizes[index] * ${scale} + "px", "important"));
})()`;

// One line each, all the same size, and never under 10 px.
const BAR_LABELS = `(() => [...document.querySelectorAll("#rail .side-label")].filter((label) => label.checkVisibility()).filter((label) => {
  const size = parseFloat(getComputedStyle(label).fontSize), text = document.createRange();
  text.selectNodeContents(label);
  const lines = text.getClientRects().length, drawn = size * label.currentCSSZoom;
  return lines !== 1 || drawn < 10 || label.scrollWidth > label.clientWidth;
}).map((label) => label.textContent))()`;
const LANGUAGES = readdirSync(new URL("../../ui/js/i18n/", import.meta.url)).filter((file) => /^[a-z]{2,3}(_\w+)?\.js$/.test(file)).map((file) => file.slice(0, -3));

let browser;
test.before(async () => { browser = await startBrowser(); });
test.after(() => browser?.stop());

async function openPhone(options, [width, height]) {
  const page = await browser.open({ platform: "android", ...options }, { width, height, mobile: true });
  await page.send("Emulation.setTouchEmulationEnabled", { enabled: true });
  return page;
}

test("the bottom bar keeps every label on one line in every language", { timeout: 240_000 }, async () => {
  assert.equal(LANGUAGES.length, 29);
  for (const lang of LANGUAGES) {
    const page = await openPhone({ lang }, PHONES["folded cover"]);
    assert.deepEqual(await page.run(BAR_LABELS), [], lang);
    for (const scale of [1.5, 4 / 3]) {
      await page.run(largerText(scale));
      await page.until(`${lang}: the labels fit`, `(${BAR_LABELS}).length === 0`);
    }
    await page.close();
  }
});

for (const [phone, size] of Object.entries(PHONES)) {
  test(`every section fits a ${phone}`, { timeout: 120_000 }, async () => {
    const page = await openPhone({ lang: "de", state: "update", addon: 1 }, size);
    for (const view of VIEWS) {
      await page.run(`document.querySelector('[data-view="${view}"]')?.click()`);
      assert.deepEqual(await page.run(WRONG), [], view);
    }
    await page.close();
  });

  test(`the main action needs no scrolling on a ${phone}`, { timeout: 120_000 }, async () => {
    for (const [lang, state] of [["es", "ready"], ["de", "update"], ["de", "first-run"], ["de", "running"], ["ru", "update"], ["el", "update"], ["fil", "first-run"], ["ms", "first-run"], ["ru", "running"]]) {
      for (const scale of [1, 1.5]) {
        const page = await openPhone({ lang, state }, size);
        await page.run(largerText(scale));
        assert.deepEqual(await page.run(MAIN_ACTION), [], `${lang} ${state} ${scale}`);
        await page.close();
      }
    }
  });

  test(`a GPU that cannot run the game is said in sight on a ${phone}`, async () => {
    const page = await openPhone({ lang: "es", gpu: "old-driver" }, size);
    await page.until("the notice", `!document.getElementById("notice").hidden`);
    assert.ok(await page.run(`document.querySelector("#notice h2, #notice strong").getBoundingClientRect().bottom <= document.getElementById("main").getBoundingClientRect().bottom`));
    assert.deepEqual(await page.run(WRONG), []);
    await page.close();
  });
}

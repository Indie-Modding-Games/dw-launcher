import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { after, before, test } from "node:test";
import { startBrowser } from "./browser.mjs";

const LANGUAGES = readdirSync(new URL("../../ui/js/i18n/", import.meta.url)).filter((file) => /^[a-z]{2,3}(_[a-z]+)?\.js$/.test(file)).map((file) => file.slice(0, -3));
const VIEWS = ["home", "games", "images", "species", "expansions", "addons", "news", "settings", "about"];
const SIZES = [{ width: 1280, height: 760 }, { width: 960, height: 600 }, { width: 360, height: 740 }];

// Names wider than their box or outside the window, and single words broken in two lines.
const CUT = `(() => {
  const cut = [];
  for (const node of document.querySelectorAll("#rail .side-label, .view:not([hidden]) :is(h1, h2, h3, .button, .settings-tab, .game-card)")) {
    if (!node.offsetParent || getComputedStyle(node).position === "absolute") continue;
    const box = node.getBoundingClientRect();
    if (node.scrollWidth > node.clientWidth + 1 || box.left < -1 || box.right > innerWidth + 1) cut.push(node.textContent);
  }
  for (const node of document.querySelectorAll("#rail .side-label, .view:not([hidden]) :is(h1, .settings-tab)")) {
    const word = node.textContent.trim();
    if (!node.offsetParent || !/^[\\p{L}-]+$/u.test(word) || /[\\p{Script=Han}\\p{Script=Kana}\\p{Script=Thai}]/u.test(word)) continue;
    const text = document.createRange();
    text.selectNodeContents(node);
    const tops = [...text.getClientRects()].filter((r) => r.width > 1).map((r) => r.bottom);
    if (Math.max(...tops) - Math.min(...tops) > parseFloat(getComputedStyle(node).fontSize) * 0.8) cut.push(word + " in two lines");
  }
  const rail = document.getElementById("rail");
  if (rail.scrollWidth > rail.clientWidth + 1 && getComputedStyle(rail).flexDirection === "row") cut.push("the bar");
  return cut;
})()`;

let browser;
before(async () => (browser = await startBrowser()));
after(() => browser.stop());

test("no name is cut in any language, at any size", { timeout: 300_000 }, async () => {
  assert.ok(LANGUAGES.length > 20);
  const found = [];
  for (const lang of LANGUAGES) {
    const page = await browser.open({ lang }, SIZES[0]);
    for (const { width, height } of SIZES) {
      await page.size(width, height);
      for (const view of VIEWS) {
        await page.run(`document.querySelector('#rail [data-view="${view}"]').click()`);
        const cut = await page.run(CUT);
        if (cut.length) found.push(`${lang} ${width} ${view}: ${cut.join(" | ")}`);
      }
    }
    found.push(...page.problems);
    await page.close();
  }
  assert.deepEqual(found, []);
});

test("the four games share a row at the usual window size", async () => {
  const page = await browser.open({}, { width: 1280, height: 760 });
  await page.run(`document.querySelector('[data-view="games"]').click()`);
  const tops = await page.run(`[...document.querySelectorAll(".game-card")].map((card) => Math.round(card.getBoundingClientRect().top))`);
  assert.equal(tops.length, 4);
  assert.equal(new Set(tops).size, 1);
  await page.close();
});

test("only the Island theme shows the island, and only at its hour", async () => {
  const picture = `getComputedStyle(document.querySelector(".backdrop-scene"))`;
  for (const [hour, part] of [[6, "dawn"], [12, "day"], [18, "sunset"], [23, "night"]]) {
    const page = await browser.open({ hour });
    assert.match(await page.run(`${picture}.backgroundImage`), new RegExp(`/${part}\\.webp`));
    await page.run(`document.querySelector('[data-view="news"]').click()`);
    assert.match(await page.run(`${picture}.backgroundImage`), new RegExp(`/${part}-blur\\.webp`));
    await page.close();
  }
  for (const theme of ["system", "dark", "light", "high-contrast"]) {
    const page = await browser.open({ theme });
    assert.equal(await page.run(`${picture}.display`), "none");
    assert.equal(await page.run(`getComputedStyle(document.querySelector(".home-logo")).display`), "none");
    await page.close();
  }
});

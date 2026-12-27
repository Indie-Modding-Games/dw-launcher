import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { after, before, test } from "node:test";
import { startBrowser } from "./browser.mjs";

const LANGUAGES = readdirSync(new URL("../../ui/js/i18n/", import.meta.url)).filter((file) => /^[a-z]{2,3}(_[a-z]+)?\.js$/.test(file)).map((file) => file.slice(0, -3));
const DESKTOP = { width: 1280, height: 760 };
const PHONE = { width: 390, height: 844 };
const PHONE_SIDEWAYS = { width: 844, height: 390 };

let browser;
before(async () => (browser = await startBrowser()));
after(() => browser.stop());

async function settings(options, size = DESKTOP) {
  const page = await browser.open(options, size);
  await page.run(`document.querySelector('#rail [data-view="settings"]').click()`);
  return page;
}

const cards = (page) =>
  page.run(`[...document.querySelectorAll("#spanel-general .is-pair .look-card")].map((card) => ({
    id: card.id, chosen: card.getAttribute("aria-pressed") === "true", disabled: card.disabled, focus: card === document.activeElement,
  }))`);
const card = (id, chosen, disabled = false, focus = false) => ({ id: `gameInterface-${id}`, chosen, disabled, focus });
const lead = (page) => page.run(`document.querySelector("#spanel-general .panel-lead").textContent`);

async function done(page) {
  assert.deepEqual(page.problems, []);
  await page.close();
}

test("without the new interface in the game nothing is offered or mentioned", async () => {
  const page = await settings({});
  assert.deepEqual(await cards(page), []);
  assert.doesNotMatch(await page.run(`document.getElementById("settingsView").innerText`), /interface/i);
  await done(page);
});

test("a click picks the interface and the keyboard stays on it", async () => {
  const page = await settings({ interface: "new" });
  assert.deepEqual(await cards(page), [card("classic", false), card("new", true)], "the default comes first");
  assert.match(await lead(page), /interface/);
  await page.run(`document.getElementById("gameInterface-classic").click()`);
  await page.until("the classic one", `document.getElementById("gameInterface-classic").getAttribute("aria-pressed") === "true"`);
  await page.until("the focus", `document.activeElement.id === "gameInterface-classic"`);
  assert.deepEqual(await cards(page), [card("classic", true, false, true), card("new", false)]);
  await done(page);
});

test("another interface chosen in the game is said, and neither card is lit", async () => {
  const page = await settings({ interface: "other" });
  assert.deepEqual(await cards(page), [card("classic", false), card("new", false)]);
  assert.match(await page.run(`document.getElementById("spanel-general").innerText`), /The game uses another interface/);
  await done(page);
});

test("the game open locks the choice and says why", async () => {
  const page = await settings({ interface: "new", state: "running" });
  assert.deepEqual(await cards(page), [card("classic", false, true), card("new", true, true)]);
  assert.match(await page.run(`document.getElementById("spanel-general").innerText`), /Close the game to change it/);
  await done(page);
});

test("the choice fits in every language, on a computer and on a phone either way up", { timeout: 300_000 }, async () => {
  const cut = `[...document.querySelectorAll("#spanel-general :is(.panel-lead, .look-card, .look-card *, .card p)")]
    .filter((node) => { const box = node.getBoundingClientRect(); return box.width && (node.scrollWidth > node.clientWidth + 1 && node.clientWidth || box.left < -1 || box.right > innerWidth + 1); })
    .map((node) => node.textContent.slice(0, 40))`;
  const found = [];
  for (const lang of LANGUAGES) {
    for (const size of [DESKTOP, PHONE, PHONE_SIDEWAYS]) {
      const page = await settings({ lang, interface: "other" }, size);
      assert.equal((await cards(page)).length, 2);
      found.push(...(await page.run(cut)).map((text) => `${lang} ${size.width}: ${text}`), ...page.problems);
      await page.close();
    }
  }
  assert.deepEqual(found, []);
});

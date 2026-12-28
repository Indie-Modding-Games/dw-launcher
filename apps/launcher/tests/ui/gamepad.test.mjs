import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { startBrowser } from "./browser.mjs";

const SECTION = `document.querySelector(".view:not([hidden])").id`;
const NEWS_BUTTON = 2;
const FRAMES = `new Promise((done) => { let left = 5; const next = () => (left-- ? requestAnimationFrame(next) : done(true)); next(); })`;

let browser;

before(async () => (browser = await startBrowser()));
after(() => browser.stop());

async function openWithPad(scene) {
  const page = await browser.open(scene);
  await page.run(`(() => {
    window.pad = { axes: [0, 0], buttons: Array.from({ length: 17 }, () => ({ pressed: false })) };
    navigator.getGamepads = () => [window.pad];
    window.dispatchEvent(new Event("gamepadconnected"));
  })()`);
  return page;
}

async function hold(page, pressed) {
  await page.run(`void (window.pad.buttons[${NEWS_BUTTON}].pressed = ${pressed})`);
  await page.run(FRAMES);
}

test("the gamepad moves through the launcher", async () => {
  const page = await openWithPad();
  await hold(page, true);
  assert.equal(await page.run(SECTION), "newsView");
  await page.close();
});

test("the gamepad belongs to the game while it runs, and a button still held at the end does nothing", async () => {
  const page = await openWithPad({ state: "running" });
  await hold(page, true);
  assert.equal(await page.run(SECTION), "homeView");
  await page.run(`import("/js/state/state.js").then(({ state }) => void (state.status.game_running = false))`);
  await page.run(FRAMES);
  assert.equal(await page.run(SECTION), "homeView");
  await hold(page, false);
  await hold(page, true);
  assert.equal(await page.run(SECTION), "newsView");
  await page.close();
});

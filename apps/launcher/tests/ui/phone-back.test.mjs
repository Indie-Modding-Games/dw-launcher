import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { startBrowser } from "./browser.mjs";

const PHONE = { width: 412, height: 915, mobile: true, userAgent: "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36" };
const VIEW = `document.querySelector(".view:not([hidden])").id`;

let browser;
let page;
before(async () => (browser = await startBrowser()));
after(() => browser.stop());

const depth = () => page.run("history.length");
const holds = (value) => page.until(`back ${value ? "to be ours" : "to leave the app"}`, `(history.state?.back === true) === ${value}`);
const back = () => page.run("history.back()");

test("the back button closes what is open, then goes home, then leaves", async () => {
  page = await browser.open({ platform: "android" }, PHONE);
  await holds(false);
  await page.click('#rail [data-view="settings"]');
  await holds(true);
  await page.click("#moreButton");
  assert.equal(await page.run(`document.getElementById("moreButton").getAttribute("aria-expanded")`), "true");
  await back();
  await page.until("the menu to close", `document.getElementById("moreButton").getAttribute("aria-expanded") === "false"`);
  assert.equal(await page.run(VIEW), "settingsView");
  await holds(true);
  await back();
  await page.until("home", `${VIEW} === "homeView"`);
  await holds(false);
  assert.deepEqual(page.problems, []);
});

test("going home by hand leaves nothing for the back button to undo", async () => {
  page = await browser.open({ platform: "android" }, PHONE);
  const before = await depth();
  for (const view of ["games", "settings", "home", "news", "home"]) {
    await page.click(`#rail [data-view="${view}"]`);
    await holds(view !== "home");
  }
  assert.ok((await depth()) <= before + 1);
  assert.deepEqual(page.problems, []);
});

test("a computer's history is left alone", async () => {
  page = await browser.open();
  const before = await depth();
  await page.click('#rail [data-view="settings"]');
  assert.equal(await depth(), before);
});

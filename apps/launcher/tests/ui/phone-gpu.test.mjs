import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { readdirSync } from "node:fs";
import { startBrowser } from "./browser.mjs";

const LANGUAGES = readdirSync(new URL("../../ui/js/i18n/", import.meta.url)).filter((file) => /^[a-z]{2,3}(_[a-z]+)?\.js$/.test(file)).map((file) => file.slice(0, -3));
const PHONE = { width: 412, height: 915, mobile: true, userAgent: "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36" };
const DESKTOP_WORDS = /nvidia|amd |intel|windows|computer|graphics card/i;

let browser;
before(async () => (browser = await startBrowser()));
after(() => browser.stop());

async function notice(options) {
  const page = await browser.open({ platform: "android", ...options }, PHONE);
  await page.until("the notice", `!document.getElementById("notice").hidden`);
  const shown = await page.run(`(() => {
    const box = document.getElementById("notice");
    const details = box.querySelector("details")?.innerText ?? "";
    return { text: box.innerText.replace(details, ""), buttons: [...box.querySelectorAll("button")].map((b) => b.innerText.trim()), report: box.querySelector("pre")?.textContent ?? "" };
  })()`);
  await page.run(`document.querySelector('#rail [data-view="settings"]').click()`);
  shown.settings = await page.run(`document.getElementById("settingsView").innerText`);
  const problems = page.problems;
  await page.close();
  assert.deepEqual(problems, []);
  return shown;
}

test("an old driver sends to a system update, never to a driver page", async () => {
  const { text, buttons, report, settings } = await notice({ gpu: "old-driver" });
  assert.match(text, /Your graphics driver is too old/);
  assert.match(text, /The GPU can run the game/);
  assert.match(text, /system update in the device's Settings/);
  assert.match(text, /Adreno \(TM\) 725/);
  assert.match(text, /512\.615\.35/, "the driver's version is in sight");
  assert.match(report, /512\.615\.35/);
  assert.doesNotMatch(text, DESKTOP_WORDS);
  assert.ok(!buttons.some((label) => DESKTOP_WORDS.test(label)), buttons.join());
  assert.match(settings, /Device requirements/);
  assert.match(settings, /cannot use this device's GPU \(Adreno \(TM\) 725\)/);
});

test("a GPU that cannot run the game is not sent to update anything", async () => {
  const { text } = await notice({ gpu: "cannot" });
  assert.match(text, /This device's GPU cannot run the game/);
  assert.match(text, /no system update will fix it/);
  assert.match(text, /Mali-G52/);
  assert.doesNotMatch(text, /Look for a system update/);
  assert.doesNotMatch(text, DESKTOP_WORDS);
});

test("a GPU without a known driver is not told that none will ever do", async () => {
  const { text } = await notice({ gpu: "no-driver" });
  assert.match(text, /The game cannot use this device's GPU/);
  assert.match(text, /We know of no driver for this GPU/);
  assert.match(text, /Adreno \(TM\) 650/);
  assert.doesNotMatch(text, /no system update will fix it|Look for a system update/);
  assert.doesNotMatch(text, DESKTOP_WORDS);
});

test("without the engine's answer the launcher does not say which of the two it is", async () => {
  const { text } = await notice({ gpu: "unknown" });
  assert.match(text, /Either the driver is old or the GPU does not support it/);
  assert.match(text, /If the newest update does not help/);
});

test("a phone in the compatible mode plays, and says so", async () => {
  const { text, buttons } = await notice({ gpu: "compatible" });
  assert.match(text, /Mali-G77/);
  assert.ok(buttons.includes("Got it"));
  assert.doesNotMatch(text, DESKTOP_WORDS);
});

test("little space on a phone does not offer another folder", async () => {
  const { text, buttons } = await notice({ space: "low", state: "first-run" });
  assert.doesNotMatch(text, /another disk/);
  assert.deepEqual(buttons, ["Check again"]);
});

test("the answer reads whole in every language", { timeout: 300_000 }, async () => {
  for (const [index, lang] of LANGUAGES.entries()) {
    const gpu = ["old-driver", "cannot", "no-driver", "unknown", "compatible"][index % 5];
    const { text } = await notice({ gpu, lang });
    assert.doesNotMatch(text, /[{}]|phone\.|why\.|req\.|undefined/, `${lang} ${gpu}`);
  }
});

import assert from "node:assert/strict";
import { after, afterEach, before, test } from "node:test";
import { startBrowser } from "./browser.mjs";

const NOTICE = `document.querySelector("#messageNotice .crash-notice")`;
const ANSWERS = `document.querySelectorAll("#messageNotice button").length`;

let browser;
let page;

before(async () => (browser = await startBrowser()));
after(() => browser.stop());
afterEach(async () => {
  const problems = page?.problems ?? [];
  await page?.close();
  page = null;
  assert.deepEqual(problems, []);
});

const open = async (options) => (page = await browser.open(options));
const noticeText = () => page.run(`${NOTICE}.innerText`);
const sent = () => page.run(`fakeCalls.filter((call) => call === "set_crash_reports").length`);
const crash = (notice) => page.run(`fakeEmit("game-exited", { failed: true, code: 3, reason: "crash", log: ["line"], report: null, advice: [], crash: ${notice} })`);

test("the first crash gives its code and asks once", async () => {
  await open({ crash: "ask" });
  await crash(`{ code: "K7F3", kind: "exit", asks: true }`);
  await page.until("the message", `document.getElementById("messageDialog").open`);
  assert.match(await noticeText(), /K7F3/);
  assert.equal(await page.run(ANSWERS), 2);
  await page.click("#crashAlways");
  await page.until("the answer", `${ANSWERS} === 0`);
  assert.match(await noticeText(), /sends itself/);
  assert.equal(await sent(), 1);
});

test("saying no sends nothing and leaves the switch off", async () => {
  await open({ crash: "ask", last: "off" });
  await page.until("the message", `document.getElementById("messageDialog").open`);
  assert.match(await page.run(`document.getElementById("messageTitle").textContent`), /computer turned off/);
  await page.click("#crashNever");
  await page.until("the answer", `${ANSWERS} === 0`);
  assert.match(await noticeText(), /Nothing will be sent/);
  await page.click("#messageDismiss");
  await page.click('#rail [data-view="settings"]');
  assert.equal(await page.run(`document.getElementById("crashReports").checked`), false);
  await page.click("#crashReports");
  await page.until("the switch on", `document.getElementById("crashReports").checked`);
  assert.equal(await sent(), 2);
});

test("a player who agreed is told, not asked", async () => {
  await open({ crash: "on" });
  await crash(`{ code: "K7F3", kind: "exit", asks: false }`);
  await page.until("the message", `document.getElementById("messageDialog").open`);
  assert.equal(await page.run(ANSWERS), 0);
  assert.match(await noticeText(), /sends itself/);
});

test("without a report server there is no code and no setting", async () => {
  await open();
  await crash("null");
  await page.until("the message", `document.getElementById("messageDialog").open`);
  assert.equal(await page.run(`${NOTICE} === null`), true);
  await page.click("#messageDismiss");
  await page.click('#rail [data-view="settings"]');
  assert.equal(await page.run(`document.getElementById("crashReports") === null`), true);
});

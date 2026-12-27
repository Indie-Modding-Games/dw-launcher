import assert from "node:assert/strict";
import { after, afterEach, before, test } from "node:test";
import { startBrowser } from "./browser.mjs";

const PHONE = { width: 412, height: 915, mobile: true, userAgent: "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36" };
const SECTION = `document.querySelector(".view:not([hidden])").id`;
const FOCUS = "document.activeElement.id";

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

const open = async (options, screen) => (page = await browser.open(options, screen));
const section = () => page.run(SECTION);
const tab = () => page.run(`document.querySelector('[role="tab"][aria-selected="true"]').id`);
const pad = (button) => page.run(`import("/js/input/pad-actions.js").then(({ PRESS }) => PRESS.${button}())`);

test("the sidebar opens every section, marks it and keeps the focus", async () => {
  await open();
  for (const view of ["games", "images", "species", "expansions", "addons", "news", "settings", "about", "home"]) {
    await page.click(`#rail [data-view="${view}"]`);
    assert.equal(await section(), `${view}View`);
    assert.deepEqual(await page.run(`[...document.querySelectorAll('#rail [aria-current="page"]')].map((item) => item.dataset.view)`), [view]);
    assert.equal(await page.run("document.activeElement.dataset.view"), view);
    assert.equal(await page.run(`document.querySelectorAll("h1").length - document.querySelectorAll(".view[hidden] h1, .autostart h1").length`), 1);
  }
  assert.equal(await page.run(`document.querySelectorAll("dialog[open]").length`), 0);
});

test("Configure stays a menu and its Settings leads to the General tab", async () => {
  await open();
  await page.click("#configureButton");
  assert.equal(await page.run(`document.querySelectorAll("#configureMenu [role=menuitem]").length`), 4);
  await page.click("#configureMenu [role=menuitem]");
  assert.equal(await section(), "settingsView");
  assert.equal(await tab(), "stab-general");
  assert.equal(await page.run(FOCUS), "stab-general");
  assert.equal(await page.run(`document.getElementById("configureMenu").hidden`), true);
});

test("the notice about the free space leads to the data folder in Settings", async () => {
  await open({ space: "low" });
  await page.until("the notice", `!document.getElementById("notice").hidden`);
  await page.click("#notice .button:last-child");
  assert.equal(await section(), "settingsView");
  assert.equal(await tab(), "stab-general");
});

test("the version pill shows version and build, and Preview until 1.0.0", async () => {
  const pill = () => page.run(`document.querySelector(".is-version").innerText.split("\\n").map((line) => line.trim()).filter(Boolean)`);
  for (const [version, shown] of [
    ["0.9.0-preview.1212", ["Version 0.9.0.1212", "Preview"]],
    ["1.0.0-release.1212", ["Version 1.0.0.1212"]],
    ["1.0.0", ["Version 1.0.0"]],
  ]) {
    await open({ version });
    assert.deepEqual(await pill(), shown);
    await page.close();
  }
  page = null;
});

test("a new version shows its dot, and its pill and the Home card lead to News", async () => {
  await open({ state: "update" });
  await page.until("the update", `Boolean(document.querySelector(".is-update .pill-button"))`);
  assert.equal(await page.run(`document.querySelectorAll('[data-view="news"] .dot').length`), 1);
  await page.click(".is-update .pill-button");
  assert.equal(await section(), "newsView");
  assert.equal(await page.run(FOCUS), "newsViewTitle");
  assert.equal(await page.run(`document.querySelectorAll("#newsMain .notes li").length`), 5);
  await page.press("Escape");
  assert.equal(await section(), "homeView");
  assert.equal(await page.run(`document.querySelectorAll("#homeNewsLines li").length`), 3);
  await page.click("#homeNewsMore");
  assert.equal(await section(), "newsView");
});

test("the keyboard walks the Settings tabs and Escape goes Home", async () => {
  await open();
  await page.press("Tab", { ctrl: true });
  assert.equal(await section(), "homeView");
  await page.click('#rail [data-view="settings"]');
  await page.press("PageDown", { ctrl: true });
  assert.equal(await tab(), "stab-appearance");
  await page.press("PageUp", { ctrl: true });
  await page.press("PageUp", { ctrl: true });
  assert.equal(await tab(), "stab-advanced");
  await page.press("ArrowDown");
  assert.equal(await tab(), "stab-general");
  assert.equal(await page.run(`document.querySelectorAll(".settings-panel:not([hidden]) .setting").length > 0`), true);
  await page.press("Escape");
  assert.equal(await section(), "homeView");
});

test("Escape closes a dialog before it leaves the section", async () => {
  await open();
  await page.click('#rail [data-view="games"]');
  await page.run(`fakeEmit("game-exited", { failed: true, code: 3, reason: "crash", log: ["line"], report: null, advice: [] })`);
  await page.until("the message", `document.getElementById("messageDialog").open`);
  await page.press("Escape");
  await page.until("the closed message", `!document.getElementById("messageDialog").open`);
  assert.equal(await section(), "gamesView");
});

test("reading the disc again from Settings goes back Home, where the progress is", async () => {
  await open();
  await page.click('#rail [data-view="settings"]');
  await page.click("#stab-disc");
  await page.click("#spanel-disc .button");
  assert.equal(await section(), "homeView");
  await page.until("the disc", `fakeCalls.includes("reextract")`);
});

test("the controller's buttons reach the sections, the tabs, Configure and News", async () => {
  await open();
  await pad("x");
  assert.equal(await section(), "newsView");
  await pad("rb");
  assert.equal(await tab(), "stab-general");
  await pad("rb");
  assert.equal(await tab(), "stab-appearance");
  await pad("lb");
  await pad("lb");
  assert.equal(await section(), "newsView");
  await pad("y");
  assert.equal(await section(), "homeView");
  assert.equal(await page.run(`document.getElementById("configureMenu").hidden`), false);
  await page.press("Escape");
  await page.click('#rail [data-view="about"]');
  await pad("b");
  assert.equal(await section(), "homeView");
});

test("an add-on's page, settings, news and count have their place", async () => {
  await open({ addon: "1" });
  await page.until("the add-on", `document.querySelectorAll("#sidebar .is-addon").length === 1 && document.querySelectorAll("#newsAside .is-addon").length > 0`);
  assert.equal(await page.run(`document.querySelector('[data-view="addons"] .count').textContent`), "1");
  await page.click("#sidebar .is-addon");
  assert.equal(await section(), "addonView");
  const frame = await page.run(`(window.keptFrame = document.querySelector("#tabpanels iframe")) !== null`);
  assert.equal(frame, true);
  await page.click('#rail [data-view="addons"]');
  assert.equal(await page.run(`document.querySelectorAll("#addonCards > .is-addon iframe").length`), 1);
  assert.equal(await page.run(`document.querySelectorAll("#settingsPanels iframe").length`), 0);
  await page.click("#addonCards .addon-actions .button");
  assert.equal(await section(), "addonView");
  assert.equal(await page.run(`document.querySelector("#tabpanels iframe") === window.keptFrame`), true);
});

test("a file dropped on Add-ons is read as an add-on, and only there", async () => {
  await open();
  await page.run(`fakeDrop({ type: "drop", paths: ["/a.zip"] })`);
  assert.equal(await page.run(`fakeCalls.includes("addon_inspect")`), false);
  await page.click('#rail [data-view="addons"]');
  await page.run(`fakeDrop({ type: "enter", paths: ["/a.zip"] })`);
  assert.equal(await page.run(`document.getElementById("addonDrop").classList.contains("is-dragging")`), true);
  await page.run(`fakeDrop({ type: "drop", paths: ["/a.zip"] })`);
  await page.until("the add-on's reading", `fakeCalls.includes("addon_inspect")`);
});

test("the phone's bar keeps the main sections and More opens the others", async () => {
  await open({ platform: "android" }, PHONE);
  const shown = `[...document.querySelectorAll("#rail .side-item")].filter((item) => item.offsetParent).map((item) => item.dataset.view ?? item.id)`;
  assert.deepEqual(await page.run(shown), ["home", "games", "news", "settings", "moreButton"]);
  for (const [at, view] of ["images", "species", "expansions", "addons", "about"].entries()) {
    await page.click("#moreButton");
    await page.click(`#morePanel li:nth-child(${at + 1}) button`);
    assert.equal(await section(), `${view}View`);
    assert.equal(await page.run(`document.activeElement.tagName`), "H1");
    assert.equal(await page.run(`document.getElementById("moreButton").classList.contains("is-current")`), true);
    assert.equal(await page.run(`document.getElementById("morePanel").hidden`), true);
  }
});

test("no section shows a missing value as text before the game is there", async () => {
  await open({ state: "first-run" });
  for (const view of ["games", "images", "species", "expansions", "addons", "news", "settings", "about"]) {
    await page.click(`#rail [data-view="${view}"]`);
    if (view === "images") await page.until("the reason", `document.querySelector("#imagesStatus .is-warning")`);
    assert.doesNotMatch(await page.run(`document.getElementById("${view}View").innerText`), /\b(null|undefined|NaN)\b/, view);
  }
});

test("the first run and a running game show on Home as before", async () => {
  await open({ state: "first-run" });
  assert.equal(await page.run(`!document.getElementById("firstRun").hidden && document.getElementById("homeNews").hidden`), true);
  await page.close();
  await open({ state: "running" });
  assert.equal(await page.run(`document.querySelectorAll(".status-pill.is-running").length`), 1);
});

test("the extra content shows its progress on Home and never stops Play", async () => {
  await open();
  await page.until("the sync", `Boolean(window.fakeExtrasDone)`);
  assert.equal(await page.run(`document.querySelectorAll(".is-extras").length`), 0);
  await page.run(`fakeEmit("extras", { done: 1048576, total: 4194304 })`);
  assert.equal(await page.run(`document.querySelector(".is-extras [role=progressbar]").getAttribute("aria-valuenow")`), "25");
  assert.match(await page.run(`document.querySelector(".is-extras").innerText`), /extra content/);
  assert.equal(await page.run(`document.getElementById("mainAction").disabled`), false);
  await page.click('#rail [data-view="species"]');
  const asked = `fakeCalls.filter((call) => call === "species_list").length`;
  const before = await page.run(asked);
  await page.run(`fakeExtrasDone({ installed: ["own"], waiting: false })`);
  await page.until("the new species", `${asked} > ${before}`);
  assert.equal(await page.run(`document.querySelectorAll(".is-extras").length`), 0);
  assert.equal(await page.run(`document.querySelectorAll("dialog[open], .toast").length`), 0);
});

test("extra content that waited goes in when the game ends", async () => {
  await open({ state: "running" });
  await page.until("the sync", `Boolean(window.fakeExtrasDone)`);
  const asked = `fakeCalls.filter((call) => call === "sync_extras").length`;
  await page.run(`fakeExtrasDone({ installed: [], waiting: true })`);
  assert.equal(await page.run(asked), 1);
  await page.run(`fakeEmit("game-exited", { failed: false, log: [], advice: [] })`);
  await page.until("the second try", `${asked} === 2`);
});

test("turning an expansion off says what goes off with it", async () => {
  await open({ expansions: 1 });
  await page.click('#rail [data-view="expansions"]');
  await page.until("the list", `document.querySelectorAll("#expansionsList li").length === 3`);
  const text = await page.run(`document.getElementById("expansionsList").innerText`);
  assert.match(text, /Includes: Caves/);
  assert.match(text, /Needed by Maps/);
  assert.match(text, /Needs base_maps 2\.0\.0, which is not installed/);
  const on = `[...document.querySelectorAll("#expansionsList .switch")].map((box) => box.checked)`;
  await page.click("#expansion-switch-places");
  assert.match(await page.run(`document.getElementById("askDialog").innerText`), /also turns off: Maps/);
  await page.click("#askCancel");
  await page.until("the list as it was", `${on}.join() === "true,true,false"`);
  await page.click("#expansion-switch-places");
  await page.click("#askOk");
  await page.until("both off", `${on}.join() === "false,false,false"`);
  await page.click("#expansion-switch-places");
  await page.until("one on, with no question", `${on}.join() === "true,false,false"`);
  assert.equal(await page.run(`document.querySelectorAll("dialog[open]").length`), 0);
});

test("a question asked right after another one closes stays open", async () => {
  await open({ expansions: 1 });
  const answers = await page.run(`(async () => {
    const { ask } = await import("/js/dom.js");
    const question = () => ask({ title: "", body: "", ok: "Yes", cancel: "No" });
    const first = question();
    document.getElementById("askCancel").click();
    const second = question();
    await new Promise((resolve) => setTimeout(resolve, 100));
    const stayed = document.getElementById("askDialog").open;
    document.getElementById("askOk").click();
    return [await first, stayed, await second];
  })()`);
  assert.deepEqual(answers, [false, true, true]);
});

test("the removed expansions of the team can be brought back", async () => {
  await open({ expansions: 1 });
  await page.until("the sync", `Boolean(window.fakeExtrasDone)`);
  await page.run(`fakeExtrasDone({ installed: [], waiting: false })`);
  await page.click('#rail [data-view="expansions"]');
  const button = `[...document.querySelectorAll("#expansionsToolbar button")].find((one) => one.textContent === "Bring back the removed ones")`;
  await page.until("the button", `Boolean(${button})`);
  await page.run(`${button}.click()`);
  await page.until("the sync again", `fakeCalls.filter((call) => call === "sync_extras").length === 2`);
  assert.equal(await page.run(`Boolean(${button})`), false);
});

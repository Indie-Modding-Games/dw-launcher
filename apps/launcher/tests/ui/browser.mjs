// Serves apps/launcher/ui with a fake backend and drives it in a headless Chrome over its debugging protocol.
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const UI = join(here, "..", "..", "ui");
const ADDONS = join(here, "..", "..", "addons");
const ADDONS_PATH = "/addons/";
const FAKE_BACKEND = join(here, "fake-backend.js");
const FAKE_PATH = "/fake-backend.js";
const CHROME = process.env.CHROME ?? "google-chrome";
const START_MS = 20_000;
const WAIT_MS = 10_000;
const POLL_MS = 25;
// Chrome drops every request under way when a network interface comes or goes, as each container that starts makes happen.
const NETWORK_CHANGED = "net::ERR_NETWORK_CHANGED";
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml", ".webp": "image/webp", ".ttf": "font/ttf" };

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export async function until(what, check, limit = WAIT_MS) {
  const end = Date.now() + limit;
  for (;;) {
    const value = await check();
    if (value) return value;
    if (Date.now() > end) throw new Error(`timed out waiting for ${what}`);
    await sleep(POLL_MS);
  }
}

function fileOf(path, fakeBackend) {
  if (path === FAKE_PATH) return fakeBackend;
  return path.startsWith(ADDONS_PATH) ? join(ADDONS, path.slice(ADDONS_PATH.length)) : join(UI, path);
}

function serve(fakeBackend) {
  const server = createServer((request, response) => {
    const path = normalize(new URL(request.url, "http://localhost").pathname);
    try {
      let body = readFileSync(fileOf(path, fakeBackend));
      if (path === "/index.html") body = String(body).replace("<head>", `<head><script src="${FAKE_PATH}"></script>`);
      response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream", "cache-control": "no-store" }).end(body);
    } catch {
      response.writeHead(404).end();
    }
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server)));
}

function connect(url) {
  const socket = new WebSocket(url);
  const pending = new Map();
  const listeners = new Set();
  let next = 0;
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (!message.id) for (const listener of listeners) listener(message);
    const call = pending.get(message.id);
    pending.delete(message.id);
    if (message.error) call?.reject(new Error(message.error.message));
    else call?.resolve(message.result);
  };
  const send = (method, params = {}, sessionId = undefined) =>
    new Promise((resolve, reject) => {
      pending.set(++next, { resolve, reject });
      socket.send(JSON.stringify({ id: next, method, params, sessionId }));
    });
  return new Promise((resolve, reject) => {
    socket.onopen = () => resolve({ send, listeners, close: () => socket.close() });
    socket.onerror = () => reject(new Error("no connection to Chrome"));
  });
}

const KEYS = { Escape: 27, Tab: 9, Enter: 13, PageDown: 34, PageUp: 33, ArrowDown: 40, ArrowUp: 38, ArrowRight: 39, ArrowLeft: 37 };
const CTRL = 2;

class Page {
  constructor(browser, sessionId, targetId) {
    Object.assign(this, { browser, sessionId, targetId, problems: [] });
  }

  send(method, params) {
    return this.browser.cdp.send(method, params, this.sessionId);
  }

  async run(expression) {
    const { result, exceptionDetails } = await this.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  }

  until(what, expression) {
    return until(what, () => this.run(expression));
  }

  click(selector) {
    return this.run(`(() => { const node = document.querySelector(${JSON.stringify(selector)}); node.focus(); node.click(); })()`);
  }

  async press(key, { ctrl = false } = {}) {
    const event = { key, code: key, windowsVirtualKeyCode: KEYS[key], modifiers: ctrl ? CTRL : 0 };
    await this.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...event });
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", ...event });
  }

  size(width, height, mobile = false) {
    return this.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile });
  }

  async close() {
    await this.browser.cdp.send("Target.closeTarget", { targetId: this.targetId });
  }
}

export async function startBrowser(fakeBackend = FAKE_BACKEND) {
  const server = await serve(fakeBackend);
  const profile = mkdtempSync(join(tmpdir(), "launcher-ui-"));
  const chrome = spawn(
    CHROME,
    ["--headless=new", "--no-sandbox", "--no-first-run", "--disable-gpu", "--hide-scrollbars", "--mute-audio", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank"],
    { stdio: "ignore" },
  );
  const gone = new Promise((resolve) => chrome.once("exit", resolve));
  const browser = { cdp: null };

  browser.stop = async () => {
    browser.cdp?.close();
    server.close();
    server.closeAllConnections();
    chrome.kill("SIGKILL");
    await gone;
    rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
  };

  try {
    const [port, path] = await until("Chrome", () => {
      try {
        const lines = readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n");
        return lines.length > 1 ? lines : null;
      } catch {
        return null;
      }
    }, START_MS);
    browser.cdp = await connect(`ws://127.0.0.1:${port}${path}`);
  } catch (error) {
    await browser.stop();
    throw error;
  }

  // Every problem the page reports (an exception, a console error) lands in page.problems.
  browser.open = async (options = {}, { width = 1280, height = 800, mobile = false, userAgent = null, scheme = "dark" } = {}) => {
    const { targetId } = await browser.cdp.send("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await browser.cdp.send("Target.attachToTarget", { targetId, flatten: true });
    const page = new Page(browser, sessionId, targetId);
    let loaded = false;
    let interrupted = false;
    browser.cdp.listeners.add(({ method, params, sessionId: from }) => {
      if (from !== sessionId) return;
      if (method === "Page.loadEventFired") loaded = true;
      if (method === "Network.loadingFailed" && params.errorText === NETWORK_CHANGED) interrupted = true;
      if (method === "Runtime.exceptionThrown") page.problems.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
      if (method === "Runtime.consoleAPICalled" && params.type === "error") page.problems.push(params.args.map((arg) => arg.value ?? arg.description).join(" "));
    });
    await page.size(width, height, mobile);
    await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    if (userAgent) await page.send("Emulation.setUserAgentOverride", { userAgent });
    await page.send("Page.enable");
    await page.send("Runtime.enable");
    await page.send("Network.enable");
    const url = `http://127.0.0.1:${server.address().port}/index.html?${new URLSearchParams(options)}`;
    do {
      loaded = interrupted = false;
      await page.send("Page.navigate", { url });
      await until("the page", () => loaded);
    } while (interrupted);
    await page.until("the launcher", `Boolean(document.getElementById("homeTitle")?.textContent) && Boolean(document.querySelector("#sidebar .side-item"))`);
    // The texts are measured, so the fallback font must be gone.
    await page.run(`Promise.allSettled([...document.fonts].map((font) => font.load())).then(() => true)`);
    return page;
  };
  return browser;
}

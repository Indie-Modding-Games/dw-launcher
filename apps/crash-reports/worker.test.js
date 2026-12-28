import { test, beforeEach, afterEach } from "node:test";
import assert from "node:assert/strict";
import worker, { fingerprint, scrub } from "./worker.js";
import { pretendGithub } from "./dev/pretend-github.js";

const KEY = "placeholder-report-key-for-tests-0123456789";
const env = { REPORT_KEY: KEY, GITHUB_TOKEN: "placeholder-token", GITHUB_REPO: "team/crashes", GITHUB_API: "https://gh.example.test" };
const REPORT = {
  code: "K7F3", player: "0123456789abcdef0123456789abcdef", kind: "exit", reason: "device-lost", exit: "113", cause: "vkQueueSubmit2 returned -4",
  game: "0.9.0-preview.1223", launcher: "0.1.35", os: "Windows 11", gpu: "AMD Radeon RX 5700 XT", driver: "32.0.21025.1024", place: "map-a", seconds: 754,
  system: "Display 4101", log: "[info] one\n[error] two",
};

let github;
let realFetch;
beforeEach(() => {
  realFetch = globalThis.fetch;
  github = pretendGithub();
  globalThis.fetch = github.handler;
});
afterEach(() => {
  globalThis.fetch = realFetch;
});

function send(body, { key = KEY, method = "POST", path = "/v1/crashes", extra = {} } = {}) {
  const headers = key ? { Authorization: `Bearer ${key}` } : {};
  const text = typeof body === "string" ? body : JSON.stringify(body);
  return worker.fetch(new Request(`https://crash.example.test${path}`, { method, headers, body: method === "GET" ? undefined : text }), { ...env, ...extra });
}

const player = (n) => n.toString(16).padStart(32, "0").split("").reverse().join("");

test("the first report of a failure opens an issue with its details", async () => {
  assert.equal((await send(REPORT)).status, 200);
  const [issue] = github.issues;
  assert.equal(issue.title, "Game closed: device-lost: vkQueueSubmit2 returned -4");
  assert.match(issue.body, /\*\*1\*\* times, \*\*1\*\* players/);
  assert.match(issue.comments[0], /### K7F3/);
  assert.match(issue.comments[0], /12 min 34 s/);
  assert.match(issue.comments[0], /32\.0\.21025\.1024/);
  assert.match(issue.comments[0], /\[error\] two/);
});

test("the same failure of other players counts in the same issue", async () => {
  await send(REPORT);
  await send({ ...REPORT, code: "AAAA", player: player(1), cause: "vkQueueSubmit2 returned -9" });
  await send({ ...REPORT, code: "BBBB", player: player(1), gpu: "GeForce RTX 2060" });
  assert.equal(github.issues.length, 1);
  assert.match(github.issues[0].body, /\*\*3\*\* times, \*\*2\*\* players/);
  assert.match(github.issues[0].body, /5700 XT` × 2<br>`GeForce RTX 2060` × 1/);
});

test("a report sent again is not counted twice", async () => {
  await send(REPORT);
  await send(REPORT);
  assert.match(github.issues[0].body, /\*\*1\*\* times/);
  assert.equal(github.issues[0].comments.length, 1);
});

test("another cause is another issue, and a place in a program tells causes apart", async () => {
  await send({ ...REPORT, cause: "game.exe+0x1a2b" });
  await send({ ...REPORT, code: "AAAA", cause: "game.exe+0x1a2c" });
  await send({ ...REPORT, code: "BBBB", kind: "pc-off" });
  assert.equal(github.issues.length, 3);
  assert.equal(await fingerprint({ ...REPORT, cause: "at 0x7ff1" }), await fingerprint({ ...REPORT, cause: "at 0x99" }));
});

test("a closed failure opens again only in a version that had not failed", async () => {
  await send(REPORT);
  github.issues[0].state = "closed";
  await send({ ...REPORT, code: "AAAA" });
  assert.equal(github.issues[0].state, "closed");
  await send({ ...REPORT, code: "BBBB", game: "0.9.0-preview.1300" });
  assert.equal(github.issues[0].state, "open");
});

test("many reports only move the counts, and the body stays within GitHub's limit", async () => {
  for (let n = 0; n < 60; n++) await send({ ...REPORT, code: `A${String(n).padStart(3, "0")}`, player: player(n), log: "x".repeat(60_000) });
  assert.equal(github.issues[0].comments.length, 25);
  assert.match(github.issues[0].body, /\*\*60\*\* times, \*\*60\*\* players/);
});

test("personal data never reaches GitHub", async () => {
  const log = "C:\\Users\\Ana Maria\\AppData\\x\n/home/ana/x\n/Users/ana/x\nana@example.com\nfrom 192.168.1.67:80\nghp_abc123";
  await send({ ...REPORT, log, cause: "C:\\Users\\ana\\a.dll" });
  assert.doesNotMatch(JSON.stringify(github.issues), /ana\b|Ana Maria|192\.168|ghp_abc/);
  assert.equal(scrub("driver 32.0.21025.1024"), "driver 32.0.21025.1024");
});

test("text in a report cannot close its block, the table or the kept state", async () => {
  await send({ ...REPORT, cause: "a | b --> ` c", place: "--><b>", log: "```\n</details>" });
  await send({ ...REPORT, code: "AAAA", cause: "a | b --> ` c", place: "--><b>" });
  assert.equal(github.issues.length, 1);
  assert.match(github.issues[0].body, /\*\*2\*\* times/);
  assert.match(github.issues[0].comments[0], /````text/);
});

test("what is not a report is refused and opens nothing", async () => {
  assert.equal((await send(REPORT, { key: null })).status, 401);
  assert.equal((await send(REPORT, { key: "another-key-that-is-long-enough" })).status, 401);
  assert.equal((await send(REPORT, { method: "GET" })).status, 405);
  assert.equal((await send(REPORT, { path: "/" })).status, 404);
  assert.equal((await send("no json")).status, 400);
  assert.equal((await send("null")).status, 400);
  assert.equal((await send({ ...REPORT, code: "a b" })).status, 400);
  assert.equal((await send({ ...REPORT, kind: "constructor" })).status, 400);
  assert.equal((await send({ ...REPORT, log: "x".repeat(300_000) })).status, 413);
  assert.equal((await send(REPORT, { extra: { REPORT_KEY: "short" } })).status, 503);
  assert.equal((await send(REPORT, { extra: { LIMIT: { limit: async () => ({ success: false }) } } })).status, 429);
  assert.equal(github.issues.length, 0);
});

test("a GitHub that fails is a try-later for the launcher, without its words", async () => {
  globalThis.fetch = async () => new Response("secret words", { status: 403 });
  const response = await send(REPORT);
  assert.equal(response.status, 502);
  assert.doesNotMatch(await response.text(), /secret|GitHub/);
});

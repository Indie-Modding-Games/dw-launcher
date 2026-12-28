// Crash reports: takes what a player's launcher sends after the game broke and keeps ONE GitHub issue per
// different failure, with how many players had it, on which cards and versions. A Cloudflare Worker in one file
// with no dependencies. Setup, secrets and format: README.md.

const DEFAULT_UPSTREAM = "https://api.github.com";
const API_VERSION = "2022-11-28";
const USER_AGENT = "dwe-crash-reports";
const MIN_KEY_LENGTH = 24;
const REPO_NAME = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/;

const MAX_BYTES = 200 * 1024;
// GitHub refuses a comment over 65536 characters.
const LOG_CHARS = 45_000;
const FIELD_CHARS = 300;
// After these, a report only moves the counts: the next hundred logs say the same.
const FULL_REPORTS = 25;
const KNOWN_PLAYERS = 2000;
const KNOWN_ENTRIES = 40;

const CODE = /^[A-Z0-9]{4,8}$/;
const PLAYER = /^[0-9a-f]{16,64}$/;
const KINDS = { exit: "Game closed", "pc-off": "Computer went off" };
const STATE = /<!-- state (\{.*\}) -->/;

export default {
  async fetch(request, env) {
    try {
      return await handle(request, env);
    } catch (error) {
      console.error("crash-reports: unexpected failure:", error && error.message);
      return answer(502, "Not kept: try later");
    }
  },
};

async function handle(request, env) {
  if (request.method !== "POST") return answer(405, "Method not allowed", { Allow: "POST" });
  if (new URL(request.url).pathname !== "/v1/crashes") return answer(404, "Not Found");
  const config = configuration(env);
  if (!config) {
    console.error("crash-reports: REPORT_KEY, GITHUB_TOKEN or GITHUB_REPO is missing or too short");
    return answer(503, "Not configured");
  }
  if (!(await authorized(request, config.keys))) return answer(401, "Bad credentials");
  if (env.LIMIT) {
    const { success } = await env.LIMIT.limit({ key: request.headers.get("CF-Connecting-IP") || "unknown" });
    if (!success) return answer(429, "Too many reports", { "Retry-After": "60" });
  }
  const bytes = await request.arrayBuffer();
  if (bytes.byteLength > MAX_BYTES) return answer(413, "Too large");
  const report = readReport(bytes);
  if (!report) return answer(400, "Not a crash report");
  await keep(config, report);
  return answer(200, "Kept");
}

function configuration(env) {
  const text = (value) => (typeof value === "string" ? value.trim() : "");
  const keys = [text(env.REPORT_KEY), text(env.REPORT_KEY_PREVIOUS)].filter(Boolean);
  const token = text(env.GITHUB_TOKEN);
  const repo = text(env.GITHUB_REPO);
  if (!text(env.REPORT_KEY) || keys.some((key) => key.length < MIN_KEY_LENGTH) || !token || !REPO_NAME.test(repo)) return null;
  return { keys, token, repo, upstream: (text(env.GITHUB_API) || DEFAULT_UPSTREAM).replace(/\/+$/, "") };
}

async function digest(text) {
  return new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
}

// Hashed first and every key compared, so the timing says nothing about the key.
async function authorized(request, keys) {
  const given = /^Bearer\s+(.+)$/i.exec((request.headers.get("Authorization") || "").trim())?.[1].trim() ?? "";
  const [a, ...wanted] = await Promise.all([given, ...keys].map(digest));
  let matched = false;
  for (const b of wanted) {
    let difference = 0;
    for (let i = 0; i < a.length; i++) difference |= a[i] ^ b[i];
    matched = difference === 0 || matched;
  }
  return matched;
}

// ---- What a report may hold ------------------------------------------------------------------------

/** The launcher already takes personal data out; this is the second net, for older or changed launchers. */
export function scrub(text) {
  return text
    .replace(/([A-Za-z]:[\\/]+Users[\\/]+)[^\\/\r\n"'<>|]+/gi, "$1<user>")
    .replace(/(\/(?:home|Users)\/)[^/\s"'<>|:]+/g, "$1<user>")
    // Only from the start of a word: without that, a long line without "@" takes minutes.
    .replace(/(?<![\w.+-])[\w.+-]{1,64}@[\w-]{1,63}(?:\.[\w-]{1,63})+/g, "<email>")
    .replace(/\b(?:gh[pousr]_|github_pat_)\w+/g, "<token>")
    .replace(/\b(?:\d{1,3}\.){3}\d{1,3}(?::\d+)?\b/g, (ip) => (ip.startsWith("127.0.0.1") ? ip : ipOrVersion(ip)));
}

// A driver version (32.0.21025.1024) has a part over 255; an address never does.
function ipOrVersion(text) {
  return text.split(":")[0].split(".").every((part) => Number(part) <= 255) ? "<address>" : text;
}

function readReport(bytes) {
  let raw;
  try {
    raw = JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    return null;
  }
  if (raw === null || typeof raw !== "object") return null;
  if (!CODE.test(raw.code) || !PLAYER.test(raw.player) || !Object.hasOwn(KINDS, raw.kind)) return null;
  const field = (name) => (typeof raw[name] === "string" ? scrub(raw[name]).replace(/\s+/g, " ").trim().slice(0, FIELD_CHARS) : "");
  const long = (name) => (typeof raw[name] === "string" ? scrub(raw[name]).slice(-LOG_CHARS) : "");
  return {
    code: raw.code,
    player: raw.player,
    kind: raw.kind,
    seconds: Number.isFinite(raw.seconds) ? Math.max(0, Math.round(raw.seconds)) : 0,
    ...Object.fromEntries(["reason", "exit", "cause", "game", "launcher", "os", "gpu", "driver", "place"].map((name) => [name, field(name)])),
    system: long("system").slice(-8000),
    log: long("log"),
  };
}

// ---- One issue per failure -------------------------------------------------------------------------

/** Two reports are the same failure when they ended the same way for the same cause; numbers that change from one
 *  run to another do not count, a place in a program (+0x1a2b) does. */
export async function fingerprint({ kind, reason, exit, cause }) {
  const same = cause.toLowerCase().replace(/(\+0x[0-9a-f]+)|0x[0-9a-f]+|\d+/g, (all, place) => place ?? "#");
  const hash = await digest([kind, reason, exit, same].join("\n"));
  return [...hash.slice(0, 5)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function keep(config, report) {
  const label = `fp-${await fingerprint(report)}`;
  const github = (method, path, body) => call(config, method, path, body);
  // By label and not by search: the search index is minutes late.
  // ponytail: two first reports in the same second open two issues, and two at once may lose a count. A Durable
  // Object would put them in a queue if that ever matters.
  const [found] = await github("GET", `/issues?state=all&per_page=1&sort=created&direction=asc&labels=${label}`);
  if (!found) {
    const state = counted({}, report);
    const issue = await github("POST", "/issues", { title: title(report), body: summary(report, state), labels: [label, report.kind] });
    await github("POST", `/issues/${issue.number}/comments`, { body: details(report) });
    return;
  }
  const before = stateOf(found.body);
  // The same report sent twice: the launcher did not get our answer.
  if (before.codes?.includes(report.code)) return;
  const newVersion = Boolean(report.game) && !Object.hasOwn(before.games ?? {}, report.game);
  const state = counted(before, report);
  const change = { body: summary(report, state) };
  // A failure closed as fixed that comes back in a version that had not failed.
  if (found.state === "closed" && newVersion) change.state = "open";
  if (state.count <= FULL_REPORTS || newVersion) await github("POST", `/issues/${found.number}/comments`, { body: details(report) });
  await github("PATCH", `/issues/${found.number}`, change);
}

function stateOf(body) {
  try {
    return JSON.parse(STATE.exec(body ?? "")[1]);
  } catch {
    return {};
  }
}

function counted(before, report) {
  const plus = (counts, name) => {
    const next = { ...counts };
    if (name && (Object.hasOwn(next, name) || Object.keys(next).length < KNOWN_ENTRIES)) next[name] = (Object.hasOwn(next, name) ? next[name] : 0) + 1;
    return next;
  };
  const players = before.players ?? [];
  // Twelve digits tell players apart here and are not the id a launcher has.
  const player = report.player.slice(0, 12);
  return {
    count: (before.count ?? 0) + 1,
    players: players.includes(player) || players.length >= KNOWN_PLAYERS ? players : [...players, player],
    codes: [...(before.codes ?? []), report.code].slice(-200),
    gpus: plus(before.gpus, report.gpu),
    games: plus(before.games, report.game),
    systems: plus(before.systems, report.os),
    places: plus(before.places, report.place),
  };
}

function title(report) {
  const what = [report.reason, report.cause || (report.exit && `exit ${report.exit}`)].filter(Boolean).join(": ");
  return `${KINDS[report.kind]}: ${what || "no cause known"}`.slice(0, 200);
}

const inline = (text) => (text ? `\`${text.replaceAll("`", "'").replaceAll("|", "/")}\`` : "-");

function ranking(counts) {
  const rows = Object.entries(counts ?? {}).sort((a, b) => b[1] - a[1]).slice(0, 10);
  return rows.map(([name, times]) => `${inline(name)} × ${times}`).join("<br>") || "-";
}

function summary(report, state) {
  // "--" would end the comment that keeps the state.
  const kept = JSON.stringify(state).replaceAll("--", "-\\u002d").replaceAll(">", "\\u003e");
  return [
    `**${state.count}** times, **${state.players.length}** players. Last one: \`${report.code}\``,
    "",
    "| | |",
    "|---|---|",
    `| Cause | ${inline(report.cause)} |`,
    `| Ended with | ${inline([report.reason, report.exit].filter(Boolean).join(" "))} |`,
    `| Cards | ${ranking(state.gpus)} |`,
    `| Game versions | ${ranking(state.games)} |`,
    `| Systems | ${ranking(state.systems)} |`,
    `| Where | ${ranking(state.places)} |`,
    "",
    `<!-- state ${kept} -->`,
  ].join("\n");
}

function block(name, text) {
  if (!text.trim()) return "";
  const longest = Math.max(2, ...[...text.matchAll(/`+/g)].map((run) => run[0].length));
  const fence = "`".repeat(longest + 1);
  return `\n<details><summary>${name}</summary>\n\n${fence}text\n${text.trim()}\n${fence}\n\n</details>\n`;
}

function details(report) {
  const minutes = Math.floor(report.seconds / 60);
  const line = (name, value) => (value ? `- ${name}: ${inline(value)}\n` : "");
  return (
    `### ${report.code}\n\n` +
    line("Game", report.game) +
    line("Launcher", report.launcher) +
    line("System", report.os) +
    line("Card", [report.gpu, report.driver].filter(Boolean).join(", ")) +
    line("Where", report.place) +
    line("Played", `${minutes} min ${report.seconds % 60} s`) +
    line("Player", report.player.slice(0, 12)) +
    block("What the system wrote", report.system) +
    block("End of the game's log", report.log)
  );
}

async function call({ upstream, repo, token }, method, path, body) {
  const response = await fetch(`${upstream}/repos/${repo}${path}`, {
    method,
    headers: {
      Accept: "application/vnd.github+json",
      Authorization: `Bearer ${token}`,
      "User-Agent": USER_AGENT,
      "X-GitHub-Api-Version": API_VERSION,
      ...(body ? { "Content-Type": "application/json" } : {}),
    },
    body: body ? JSON.stringify(body) : undefined,
  });
  if (!response.ok) throw new Error(`GitHub answered ${response.status} to ${method} ${path.split("?")[0]}`);
  return response.json();
}

function answer(status, message, headers = {}) {
  return new Response(JSON.stringify({ message }), { status, headers: { "Content-Type": "application/json", "Cache-Control": "no-store", ...headers } });
}

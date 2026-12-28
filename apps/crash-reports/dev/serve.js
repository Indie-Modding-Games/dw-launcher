// The Worker on this computer against a GitHub that only lives in memory, to try a launcher with it:
//   REPORT_KEY=<24 characters or more> node apps/crash-reports/dev/serve.js [--port 8788]
// GET /issues shows what it would have opened.
import http from "node:http";
import worker from "../worker.js";
import { pretendGithub } from "./pretend-github.js";

const at = process.argv.indexOf("--port");
const port = at > 0 ? Number(process.argv[at + 1]) : 8788;
const github = pretendGithub();
globalThis.fetch = github.handler;
const env = { REPORT_KEY: process.env.REPORT_KEY, GITHUB_TOKEN: "pretend", GITHUB_REPO: "team/crashes" };

http
  .createServer(async (req, res) => {
    if (req.method === "GET" && req.url === "/issues") {
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(JSON.stringify(github.issues, null, 2));
      return;
    }
    const chunks = [];
    for await (const chunk of req) chunks.push(chunk);
    const headers = new Headers(Object.entries(req.headers).filter(([, value]) => typeof value === "string"));
    const body = req.method === "GET" || req.method === "HEAD" ? undefined : Buffer.concat(chunks);
    const response = await worker.fetch(new Request(`http://127.0.0.1:${port}${req.url}`, { method: req.method, headers, body }), env);
    res.writeHead(response.status, Object.fromEntries(response.headers));
    res.end(Buffer.from(await response.arrayBuffer()));
    console.log(`crash-reports: ${req.method} ${req.url} -> ${response.status}`);
  })
  .listen(port, "127.0.0.1", () => console.log(`listening http://127.0.0.1:${port}`));

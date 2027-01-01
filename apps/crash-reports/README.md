# Crash reports

A Cloudflare Worker that takes what a player's launcher sends after the game broke, or after the computer went off
while playing, and keeps **one GitHub issue per different failure**. The issue counts how many reports and how many
players there are, on which cards, systems and versions. One JavaScript file with no dependencies.

## Public files

- `worker.js`: the Worker: the key check, what a report may hold, and the issue it opens or updates
- `worker.test.js`: its tests under node
- `dev/serve.js`: the Worker under node against a GitHub that only lives in memory
- `dev/pretend-github.js`: that GitHub, also used by the tests

## Diagram

```
launcher ──(Authorization: Bearer <key>, POST /v1/crashes)──► Worker ──(token: Issues)──► private repository
```

The GitHub token stays in the Worker: the launcher never has it.

## What it does

- **The key** is the one the launcher already carries for the [gateway](../beta-gateway/README.md). Like there, it is a
  light barrier and not a secret.
- **A report** is a JSON of 200 KB at most: `code` (what the player sees, like `K7F3`), `player` (a random number of that
  installation, not a name), `kind` (`exit` or `pc-off`), `reason`, `exit`, `cause`, `game`, `launcher`, `os`, `gpu`,
  `driver`, `place`, `seconds`, `system` (what Windows or Linux noted) and `log` (the end of the game's log). Anything
  else is dropped.
- **Personal data** is taken out by the launcher and again here: the names in home folders, emails, addresses and tokens.
- **The same failure** is the same kind, reason, exit code and cause. It becomes the label `fp-<10 characters>`, and with it
  the next report finds its issue. The first 25 reports are added as comments; from then on only the counts move.
- **A closed issue** opens again only when a version that had not failed before does.

| Answer | When |
|---|---|
| `200` | Kept |
| `400`, `413` | Not a report, or too large: the launcher does not send it again |
| `401` | No key, or another one |
| `429` | Too many from one address (only with the `LIMIT` binding) |
| `502`, `503` | GitHub did not take it, or a setting is missing: the launcher tries again another day |

## Worker settings

| Name | Type | Value |
|---|---|---|
| `REPORT_KEY` | Secret | The same value as the gateway's `BETA_KEY` (24 characters or more) |
| `REPORT_KEY_PREVIOUS` | Secret, optional | The previous key, only while a key change lasts |
| `GITHUB_TOKEN` | Secret | The GitHub token (below) |
| `GITHUB_REPO` | Text variable | `owner/repo` of the **private** repository that keeps the issues |
| `LIMIT` | Rate limiting binding, optional | How many reports one address may send. Without it there is no limit |

`GITHUB_API` exists only for local tests.

## Deploying it (Cloudflare dashboard)

1. **Workers & Pages → Create → Create Worker**. Name: `dwe-crash-reports`. **Deploy**.
2. **Edit code**: replace everything with `worker.js` and press **Deploy**.
3. **Settings → Variables and Secrets → Add** the settings above, and **Deploy**.
4. In this repository, set the variable `DWE_CRASH_REPORTS` (Settings → Secrets and variables → Actions → Variables) to
   the Worker's address, `https://dwe-crash-reports.<subdomain>.workers.dev`. The next launcher release carries it. A
   launcher built without it sends nothing and does not ask the player.

The two secrets can also be put in by GitHub: keep the token below as this repository's secret
`CRASH_REPORTS_GITHUB_TOKEN` and run **Actions → Crash report keys**. It copies it and `DWE_BETA_KEY` to the Worker and
sends a test report, which opens the issue "key-check". It needs the secret `CLOUDFLARE_API_TOKEN` (*Edit Cloudflare
Workers*) and the variable `CLOUDFLARE_ACCOUNT_ID`.

Without a key it must answer `401`:

```bash
curl -s -o /dev/null -w '%{http_code}\n' -X POST https://dwe-crash-reports.<subdomain>.workers.dev/v1/crashes
```

## The GitHub token

A *fine-grained personal access token*:

1. GitHub → **Settings → Developer settings → Personal access tokens → Fine-grained tokens → Generate new token**.
2. **Resource owner:** the organization of the private repository.
3. **Repository access:** *Only select repositories* → that repository, and no other.
4. **Permissions → Repository permissions → Issues: Read and write**. GitHub adds *Metadata: Read-only* by itself.
5. Paste it straight into the Worker's `GITHUB_TOKEN`. When it expires the reports wait in the players' computers, so
   create the next one before.

## Testing locally

```bash
(cd apps/crash-reports && node --test)
REPORT_KEY=a-test-key-of-24-characters-or-more node apps/crash-reports/dev/serve.js --port 8788
```

`GET http://127.0.0.1:8788/issues` shows the issues it would have opened. A launcher talks to it with
`DWE_LAUNCHER_CRASH_REPORTS=http://127.0.0.1:8788` and `DWE_LAUNCHER_BETA_KEY=<the same key>`.

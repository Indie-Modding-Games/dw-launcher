#!/usr/bin/env python3
"""A local stand-in for the GitHub releases API, to try the launcher's updates by hand
(apps/docs/modules/apps/launcher.md). Each subfolder of <releases> is a release: its files are the
release's files and notes.md (if there) its notes; the newest folder (by name) comes first. A
folder named like a test version (a "-" in the name, v0.4.0-beta.1) is a prerelease, any other
(v0.4.0) a normal release. The folder is read again on every request, so a release can be added
while the launcher runs.

    fake_release_server.py <releases> [--port 8765] [--token secret] [--repo team/game]
        [--content-root <releases>] [--content-repo own/content]

Start the launcher with DWE_LAUNCHER_API=http://127.0.0.1:<port>, or run the beta gateway
(apps/beta-gateway) with GITHUB_API=http://127.0.0.1:<port> in front of it. With --token,
requests without "Authorization: Bearer <token>" get 404, as a private repository answers.

Like GitHub, a file asked for as application/octet-stream is a 302 to a signed URL on another
host (http://localhost:<port>/_objects/<id>), which refuses any request that carries an
Authorization header (as GitHub's storage does); without octet-stream it is the file's
description. /releases/tags/<tag> answers one release; /releases/latest the newest normal
release, or 404 while there is none.

--content-root serves a second folder of releases as another repository (the encrypted content).
Files take Range requests, as GitHub's storage does. A file named cut-after in that folder holds
a number: the next download of a longer file is dropped after that many bytes, once.
"""
import argparse
import json
import os
import re
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path


CONTENT_IDS = 1_000_000


def releases(root: Path, base: str, repo: str, first_id: int = 0):
    listed = []
    for number, folder in enumerate(sorted((p for p in root.iterdir() if p.is_dir()), reverse=True)):
        files = sorted(f for f in folder.iterdir() if f.is_file() and f.name != "notes.md")
        notes = folder / "notes.md"
        assets = []
        for index, file in enumerate(files):
            asset_id = first_id + (number + 1) * 1000 + index
            assets.append({"id": asset_id, "name": file.name, "size": file.stat().st_size,
                           "url": f"{base}/repos/{repo}/releases/assets/{asset_id}", "_path": str(file)})
        listed.append({"tag_name": folder.name, "name": folder.name, "draft": False, "prerelease": "-" in folder.name,
                       "published_at": "2026-11-04T12:00:00Z",
                       "body": notes.read_text(encoding="utf-8") if notes.exists() else "", "assets": assets})
    return listed


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path)
    parser.add_argument("--port", type=int, default=8765)
    parser.add_argument("--token")
    parser.add_argument("--repo", default="Indie-Modding-Games/dw-engine")
    parser.add_argument("--content-root", type=Path)
    parser.add_argument("--content-repo", default="own/content")
    args = parser.parse_args()
    args.root = args.root.resolve()
    if args.content_root:
        args.content_root = args.content_root.resolve()
    base = f"http://127.0.0.1:{args.port}"

    class Handler(BaseHTTPRequestHandler):
        def send(self, code, body=b"", kind="application/json"):
            self.send_response(code)
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def send_file(self, path):
            body = path.read_bytes()
            total, start = len(body), 0
            wanted = re.fullmatch(r"bytes=(\d+)-", self.headers.get("Range") or "")
            if wanted and int(wanted[1]) >= total:
                self.send_response(416)
                self.send_header("Content-Range", f"bytes */{total}")
                self.send_header("Content-Length", "0")
                return self.end_headers()
            if wanted:
                start = int(wanted[1])
            self.send_response(206 if wanted else 200)
            if wanted:
                self.send_header("Content-Range", f"bytes {start}-{total - 1}/{total}")
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Length", str(total - start))
            self.end_headers()
            cut = args.content_root and args.content_root / "cut-after"
            if cut and cut.exists() and start + int(cut.read_text()) < total:
                body = body[:start + int(cut.read_text())]
                cut.unlink()
                self.close_connection = True
            self.wfile.write(body[start:])

        def find(self, listing, asset_id):
            for release in listing:
                for asset in release["assets"]:
                    if str(asset["id"]) == asset_id:
                        return asset
            return None

        def do_GET(self):
            path = self.path.split("?")[0]
            repo, listing = args.repo, releases(args.root, base, args.repo)
            if args.content_root:
                content = releases(args.content_root, base, args.content_repo, CONTENT_IDS)
                if path.startswith(f"/repos/{args.content_repo}/"):
                    repo, listing = args.content_repo, content
                elif path.startswith("/_objects/"):
                    listing = listing + content
            if path.startswith("/_objects/"):
                if self.headers.get("Authorization"):
                    return self.send(400, b'{"message":"Only one auth mechanism allowed"}')
                asset = self.find(listing, path[len("/_objects/"):])
                if asset is None:
                    return self.send(404, b'{"message":"Not Found"}')
                return self.send_file(Path(asset["_path"]))
            if args.token and self.headers.get("Authorization") != f"Bearer {args.token}":
                return self.send(404, b'{"message":"Not Found"}')
            public = [{**r, "assets": [{k: v for k, v in a.items() if k != "_path"} for a in r["assets"]]}
                      for r in listing]
            if path == f"/repos/{repo}/releases":
                return self.send(200, json.dumps(public).encode())
            if path == f"/repos/{repo}/releases/latest":
                for release in public:
                    if not release["prerelease"]:
                        return self.send(200, json.dumps(release).encode())
                return self.send(404, b'{"message":"Not Found"}')
            tags = f"/repos/{repo}/releases/tags/"
            if path.startswith(tags):
                for release in public:
                    if release["tag_name"] == path[len(tags):]:
                        return self.send(200, json.dumps(release).encode())
            prefix = f"/repos/{repo}/releases/assets/"
            if path.startswith(prefix):
                asset = self.find(listing, path[len(prefix):])
                if asset is not None:
                    if "application/octet-stream" in self.headers.get("Accept", ""):
                        self.send_response(302)
                        self.send_header("Location", f"http://localhost:{args.port}/_objects/{asset['id']}?sig=fake")
                        self.send_header("Content-Length", "0")
                        self.end_headers()
                        return
                    return self.send(200, json.dumps({k: v for k, v in asset.items() if k != "_path"}).encode())
            self.send(404, b'{"message":"Not Found"}')

        def log_message(self, fmt, *values):
            print("fake-release:", fmt % values, flush=True)

    os.chdir(args.root)
    ThreadingHTTPServer(("127.0.0.1", args.port), Handler).serve_forever()


if __name__ == "__main__":
    main()

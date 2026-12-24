#!/usr/bin/env python3
"""Regression tests for scripts/check-pages-release.py and Pages/Release ordering."""

from __future__ import annotations

import importlib.util
import json
import pathlib
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ROOT = pathlib.Path(__file__).resolve().parent.parent
SCRIPT_PATH = ROOT / "scripts" / "check-pages-release.py"

spec = importlib.util.spec_from_file_location("check_pages_release", SCRIPT_PATH)
assert spec and spec.loader
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


def start_mock_api(releases: dict[str, dict | None]) -> tuple[ThreadingHTTPServer, str]:
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, fmt, *args):
            pass

        def do_GET(self):
            prefix = "/repos/wnzai/magpie-rust/releases/tags/"
            if not self.path.startswith(prefix):
                self.send_response(404)
                self.end_headers()
                return
            tag = self.path[len(prefix) :]
            payload = releases.get(tag)
            if payload is None:
                self.send_response(404)
                self.send_header("Content-Type", "application/json")
                self.end_headers()
                self.wfile.write(b'{"message":"Not Found"}')
                return
            raw = json.dumps(payload).encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

    srv = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    port = srv.server_address[1]
    t = threading.Thread(target=srv.serve_forever, daemon=True)
    t.start()
    return srv, f"http://127.0.0.1:{port}"


def full_release(tag: str, vc: int, *, draft: bool = False, prerelease: bool = False, omit: set[str] | None = None, zero_size: set[str] | None = None) -> dict:
    omit = omit or set()
    zero_size = zero_size or set()
    names = [
        "magpie-rust-desktop-macos-arm64.dmg",
        "magpie-rust-desktop-windows-x64.msi",
        "magpie-rust-desktop-windows-x64.exe",
        "magpie-rust-desktop-linux-x64.AppImage",
        "magpie-rust-desktop-linux-x64.deb",
        "magpie-rust-macos-arm64.tar.gz",
        "magpie-rust-macos-arm64.tar.gz.sha256",
        "magpie-rust-linux-x86_64.tar.gz",
        "magpie-rust-linux-x86_64.tar.gz.sha256",
        "magpie-rust-windows-x86_64.zip",
        "magpie-rust-windows-x86_64.zip.sha256",
        f"magpie-rust-android-{tag}-vc{vc}-release.apk",
        f"magpie-rust-android-{tag}-vc{vc}-release.apk.sha256",
        "SHA256SUMS.txt",
    ]
    assets = [
        {
            "name": n,
            "state": "uploaded",
            "size": 0 if n in zero_size else 1024,
        }
        for n in names
        if n not in omit
    ]
    return {"tag_name": tag, "draft": draft, "prerelease": prerelease, "assets": assets}


class PagesReleaseGateTests(unittest.TestCase):
    def _make_site(self, tag: str = "v0.9.5", vc: int = 22) -> tempfile.TemporaryDirectory:
        td = tempfile.TemporaryDirectory()
        d = pathlib.Path(td.name)
        (d / "index.html").write_text(
            f"""
            <a href="https://github.com/wnzai/magpie-rust/releases/download/{tag}/magpie-rust-desktop-macos-arm64.dmg">mac</a>
            <a href="https://github.com/wnzai/magpie-rust/releases/download/{tag}/magpie-rust-desktop-windows-x64.msi">win</a>
            <a href="https://github.com/wnzai/magpie-rust/releases/download/{tag}/magpie-rust-desktop-linux-x64.AppImage">lin</a>
            <a href="https://github.com/wnzai/magpie-rust/releases/download/{tag}/magpie-rust-android-{tag}-vc{vc}-release.apk">apk</a>
            <a href="https://github.com/wnzai/magpie-rust/releases/tag/{tag}">tag</a>
            <code>curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/{tag}/scripts/install.sh | sh -s -- {tag}</code>
            """,
            encoding="utf-8",
        )
        (d / "languages.js").write_text(
            f'const u = "https://github.com/wnzai/magpie-rust/releases/download/{tag}/magpie-rust-desktop-macos-arm64.dmg";',
            encoding="utf-8",
        )
        return td

    def test_defers_when_release_missing_and_writes_github_output(self):
        with self._make_site("v0.9.6", 23) as td:
            srv, base = start_mock_api({"v0.9.5": full_release("v0.9.5", 22)})
            try:
                out_file = pathlib.Path(td) / "gh_out.txt"
                rc = gate.main(
                    [
                        "--site-dir",
                        td,
                        "--repo",
                        "wnzai/magpie-rust",
                        "--api-base",
                        base,
                        "--github-output",
                        str(out_file),
                    ]
                )
                self.assertEqual(rc, 0)
                content = out_file.read_text("utf-8")
                self.assertIn("deploy=false\n", content)
                self.assertIn("v0.9.6", content)
                # Strict mode exits 1
                rc_strict = gate.main(
                    ["--site-dir", td, "--repo", "wnzai/magpie-rust", "--api-base", base, "--strict"]
                )
                self.assertEqual(rc_strict, 1)
            finally:
                srv.shutdown()
                srv.server_close()

    def test_defers_when_draft_or_prerelease(self):
        with self._make_site("v0.9.6", 23) as td:
            for kwargs in ({"draft": True}, {"prerelease": True}):
                srv, base = start_mock_api({"v0.9.6": full_release("v0.9.6", 23, **kwargs)})
                try:
                    reqs = gate.extract_requirements(pathlib.Path(td))
                    ready, reasons = gate.evaluate_release_readiness(reqs, api_base=base)
                    self.assertFalse(ready)
                    self.assertTrue(reasons)
                finally:
                    srv.shutdown()
                    srv.server_close()

    def test_defers_when_signed_apk_or_sha256_missing(self):
        with self._make_site("v0.9.6", 23) as td:
            srv, base = start_mock_api(
                {
                    "v0.9.6": full_release(
                        "v0.9.6",
                        23,
                        omit={
                            "magpie-rust-android-v0.9.6-vc23-release.apk",
                            "magpie-rust-android-v0.9.6-vc23-release.apk.sha256",
                        },
                    )
                }
            )
            try:
                reqs = gate.extract_requirements(pathlib.Path(td))
                ready, reasons = gate.evaluate_release_readiness(reqs, api_base=base)
                self.assertFalse(ready)
                self.assertIn("magpie-rust-android-v0.9.6-vc23-release.apk", "; ".join(reasons))
            finally:
                srv.shutdown()
                srv.server_close()

    def test_defers_when_asset_is_zero_bytes(self):
        with self._make_site("v0.9.6", 23) as td:
            srv, base = start_mock_api(
                {
                    "v0.9.6": full_release(
                        "v0.9.6", 23, zero_size={"magpie-rust-desktop-macos-arm64.dmg"}
                    )
                }
            )
            try:
                reqs = gate.extract_requirements(pathlib.Path(td))
                ready, reasons = gate.evaluate_release_readiness(reqs, api_base=base)
                self.assertFalse(ready)
                self.assertIn("incomplete asset", "; ".join(reasons))
            finally:
                srv.shutdown()
                srv.server_close()

    def test_deploys_immediately_for_published_release_and_normal_site_edits(self):
        with self._make_site("v0.9.5", 22) as td:
            # Even if an unrelated future draft exists, normal edits targeting v0.9.5 deploy immediately.
            srv, base = start_mock_api(
                {
                    "v0.9.5": full_release("v0.9.5", 22),
                    "v0.9.6": full_release("v0.9.6", 23, draft=True),
                }
            )
            try:
                out_file = pathlib.Path(td) / "gh_out.txt"
                rc = gate.main(
                    [
                        "--site-dir",
                        td,
                        "--repo",
                        "wnzai/magpie-rust",
                        "--api-base",
                        base,
                        "--github-output",
                        str(out_file),
                        "--strict",
                    ]
                )
                self.assertEqual(rc, 0)
                self.assertIn("deploy=true\n", out_file.read_text("utf-8"))
            finally:
                srv.shutdown()
                srv.server_close()

    def test_deploys_when_site_has_no_release_links(self):
        with tempfile.TemporaryDirectory() as td:
            (pathlib.Path(td) / "index.html").write_text("<h1>Hello</h1>", encoding="utf-8")
            out_file = pathlib.Path(td) / "gh_out.txt"
            rc = gate.main(["--site-dir", td, "--github-output", str(out_file), "--strict"])
            self.assertEqual(rc, 0)
            self.assertIn("deploy=true\n", out_file.read_text("utf-8"))

    def test_real_repo_site_extracts_current_release_assets(self):
        reqs = gate.extract_requirements(ROOT / "site")
        self.assertEqual(len(reqs), 1, f"expected single release tag in site/, got {reqs.keys()}")
        tag, assets = next(iter(reqs.items()))
        self.assertTrue(tag.startswith("v0."))
        for expected in (
            "magpie-rust-desktop-macos-arm64.dmg",
            "magpie-rust-desktop-windows-x64.msi",
            "magpie-rust-desktop-linux-x64.AppImage",
            "magpie-rust-macos-arm64.tar.gz",
            "magpie-rust-linux-x86_64.tar.gz",
            "magpie-rust-windows-x86_64.zip",
            "SHA256SUMS.txt",
        ):
            self.assertIn(expected, assets)
        self.assertTrue(any(a.endswith(".apk") for a in assets))
        self.assertTrue(any(a.endswith(".apk.sha256") for a in assets))

    def test_workflows_enforce_main_checkout_and_auto_redeploy_without_rollback(self):
        pages_yml = (ROOT / ".github/workflows/pages.yml").read_text("utf-8")
        self.assertIn("workflow_run:", pages_yml)
        self.assertIn('workflows: ["Release"]', pages_yml)
        self.assertIn("ref: main", pages_yml)
        self.assertIn("scripts/check-pages-release.py", pages_yml)
        self.assertIn("needs.build.outputs.deploy == 'true'", pages_yml)

        apk_script = (ROOT / "scripts/release-apk.sh").read_text("utf-8")
        self.assertIn("gh workflow run pages.yml", apk_script)
        self.assertIn("--ref main", apk_script)


if __name__ == "__main__":
    unittest.main()

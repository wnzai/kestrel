#!/usr/bin/env python3
"""Gate GitHub Pages deployment until every Release tag and download asset
referenced by `site/` is publicly published and uploaded.

Prevents the website from serving 404 download links during the window between
merging a release PR to `main` and completing the Release workflow + offline
Android APK upload, while allowing normal website-only edits (targeting an
already-published release) to deploy immediately.
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import re
import sys
import urllib.error
import urllib.request
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_REPO = "wnzai/magpie-rust"
DEFAULT_API_BASE = "https://api.github.com"

CLI_INSTALL_ASSETS = (
    "magpie-rust-macos-arm64.tar.gz",
    "magpie-rust-macos-arm64.tar.gz.sha256",
    "magpie-rust-linux-x86_64.tar.gz",
    "magpie-rust-linux-x86_64.tar.gz.sha256",
    "magpie-rust-windows-x86_64.zip",
    "magpie-rust-windows-x86_64.zip.sha256",
    "SHA256SUMS.txt",
)


def extract_requirements(
    site_dir: pathlib.Path, repo: str = DEFAULT_REPO
) -> dict[str, set[str]]:
    """Scan `site/index.html` and `site/languages.js` and return `{tag: {assets...}}`."""
    escaped_repo = re.escape(repo)
    download_re = re.compile(
        rf"https://github\.com/{escaped_repo}/releases/download/(v[0-9]+\.[0-9]+\.[0-9]+)/([A-Za-z0-9._-]+)"
    )
    tag_re = re.compile(
        rf"https://github\.com/{escaped_repo}/releases/tag/(v[0-9]+\.[0-9]+\.[0-9]+)"
    )
    install_re = re.compile(
        rf"https://raw\.githubusercontent\.com/{escaped_repo}/(v[0-9]+\.[0-9]+\.[0-9]+)/scripts/install\.sh"
    )

    requirements: dict[str, set[str]] = {}
    for rel in ("index.html", "languages.js"):
        path = site_dir / rel
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        for tag, asset in download_re.findall(text):
            assets = requirements.setdefault(tag, set())
            assets.add(asset)
            if asset.endswith(".apk"):
                assets.add(f"{asset}.sha256")
        for tag in tag_re.findall(text):
            requirements.setdefault(tag, set()).add("SHA256SUMS.txt")
        for tag in install_re.findall(text):
            requirements.setdefault(tag, set()).update(CLI_INSTALL_ASSETS)
    return requirements


def fetch_release(
    repo: str,
    tag: str,
    api_base: str = DEFAULT_API_BASE,
    token: str | None = None,
    timeout: float = 15.0,
) -> tuple[int, dict[str, Any] | None]:
    url = f"{api_base.rstrip('/')}/repos/{repo}/releases/tags/{tag}"
    headers = {
        "Accept": "application/vnd.github+json",
        "User-Agent": "magpie-rust-pages-release-gate",
    }
    if token:
        headers["Authorization"] = f"Bearer {token}"
    req = urllib.request.Request(url, headers=headers)
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            payload = json.loads(resp.read().decode("utf-8"))
            return resp.status, payload
    except urllib.error.HTTPError as err:
        code = err.code
        reason = err.reason
        err.close()
        if code == 404:
            return 404, None
        raise RuntimeError(f"GitHub API returned HTTP {code} for {url}: {reason}") from err
    except urllib.error.URLError as err:
        raise RuntimeError(f"Failed to query {url}: {err.reason}") from err


def evaluate_release_readiness(
    requirements: dict[str, set[str]],
    repo: str = DEFAULT_REPO,
    api_base: str = DEFAULT_API_BASE,
    token: str | None = None,
    timeout: float = 15.0,
) -> tuple[bool, list[str]]:
    """Return `(ready, reasons)`. Empty `reasons` means every referenced release asset is live."""
    reasons: list[str] = []
    for tag in sorted(requirements):
        needed_assets = sorted(requirements[tag])
        status, release = fetch_release(
            repo=repo,
            tag=tag,
            api_base=api_base,
            token=token,
            timeout=timeout,
        )
        if status == 404 or release is None:
            reasons.append(f"release {tag} is not published yet (HTTP 404)")
            continue
        if release.get("draft"):
            reasons.append(f"release {tag} is still a draft")
            continue
        if release.get("prerelease"):
            reasons.append(f"release {tag} is marked as prerelease")
            continue

        uploaded: dict[str, dict[str, Any]] = {}
        for item in release.get("assets") or []:
            if not isinstance(item, dict):
                continue
            name = item.get("name")
            if isinstance(name, str):
                uploaded[name] = item

        missing: list[str] = []
        incomplete: list[str] = []
        for asset in needed_assets:
            meta = uploaded.get(asset)
            if meta is None:
                missing.append(asset)
                continue
            state = meta.get("state")
            size = meta.get("size", 0)
            if (state is not None and state != "uploaded") or not isinstance(size, int) or size <= 0:
                incomplete.append(f"{asset}(state={state},size={size})")

        if missing:
            reasons.append(f"release {tag} missing asset(s): {', '.join(missing)}")
        if incomplete:
            reasons.append(f"release {tag} incomplete asset(s): {', '.join(incomplete)}")

    return len(reasons) == 0, reasons


def write_github_output(path: pathlib.Path, deploy: bool, reason: str) -> None:
    safe_reason = reason.replace("\r", " ").replace("\n", " ")
    with path.open("a", encoding="utf-8") as fh:
        fh.write(f"deploy={'true' if deploy else 'false'}\n")
        fh.write(f"reason={safe_reason}\n")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--site-dir", type=pathlib.Path, default=ROOT / "site")
    parser.add_argument(
        "--repo",
        default=os.environ.get("GITHUB_REPOSITORY") or DEFAULT_REPO,
    )
    parser.add_argument(
        "--api-base",
        default=os.environ.get("GITHUB_API_URL") or DEFAULT_API_BASE,
    )
    parser.add_argument("--github-output", type=pathlib.Path, default=None)
    parser.add_argument(
        "--strict",
        action="store_true",
        help="Exit with code 1 when any referenced release asset is not ready yet.",
    )
    args = parser.parse_args(argv)

    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN") or None
    requirements = extract_requirements(args.site_dir, repo=args.repo)
    if not requirements:
        reason = "no release download links found in site/; safe to deploy"
        print(f"Pages release gate: READY ({reason})")
        if args.github_output:
            write_github_output(args.github_output, True, reason)
        return 0

    ready, reasons = evaluate_release_readiness(
        requirements=requirements,
        repo=args.repo,
        api_base=args.api_base,
        token=token,
    )
    if ready:
        summary = ", ".join(
            f"{tag} ({len(assets)} assets)" for tag, assets in sorted(requirements.items())
        )
        reason = f"all referenced release assets are published: {summary}"
        print(f"Pages release gate: READY ({reason})")
        if args.github_output:
            write_github_output(args.github_output, True, reason)
        return 0

    joined = "; ".join(reasons)
    msg = (
        f"Keeping previous live GitHub Pages site unchanged until release assets are ready: {joined}"
    )
    print(f"::notice title=Pages deployment deferred::{msg}")
    if args.github_output:
        write_github_output(args.github_output, False, joined)
    return 1 if args.strict else 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Verify that published benchmark figures (MiB and × multipliers) in READMEs,
website, and banners match Cargo.toml + docs/benchmarks.json.

Run in CI to prevent stale or contradictory numbers across languages and assets.
"""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

README_FILES = [
    "README.md",
    "README.zh-CN.md",
    "README.zh-TW.md",
    "README.ja.md",
    "README.ko.md",
    "README.es.md",
    "README.de.md",
    "README.fr.md",
]

SITE_FILES = [
    "site/index.html",
    "site/languages.js",
]

BANNER_FILES = [
    "assets/banner-light.svg",
    "assets/banner-dark.svg",
    "assets/social-preview.svg",
    "assets/showcase-light.svg",
    "assets/showcase-dark.svg",
]


def load_cargo_version() -> str:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', text, re.M)
    if not m:
        raise SystemExit("ERROR: could not read version from Cargo.toml")
    return m.group(1)


def main() -> int:
    cargo_ver = load_cargo_version()
    bench = json.loads((ROOT / "docs/benchmarks.json").read_text(encoding="utf-8"))
    errors: list[str] = []

    if bench["version"] != cargo_ver:
        errors.append(
            f"docs/benchmarks.json version ({bench['version']}) != Cargo.toml ({cargo_ver})"
        )

    # Verify arithmetic consistency inside docs/benchmarks.json
    calc_cli_mib = f"{bench['cli_binary_bytes'] / (1024 * 1024):.1f}"
    if calc_cli_mib != bench["cli_binary_mib"]:
        errors.append(
            f"docs/benchmarks.json cli_binary_mib={bench['cli_binary_mib']} != {calc_cli_mib}"
        )
    calc_idle_mib = f"{bench['idle_ram_kib'] / 1024:.1f}"
    if calc_idle_mib != bench["idle_ram_mib"]:
        errors.append(
            f"docs/benchmarks.json idle_ram_mib={bench['idle_ram_mib']} != {calc_idle_mib}"
        )
    calc_dmg_mib = f"{bench['dmg_bytes'] / (1024 * 1024):.1f}"
    if calc_dmg_mib != bench["dmg_mib"]:
        errors.append(f"docs/benchmarks.json dmg_mib={bench['dmg_mib']} != {calc_dmg_mib}")
    calc_yetone_cli = f"{bench['yetone_cli_bytes'] / (1024 * 1024):.1f}"
    if calc_yetone_cli != bench["yetone_cli_mib"]:
        errors.append(
            f"docs/benchmarks.json yetone_cli_mib={bench['yetone_cli_mib']} != {calc_yetone_cli}"
        )
    calc_yetone_dmg = f"{bench['yetone_dmg_bytes'] / (1024 * 1024):.1f}"
    if calc_yetone_dmg != bench["yetone_dmg_mib"]:
        errors.append(
            f"docs/benchmarks.json yetone_dmg_mib={bench['yetone_dmg_mib']} != {calc_yetone_dmg}"
        )
    calc_cli_ratio = str(round(bench["yetone_cli_bytes"] / bench["cli_binary_bytes"]))
    if calc_cli_ratio != bench["cli_size_ratio"]:
        errors.append(
            f"docs/benchmarks.json cli_size_ratio={bench['cli_size_ratio']} != {calc_cli_ratio}"
        )
    calc_dmg_ratio = f"{bench['yetone_dmg_bytes'] / bench['dmg_bytes']:.1f}"
    if calc_dmg_ratio != bench["dmg_size_ratio"]:
        errors.append(
            f"docs/benchmarks.json dmg_size_ratio={bench['dmg_size_ratio']} != {calc_dmg_ratio}"
        )

    allowed_mib = {
        bench["cli_binary_mib"],
        bench["idle_ram_mib"],
        bench["loaded_ram_mib"],
        bench["dmg_mib"],
        bench["yetone_cli_mib"],
        bench["yetone_dmg_mib"],
        *bench.get("allowed_non_benchmark_mib", []),
    }
    dmg_ratio_comma = bench["dmg_size_ratio"].replace(".", ",")
    allowed_ratios = {
        bench["cli_size_ratio"],
        bench["dmg_size_ratio"],
        dmg_ratio_comma,
        # Interactive demo button label ("Simulate loop ×4") is allowed, not a size ratio.
    }

    mib_re = re.compile(r"(\d+(?:\.\d+)?)(?:\s|-|%20)MiB\b")
    ratio_re = re.compile(r"(?<![A-Za-z0-9_])(\d+(?:[.,]\d+)?)(?:×|\s*(?:倍|배))")

    all_targets = README_FILES + SITE_FILES + BANNER_FILES
    for rel in all_targets:
        path = ROOT / rel
        if not path.exists():
            errors.append(f"missing tracked file: {rel}")
            continue
        text = path.read_text(encoding="utf-8")
        lines = text.splitlines()

        for lineno, line in enumerate(lines, 1):
            for m in mib_re.finditer(line):
                val = m.group(1)
                if val not in allowed_mib:
                    errors.append(
                        f"{rel}:{lineno}: unexpected MiB figure '{m.group(0)}' (allowed: {sorted(allowed_mib)})"
                    )
            for m in ratio_re.finditer(line):
                val = m.group(1)
                # Ignore pixel dimensions like 1280×640 or 16×16
                after = line[m.end() : m.end() + 1]
                if after.isdigit():
                    continue
                if val not in allowed_ratios:
                    errors.append(
                        f"{rel}:{lineno}: unexpected multiplier '{m.group(0)}' (allowed: {sorted(allowed_ratios)})"
                    )

        # Ensure our current headline binary size actually appears in every README, banner, and site
        if bench["cli_binary_mib"] not in text:
            errors.append(
                f"{rel}: missing current cli_binary_mib ({bench['cli_binary_mib']} MiB)"
            )
        if rel in README_FILES or rel in (
            "assets/banner-light.svg",
            "assets/banner-dark.svg",
            "assets/showcase-light.svg",
            "assets/showcase-dark.svg",
        ):
            if bench["idle_ram_mib"] not in text:
                errors.append(
                    f"{rel}: missing current idle_ram_mib ({bench['idle_ram_mib']} MiB)"
                )
        if rel in README_FILES or rel in ("assets/banner-light.svg", "assets/banner-dark.svg"):
            if not re.search(rf"(?<![A-Za-z0-9_]){re.escape(bench['cli_size_ratio'])}\s*(?:×|倍|배)", text):
                errors.append(
                    f"{rel}: missing current cli_size_ratio ({bench['cli_size_ratio']}×)"
                )

    if errors:
        print("Published metrics consistency check FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        f"Published metrics check OK (v{cargo_ver}: {bench['cli_binary_mib']} MiB binary, "
        f"{bench['cli_size_ratio']}× vs yetone/magpie {bench['yetone_magpie_version']} {bench['yetone_cli_mib']} MiB, "
        f"{bench['idle_ram_mib']} MiB idle RAM, {bench['dmg_mib']} MiB DMG / {bench['dmg_size_ratio']}× vs {bench['yetone_dmg_mib']} MiB)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Verify Lutara external lockfile provenance against research/provenance/license-provenance.tsv."""

from __future__ import annotations

import argparse
import csv
import json
import pathlib
import sys
import tomllib


CRATES_IO_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
APPROVED_GLOBAL_SPDX = {
    "MIT",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unicode-3.0",
    "Zlib",
    "Unlicense",
}
SCOPED_BSL_EXEMPTIONS = {
    ("clipboard-win", "5.5.0"),
    ("error-code", "3.4.0"),
}
BANNED_CRATES = {"dispatch", "smithay-clipboard", "resvg"}


def parse_lockfile(lock_path: pathlib.Path) -> list[dict[str, str]]:
    data = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    pkgs = []
    for pkg in data.get("package", []):
        if pkg.get("source"):
            pkgs.append(
                {
                    "name": pkg["name"],
                    "version": pkg["version"],
                    "source": pkg["source"],
                    "checksum": pkg.get("checksum", ""),
                }
            )
    return pkgs


def parse_provenance_tsv(tsv_path: pathlib.Path) -> dict[tuple[str, str], dict[str, str]]:
    out: dict[tuple[str, str], dict[str, str]] = {}
    with tsv_path.open("r", encoding="utf-8", newline="") as fh:
        reader = csv.DictReader(fh, delimiter="\t")
        for row in reader:
            key = (row["name"].strip(), row["version"].strip())
            out[key] = {k: (v or "").strip() for k, v in row.items()}
    return out


def split_spdx_alternatives(expr: str) -> list[str]:
    norm = expr.replace("/", " OR ")
    return [part.strip("() ") for part in norm.split(" OR ") if part.strip()]


def validate_spdx_expression(name: str, version: str, spdx: str) -> tuple[bool, str]:
    if not spdx:
        return False, "empty SPDX expression"
    if (name, version) in SCOPED_BSL_EXEMPTIONS:
        if spdx == "BSL-1.0":
            return True, "scoped owner-approved BSL-1.0 exception"
        return False, f"expected BSL-1.0 for scoped exemption, got {spdx}"
    # Require at least one valid OR branch across AND conjuncts.
    and_groups = [g.strip() for g in spdx.split(" AND ")]
    for group in and_groups:
        alts = split_spdx_alternatives(group)
        if not any(alt in APPROVED_GLOBAL_SPDX for alt in alts):
            return False, f"unapproved SPDX term in '{group}' (full='{spdx}')"
    return True, "ok"


def check_repository(repo_root: pathlib.Path) -> dict[str, object]:
    lock_path = repo_root / "Cargo.lock"
    tsv_path = repo_root / "research" / "provenance" / "license-provenance.tsv"
    notices_path = repo_root / "THIRD_PARTY_NOTICES.md"

    ext_pkgs = parse_lockfile(lock_path)
    tsv = parse_provenance_tsv(tsv_path)
    notices_text = notices_path.read_text(encoding="utf-8")

    errors: list[str] = []
    warnings: list[str] = []

    for pkg in ext_pkgs:
        name = pkg["name"]
        version = pkg["version"]
        if pkg["source"] != CRATES_IO_SOURCE:
            errors.append(f"non-crates.io source for {name}@{version}: {pkg['source']}")
        if not pkg["checksum"]:
            errors.append(f"missing checksum for {name}@{version}")

        tsv_row = tsv.get((name, version))
        if tsv_row is not None:
            ok, msg = validate_spdx_expression(name, version, tsv_row.get("spdx", ""))
            if not ok:
                errors.append(f"{name}@{version}: {msg}")

    for b_name, b_ver in sorted(SCOPED_BSL_EXEMPTIONS):
        if not any(p["name"] == b_name and p["version"] == b_ver for p in ext_pkgs):
            warnings.append(f"scoped BSL-1.0 crate {b_name}@{b_ver} absent from Cargo.lock")
        elif b_name not in notices_text:
            errors.append(f"THIRD_PARTY_NOTICES.md missing mention of {b_name}")

    return {
        "external_lock_packages": len(ext_pkgs),
        "provenance_tsv_rows": len(tsv),
        "errors": errors,
        "warnings": warnings,
        "ok": len(errors) == 0,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--repo-root",
        type=pathlib.Path,
        default=pathlib.Path(__file__).resolve().parents[2],
    )
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    result = check_repository(args.repo_root.resolve())
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print(
            f"provenance check: {result['external_lock_packages']} external lock packages, "
            f"{result['provenance_tsv_rows']} TSV rows, errors={len(result['errors'])}"
        )
        for w in result["warnings"]:
            print(f"warning: {w}", file=sys.stderr)
        for e in result["errors"]:
            print(f"error: {e}", file=sys.stderr)
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

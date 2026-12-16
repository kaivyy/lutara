#!/usr/bin/env python3
"""Unit and negative policy checks for Lutara security configuration and provenance."""

from __future__ import annotations

import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import importlib.util

_SPEC = importlib.util.spec_from_file_location(
    "generate_provenance",
    pathlib.Path(__file__).resolve().parent / "generate-provenance.py",
)
assert _SPEC and _SPEC.loader
generate_provenance = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(generate_provenance)

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]


class SecurityPolicyTests(unittest.TestCase):
    def test_provenance_repository_check_passes(self) -> None:
        res = generate_provenance.check_repository(REPO_ROOT)
        self.assertTrue(res["ok"], f"provenance errors: {res['errors']}")
        self.assertGreaterEqual(res["external_lock_packages"], 320)

    def test_unapproved_spdx_is_rejected(self) -> None:
        ok_mpl, _ = generate_provenance.validate_spdx_expression("resvg", "0.45.0", "MPL-2.0")
        self.assertFalse(ok_mpl)
        ok_bsl_other, _ = generate_provenance.validate_spdx_expression("random-crate", "1.0.0", "BSL-1.0")
        self.assertFalse(ok_bsl_other)
        ok_bsl_clip, _ = generate_provenance.validate_spdx_expression("clipboard-win", "5.5.0", "BSL-1.0")
        self.assertTrue(ok_bsl_clip)
        ok_self_cell, _ = generate_provenance.validate_spdx_expression(
            "self_cell", "1.3.0", "Apache-2.0 OR GPL-2.0-only"
        )
        self.assertTrue(ok_self_cell)

    def test_deny_toml_invariants(self) -> None:
        cfg = tomllib.loads((REPO_ROOT / "deny.toml").read_text(encoding="utf-8"))

        # Strict source control
        sources = cfg["sources"]
        self.assertEqual(sources["unknown-registry"], "deny")
        self.assertEqual(sources["unknown-git"], "deny")
        self.assertEqual(
            sources["allow-registry"], ["https://github.com/rust-lang/crates.io-index"]
        )
        self.assertEqual(sources.get("allow-git", []), [])

        # Strict license policy and scoped BSL-1.0 exceptions
        licenses = cfg["licenses"]
        self.assertNotIn("BSL-1.0", licenses["allow"])
        self.assertNotIn("GPL-2.0-only", licenses["allow"])
        self.assertNotIn("GPL-3.0-only", licenses["allow"])
        self.assertNotIn("MPL-2.0", licenses["allow"])
        exceptions = {e["crate"]: e["allow"] for e in licenses.get("exceptions", [])}
        self.assertEqual(
            exceptions,
            {
                "clipboard-win@5.5.0": ["BSL-1.0"],
                "error-code@3.4.0": ["BSL-1.0"],
            },
        )

        # Explicitly banned crates
        denied = {d["crate"] for d in cfg["bans"].get("deny", [])}
        self.assertTrue({"dispatch", "smithay-clipboard", "resvg"}.issubset(denied))

        # Only the 4 triaged unmaintained notices may appear in [advisories].ignore
        allowed_unmaintained = {
            "RUSTSEC-2026-0192",
            "RUSTSEC-2026-0370",
            "RUSTSEC-2026-0371",
            "RUSTSEC-2026-0372",
        }
        ignored = cfg["advisories"].get("ignore", [])
        for entry in ignored:
            self.assertIn(entry["id"], allowed_unmaintained)
            self.assertTrue(len(entry.get("reason", "")) > 20)
            self.assertIn("unmaintained", entry["reason"].lower())

    def test_gitleaks_toml_allowlist_is_strictly_scoped(self) -> None:
        cfg = tomllib.loads((REPO_ROOT / ".gitleaks.toml").read_text(encoding="utf-8"))
        self.assertTrue(cfg["extend"]["useDefault"])
        allowlists = cfg.get("allowlists", [])
        self.assertEqual(len(allowlists), 1)
        entry = allowlists[0]
        self.assertEqual(entry["paths"], [r"^research/provenance/license-provenance\.tsv$"])
        self.assertEqual(
            entry["regexes"],
            ["c9a75f18b9ab2927829a208fc6aa2cf4e63b8420887ba29cdb265d6619ae82d5"],
        )

    def test_gitleaks_catches_synthetic_secret_negative_case(self) -> None:
        gitleaks_bin = os.environ.get("GITLEAKS_BIN") or shutil.which("gitleaks")
        if not gitleaks_bin:
            fallback = pathlib.Path("/var/tmp/lutara-sec-tools/gitleaks")
            if fallback.exists():
                gitleaks_bin = str(fallback)
        if not gitleaks_bin:
            self.skipTest("gitleaks binary not installed in PATH")

        # Construct synthetic high-entropy token dynamically so no static secret lives in this file.
        synthetic_pat = "ghp_" + "".join(["9xK2mP7q", "R4tV8wZ1", "bC5dF3hJ", "6nL0pQ9s", "T4yU"])
        with tempfile.TemporaryDirectory() as tmp:
            sample = pathlib.Path(tmp) / "leak_check.env"
            sample.write_text(f"GITHUB_TOKEN={synthetic_pat}\n", encoding="utf-8")
            proc = subprocess.run(
                [
                    gitleaks_bin,
                    "dir",
                    "--no-banner",
                    "--redact",
                    "--config",
                    str(REPO_ROOT / ".gitleaks.toml"),
                    tmp,
                ],
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(
                proc.returncode,
                0,
                "gitleaks must fail on synthetic secret outside narrow allowlist",
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)

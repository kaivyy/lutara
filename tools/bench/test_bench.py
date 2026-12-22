#!/usr/bin/env python3
"""Unit tests for Lutara P5-A benchmark schema, runner, redaction, and comparator."""
from __future__ import annotations

import copy
import json
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import compare_bench  # noqa: E402
import run_bench  # noqa: E402


class BenchTests(unittest.TestCase):
    def test_reads_both_pipes_during_memory_sampling(self) -> None:
        _, code, metrics, _ = run_bench._execute_once(
            [sys.executable, "-c", "import sys; print('x'*131072); "
             "print('y'*131072, file=sys.stderr); print('{\"metrics\":{\"frames\":7}}')"],
            pathlib.Path.cwd(),
        )
        self.assertEqual(code, 0)
        self.assertEqual(metrics["frames"], 7)

    def test_redaction_strips_sensitive_patterns(self) -> None:
        raw = r"ssh user@example.com 10.20.30.40 C:\Users\alice\work S-1-5-21-111-222-333-1001"
        cleaned = run_bench.redact_text(raw)
        assert cleaned is not None
        self.assertNotIn("example.com", cleaned)
        self.assertNotIn("10.20.30.40", cleaned)
        self.assertNotIn("alice", cleaned)
        self.assertNotIn("S-1-5-21", cleaned)
        self.assertIn("<REDACTED_EMAIL>", cleaned)
        self.assertIn("<REDACTED_IP>", cleaned)
        self.assertIn("<REDACTED_SID>", cleaned)

    def test_dry_run_produces_valid_schema(self) -> None:
        ns_logic = run_bench.build_parser().parse_args(
            [
                "--workload",
                "smoke_logic",
                "--backend",
                "logic_only",
                "--dry-run",
            ]
        )
        rec_logic = run_bench.run_benchmark(ns_logic)
        self.assertTrue(rec_logic["dry_run"])
        self.assertIsNone(rec_logic["device_policy"])
        self.assertNotEqual(rec_logic["framework"]["version"], "unknown")
        self.assertEqual(run_bench.validate_record(rec_logic), [])

        ns = run_bench.build_parser().parse_args(
            [
                "--workload",
                "smoke_gpu",
                "--backend",
                "vulkan",
                "--presentation-mode",
                "gpu_offscreen",
                "--shader-cache-state",
                "warm",
                "--policy-id",
                "m3_16k",
                "--constructor-path",
                "SceneRenderer::new",
                "--dry-run",
            ]
        )
        rec = run_bench.run_benchmark(ns)
        self.assertTrue(rec["dry_run"])
        self.assertEqual(rec["schema_version"], "lutara.bench.v1")
        self.assertEqual(rec["device_policy"]["policy_id"], "m3_16k")
        self.assertEqual(run_bench.validate_record(rec), [])

    def test_policy_rejected_on_non_gpu_backends(self) -> None:
        for backend in ("logic_only", "cpu_headless", "softbuffer"):
            ns = run_bench.build_parser().parse_args(
                [
                    "--workload",
                    "bad_policy",
                    "--backend",
                    backend,
                    "--policy-id",
                    "m3_16k",
                    "--dry-run",
                ]
            )
            with self.assertRaises(ValueError):
                run_bench.run_benchmark(ns)

    def test_live_smoke_and_paired_comparison(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            b_path = pathlib.Path(td) / "base.json"
            c_path = pathlib.Path(td) / "cand.json"
            ns_b = run_bench.build_parser().parse_args(
                [
                    "--workload",
                    "py_metrics",
                    "--backend",
                    "logic_only",
                    "--warmup",
                    "0",
                    "--repeats",
                    "3",
                    "--out",
                    str(b_path),
                    "--",
                    sys.executable,
                    "-c",
                    'print(\'{"metrics":{"custom.bytes":1000}}\')',
                ]
            )
            ns_c = run_bench.build_parser().parse_args(
                [
                    "--workload",
                    "py_metrics",
                    "--backend",
                    "logic_only",
                    "--warmup",
                    "0",
                    "--repeats",
                    "3",
                    "--out",
                    str(c_path),
                    "--",
                    sys.executable,
                    "-c",
                    'print(\'{"metrics":{"custom.bytes":800}}\')',
                ]
            )
            rec_b = run_bench.run_benchmark(ns_b)
            rec_c = run_bench.run_benchmark(ns_c)
            b_path.write_text(json.dumps(rec_b), encoding="utf-8")
            c_path.write_text(json.dumps(rec_c), encoding="utf-8")

            res = compare_bench.compare_records(rec_b, rec_c)
            self.assertTrue(res["comparable"])
            self.assertEqual(res["metrics"]["custom.bytes"]["abs_delta"], -200.0)
            self.assertEqual(res["metrics"]["custom.bytes"]["pct_delta"], -20.0)

    def test_comparator_rejects_mismatched_dimensions(self) -> None:
        ns = run_bench.build_parser().parse_args(
            [
                "--workload",
                "w",
                "--backend",
                "dx12",
                "--session-type",
                "session0",
                "--presentation-mode",
                "gpu_offscreen",
                "--shader-cache-state",
                "warm",
                "--adapter-vendor",
                "0x8086",
                "--adapter-device",
                "0x3e91",
                "--policy-id",
                "m3_16k",
                "--dry-run",
            ]
        )
        base = run_bench.run_benchmark(ns)

        diff_backend = copy.deepcopy(base)
        diff_backend["environment"]["backend"] = "vulkan"
        with self.assertRaises(ValueError):
            compare_bench.compare_records(base, diff_backend)

        diff_session = copy.deepcopy(base)
        diff_session["environment"]["session_type"] = "console_session_1plus"
        with self.assertRaises(ValueError):
            compare_bench.compare_records(base, diff_session)

        diff_shader = copy.deepcopy(base)
        diff_shader["environment"]["shader_cache_state"] = "cold"
        with self.assertRaises(ValueError):
            compare_bench.compare_records(base, diff_shader)

        diff_policy = copy.deepcopy(base)
        diff_policy["device_policy"]["policy_id"] = "m0"
        with self.assertRaises(ValueError):
            compare_bench.compare_records(base, diff_policy)
        allowed = compare_bench.compare_records(base, diff_policy, allow_policy_diff=True)
        self.assertTrue(allowed["comparable"])
        diff_features = copy.deepcopy(base)
        diff_features["workload"]["features"] = ["viewport-3d"]
        with self.assertRaisesRegex(ValueError, "workload.features"):
            compare_bench.compare_records(base, diff_features)
        diff_profile = copy.deepcopy(base)
        diff_profile["workload"]["profile"] = "dev"
        with self.assertRaisesRegex(ValueError, "workload.profile"):
            compare_bench.compare_records(base, diff_profile)


if __name__ == "__main__":
    unittest.main()

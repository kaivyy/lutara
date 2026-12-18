#!/usr/bin/env python3
"""Lutara P5-A paired benchmark comparator with strict comparability guards."""
from __future__ import annotations

import argparse
import json
import pathlib
import sys
from typing import Any

from run_bench import SCHEMA_VERSION, validate_record


def check_comparability(
    baseline: dict[str, Any],
    candidate: dict[str, Any],
    *,
    allow_policy_diff: bool = False,
    allow_shader_diff: bool = False,
) -> list[str]:
    reasons: list[str] = []
    for label, rec in (("baseline", baseline), ("candidate", candidate)):
        errs = validate_record(rec)
        if errs:
            reasons.append(f"{label} invalid schema: {errs}")
    if baseline.get("schema_version") != SCHEMA_VERSION or candidate.get("schema_version") != SCHEMA_VERSION:
        reasons.append("schema_version mismatch")

    b_env = baseline.get("environment", {})
    c_env = candidate.get("environment", {})
    for key in ("os", "arch", "target_triple", "cpu_model", "backend", "session_type", "presentation_mode"):
        if b_env.get(key) != c_env.get(key):
            reasons.append(f"environment.{key} mismatch: {b_env.get(key)!r} != {c_env.get(key)!r}")
    if not allow_shader_diff and b_env.get("shader_cache_state") != c_env.get("shader_cache_state"):
        reasons.append(
            f"environment.shader_cache_state mismatch: {b_env.get('shader_cache_state')!r} != {c_env.get('shader_cache_state')!r}"
        )
    b_adp = b_env.get("adapter", {})
    c_adp = c_env.get("adapter", {})
    for key in ("vendor_id", "device_id", "driver"):
        if b_adp.get(key) != c_adp.get(key):
            reasons.append(f"environment.adapter.{key} mismatch: {b_adp.get(key)!r} != {c_adp.get(key)!r}")

    b_w = baseline.get("workload", {})
    c_w = candidate.get("workload", {})
    if b_w.get("id") != c_w.get("id"):
        reasons.append(f"workload.id mismatch: {b_w.get('id')!r} != {c_w.get('id')!r}")
    if b_w.get("profile") != c_w.get("profile"):
        reasons.append("workload.profile mismatch")
    if set(b_w.get("features", [])) != set(c_w.get("features", [])):
        reasons.append("workload.features mismatch")

    if not allow_policy_diff:
        b_pol = (baseline.get("device_policy") or {}).get("policy_id")
        c_pol = (candidate.get("device_policy") or {}).get("policy_id")
        if b_pol != c_pol:
            reasons.append(f"device_policy.policy_id mismatch: {b_pol!r} != {c_pol!r}")

    return reasons


def compare_records(
    baseline: dict[str, Any],
    candidate: dict[str, Any],
    *,
    allow_policy_diff: bool = False,
    allow_shader_diff: bool = False,
) -> dict[str, Any]:
    reasons = check_comparability(
        baseline,
        candidate,
        allow_policy_diff=allow_policy_diff,
        allow_shader_diff=allow_shader_diff,
    )
    if reasons:
        raise ValueError("Incompatible benchmark records: " + "; ".join(reasons))

    b_metrics = baseline.get("summary", {}).get("metrics", {})
    c_metrics = candidate.get("summary", {}).get("metrics", {})
    shared_keys = sorted(set(b_metrics.keys()) & set(c_metrics.keys()))
    deltas: dict[str, Any] = {}
    for key in shared_keys:
        b_med = float(b_metrics[key]["median"])
        c_med = float(c_metrics[key]["median"])
        abs_delta = round(c_med - b_med, 4)
        pct_delta = round(((c_med - b_med) / b_med) * 100.0, 2) if b_med != 0.0 else None
        deltas[key] = {
            "baseline_median": b_med,
            "candidate_median": c_med,
            "abs_delta": abs_delta,
            "pct_delta": pct_delta,
            "baseline_min": b_metrics[key]["min"],
            "baseline_max": b_metrics[key]["max"],
            "candidate_min": c_metrics[key]["min"],
            "candidate_max": c_metrics[key]["max"],
        }

    return {
        "schema_version": SCHEMA_VERSION,
        "comparable": True,
        "workload_id": baseline["workload"]["id"],
        "baseline_run_id": baseline["run_id"],
        "candidate_run_id": candidate["run_id"],
        "baseline_samples": baseline["summary"]["sample_count"],
        "candidate_samples": candidate["summary"]["sample_count"],
        "metrics": deltas,
    }


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description="Lutara P5-A benchmark comparator")
    p.add_argument("--baseline", required=True)
    p.add_argument("--candidate", required=True)
    p.add_argument("--allow-policy-diff", action="store_true")
    p.add_argument("--allow-shader-diff", action="store_true")
    p.add_argument("--out", default="-")
    args = p.parse_args(argv)

    b = json.loads(pathlib.Path(args.baseline).read_text(encoding="utf-8"))
    c = json.loads(pathlib.Path(args.candidate).read_text(encoding="utf-8"))
    try:
        report = compare_records(
            b,
            c,
            allow_policy_diff=args.allow_policy_diff,
            allow_shader_diff=args.allow_shader_diff,
        )
    except ValueError as err:
        sys.stderr.write(f"ERROR: {err}\n")
        return 2

    text = json.dumps(report, indent=2) + "\n"
    if args.out == "-":
        sys.stdout.write(text)
    else:
        out_path = pathlib.Path(args.out)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

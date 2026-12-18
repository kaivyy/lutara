#!/usr/bin/env python3
"""Lutara P5-A versioned benchmark runner (lutara.bench.v1, stdlib-only)."""
from __future__ import annotations

import argparse
import datetime
import json
import math
import os
import pathlib
import platform
import re
import statistics
import subprocess
import sys
import time
import uuid
import tomllib
from typing import Any

SCHEMA_VERSION = "lutara.bench.v1"
BACKENDS = {"logic_only", "cpu_headless", "softbuffer", "vulkan", "dx12", "metal", "other"}
SESSION_TYPES = {
    "headless",
    "xvfb",
    "session0",
    "console_session_1plus",
    "desktop_linux",
    "other",
}
PRESENTATION_MODES = {
    "logic_only",
    "cpu_offscreen",
    "gpu_offscreen",
    "session0_deferred_surface",
    "interactive_window",
}
SHADER_STATES = {"na", "cold", "warm", "mixed", "unknown"}

_SECRET_RE = [
    (re.compile(r"\b\d{1,3}(?:\.\d{1,3}){3}\b"), "<REDACTED_IP>"),
    (re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}"), "<REDACTED_EMAIL>"),
    (re.compile(r"S-1-5-21-[0-9-]+", re.IGNORECASE), "<REDACTED_SID>"),
    (re.compile(r"(gh[pousr]_[A-Za-z0-9_]{12,}|crates_io_[A-Za-z0-9_]{12,})"), "<REDACTED_TOKEN>"),
]


def redact_text(text: str | None) -> str | None:
    if text is None:
        return None
    out = text
    for pat, repl in _SECRET_RE:
        out = pat.sub(repl, out)
    out = re.sub(r"C:\\Users\\[^\\\s\"']+", r"C:\\Users\\<REDACTED>", out, flags=re.IGNORECASE)
    return out


def percentile(values: list[float], p: float) -> float:
    if not values:
        return 0.0
    ordered = sorted(values)
    idx = (len(ordered) - 1) * (p / 100.0)
    lo = math.floor(idx)
    hi = math.ceil(idx)
    if lo == hi:
        return float(ordered[lo])
    frac = idx - lo
    return float(ordered[lo] * (1.0 - frac) + ordered[hi] * frac)


def summarize_samples(samples: list[dict[str, Any]]) -> dict[str, Any]:
    buckets: dict[str, list[float]] = {}
    for sample in samples:
        dur = sample.get("duration_ms")
        if isinstance(dur, (int, float)):
            buckets.setdefault("duration_ms", []).append(float(dur))
        for k, v in sample.get("metrics", {}).items():
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                buckets.setdefault(k, []).append(float(v))
    metrics_summary = {}
    for key, vals in sorted(buckets.items()):
        metrics_summary[key] = {
            "count": len(vals),
            "median": round(float(statistics.median(vals)), 4),
            "min": round(float(min(vals)), 4),
            "max": round(float(max(vals)), 4),
            "p95": round(percentile(vals, 95.0), 4),
            "p99": round(percentile(vals, 99.0), 4),
        }
    return {"sample_count": len(samples), "metrics": metrics_summary}


def _read_linux_proc_metrics(pid: int) -> dict[str, int]:
    metrics: dict[str, int] = {}
    try:
        status_text = pathlib.Path(f"/proc/{pid}/status").read_text(encoding="utf-8", errors="ignore")
        for line in status_text.splitlines():
            for field, key in (("VmRSS:", "linux.vm_rss_bytes"), ("VmHWM:", "linux.vm_hwm_bytes")):
                if line.startswith(field):
                    parts = line.split()
                    if len(parts) >= 2 and parts[1].isdigit():
                        metrics[key] = int(parts[1]) * 1024
    except OSError:
        pass
    try:
        smaps_text = pathlib.Path(f"/proc/{pid}/smaps_rollup").read_text(encoding="utf-8", errors="ignore")
        for line in smaps_text.splitlines():
            for field, key in (
                ("Pss:", "linux.pss_bytes"),
                ("Private_Dirty:", "linux.private_dirty_bytes"),
            ):
                if line.startswith(field):
                    parts = line.split()
                    if len(parts) >= 2 and parts[1].isdigit():
                        metrics[key] = int(parts[1]) * 1024
    except OSError:
        pass
    return metrics


def _detect_git_meta(repo_root: pathlib.Path) -> tuple[str, bool, str]:
    commit = "unknown"
    dirty = False
    version = "unknown"
    cargo_toml = repo_root / "Cargo.toml"
    if cargo_toml.exists():
        data = tomllib.loads(cargo_toml.read_text(encoding="utf-8"))
        version = (
            data.get("workspace", {}).get("package", {}).get("version")
            or data.get("package", {}).get("version")
            or "unknown"
        )
    cargo_toml = repo_root / "Cargo.toml"
    if cargo_toml.exists():
        m = re.search(r'^version\s*=\s*"([^"]+)"', cargo_toml.read_text(encoding="utf-8"), re.M)
        if m:
            version = m.group(1)
    p = subprocess.run(["git", "rev-parse", "HEAD"], cwd=repo_root, capture_output=True, text=True)
    if p.returncode == 0:
        commit = p.stdout.strip()
    st = subprocess.run(["git", "status", "--porcelain"], cwd=repo_root, capture_output=True, text=True)
    if st.returncode == 0:
        dirty = bool(st.stdout.strip())
    return commit, dirty, version


def _detect_cpu_model() -> str | None:
    if sys.platform.startswith("linux"):
        cpuinfo = pathlib.Path("/proc/cpuinfo")
        if cpuinfo.exists():
            for line in cpuinfo.read_text(encoding="utf-8", errors="ignore").splitlines():
                if line.lower().startswith("model name"):
                    return line.split(":", 1)[1].strip()
    return platform.processor() or None


def validate_record(record: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    req_top = {
        "schema_version",
        "run_id",
        "recorded_at_utc",
        "dry_run",
        "framework",
        "environment",
        "workload",
        "device_policy",
        "samples",
        "summary",
    }
    missing = sorted(req_top - set(record.keys()))
    if missing:
        errors.append(f"missing top-level keys: {missing}")
    if record.get("schema_version") != SCHEMA_VERSION:
        errors.append(f"invalid schema_version: {record.get('schema_version')!r}")
    env = record.get("environment", {})
    if env.get("backend") not in BACKENDS:
        errors.append(f"invalid backend: {env.get('backend')!r}")
    if env.get("session_type") not in SESSION_TYPES:
        errors.append(f"invalid session_type: {env.get('session_type')!r}")
    if env.get("presentation_mode") not in PRESENTATION_MODES:
        errors.append(f"invalid presentation_mode: {env.get('presentation_mode')!r}")
    if env.get("shader_cache_state") not in SHADER_STATES:
        errors.append(f"invalid shader_cache_state: {env.get('shader_cache_state')!r}")
    policy = record.get("device_policy")
    if policy is not None:
        req_p = {
            "policy_id",
            "constructor_path",
            "block_min_bytes",
            "block_max_bytes",
            "max_non_sampler_bindings_cap",
            "effective_max_non_sampler_bindings",
        }
        pmiss = sorted(req_p - set(policy.keys()))
        if pmiss:
            errors.append(f"missing device_policy keys: {pmiss}")
    if not isinstance(record.get("samples"), list):
        errors.append("samples must be a list")
    return errors


def _execute_once(cmd: list[str], cwd: pathlib.Path) -> tuple[float, int, dict[str, Any], dict[str, Any] | None]:
    t0 = time.perf_counter()
    proc = subprocess.Popen(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    peak_metrics: dict[str, int] = {}
    if sys.platform.startswith("linux"):
        while True:
            for k, v in _read_linux_proc_metrics(proc.pid).items():
                peak_metrics[k] = max(peak_metrics.get(k, 0), v)
            try:
                stdout, stderr = proc.communicate(timeout=0.01)
                break
            except subprocess.TimeoutExpired:
                continue
    else:
        stdout, stderr = proc.communicate()
    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    parsed_metrics: dict[str, Any] = dict(peak_metrics)
    alloc_report: dict[str, Any] | None = None
    for line in (stdout or "").splitlines() + (stderr or "").splitlines():
        line = line.strip()
        if line.startswith("{") and line.endswith("}"):
            try:
                obj = json.loads(line)
                if isinstance(obj, dict):
                    if isinstance(obj.get("metrics"), dict):
                        for k, v in obj["metrics"].items():
                            parsed_metrics[k] = v
                    if isinstance(obj.get("allocator_report"), dict):
                        alloc_report = obj["allocator_report"]
            except json.JSONDecodeError:
                pass
    return round(elapsed_ms, 4), int(proc.returncode), parsed_metrics, alloc_report


def run_benchmark(args: argparse.Namespace) -> dict[str, Any]:
    repo_root = pathlib.Path(args.repo_root).resolve()
    commit, dirty, version = _detect_git_meta(repo_root)
    if (args.policy_json or args.policy_id) and args.backend not in ("vulkan", "dx12", "metal"):
        raise ValueError(
            f"--policy-id/--policy-json is only valid on GPU backends (got backend={args.backend!r})"
        )
    policy_obj: dict[str, Any] | None = None
    if args.policy_json:
        policy_obj = json.loads(pathlib.Path(args.policy_json).read_text(encoding="utf-8"))
    elif args.policy_id:
        policy_obj = {
            "policy_id": args.policy_id,
            "constructor_path": args.constructor_path or "unspecified",
            "block_min_bytes": args.block_min_bytes,
            "block_max_bytes": args.block_max_bytes,
            "max_non_sampler_bindings_cap": args.binding_cap,
            "effective_max_non_sampler_bindings": args.binding_cap,
        }

    cmd_list = list(args.cmd[1:] if args.cmd and args.cmd[0] == "--" else args.cmd)
    samples: list[dict[str, Any]] = []
    if not args.dry_run:
        if not cmd_list:
            raise ValueError("command (after --) is required unless --dry-run is specified")
        for _ in range(args.warmup):
            _execute_once(cmd_list, repo_root)
        for idx in range(args.repeats):
            dur_ms, rc, metrics, alloc_report = _execute_once(cmd_list, repo_root)
            samples.append(
                {
                    "run_index": idx,
                    "duration_ms": dur_ms,
                    "exit_code": rc,
                    "metrics": metrics,
                    "allocator_report": alloc_report,
                }
            )
            if rc != 0 and not args.allow_nonzero_exit:
                raise RuntimeError(f"benchmark command exited with {rc} on repeat {idx}")

    features = [f.strip() for f in args.features.split(",") if f.strip()] if args.features else []
    target_triple = args.target_triple or f"{platform.machine()}-{sys.platform}"
    cmd_summary = redact_text(" ".join(cmd_list)) if cmd_list else None

    record = {
        "schema_version": SCHEMA_VERSION,
        "run_id": args.run_id or f"{args.workload}-{uuid.uuid4().hex[:8]}",
        "recorded_at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "dry_run": bool(args.dry_run),
        "framework": {
            "name": args.framework_name,
            "version": args.framework_version or version,
            "git_commit": commit,
            "dirty": dirty,
        },
        "environment": {
            "os": platform.system().lower(),
            "arch": platform.machine().lower(),
            "target_triple": target_triple,
            "cpu_model": redact_text(_detect_cpu_model()),
            "backend": args.backend,
            "session_type": args.session_type,
            "presentation_mode": args.presentation_mode,
            "shader_cache_state": args.shader_cache_state,
            "adapter": {
                "vendor_id": args.adapter_vendor,
                "device_id": args.adapter_device,
                "device_type": args.adapter_type,
                "name": redact_text(args.adapter_name),
                "driver": redact_text(args.adapter_driver),
            },
        },
        "workload": {
            "id": args.workload,
            "variant": args.variant,
            "profile": args.profile,
            "features": features,
            "warmup_runs": int(args.warmup),
            "measured_runs": len(samples),
            "command_summary": cmd_summary,
            "notes": redact_text(args.notes),
        },
        "device_policy": policy_obj,
        "samples": samples,
        "summary": summarize_samples(samples),
    }
    errs = validate_record(record)
    if errs:
        raise ValueError(f"generated invalid benchmark record: {errs}")
    return record


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(description="Lutara P5-A benchmark runner (lutara.bench.v1)")
    p.add_argument("--repo-root", default=str(pathlib.Path(__file__).resolve().parents[2]))
    p.add_argument("--run-id", default=None)
    p.add_argument("--framework-name", default="lutara")
    p.add_argument("--framework-version", default=None)
    p.add_argument("--workload", required=True)
    p.add_argument("--variant", default="default")
    p.add_argument("--profile", default="release")
    p.add_argument("--features", default="")
    p.add_argument("--target-triple", default=None)
    p.add_argument("--backend", default="logic_only", choices=sorted(BACKENDS))
    p.add_argument("--session-type", default="headless", choices=sorted(SESSION_TYPES))
    p.add_argument("--presentation-mode", default="logic_only", choices=sorted(PRESENTATION_MODES))
    p.add_argument("--shader-cache-state", default="na", choices=sorted(SHADER_STATES))
    p.add_argument("--adapter-vendor", default=None)
    p.add_argument("--adapter-device", default=None)
    p.add_argument("--adapter-type", default=None)
    p.add_argument("--adapter-name", default=None)
    p.add_argument("--adapter-driver", default=None)
    p.add_argument("--policy-json", default=None)
    p.add_argument("--policy-id", default=None)
    p.add_argument("--constructor-path", default=None)
    p.add_argument("--block-min-bytes", type=int, default=4 * 1024 * 1024)
    p.add_argument("--block-max-bytes", type=int, default=8 * 1024 * 1024)
    p.add_argument("--binding-cap", type=int, default=16_384)
    p.add_argument("--warmup", type=int, default=1)
    p.add_argument("--repeats", type=int, default=3)
    p.add_argument("--notes", default=None)
    p.add_argument("--dry-run", action="store_true")
    p.add_argument("--allow-nonzero-exit", action="store_true")
    p.add_argument("--out", default="-")
    p.add_argument("cmd", nargs=argparse.REMAINDER)
    return p


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.cmd and args.cmd[0] == "--":
        args.cmd = args.cmd[1:]
    record = run_benchmark(args)
    text = json.dumps(record, indent=2) + "\n"
    if args.out == "-":
        sys.stdout.write(text)
    else:
        out_path = pathlib.Path(args.out)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

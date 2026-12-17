#!/usr/bin/env python3
"""Verify Lutara dependency pin provenance, Cargo feature isolation, and zero-unsafe policy in CI."""
from __future__ import annotations
import csv
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
PROVENANCE = ROOT / "research/provenance"

EXPECTED_PROFILES: list[tuple[str, list[str], int]] = [
    ("logic", [], 2),
    ("editor", ["editor"], 2),
    ("cpu-headless", ["cpu-headless"], 47),
    ("visualization", ["visualization"], 47),
    ("desktop-cpu", ["desktop-cpu"], 103),
    ("desktop-gpu", ["desktop-gpu"], 140),
    ("viewport-3d", ["viewport-3d"], 140),
    ("visualization,viewport-3d", ["visualization", "viewport-3d"], 144),
    ("native-clipboard", ["native-clipboard"], 18),
    ("accessibility", ["accessibility"], 88),
    (
        "all-features",
        [
            "editor",
            "viewport-3d",
            "visualization",
            "cpu-headless",
            "desktop-gpu",
            "desktop-cpu",
            "native-clipboard",
            "accessibility",
        ],
        211,
    ),
]

EXPECTED_WINDOWS_PROFILES: list[tuple[str, list[str], int]] = [
    ("logic", [], 2),
    ("editor", ["editor"], 2),
    ("cpu-headless", ["cpu-headless"], 46),
    ("visualization", ["visualization"], 46),
    ("desktop-cpu", ["desktop-cpu"], 61),
    ("desktop-gpu", ["desktop-gpu"], 112),
    ("viewport-3d", ["viewport-3d"], 112),
    ("visualization,viewport-3d", ["visualization", "viewport-3d"], 116),
    ("native-clipboard", ["native-clipboard"], 8),
    ("accessibility", ["accessibility"], 24),
    (
        "all-features",
        [
            "editor",
            "viewport-3d",
            "visualization",
            "cpu-headless",
            "desktop-gpu",
            "desktop-cpu",
            "native-clipboard",
            "accessibility",
        ],
        125,
    ),
]


def cargo_cmd() -> list[str]:
    probe = subprocess.run(
        ["cargo", "--version"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    return ["cargo"] if probe.returncode == 0 else ["cargo", "+stable"]


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rows(path: Path) -> dict[tuple[str, str], dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as f:
        return {(r["name"], r["version"]): r for r in csv.DictReader(f, delimiter="\t")}


def check_lock_provenance() -> tuple[set[str], int]:
    lock_data = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    workspace_names = {p["name"] for p in lock_data["package"] if "source" not in p}
    ext_pkgs = {(p["name"], p["version"]): p for p in lock_data["package"] if "source" in p}

    approved = {
        (p["name"], p["version"]): p
        for p in tomllib.loads((PROVENANCE / "phase1-review.Cargo.lock").read_text(encoding="utf-8"))["package"]
        if "source" in p
    }
    notices = rows(PROVENANCE / "license-provenance.tsv")

    taffy = ("taffy", "0.15.1")
    taffy_sha = "31f7bd2d97198df05186f93a3a3c306845f40e8b3c22bf9279cdd7e5cf5fea7d"
    assert digest(PROVENANCE / "taffy-0.15.1-LICENSE") == (
        "f97daf1a0124413dccf399a4e6626b4b74acd05282f80b6d64ac82225650b77a"
    ), "Taffy MIT notice mismatch"
    assert digest(PROVENANCE / "accesskit-LICENSE-MIT") == (
        "23f18e03dc49df91622fe2a76176497404e46ced8a715d9d2b67a7446571cca3"
    ), "AccessKit MIT notice mismatch"
    assert digest(PROVENANCE / "accesskit-LICENSE-APACHE") == (
        "62c7a1e35f56406896d7aa7ca52d0cc0d272ac022b5d2796e7d6905db8a3636a"
    ), "AccessKit Apache notice mismatch"
    assert digest(PROVENANCE / "BSL-1.0-LICENSE") == (
        "c9bff75738922193e67fa726fa225535870d2aa1059f91452c411736284ad566"
    ), "BSL-1.0 notice mismatch"
    approved[taffy] = {
        "source": "registry+https://github.com/rust-lang/crates.io-index",
        "checksum": taffy_sha,
    }
    notices[taffy] = {"spdx": "MIT"}

    for key, row in rows(PROVENANCE / "approved-phase3j-pins.tsv").items():
        approved[key] = {
            "source": "registry+https://github.com/rust-lang/crates.io-index",
            "checksum": row["sha256"],
        }
        notices[key] = {"spdx": row["spdx"], "license_file": ""}

    drifted = []
    for key, pkg in sorted(ext_pkgs.items()):
        if key not in approved:
            drifted.append(f"unapproved:{key[0]}={key[1]}")
        elif any(pkg[f] != approved[key][f] for f in ("source", "checksum")):
            drifted.append(f"checksum_or_source_drift:{key[0]}={key[1]}")
        elif key not in notices or not (notices[key].get("spdx") or notices[key].get("license_file")):
            drifted.append(f"missing_license:{key[0]}={key[1]}")
    if drifted:
        sys.exit(f"Cargo.lock provenance violations: {', '.join(drifted)}")
    return workspace_names, len(ext_pkgs)


def check_profiles(
    workspace_names: set[str],
    target: str,
    profiles: list[tuple[str, list[str], int]],
) -> None:
    prefix = cargo_cmd()
    for label, feats, expected_count in profiles:
        cmd = [
            *prefix,
            "tree",
            "-p",
            "lutara",
            "--locked",
            "--target",
            target,
            "--no-default-features",
            "-e",
            "normal,build,dev",
            "--prefix",
            "none",
            "--format",
            "{p}|{f}",
        ]
        if feats:
            cmd += ["--features", ",".join(feats)]
        out = subprocess.check_output(cmd, cwd=ROOT, text=True, timeout=120)
        ext_pkgs = set()
        ext_names = set()
        internal = set()
        for raw in out.splitlines()[1:]:
            if not raw or raw.startswith("["):
                continue
            line = raw.removesuffix(" (*)")
            pkg_base = line.split("|", 1)[0].removesuffix(" (proc-macro)")
            pkg_name = pkg_base.split(" v", 1)[0]
            if pkg_name in workspace_names:
                internal.add(pkg_name)
            else:
                ext_pkgs.add(pkg_base)
                ext_names.add(pkg_name)
        if len(ext_pkgs) != expected_count:
            sys.exit(f"[{target}] Profile {label}: expected {expected_count} external crates, got {len(ext_pkgs)}")
        if "dispatch" in ext_names:
            sys.exit(f"[{target}] Profile {label}: macOS dispatch leaked into graph")
        if target == "x86_64-unknown-linux-gnu" and (
            {"accesskit_windows", "clipboard-win", "error-code", "range-alloc"} & ext_names
        ):
            sys.exit(f"[{target}] Profile {label}: Windows-only crates leaked into Linux graph")
        if target == "x86_64-pc-windows-msvc" and (
            {"accesskit_unix", "zbus", "async-io", "ash", "wayland-client", "x11rb"} & ext_names
        ):
            sys.exit(f"[{target}] Profile {label}: Linux-only crates leaked into Windows graph")
        fset = set(feats)
        gpu = bool({"desktop-gpu", "viewport-3d"} & fset)
        cpu = bool({"cpu-headless", "desktop-cpu", "visualization"} & fset)
        if not gpu and ({"wgpu", "wgpu-core", "naga", "ash", "range-alloc"} & ext_names or "lutara-render-gpu" in internal):
            sys.exit(f"[{target}] Profile {label}: GPU dependencies leaked")
        if not cpu and ("tiny-skia" in ext_names or "lutara-render-cpu" in internal):
            sys.exit(f"[{target}] Profile {label}: CPU raster dependencies leaked")
        if not ({"editor", "visualization"} & fset) and "lutara-editor" in internal:
            sys.exit(f"[{target}] Profile {label}: lutara-editor leaked")
        if "accessibility" not in fset and (
            {"accesskit", "accesskit_unix", "accesskit_windows", "zbus", "async-io"} & ext_names
        ):
            sys.exit(f"[{target}] Profile {label}: accessibility dependencies leaked")
        if "native-clipboard" not in fset and ({"arboard", "clipboard-win", "error-code"} & ext_names):
            sys.exit(f"[{target}] Profile {label}: clipboard dependencies leaked")
        if "desktop-cpu" not in fset and "softbuffer" in ext_names:
            sys.exit(f"[{target}] Profile {label}: softbuffer leaked")
        print(f"target={target:24s} profile={label:26s} external={len(ext_pkgs):3d} internal={len(internal)} OK")


def check_forbid_unsafe(workspace_names: set[str]) -> None:
    metadata = json.loads(subprocess.check_output(
        [*cargo_cmd(), "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
    ))
    members = [p for p in metadata["packages"] if p["id"] in metadata["workspace_members"]]
    if {p["name"] for p in members} != workspace_names:
        sys.exit("Workspace and local lockfile package names disagree")
    roots = [Path(t["src_path"]) for p in members for t in p["targets"]
             if set(t["kind"]) & {"lib", "bin", "proc-macro", "cdylib", "staticlib", "rlib"}]
    if len(roots) < len(members):
        sys.exit("Missing workspace crate roots")
    for path in roots:
        if "#![forbid(unsafe_code)]" not in path.read_text(encoding="utf-8"):
            sys.exit(f"Missing #![forbid(unsafe_code)] in {path.relative_to(ROOT)}")
    unsafe_pat = re.compile(r"\bunsafe\s*(?:\{|fn\b|impl\b|trait\b)")
    for base in (ROOT / "src", ROOT / "crates", ROOT / "examples", ROOT / "tests"):
        for rs in sorted(base.rglob("*.rs")):
            text = rs.read_text(encoding="utf-8")
            for lineno, line in enumerate(text.splitlines(), 1):
                code = line.split("//", 1)[0]
                if unsafe_pat.search(code):
                    sys.exit(f"Disallowed unsafe syntax in {rs.relative_to(ROOT)}:{lineno}")
    print(f"forbid_unsafe={len(roots)} crate roots verified, 0 unsafe blocks OK")


def main() -> None:
    ws, ext_count = check_lock_provenance()
    print(f"lock_provenance={ext_count} external pins (+ {len(ws)} internal crates) verified OK")
    check_profiles(ws, "x86_64-unknown-linux-gnu", EXPECTED_PROFILES)
    check_profiles(ws, "x86_64-pc-windows-msvc", EXPECTED_WINDOWS_PROFILES)
    check_forbid_unsafe(ws)


if __name__ == "__main__":
    main()

"""Verify approved registry archives, feature closures, notices, and fixture fonts before compiling."""
import csv
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tomllib

provenance = Path("research/provenance")
ibm_font = Path("research/benchmarks/foundation-input-review/font")
arabic_fixture = Path("research/fixtures/arabic-font")
profile = sys.argv[1] if len(sys.argv) == 2 else "cpu-headless"
features = [f.strip() for f in profile.split(",") if f.strip()]

def cargo_prefix():
    probe = subprocess.run(
        ["cargo", "+stable", "--version"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    return ["cargo", "+stable"] if probe.returncode == 0 else ["cargo"]

offline = [
    "-p",
    "lutara",
    "--locked",
    "--offline",
    "--target",
    "x86_64-unknown-linux-gnu",
    "--no-default-features",
    "-e",
    "normal,build,dev",
]
if features:
    offline += ["--features", ",".join(features)]

graph = subprocess.check_output(
    [*cargo_prefix(), "tree", *offline, "--prefix", "none", "--format", "{p}|{f}"],
    text=True,
    timeout=100,
)
lock_data = tomllib.loads(Path("Cargo.lock").read_text())
workspace_names = {p["name"] for p in lock_data["package"] if "source" not in p}

actual = set()
internal_selected = set()
internal_features = set()
for raw in graph.splitlines()[1:]:
    if not raw or raw.startswith("["):
        continue
    line = raw.removesuffix(" (*)")
    left, feat = line.split("|", 1)
    pkg_base = left.removesuffix(" (proc-macro)")
    pkg_name = pkg_base.split(" v", 1)[0]
    if pkg_name in workspace_names:
        internal_selected.add(pkg_name)
        internal_features.add(f"{pkg_name}|{feat}")
    else:
        actual.add(line)

# Exact expected feature closure for the two original Phase 1/3H baseline profiles.
baseline_map = {"cpu-headless": "cpu", "desktop-gpu": "linux"}
if profile in baseline_map:
    evidence = baseline_map[profile]
    expected = {
        line.removesuffix(" (*)")
        for line in (provenance / f"{evidence}-packages.tsv").read_text().splitlines()[1:]
    }
    expected.add("taffy v0.15.1|flexbox,std")
    if actual != expected:
        sys.exit(
            f"{profile} feature graph differs: missing {expected - actual}; extra {actual - expected}"
        )

def packages(data):
    return {
        (p["name"], p["version"]): p
        for p in data["package"]
        if "source" in p
    }

def rows(path):
    with path.open(newline="") as f:
        return {(row["name"], row["version"]): row for row in csv.DictReader(f, delimiter="\t")}

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

root = packages(lock_data)
approved = packages(tomllib.loads((provenance / "phase1-review.Cargo.lock").read_text()))
archives = rows(provenance / "verified-archives.tsv")
notices = rows(provenance / "license-provenance.tsv")
phase3j_pins = provenance / "approved-phase3j-pins.tsv"

# Phase 3H approved layout pin.
taffy = ("taffy", "0.15.1")
taffy_sha = "31f7bd2d97198df05186f93a3a3c306845f40e8b3c22bf9279cdd7e5cf5fea7d"
if (
    digest(provenance / "taffy-0.15.1-LICENSE")
    != "f97daf1a0124413dccf399a4e6626b4b74acd05282f80b6d64ac82225650b77a"
):
    sys.exit("Taffy MIT notice mismatch")
approved[taffy] = {
    "source": "registry+https://github.com/rust-lang/crates.io-index",
    "checksum": taffy_sha,
}
archives[taffy] = {"sha256": taffy_sha}
notices[taffy] = {"spdx": "MIT"}

# Phase 3J approved optional Linux native-service pins (arboard, softbuffer, accesskit/unix).
if phase3j_pins.is_file():
    for notice_file, expected_sha in [
        (
            provenance / "accesskit-LICENSE-MIT",
            "23f18e03dc49df91622fe2a76176497404e46ced8a715d9d2b67a7446571cca3",
        ),
        (
            provenance / "accesskit-LICENSE-APACHE",
            "62c7a1e35f56406896d7aa7ca52d0cc0d272ac022b5d2796e7d6905db8a3636a",
        ),
    ]:
        if digest(notice_file) != expected_sha:
            sys.exit(f"AccessKit notice mismatch: {notice_file}")
    for key, row in rows(phase3j_pins).items():
        approved[key] = {
            "source": "registry+https://github.com/rust-lang/crates.io-index",
            "checksum": row["sha256"],
        }
        archives[key] = {"sha256": row["sha256"]}
        notices[key] = {"spdx": row["spdx"], "license_file": ""}

selected = {
    tuple(line.split("|", 1)[0].removesuffix(" (proc-macro)").split(" v", 1))
    for line in actual
}
selected_names = {name for name, _ in selected}

if not selected <= root.keys():
    sys.exit("selected packages missing from production lockfile")
if any(
    key not in approved or any(pkg[field] != approved[key][field] for field in ("source", "checksum"))
    for key, pkg in root.items()
):
    sys.exit("production lock has drifted from the approved pins")
if "dispatch" in selected_names:
    sys.exit("macOS dispatch dependency is outside approved Linux profiles")
gpu = bool({"desktop-gpu", "viewport-3d"} & set(features))
cpu = bool({"cpu-headless", "desktop-cpu", "visualization"} & set(features))
if "viewport-3d" in features and "wgpu" not in selected_names:
    sys.exit("missing Vulkan backend for viewport-3d")
if "visualization" in features and "tiny-skia" not in selected_names:
    sys.exit("missing canvas rasterizer")
if not gpu:
    if "lutara-render-gpu" in internal_selected or (
        selected_names & {"wgpu", "wgpu-core", "wgpu-hal", "naga", "ash"}
    ):
        sys.exit(f"GPU dependencies leaked into non-GPU profile: {profile}")
if not cpu:
    if "lutara-render-cpu" in internal_selected or "tiny-skia" in selected_names:
        sys.exit(f"CPU raster dependencies leaked into non-CPU profile: {profile}")
if not gpu and not ({"desktop-cpu", "native-clipboard", "accessibility"} & set(features)):
    if "lutara-platform" in internal_selected:
        sys.exit(f"Platform crate leaked into non-platform profile: {profile}")
if not ({"editor", "visualization"} & set(features)):
    if "lutara-editor" in internal_selected:
        sys.exit(f"Editor crate leaked into non-editor profile: {profile}")
if not gpu and "desktop-cpu" not in features and "winit" in selected_names:
    sys.exit(f"Winit leaked into headless profile: {profile}")
if not (gpu or cpu) and "cosmic-text" in selected_names:
    sys.exit(f"Text shaping crate leaked into text-free profile: {profile}")
if "accessibility" not in features and (
    selected_names & {"accesskit", "accesskit_unix", "zbus", "async-io"}
):
    sys.exit(f"Accessibility/async dependencies leaked into profile: {profile}")
if "native-clipboard" not in features and "arboard" in selected_names:
    sys.exit(f"Clipboard dependency leaked into profile: {profile}")
if "desktop-cpu" not in features and "softbuffer" in selected_names:
    sys.exit(f"Softbuffer dependency leaked into profile: {profile}")

cargo_home = os.environ.get("CARGO_HOME")
if not cargo_home:
    sys.exit("CARGO_HOME must point to the verified offline Cargo cache")
cache = Path(cargo_home) / "registry/cache"
if not cache.is_dir():
    sys.exit(f"missing registry cache directory: {cache}")
print(graph, end="")
for name, version in sorted(selected):
    key = name, version
    package = root[key]
    matches = list(cache.glob(f"index.crates.io-*/{name}-{version}.crate"))
    if (
        any(package[field] != approved[key][field] for field in ("source", "checksum"))
        or len(matches) != 1
        or digest(matches[0]) != package["checksum"]
        or archives[key]["sha256"] != package["checksum"]
        or not (notices[key].get("spdx") or notices[key].get("license_file"))
    ):
        sys.exit(f"unverified dependency input: {name} {version}")
    print(
        name,
        version,
        package["checksum"],
        notices[key].get("spdx") or notices[key].get("license_file"),
    )

for manifest_dir in [ibm_font, arabic_fixture]:
    sums = manifest_dir / "SHA256SUMS"
    if sums.is_file():
        for line in sums.read_text().splitlines():
            expected_digest, asset = line.split()
            if digest(manifest_dir / asset) != expected_digest:
                sys.exit(f"fixture font asset checksum mismatch: {manifest_dir / asset}")
            print(asset, expected_digest)

print("Production lock SHA-256:", digest(Path("Cargo.lock")))
print(
    f"Verified {len(selected)} locked registry archives (+ {len(internal_selected)} internal workspace crates), feature records and license records."
)

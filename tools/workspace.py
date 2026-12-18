"""Offline workspace discovery. Live distribution still requires explicit package approval."""
from graphlib import TopologicalSorter
from pathlib import Path
import json
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def publish_order(metadata, version=None):
    members = set(metadata["workspace_members"])
    packages = {p["name"]: p for p in metadata["packages"]
                if p["id"] in members and p["publish"] != []}
    graph = {}
    for name, package in sorted(packages.items()):
        dependencies = set()
        for dep in package["dependencies"]:
            if dep["kind"] == "dev" or not dep.get("path"):
                continue
            if dep["name"] not in packages:
                raise ValueError(f"{name}: unpublished path dependency {dep['name']}")
            if version is not None and dep.get("req") not in (version, f"^{version}", f"={version}"):
                raise ValueError(
                    f"{name}: path dependency {dep['name']} must name release version {version}"
                )
            dependencies.add(dep["name"])
        graph[name] = sorted(dependencies)
    return list(TopologicalSorter(graph).static_order())


def approved_manifests(version):
    """Auth-only jobs have no Rust toolchain. Never invoke Cargo on that path."""
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+-dev\.[0-9]+", version):
        raise ValueError("Expected development version")
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    if workspace["package"]["version"] != version:
        raise ValueError("Requested version differs from workspace")
    allowed = (ROOT / "tools/release-packages.txt").read_text().splitlines()
    packages = []
    for directory in workspace["members"]:
        pkg = tomllib.loads((ROOT / directory / "Cargo.toml").read_text())["package"]
        if pkg.get("publish") is False:
            continue
        name = pkg["name"]
        if directory != ("." if name == "lutara" else f"crates/{name}"):
            raise ValueError(f"{name}: unexpected package directory")
        if pkg["version"] not in (version, {"workspace": True}):
            raise ValueError(f"{name}: unexpected version")
        if any(len(pkg.get(field, [])) > 5 for field in ("keywords", "categories")):
            raise ValueError(f"{name}: excessive keywords or categories")
        packages.append(name)
    if sorted(packages) != sorted(allowed) or "lutara" not in packages:
        raise ValueError("Review package ownership and Trusted Publishing before changing the release list")
    return packages


if __name__ == "__main__":
    packages = approved_manifests(sys.argv[1])
    if "--manifest-only" not in sys.argv:
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"], cwd=ROOT))
        order = publish_order(metadata, sys.argv[1])
        if sorted(packages) != sorted(order):
            raise ValueError("Cargo and manifest package sets disagree")
        print(*order, sep="\n")

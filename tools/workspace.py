"""Offline workspace discovery. Live distribution still requires explicit package approval."""
from graphlib import TopologicalSorter
from pathlib import Path
import json
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def publish_order(metadata):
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
            dependencies.add(dep["name"])
        graph[name] = sorted(dependencies)
    return list(TopologicalSorter(graph).static_order())


def release_plan(version):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+-dev\.[0-9]+", version):
        raise ValueError("Expected development version")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"], cwd=ROOT))
    order = publish_order(metadata)
    approved = (ROOT / "tools/release-packages.txt").read_text().splitlines()
    if sorted(order) != sorted(approved) or "lutara" not in order:
        raise ValueError("Review package ownership and Trusted Publishing before changing the release list")
    for pkg in metadata["packages"]:
        name = pkg["name"]
        if name not in order:
            continue
        directory = ROOT if name == "lutara" else ROOT / "crates" / name
        if Path(pkg["manifest_path"]) != directory / "Cargo.toml" or pkg["version"] != version:
            raise ValueError(f"{name}: incorrect directory or version")
        if len(pkg["keywords"]) > 5 or len(pkg["categories"]) > 5:
            raise ValueError(f"{name}: excessive keywords or categories")
    return order


if __name__ == "__main__":
    print(*release_plan(sys.argv[1]), sep="\n")

#!/usr/bin/env python3
"""Verify Lutara workspace .crate packaging, manifest hygiene, and bundled license notices."""
from __future__ import annotations

from workspace import publish_order
import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
CRATES_IO_MAX_TARBALL_BYTES = 10 * 1024 * 1024
CRATES_IO_KEYWORD_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_-]*$")
NOTICE_BUNDLED_CRATES = {"lutara", "lutara-platform"}
FORBIDDEN_PREFIXES = (
    "research/",
    "docs/",
    "examples/",
    "tests/",
    "tools/",
    "website/",
    ".github/",
)
FORBIDDEN_SUFFIXES = (".ttf", ".webp", ".ppm", ".png")
SENSITIVE_PATTERNS = (
    "@gmail.com",
    "/root/",
    "C:\\Users\\",
    "E:\\lutara-qualification",
    "-----BEGIN ",
)
CGNAT_IP_RE = re.compile(r"\b100\.(?:6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.\d{1,3}\.\d{1,3}\b")


def find_sensitive_match(txt: str) -> str | None:
    for pat in SENSITIVE_PATTERNS:
        if pat in txt:
            return pat
    if m := CGNAT_IP_RE.search(txt):
        return m.group(0)
    return None


def verify_packaged_manifest(
    name: str,
    packaged_pkg: dict[str, object],
    expected_version: str,
    expected_repo: str,
    expected_homepage: str,
) -> None:
    if packaged_pkg.get("name") != name:
        sys.exit(f"{name}: packaged Cargo.toml name mismatch: {packaged_pkg.get('name')!r}")
    if packaged_pkg.get("version") != expected_version:
        sys.exit(f"{name}: packaged Cargo.toml version mismatch: {packaged_pkg.get('version')!r}")
    if packaged_pkg.get("license") != "MIT OR Apache-2.0":
        sys.exit(f"{name}: unexpected license {packaged_pkg.get('license')!r}")
    if not str(packaged_pkg.get("rust-version") or "").strip():
        sys.exit(f"{name}: missing packaged rust-version")
    if packaged_pkg.get("repository") != expected_repo:
        sys.exit(f"{name}: packaged repository mismatch: {packaged_pkg.get('repository')!r}")
    if packaged_pkg.get("homepage") != expected_homepage:
        sys.exit(f"{name}: packaged homepage mismatch: {packaged_pkg.get('homepage')!r}")


def verify_lock(name: str, version: str, lock: dict, approved: dict) -> None:
    """Cargo repackages a subset of the workspace graph for each archive."""
    roots = []
    for pkg in lock["package"]:
        key = (pkg["name"], pkg["version"])
        if "source" not in pkg:
            roots.append(key)
        elif not pkg.get("checksum") or approved.get((*key, pkg["source"])) != pkg["checksum"]:
            sys.exit(f"{name}: unapproved Cargo.lock source, version or checksum for {key}")
    if roots != [(name, version)]:
        sys.exit(f"{name}: unexpected Cargo.lock roots")


def verify_extracted_consumer(
    pkg_dir: Path,
    order: list[str],
    version: str,
    online: bool,
    target_dir: Path,
) -> None:
    with tempfile.TemporaryDirectory(prefix="lutara-extract-verify-") as tmp:
        root = Path(tmp)
        unpacked: dict[str, Path] = {}
        for name in order:
            tarball = pkg_dir / f"{name}-{version}.crate"
            with tarfile.open(tarball, "r:gz") as tf:
                tf.extractall(root, filter="data")
            crate_root = root / f"{name}-{version}"
            if not (crate_root / "Cargo.toml").is_file():
                sys.exit(f"Extracted {tarball.name} missing Cargo.toml")
            unpacked[name] = crate_root

        consumer = root / "consumer"
        (consumer / "src").mkdir(parents=True)
        patch_lines = "\n".join(
            f'{name} = {{ path = "{path.as_posix()}" }}' for name, path in unpacked.items()
        )
        (consumer / "Cargo.toml").write_text(
            f"""[package]
name = "lutara-packaged-smoke"
version = "0.1.0"
edition = "2024"

[dependencies]
lutara = {{ version = "{version}", default-features = false, features = ["desktop-cpu", "visualization"] }}

[patch.crates-io]
{patch_lines}
""",
            encoding="utf-8",
        )
        shutil.copy2(ROOT / "Cargo.lock", consumer / "Cargo.lock")
        (consumer / "src" / "main.rs").write_text(
            """use lutara::prelude::*;

fn main() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("smoke", Rect::new(0, 0, 128, 64))
            .label(Label::themed("lbl", "Packaged OK"))
            .button(Button::themed("btn", "Go")),
    );
    let mut scene = Scene::default();
    let bounds = Rect::new(0, 0, 128, 64);
    scene.rect(bounds, bounds, Color::rgb(16, 20, 28));
    let mut cpu = CpuSurface::new(128, 64).expect("CpuSurface");
    let stats = cpu.render_incremental(&scene, 1.0);
    assert!(stats.commands_total >= 1);
}

#[test]
fn extracted_tarballs_build_and_render() {
    main();
}
""",
            encoding="utf-8",
        )
        test_cmd = [
            *cargo_cmd(),
            "test",
            "--target-dir",
            str(target_dir / "extract-verify"),
            "-j",
            "1",
        ]
        if not online:
            test_cmd.append("--offline")
        proc = subprocess.run(test_cmd, cwd=consumer, capture_output=True, text=True)
        if proc.returncode != 0:
            sys.stderr.write(proc.stdout + proc.stderr)
            sys.exit(f"Extracted .crate consumer smoke test failed ({proc.returncode})")
        print("verify-extract OK: built and tested unpacked 7-crate consumer cleanly", flush=True)


def cargo_cmd() -> list[str]:
    probe = subprocess.run(
        ["cargo", "--version"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    return ["cargo"] if probe.returncode == 0 else ["cargo", "+stable"]


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def verify_unpublished(names: list[str], version: str) -> None:
    """Check the entire release before requesting a publishing token."""
    conflicts = []
    for name in names:
        request = Request(
            f"https://crates.io/api/v1/crates/{name}/{version}",
            headers={"User-Agent": "Lutara package preflight (https://github.com/kaivyy/lutara)"},
        )
        try:
            with urlopen(request, timeout=15) as response:
                if response.status != 200:
                    raise ValueError(f"{name}: unexpected registry HTTP {response.status}")
                conflicts.append(name)
        except HTTPError as error:
            if error.code != 404:
                raise ValueError(f"{name}: registry preflight returned HTTP {error.code}") from error
        except (URLError, TimeoutError) as error:
            raise ValueError(f"{name}: registry preflight could not confirm availability") from error
    if conflicts:
        raise ValueError(f"{version} already exists on crates.io for: {', '.join(conflicts)}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target-dir", default=None, help="Cargo target directory for package output")
    parser.add_argument("--allow-dirty", action="store_true", help="Pass --allow-dirty to cargo package")
    parser.add_argument("--online", action="store_true", help="Omit --offline when needed outside offline caches")
    parser.add_argument("--json-out", default=None, help="Optional path to write verification summary JSON")
    parser.add_argument(
        "--require-unpublished", action="store_true",
        help="Check the registry for existing versions across the entire release plan",
    )
    parser.add_argument(
        "--verify-extract", action="store_true",
        help="Extract packaged .crate tarballs and compile/test an isolated consumer crate",
    )
    args = parser.parse_args()

    manifest_toml = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    version = manifest_toml["workspace"]["package"]["version"]
    homepage = manifest_toml["workspace"]["package"]["homepage"]
    repository = manifest_toml["workspace"]["package"]["repository"]
    if homepage == repository:
        sys.exit(f"Canonical homepage ({homepage}) must differ from repository ({repository})")

    meta_cmd = [*cargo_cmd(), "metadata", "--locked", "--format-version", "1", "--no-deps"]
    if not args.online:
        meta_cmd.append("--offline")
    meta_proc = subprocess.run(meta_cmd, cwd=ROOT, capture_output=True, text=True)
    if meta_proc.returncode != 0:
        sys.stderr.write(meta_proc.stderr)
        sys.exit(f"cargo metadata failed with exit code {meta_proc.returncode}")
    metadata = json.loads(meta_proc.stdout)
    ws_pkgs = {pkg["name"]: pkg for pkg in metadata.get("packages", [])}
    order = publish_order(metadata, version)
    for name in order:
        if ws_pkgs[name]["version"] != version:
            sys.exit(f"Crate {name} version mismatch")
    if not order:
        sys.exit("No publishable packages")
    if args.require_unpublished:
        try:
            verify_unpublished(order, version)
        except ValueError as error:
            sys.exit(str(error))
    created_temp = None
    if args.target_dir:
        target_dir = Path(args.target_dir)
    else:
        created_temp = tempfile.TemporaryDirectory(prefix="lutara-pkg-")
        target_dir = Path(created_temp.name)

    try:
        cmd = [
            *cargo_cmd(),
            "package",
            "--workspace",
            "--locked",
            "--no-verify",
            "--target-dir",
            str(target_dir),
            "-j",
            "1",
        ]
        if not args.online:
            cmd.append("--offline")
        if args.allow_dirty:
            cmd.append("--allow-dirty")

        proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
        if proc.returncode != 0:
            sys.stderr.write(proc.stderr)
            sys.exit(f"cargo package failed with exit code {proc.returncode}")

        raw_warnings = [
            ln.strip()
            for ln in (proc.stdout + "\n" + proc.stderr).splitlines()
            if "warning:" in ln.lower() or "redundant_homepage" in ln.lower()
        ]
        ignored_exclusion_notices = [
            w for w in raw_warnings if " is not included in the published package" in w
        ]
        warnings = [
            w for w in raw_warnings if " is not included in the published package" not in w
        ]
        if warnings:
            sys.exit(f"Unexpected cargo package warnings:\n" + "\n".join(warnings))

        pkg_dir = target_dir / "package"
        crates_info = []
        total_bytes = 0
        approved = {
            (pkg["name"], pkg["version"], pkg["source"]): pkg["checksum"]
            for pkg in tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
            if "source" in pkg
        }

        for name in order:
            tarball = pkg_dir / f"{name}-{version}.crate"
            if not tarball.is_file():
                sys.exit(f"Missing expected package tarball: {tarball}")
            size = tarball.stat().st_size
            if size > CRATES_IO_MAX_TARBALL_BYTES:
                sys.exit(
                    f"{tarball.name} compressed size {size} B exceeds crates.io limit "
                    f"({CRATES_IO_MAX_TARBALL_BYTES} B)"
                )
            total_bytes += size
            manifest_dir = ROOT if name == "lutara" else ROOT / "crates" / name
            crate_pkg = tomllib.loads((manifest_dir / "Cargo.toml").read_text(encoding="utf-8"))["package"]
            kw = crate_pkg.get("keywords", [])
            if len(kw) > 5:
                sys.exit(f"{name}: keywords count {len(kw)} exceeds crates.io maximum of 5: {kw}")
            for item in kw:
                if not (1 <= len(item) <= 20) or not CRATES_IO_KEYWORD_RE.fullmatch(item):
                    sys.exit(f"{name}: invalid crates.io keyword {item!r}")
            cats = crate_pkg.get("categories", [])
            if len(cats) > 5:
                sys.exit(f"{name}: categories count {len(cats)} exceeds crates.io maximum of 5: {cats}")
            desc = (crate_pkg.get("description") or "").strip()
            if not (1 <= len(desc) <= 1000):
                sys.exit(f"{name}: description length {len(desc)} outside 1..=1000 crates.io limit")
            prefix = f"{name}-{version}/"
            with tarfile.open(tarball, "r:gz") as tf:
                rel_paths = []
                for member in tf:
                    relative = member.name.removeprefix(prefix)
                    if (not member.isfile() or relative == member.name
                            or ".." in Path(relative).parts or Path(relative).is_absolute()):
                        sys.exit(f"{tarball.name} contains unexpected member: {member.name}")
                    rel_paths.append(relative)
                if len(rel_paths) != len(set(rel_paths)):
                    sys.exit(f"{tarball.name} contains duplicate paths")
                for needed in ("LICENSE-MIT", "LICENSE-APACHE", "README.md", "Cargo.lock"):
                    if needed not in rel_paths:
                        sys.exit(f"{tarball.name} missing required package file {needed}")
                with tf.extractfile(prefix + "Cargo.lock") as file:
                    verify_lock(name, version, tomllib.load(file), approved)
                # Cargo's temporary registry uses the archives just built in publish order.
                digest = sha256_file(tarball)
                approved[name, version, "registry+https://github.com/rust-lang/crates.io-index"] = digest
                packaged_toml_member = tf.getmember(prefix + "Cargo.toml")
                packaged_toml_obj = tf.extractfile(packaged_toml_member)
                if packaged_toml_obj is None:
                    sys.exit(f"{tarball.name} missing readable Cargo.toml")
                packaged_pkg = tomllib.loads(
                    packaged_toml_obj.read().decode("utf-8")
                )["package"]
                verify_packaged_manifest(name, packaged_pkg, version, repository, homepage)
                if name in NOTICE_BUNDLED_CRATES:
                    for needed in ("THIRD_PARTY_NOTICES.md", "BSL-1.0-LICENSE"):
                        if needed not in rel_paths:
                            sys.exit(f"{tarball.name} missing required notice file {needed}")
                for rel in rel_paths:
                    if rel.startswith(FORBIDDEN_PREFIXES) or rel.endswith(FORBIDDEN_SUFFIXES):
                        sys.exit(f"{tarball.name} leaked excluded asset/path: {rel}")
                    m = tf.getmember(prefix + rel)
                    fobj = tf.extractfile(m)
                    if fobj is not None:
                        raw = fobj.read()
                        txt = raw.decode("utf-8", errors="ignore")
                        if match := find_sensitive_match(txt):
                            sys.exit(f"{tarball.name}:{rel} matched forbidden literal {match!r}")

            crates_info.append(
                {
                    "name": name,
                    "version": version,
                    "tarball": tarball.name,
                    "compressed_bytes": size,
                    "sha256": digest,
                    "file_count": len(rel_paths),
                    "notices_bundled": name in NOTICE_BUNDLED_CRATES,
                }
            )

        if args.verify_extract:
            verify_extracted_consumer(pkg_dir, order, version, args.online, target_dir)

        summary = {
            "gate": "C6",
            "version": version,
            "homepage": homepage,
            "repository": repository,
            "manifest_warnings": warnings,
            "manifest_limits_checked": True,
            "extract_verified": bool(args.verify_extract),
            "expected_excluded_target_notices": len(ignored_exclusion_notices),
            "total_compressed_bytes": total_bytes,
            "crates": crates_info,
        }
        if args.json_out:
            out_path = Path(args.json_out)
            out_path.parent.mkdir(parents=True, exist_ok=True)
            out_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

        print(
            f"verify-packages OK: {len(crates_info)}/{len(order)} crates, {total_bytes} B total, 0 manifest warnings, homepage={homepage}"
        )
        return 0
    finally:
        if created_temp is not None:
            created_temp.cleanup()


if __name__ == "__main__":
    raise SystemExit(main())

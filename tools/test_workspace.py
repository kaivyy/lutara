"""Offline tests for dependency order and pre-upload safeguards."""
from graphlib import CycleError
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import MagicMock, patch
from urllib.error import HTTPError

import workspace


def package(name, *dependencies):
    return dict(id=name, name=name, publish=None,
                dependencies=[dict(name=dep, path=dep, kind=None) for dep in dependencies])


def order(*packages):
    return workspace.publish_order(dict(packages=packages,
                                        workspace_members=[p["id"] for p in packages]))


class ReleaseChecks(unittest.TestCase):
    def test_archive_lock_rejects_dependency_drift(self):
        verify = runpy.run_path(str(Path(__file__).with_name("verify-packages.py")))["verify_lock"]
        approved = {("zbus", "5.19.2", "registry"): "expected"}
        root = dict(name="client", version="1.0.0")
        dep = dict(name="zbus", version="5.19.2", source="registry", checksum="expected")
        verify("client", "1.0.0", dict(package=[root, dep]), approved)
        for change in [dict(version="5.19.1"), dict(source="other"), dict(checksum="wrong")]:
            with self.subTest(change=change), self.assertRaises(SystemExit):
                verify("client", "1.0.0", dict(package=[root, dep | change]), approved)
        with self.assertRaises(SystemExit):
            verify("client", "1.0.0", dict(package=[dep]), approved)

    def test_derived_order_and_private_edges(self):
        app = package("client", "model")
        model = package("model", "base")
        base = package("base")
        base["dependencies"].append(dict(name="client", path="client", kind="dev"))
        self.assertEqual(order(app, base, model), ["base", "model", "client"])
        model["publish"] = []
        with self.assertRaisesRegex(ValueError, "unpublished path"):
            order(app, base, model)
        with self.assertRaises(CycleError):
            order(package("a", "b"), package("b", "a"))

    def test_path_dependencies_name_the_release_version(self):
        version = "0.1.0-dev.6"
        root = package("lutara", "lutara-core")
        core = package("lutara-core")
        metadata = dict(packages=[root, core], workspace_members=[root["id"], core["id"]])
        dependency = root["dependencies"][0]
        dependency["req"] = "^0.1.0-dev.5"
        with self.assertRaisesRegex(ValueError, "must name release version"):
            workspace.publish_order(metadata, version)
        dependency["req"] = "^" + version
        self.assertEqual(workspace.publish_order(metadata, version), ["lutara-core", "lutara"])

    def test_registry_probe_blocks_partial_publication_and_registry_failure(self):
        verify = runpy.run_path(str(workspace.ROOT / "tools/verify-packages.py"))["verify_unpublished"]
        version = "0.1.0-dev.6"
        response = MagicMock()
        response.__enter__.return_value.status = 200
        missing = HTTPError("", 404, "not found", {}, None)
        throttled = HTTPError("", 429, "rate limited", {}, None)
        with patch.dict(verify.__globals__, urlopen=MagicMock(side_effect=[missing, response])):
            with self.assertRaisesRegex(ValueError, "already exists.*lutara$"):
                verify(["lutara-core", "lutara"], version)
        with patch.dict(verify.__globals__, urlopen=MagicMock(side_effect=throttled)):
            with self.assertRaisesRegex(ValueError, "HTTP 429"):
                verify(["lutara"], version)
        with patch.dict(verify.__globals__, urlopen=MagicMock(side_effect=[missing, missing])):
            verify(["lutara-core", "lutara"], version)

    def test_manifest_guards_before_upload(self):
        version = "0.1.0-dev.5"
        with tempfile.TemporaryDirectory() as temp, patch.object(workspace, "ROOT", Path(temp)):
            (Path(temp) / "tools").mkdir()
            allow = Path(temp) / "tools/release-packages.txt"
            allow.write_text("lutara\n")
            manifest = Path(temp) / "Cargo.toml"
            valid = ('[workspace]\nmembers=["."]\n[workspace.package]\nversion="'
                     + version + '"\n[package]\nname="lutara"\nversion.workspace=true\n')
            manifest.write_text(valid)
            self.assertEqual(workspace.approved_manifests(version), ["lutara"])
            with self.assertRaises(ValueError):
                workspace.approved_manifests("0.1.0-dev.4")
            for field in ("keywords", "categories"):
                manifest.write_text(valid + field + '=["a","b","c","d","e","f"]')
                with self.assertRaisesRegex(ValueError, "excessive"):
                    workspace.approved_manifests(version)
            manifest.write_text(valid)
            allow.write_text("lutara\nunknown\n")
            with self.assertRaisesRegex(ValueError, "ownership"):
                workspace.approved_manifests(version)


class PackageVerificationTests(unittest.TestCase):
    def test_sensitive_patterns_and_manifest_guards(self) -> None:
        import importlib.util

        spec = importlib.util.spec_from_file_location(
            "verify_packages",
            Path(__file__).resolve().parent / "verify-packages.py",
        )
        assert spec and spec.loader
        vp = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(vp)

        self.assertIsNone(vp.find_sensitive_match("lutara = { version = \"0.1.0-dev.5\" }"))
        for bad in (
            "100." + "100.10.20",
            "C:\\Users\\example\\key",
            "E:\\lutara-qualification\\tmp",
            "-----BEGIN PRIVATE KEY-----",
            "/root/secret",
        ):
            self.assertIsNotNone(vp.find_sensitive_match(bad), f"missed literal: {bad}")

        valid_pkg = {
            "name": "lutara-core",
            "version": "0.1.0-dev.5",
            "license": "MIT OR Apache-2.0",
            "rust-version": "1.100.1",
            "repository": "https://github.com/kaivyy/lutara",
            "homepage": "https://lutara.kaivylabs.com",
        }
        vp.verify_packaged_manifest(
            "lutara-core",
            valid_pkg,
            "0.1.0-dev.5",
            "https://github.com/kaivyy/lutara",
            "https://lutara.kaivylabs.com",
        )
        for key, bad_val in (
            ("license", "GPL-3.0-only"),
            ("rust-version", ""),
            ("homepage", "https://example.invalid"),
        ):
            bad_pkg = dict(valid_pkg)
            bad_pkg[key] = bad_val
            with self.assertRaises(SystemExit):
                vp.verify_packaged_manifest(
                    "lutara-core",
                    bad_pkg,
                    "0.1.0-dev.5",
                    "https://github.com/kaivyy/lutara",
                    "https://lutara.kaivylabs.com",
                )


if __name__ == "__main__":
    unittest.main()

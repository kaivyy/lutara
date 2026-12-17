"""Offline tests for dependency order and pre-upload safeguards."""
from graphlib import CycleError
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import workspace


def package(name, *dependencies):
    return dict(id=name, name=name, publish=None,
                dependencies=[dict(name=dep, path=dep, kind=None) for dep in dependencies])


def order(*packages):
    return workspace.publish_order(dict(packages=packages,
                                        workspace_members=[p["id"] for p in packages]))


class ReleaseChecks(unittest.TestCase):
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

    def test_manifest_guards_before_upload(self):
        version = "0.1.0-dev.4"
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
                workspace.approved_manifests("0.1.0-dev.3")
            for field in ("keywords", "categories"):
                manifest.write_text(valid + field + '=["a","b","c","d","e","f"]')
                with self.assertRaisesRegex(ValueError, "excessive"):
                    workspace.approved_manifests(version)
            manifest.write_text(valid)
            allow.write_text("lutara\nunknown\n")
            with self.assertRaisesRegex(ValueError, "ownership"):
                workspace.approved_manifests(version)


if __name__ == "__main__":
    unittest.main()

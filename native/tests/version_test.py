"""Keep the native version numbers in step with native/version.txt."""

import json
import pathlib
import re
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SEMVER = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")


def read_version(name):
    text = (ROOT / "native" / name).read_text().strip()
    if not SEMVER.fullmatch(text):
        raise AssertionError(f"native/{name} enthält keine Version aus drei Zahlen: {text!r}")
    return text


class VersionTests(unittest.TestCase):
    def test_cargo_manifests_match_release_version(self):
        # Cargo cannot read the version from a file; the Windows resources use CARGO_PKG_VERSION.
        release = read_version("version.txt")
        for manifest in ("native/frontend/Cargo.toml", "native/migration/Cargo.toml"):
            with self.subTest(manifest=manifest):
                package = tomllib.loads((ROOT / manifest).read_text())["package"]
                self.assertEqual(package["version"], release, f"{manifest} an native/version.txt anpassen")

    def test_linux_patch_release_is_not_older(self):
        release = tuple(map(int, read_version("version.txt").split(".")))
        linux = tuple(map(int, read_version("linux-version.txt").split(".")))
        self.assertGreaterEqual(linux, release)
        self.assertEqual(linux[:2], release[:2], "Linux darf nur eine eigene Patch-Version tragen")

    def test_dotnet_sdk_matches_reviewed_toolchain(self):
        sdk = json.loads((ROOT / "global.json").read_text(encoding="utf-8"))["sdk"]
        review = json.loads((ROOT / "native/scripts/license-evidence.json").read_text(encoding="utf-8"))["review"]
        self.assertIn(f".NET SDK {sdk['version']} notices", review["toolchain"])
        self.assertEqual(sdk["rollForward"], "disable")
        self.assertFalse(sdk["allowPrerelease"])

    def test_build_files_read_the_version_files(self):
        project = (ROOT / "native/backend/Organizer.Backend.csproj").read_text()
        self.assertIn("../version.txt", project)
        self.assertIn("../linux-version.txt", project)
        self.assertNotRegex(project, r"<Version>\d")
        package = (ROOT / "native/scripts/package-ci.py").read_text()
        self.assertNotRegex(package, r"CFBundle\w*Version='\d")


if __name__ == "__main__":
    unittest.main()

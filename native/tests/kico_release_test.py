"""Exercise the release CLI with a disposable publisher identity and native package metadata."""

import base64
import hashlib
import io
import json
import os
import plistlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = Path("native/distribution/prepare-kico-release.py")


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.script = self.root / SCRIPT
        self.script.parent.mkdir(parents=True)
        shutil.copyfile(ROOT / SCRIPT, self.script)
        self.secret = Ed25519PrivateKey.generate()
        self.key_id = os.urandom(8)
        self.public = self.secret.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
        packet = base64.b64encode(b"Ed" + self.key_id + self.public)
        public = base64.b64encode(b"untrusted comment: test public key\n" + packet + b"\n").decode()
        conf = self.root / "classic/src-tauri/tauri.conf.json"
        conf.parent.mkdir(parents=True)
        conf.write_text(json.dumps({"plugins": {"updater": {"pubkey": public}}}))
        self.linux = self.root / "test.tar.gz"
        with tarfile.open(self.linux, "w:gz") as archive:
            data = b'{"version":"1.2.0","platform":"linux-x64"}'
            item = tarfile.TarInfo("IT-Organizer-Pro/BUILD-INFO.json")
            item.size = len(data)
            archive.addfile(item, io.BytesIO(data))
        self.sig = self.sign(self.linux, "it-organizer-pro 1.2.0 linux x86_64")
        self.options = ["--artifact", "linux", "x86_64", self.linux, self.sig]
        self.destination = self.root / "out/it-organizer-pro/1.2.0"

    def sign(self, package, comment, wrapped=False):
        raw = self.secret.sign(hashlib.blake2b(package.read_bytes()).digest())
        text = b"\n".join(
            [
                b"untrusted comment: test",
                base64.b64encode(b"ED" + self.key_id + raw),
                b"trusted comment: " + comment.encode(),
                base64.b64encode(self.secret.sign(raw + comment.encode())),
                b"",
            ]
        )
        signature = package.with_suffix(".sig")
        signature.write_bytes(base64.b64encode(text) if wrapped else text)
        return signature

    def cli(self, *artifacts):
        return subprocess.run(
            [
                sys.executable,
                self.script,
                "--output",
                self.root / "out",
                "--version",
                "1.2.0",
                "--notes",
                "Updateprüfung",
                *artifacts,
            ],
            text=True,
            capture_output=True,
        )

    def test_signed_archives_form_one_immutable_multi_platform_release(self):
        windows = self.root / "windows-x64.zip"
        with zipfile.ZipFile(windows, "w") as archive:
            archive.writestr("windows-x64/build-status.json", '{"version":"1.2.0","platform":"windows-x64"}')
        sig = self.sign(windows, "it-organizer-pro 1.2.0 windows x86_64", wrapped=True)
        result = self.cli(*self.options, "--artifact", "windows", "x86_64", windows, sig)
        self.assertEqual(result.returncode, 0, result.stderr)
        release = json.loads((self.destination / "release.json").read_bytes())
        self.assertEqual((release["channel"], release["version"]), ("stable", "1.2.0"))
        for item, source in zip(release["artifacts"], [self.linux, windows], strict=True):
            staged = (self.destination / item["filename"]).read_bytes()
            self.assertEqual(staged, source.read_bytes())
            self.assertEqual(item["size"], len(staged))
            self.assertEqual(item["sha256"], hashlib.sha256(staged).hexdigest())
            self.assertEqual(item["url"], "https://download.kico-dev.de/it-organizer-pro/1.2.0/" + item["filename"])
            self.assertEqual(item["kind"], "both")
            self.assertTrue(base64.b64decode(item["signature"]).startswith(b"untrusted comment: "))
        self.assertNotEqual(self.cli(*self.options).returncode, 0)

    def test_bad_content_or_identity_leaves_no_release(self):
        self.sign(self.linux, "it-organizer-pro 1.2.0 macos aarch64")
        self.assertNotEqual(self.cli(*self.options).returncode, 0)
        self.sign(self.linux, "it-organizer-pro 1.2.0 linux x86_64")
        self.assertNotEqual(self.cli(*self.options, *self.options).returncode, 0)
        with self.linux.open("ab") as archive:
            archive.write(b"changed")
        self.assertNotEqual(self.cli(*self.options).returncode, 0)
        self.assertFalse(self.destination.exists())

    def test_mac_minimum_version_is_read_from_the_signed_application(self):
        mac = self.root / "macos-arm64.zip"
        with zipfile.ZipFile(mac, "w") as archive:
            archive.writestr("macos-arm64/build-status.json", '{"version":"1.2.0","platform":"macos-arm64"}')
            archive.writestr(
                "macos-arm64/IT-Organizer Pro.app/Contents/Info.plist",
                plistlib.dumps({"LSMinimumSystemVersion": "15.0"}),
            )
        sig = self.sign(mac, "it-organizer-pro 1.2.0 macos aarch64")
        result = self.cli("--artifact", "macos", "aarch64", mac, sig)
        self.assertEqual(result.returncode, 0, result.stderr)
        release = json.loads((self.destination / "release.json").read_bytes())
        self.assertEqual(release["artifacts"][0]["minimum_os_version"], "15.0")

    def test_existing_native_and_release_public_keys_match(self):
        conf = json.loads((ROOT / "classic/src-tauri/tauri.conf.json").read_text())
        packet = base64.b64decode(conf["plugins"]["updater"]["pubkey"]).splitlines()[1].decode()
        self.assertIn(f'PublicKey = "{packet}"', (ROOT / "native/backend/Updates.cs").read_text())

    def test_signed_build_with_different_embedded_version_is_rejected(self):
        windows = self.root / "windows-x64.zip"
        with zipfile.ZipFile(windows, "w") as archive:
            archive.writestr("windows-x64/build-status.json", '{"version":"1.1.0","platform":"windows-x64"}')
        sig = self.sign(windows, "it-organizer-pro 1.2.0 windows x86_64")
        result = self.cli("--artifact", "windows", "x86_64", windows, sig)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("im gebauten Archiv", result.stderr)
        self.assertFalse(self.destination.exists())


if __name__ == "__main__":
    unittest.main()

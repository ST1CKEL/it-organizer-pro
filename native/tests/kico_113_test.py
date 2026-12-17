"""Test the 14-file update accepted by the released Windows 1.1.2 worker.

Set ITOP_KICO_113_ZIP (with adjacent .zip.minisig) and ITOP_KICO_113_RUNTIME
to also check local release artifacts. ITOP_KICO_112_ORIGINAL and
ITOP_KICO_113_ORIGINAL override the ZIPs in native/output/windows-*/signed.
No downloads.
"""

import hashlib
import json
import os
import re
import runpy
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import Mock, patch

NATIVE = Path(__file__).resolve().parents[1]
script = runpy.run_path(str(NATIVE / 'scripts/build-kico-113.py'))
example_pair = runpy.run_path(str(NATIVE / 'tests/signpath_windows_test.py'))['example_pair']
checks = script['CHECK']
frontend = script['FRONTEND']
extras = checks['RDP_FILES'] - checks['BASE_FILES']
readme = 'windows-x64/LIESMICH.md'
notices = 'windows-x64/licenses/THIRD-PARTY-NOTICES.txt'
# Source hashes from the signed KICO 1.1.3 payload (SHA-256 4c946513ae93f1e4…),
# independently checked against f8ae4e8cf0f6e5fa68d6b1a2926a14c38112cf55.
# A later source archive has neither those frontend sources nor a Git history.
sources_113 = {
    'Cargo.toml': '24951f06475847c0a578166b6ce86619d799acacda4002190a5a2a283159c98f',
    'src/bridge.rs': '5d6f7d3a7988d445a0619b4d5b7b0dacaa3ce9b1d99aeff28f3b1471b1547efc',
    'src/main.rs': '6bf8741414e1a2dff0ff37740a9aa18a5b23788e9493752c61c9a9d2397335d1',
    'src/kico_upgrade.rs': '5c0d711dab3d33f6352e92fb2cac5d730acfc705da24217ef9eb5bfae6134251',
    'src/kico_runtime.rs': '3b4f79daa4ef49124ee467acaf0c4ad0945693cc2139a5c4bed5c59b4adcc471',
    'src/kico_start.rs': '4f93cbf466c8ea29164d2c3a87adb5e71f7fa5a684a66aee366f7cb516effcd5',
    'src/kico_recovery.rs': '07a4bcc86286cb7f2f2a0c3ff8306ab4b4ccd0ec05782debbd622f0ed2fe29be',
}
# Published 1.1.2 hashes in the order of the worker's old-9 through old-13.
programs_112 = {
    'itop-key-export.exe': '17b78c05ed465d2c7a48f4dfa29b2155cf62a265f901401f1cf46c2859084718',
    'itop-legacy-import.exe': 'ef9d5e901f8e1929b57faeaf2ad61304aec611f35afb5bd876112802c1d3882e',
    'itop-team-crypto.exe': 'f1b928b73aee1ea5cd8a1930146cd13c055620865ed3c0a188513072857a32f7',
    'Organizer.Backend.exe': 'ca55a53b4e5ce1c48889047a8089e3fc8da35546d94c19db94b5266b4c89f50f',
    'IT-Organizer-Pro.exe': '051f62e76f3b410c51d58663ba16571265d1a6b34ac2aec781e19a657eb08d03',
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


class Kico113Tests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.output = self.root / 'compact.zip'

    def test_reject_unpinned_inputs_and_incomplete_original(self):
        archive = self.root / 'unreviewed.zip'
        with zipfile.ZipFile(archive, 'x') as source:
            for name in checks['BASE_FILES']:
                source.writestr(name, b'fixture')
        read = script['read_original']
        with self.assertRaisesRegex(ValueError, 'verified GitHub'):
            read(archive)
        with self.assertRaisesRegex(ValueError, 'Microsoft runtime'):
            script['runtime_manifest'](archive)
        with patch.dict(read.__globals__, ORIGINAL=sha(archive.read_bytes())):
            with self.assertRaisesRegex(ValueError, 'full RDP release'):
                read(archive)

    def package(self, omit=None, substitute=False):
        files = {name: f'<{name}>'.encode() for name in checks['RDP_FILES']}
        files[checks['BUILD']] = b'{"embeddedRdp": true}'
        manifest = b'{"dotnet.exe": "test digest"}'
        parts = {name: files[name] for name in extras | {checks['STATUS']}}
        parts.update({name: digest.encode() for name, digest in programs_112.items()})
        parts.update(
            runtime=manifest, version='1.1.3'.encode('utf-16le'), product='IT-Organizer Pro'.encode('utf-16le')
        )
        unsigned, signed = example_pair(b''.join(data for name, data in parts.items() if name != omit))
        if substitute:
            signed[2] ^= 1
        candidate, executable, cert = (self.root / name for name in ('unsigned.exe', 'signed.exe', 'publisher.pem'))
        candidate.write_bytes(unsigned)
        executable.write_bytes(signed)
        package = script['package']
        pin, verify = Mock(), Mock()
        with (
            patch.dict(script['SIGNER'], certificate_pin=pin, verify_signature=verify, timestamp_roots=Mock()),
            patch.dict(package.__globals__, runtime_manifest=Mock(return_value=manifest)),
        ):
            package(files, self.root / 'runtime.zip', candidate, executable, cert, self.output)
        pin.assert_called_once_with(cert, script['CERTIFICATE'])
        verify.assert_called_once()
        self.assertEqual(verify.call_args.args[1:4], (executable, cert, script['CERTIFICATE']))
        return files, manifest

    def test_reject_substituted_frontend_and_missing_resources_before_packaging(self):
        with self.assertRaisesRegex(ValueError, 'differs from'):
            self.package(substitute=True)
        for item in extras | {checks['STATUS'], 'runtime', 'version', 'product'}:
            with self.subTest(missing=item):
                with self.assertRaisesRegex(ValueError, 'Original payload missing|Missing runtime|Unexpected frontend'):
                    self.package(omit=item)
                self.assertFalse(self.output.exists())

    def check_archive(self, path, original, manifest, expected_sources):
        with zipfile.ZipFile(path) as archive:
            self.assertEqual(len(archive.infolist()), 14)
            self.assertEqual(checks['inventory'](archive), checks['BASE_FILES'])
            for name in checks['BASE_FILES'] - {frontend, checks['BUILD'], readme, notices}:
                self.assertEqual(sha(archive.read(name)), sha(original[name]), name)
            self.assertTrue(archive.read(readme).endswith(original[readme]))
            self.assertEqual(
                sha(archive.read(notices)), sha(original[notices] + b'\n\n' + original[checks['RDP_NOTICES']])
            )
            build = checks['read_metadata'](archive, checks['BUILD'])
            self.assertTrue(build['embeddedRdp'])
            self.assertEqual(build['kicoTransitionFrom'], '1.1.2')
            self.assertEqual(build['rdpStorage'], 'frontend-resources')
            self.assertEqual(build['originalZipSha256'], script['ORIGINAL'])
            self.assertEqual(build['installedRdp'], {name: sha(original[name]) for name in extras})
            self.assertEqual(build['frontendSourceSha256'], expected_sources)
            data = archive.read(frontend)
            self.assertEqual(len(extras), 9)
            for name in extras | {checks['STATUS']}:
                self.assertTrue(original[name] in data, name)
            for name, digest in programs_112.items():
                self.assertTrue(digest.encode() in data, f'Missing recovery pin for {name}')
            self.assertTrue(manifest in data, 'Missing Microsoft runtime digests')
            return data

    def test_compact_layout_preserves_payloads_and_existing_output(self):
        self.assertIn('src/kico_recovery.rs', script['CHANGES'])
        source = (NATIVE / 'frontend/src/kico_recovery.rs').read_text(encoding='utf-8')
        pins = re.findall(r'\("([^"]+)",\s*\d+,\s*"([a-f0-9]{64})"\)', source)
        self.assertEqual(pins[9:], [('IT-Organizer-Pro/' + name, digest) for name, digest in programs_112.items()])
        files, manifest = self.package()
        local_sources = {name: sha((NATIVE / 'frontend' / name).read_bytes()) for name in script['CHANGES']}
        self.check_archive(self.output, files, manifest, local_sources)
        before = sha(self.output.read_bytes())
        with self.assertRaises(FileExistsError):
            self.package()
        self.assertEqual(sha(self.output.read_bytes()), before)

    @unittest.skipUnless(os.getenv('ITOP_KICO_113_ZIP'), 'Set ITOP_KICO_113_ZIP and ITOP_KICO_113_RUNTIME')
    def test_local_signed_release(self):
        previous = NATIVE / 'output/windows-1.1.2/signed/IT-Organizer-Pro-1.1.2-windows-x86_64.zip'
        previous = Path(os.getenv('ITOP_KICO_112_ORIGINAL', previous))
        self.assertEqual(sha(previous.read_bytes()), '144726d694bd29e1d5f38aac50e635356db76fc7f4658a63731bd1ed694bd51f')
        with zipfile.ZipFile(previous) as archive:
            for name, digest in programs_112.items():
                self.assertEqual(sha(archive.read(checks['PROGRAMS'] + name)), digest, name)
        compact = Path(os.environ['ITOP_KICO_113_ZIP'])
        runtime = Path(os.environ['ITOP_KICO_113_RUNTIME'])
        default = NATIVE / 'output/windows-1.1.3/signed/IT-Organizer-Pro-1.1.3-windows-x86_64.zip'
        original = Path(os.getenv('ITOP_KICO_113_ORIGINAL', default))
        # Exercise KICO's publisher key, signed identity and platform/version checks.
        prepare = runpy.run_path(str(NATIVE / 'distribution/prepare-kico-release.py'))['prepare']
        inputs = [('windows', 'x86_64', compact, compact.with_suffix('.zip.minisig'))]
        stage = prepare(self.root, '1.1.3', 'Local validation', inputs)
        artifact = json.loads((stage / 'release.json').read_bytes())['artifacts'][0]
        self.assertEqual(artifact['sha256'], sha(compact.read_bytes()))
        files = script['read_original'](original)
        manifest = script['runtime_manifest'](runtime)
        data = self.check_archive(stage / artifact['filename'], files, manifest, sources_113)
        self.assertTrue(hashlib.sha512(runtime.read_bytes()).hexdigest().encode() in data, 'Missing runtime ZIP pin')
        with zipfile.ZipFile(runtime) as archive:
            expected = {item.filename: sha(archive.read(item)) for item in archive.infolist() if not item.is_dir()}
            self.assertEqual(json.loads(manifest), expected)


if __name__ == '__main__':
    unittest.main()

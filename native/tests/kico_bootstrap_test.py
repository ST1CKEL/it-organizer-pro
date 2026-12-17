"""Offline regression checks for the native Windows 1.1.3 bootstrap.

Set ITOP_KICO_BOOTSTRAP_PAYLOAD to the original signed KICO 1.1.4 ZIP
(with adjacent .zip.minisig) to exercise the real release signature.
"""

import hashlib
import io
import json
import os
import runpy
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import Mock, patch

NATIVE = Path(__file__).resolve().parents[1]
SCRIPT = NATIVE / 'scripts/build-kico-bootstrap.py'
bootstrap = runpy.run_path(str(SCRIPT))
checks = bootstrap['CHECK']
frontend = bootstrap['FRONTEND']
example_pair = runpy.run_path(str(NATIVE / 'tests/signpath_windows_test.py'))['example_pair']


def sha(data):
    return hashlib.sha256(data).hexdigest()


class KicoBootstrapTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.files = {name: name.encode() for name in checks['RDP_FILES']}
        self.files[checks['BUILD']] = b'{"embeddedRdp": true, "platform": "windows-x64"}'
        self.guard = b'guard'
        self.dll = b'disabled DLL'
        self.starter, self.manifest = bootstrap['prepare'](self.files, self.guard, self.dll)
        self.frontend = bootstrap['PAYLOAD'].encode() + self.manifest

    def test_exact_manifest_and_legacy_package(self):
        rows = json.loads(self.manifest)
        self.assertEqual(len(rows), 23)
        self.assertEqual(self.manifest, json.dumps(rows, separators=(',', ':')).encode())
        names = sorted(self.files, key=lambda n: (n == frontend, n))
        self.assertEqual([row[0] for row in rows], [name.removeprefix('windows-x64/') for name in names])
        self.assertEqual(rows[-1][0], 'IT-Organizer-Pro/IT-Organizer-Pro.exe')
        package = bootstrap['package']
        output = package(self.starter, self.manifest, self.frontend)
        self.assertEqual(output, package(self.starter, self.manifest, self.frontend))
        with zipfile.ZipFile(io.BytesIO(output)) as archive:
            self.assertEqual(checks['inventory'](archive), checks['RDP_FILES'])
            for name, (_, size, final_hash, start_hash) in zip(names, rows, strict=True):
                blob = archive.read(name)
                self.assertEqual((size, final_hash), (len(self.files[name]), sha(self.files[name])))
                self.assertEqual(start_hash, '' if name == frontend else sha(blob))
                if name == frontend:
                    self.assertEqual(blob, self.frontend)
                elif name in checks['ALL_BINARIES'] and name.endswith('.dll'):
                    self.assertEqual(blob, self.dll)
                elif name in checks['ALL_BINARIES']:
                    self.assertEqual(blob, self.guard)
                elif name == checks['BUILD']:
                    info = json.loads(blob)
                    self.assertEqual(info['payloadSha256'], bootstrap['PAYLOAD'])
                    self.assertEqual(info['kicoTransitionFrom'], '1.1.3')
                    self.assertTrue(info['embeddedRdp'])
                elif name == checks['RDP_REPORT']:
                    report = json.loads(blob)
                    self.assertEqual(report['kind'], 'pending-update')
                    self.assertEqual(report['noticesSha256'], sha(archive.read(checks['RDP_NOTICES'])))
                    self.assertEqual(
                        report['files'],
                        {Path(n).name: {'sha256': sha(archive.read(n))} for n in checks['RDP_BINARIES']},
                    )
                elif name == 'windows-x64/LIESMICH.md':
                    self.assertIn('Automatisches Startpaket für Windows 1.1.3.', blob.decode())
                else:
                    self.assertEqual(blob, self.files[name])

    def test_worker_matches_the_signed_windows_package(self):
        main = (NATIVE / 'bootstrap/main.rs').read_text(encoding='utf-8')
        self.assertIn(f'; {len(self.files)}] =', main)
        self.assertIn(bootstrap['PAYLOAD'], main)
        self.assertIn(str(bootstrap['PAYLOAD_SIZE']), main.replace('_', ''))
        self.assertIn(
            '/1.1.4/payload/IT-Organizer-Pro-1.1.4-windows-x86_64.zip',
            (NATIVE / 'bootstrap/transfer.rs').read_text(encoding='utf-8'),
        )
        runtime = (NATIVE / 'bootstrap/runtime-10.0.16.json').read_bytes()
        self.assertEqual(len(json.loads(runtime)), 193)
        self.assertEqual(sha(runtime), '2e912d1057d26d011bfdfe05a1426658652feaeb887b2178bfb4e8216263aa58')

    def test_require_embedded_manifest_hash_and_size_limit(self):
        package = bootstrap['package']
        for invalid in [self.manifest, bootstrap['PAYLOAD'].encode(), self.frontend[:-1]]:
            with self.assertRaisesRegex(ValueError, 'manifest'):
                package(self.starter, self.manifest, invalid)
        with self.assertRaisesRegex(ValueError, '1 MiB'):
            package(self.starter, self.manifest, self.frontend + os.urandom(1024 * 1024))

    def test_certificate_timestamp_and_same_pe_are_required(self):
        verify = bootstrap['checked_program']
        cert = self.root / 'publisher.pem'
        original = self.root / 'unsigned.exe'
        signed = self.root / 'signed.exe'
        data, signature = example_pair('IT-Organizer Pro|1.1.4'.encode('utf-16le'))
        original.write_bytes(data)
        signed.write_bytes(signature)
        pin, timestamp = Mock(), Mock()
        with patch.dict(bootstrap['SIGNER'], certificate_pin=pin, verify_signature=timestamp, timestamp_roots=Mock()):
            self.assertEqual(verify(original, signed, cert), signature)
            pin.assert_called_once_with(cert, bootstrap['CERTIFICATE'])
            timestamp.assert_called_once()
            self.assertEqual(timestamp.call_args.args[2:4], (cert, bootstrap['CERTIFICATE']))
            timestamp.side_effect = ValueError('bad timestamp')
            with self.assertRaisesRegex(ValueError, 'timestamp'):
                verify(original, signed, cert)
            signature[2] ^= 1
            signed.write_bytes(signature)
            with self.assertRaisesRegex(ValueError, 'differs from'):
                verify(original, signed, cert)

    def test_unverified_payload_is_rejected(self):
        payload = self.root / 'main.zip'
        payload.write_bytes(b'wrong')
        read = bootstrap['read_payload']
        with self.assertRaisesRegex(ValueError, 'payload size'):
            read(payload)
        with payload.open('wb') as stream:
            stream.truncate(bootstrap['PAYLOAD_SIZE'])
        with self.assertRaisesRegex(ValueError, 'payload hash'):
            read(payload)
        payload.with_suffix('.zip.minisig').write_bytes(b'wrong')
        with patch.dict(read.__globals__, PAYLOAD=sha(payload.read_bytes())):
            with self.assertRaisesRegex(ValueError, 'payload signature'):
                read(payload)

    def test_cli_and_no_overwrite(self):
        for command in ('guard', 'guard-dll', 'build', 'package'):
            help_text = subprocess.check_output([sys.executable, SCRIPT, command, '--help'], text=True)
            self.assertIn('output', help_text)
        output = self.root / 'existing.exe'
        output.write_bytes(b'keep')
        result = subprocess.run([sys.executable, SCRIPT, 'guard', output], capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(output.read_bytes(), b'keep')

    @unittest.skipUnless(os.getenv('ITOP_KICO_BOOTSTRAP_PAYLOAD'), 'Set ITOP_KICO_BOOTSTRAP_PAYLOAD')
    def test_real_kico_payload_and_signature(self):
        payload = Path(os.environ['ITOP_KICO_BOOTSTRAP_PAYLOAD'])
        read = bootstrap['read_payload']
        files = read(payload)
        self.assertEqual(set(files), checks['RDP_FILES'])
        status = json.loads(files[checks['STATUS']])
        self.assertEqual((status['version'], status['platform']), ('1.1.4', 'windows-x64'))
        with patch.dict(read.__globals__, PUBLIC_KEY=bootstrap['PUBLIC_KEY'][:-4] + 'AAAA'):
            with self.assertRaisesRegex(ValueError, 'signature'):
                read(payload)


if __name__ == '__main__':
    unittest.main()

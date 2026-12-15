"""Regression tests for the package checks. No system libraries or binaries are executed."""

import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from check_distribution import WINDOWS_DLL_HASHES, audit, digest


class DistributionTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.imports = {}
        mock = patch('check_distribution.dependencies', side_effect=lambda file, _: self.imports[file.name])
        mock.start()
        self.addCleanup(mock.stop)

    def stage(self, name, *imports):
        path = self.root / name
        path.write_bytes(b'\x003.34.2\0')
        self.imports[name] = list(imports)
        return path

    def test_linux_dynamic_dependencies_only(self):
        worker = self.stage('itop-rdp', 'libc.so.6', 'libfreerdp3.so.3', 'libwinpr3.so.3')
        self.assertEqual(audit(worker)['problems'], [])
        self.stage('libwinpr3.so.3')
        self.assertIn('Unexpected library', audit(worker)['problems'][0])

    def test_windows_dependency_closure_and_license_notices(self):
        worker = self.stage('itop-rdp.exe', 'libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('libwinpr3.dll', 'kernel32.dll', 'libwinpthread-1.dll')
        notices = self.root / 'RDP-NOTICES.txt'
        notices.write_text(
            'FreeRDP and WinPR 3.34.2\nApache License\n2. Grant of Copyright License.\n'
            '3. Grant of Patent License.\n4. Redistribution.\n'
            '9. Accepting Warranty or Additional Liability.\nEND OF TERMS AND CONDITIONS\n'
        )
        self.assertIn('Unresolved import', audit(worker)['problems'][0])
        self.stage('libwinpthread-1.dll')
        problems = audit(worker)['problems']
        self.assertIn('Lockless', problems[0])
        self.assertIn('Unreviewed Windows DLL checksum: libwinpr3.dll', problems)
        approved = patch.dict(WINDOWS_DLL_HASHES, {p.name: digest(p) for p in self.root.glob('*.dll')})
        approved.start()
        self.addCleanup(approved.stop)
        with notices.open('a') as f:
            f.write(Path(__file__).with_name('winpthreads-14.0.0-COPYING.txt').read_text())
        self.assertEqual(audit(worker)['problems'], [])
        self.stage('libfreerdp3.dll', 'libwinpr3.dll').write_bytes(b'other version')
        self.assertIn('version from RDP-NOTICES.txt', audit(worker)['problems'][0])
        self.stage('libfreerdp3.dll', 'libwinpr3.dll').write_bytes(b'unreviewed extension\x003.34.2\x00')
        self.assertEqual(audit(worker)['problems'], ['Unreviewed Windows DLL checksum: libfreerdp3.dll'])
        self.stage('libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('liburiparser-1.dll')
        self.assertIn('No import', audit(worker)['problems'][0])

    def test_reject_outdated_openssl_and_unmatched_gcc_source(self):
        worker = self.stage('itop-rdp.exe', 'libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('libfreerdp3.dll', 'libgcc_s_seh-1.dll')
        self.stage('libwinpr3.dll', 'libcrypto-3-x64.dll')
        self.stage('libcrypto-3-x64.dll').write_bytes(b'OpenSSL 3.2.4 11 Feb 2025')
        self.stage('libgcc_s_seh-1.dll')
        source = self.root / 'source.rpm'
        source.write_bytes(b'wrong source')
        report = audit(worker, source)
        self.assertIn('Unverified libgcc DLL/source hash pair', report['problems'])
        self.assertTrue(any('outside upstream support' in item for item in report['problems']))


if __name__ == '__main__':
    unittest.main()

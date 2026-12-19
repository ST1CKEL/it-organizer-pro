"""Regression tests for the package checks. No system libraries or binaries are executed."""

import datetime
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from check_distribution import OPENSSL_SUPPORT_END, OPENSSL_VERSION, WINDOWS_DLL_HASHES, audit, audit_macos, digest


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

    def test_portable_mac_requires_target_arch_system_imports_and_notices(self):
        worker = self.root / 'Contents/MacOS/itop-rdp'
        worker.parent.mkdir(parents=True)
        worker.write_bytes(b'FreeRDP/3.34.2\0OpenSSL 3.5.10 release')
        worker.chmod(0o644)
        with self.assertRaisesRegex(ValueError, 'executable'):
            audit_macos(worker, 'macos-arm64')
        worker.chmod(0o755)
        notices = self.root / 'Contents/Resources/licenses/RDP-NOTICES.txt'
        notices.parent.mkdir(parents=True)
        notices.write_text('reviewed test notices')
        libraries = 'itop-rdp:\n\t/usr/lib/libSystem.B.dylib (compatibility version 1.0.0, current version 1.0.0)\n'
        self.enterContext(patch('check_distribution.MACOS_NOTICES_HASH', digest(notices)))

        def verify(arch='arm64', imports=libraries, platform='macos-arm64'):
            with patch('subprocess.check_output', side_effect=[arch + '\n', imports]):
                return audit_macos(worker, platform)['problems']

        self.assertFalse(verify())
        self.assertFalse(verify(arch='x86_64', platform='macos-x64'))
        self.assertTrue(verify(arch='x86_64'))
        self.assertTrue(verify(imports=libraries + '\t/opt/homebrew/lib/libssl.dylib\n'))
        self.assertTrue(verify(imports=libraries + '\t@rpath/libfreerdp3.dylib\n'))
        with patch('check_distribution.GATEWAY_PATCH_HASH', '0' * 64):
            self.assertIn('patch', verify()[0])
        notices.unlink()
        self.assertIn('notices', verify()[0])
        worker.write_bytes(b'FreeRDP/3.34.2')
        self.assertIn('version', verify()[-1])

    def test_linux_stable_requires_patch_notices_and_no_dynamic_freerdp(self):
        worker = self.stage('itop-rdp', 'libc.so.6', 'libm.so.6', 'libssl.so.3', 'libcrypto.so.3', 'libz.so.1')
        worker.write_bytes(b'FreeRDP/3.34.2')
        self.assertIn('notices', audit(worker, linux_stable=True)['problems'][0])
        notices = self.root / 'RDP-NOTICES.txt'
        notices.write_text('reviewed test notices')
        with patch('check_distribution.LINUX_NOTICES_HASH', digest(notices)):
            self.assertFalse(audit(worker, linux_stable=True)['problems'])
            with patch('check_distribution.GATEWAY_PATCH_HASH', '0' * 64):
                self.assertIn('patch', audit(worker, linux_stable=True)['problems'][0])
            self.imports[worker.name].append('libfreerdp3.so.3')
            self.assertTrue(audit(worker, linux_stable=True)['problems'])

    def test_windows_dependency_closure_and_license_notices(self):
        worker = self.stage('itop-rdp.exe', 'libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('libwinpr3.dll', 'kernel32.dll', 'libwinpthread-1.dll', 'libssl-3-x64.dll')
        self.stage('libssl-3-x64.dll', 'libcrypto-3-x64.dll')
        self.stage('libcrypto-3-x64.dll').write_bytes(f'OpenSSL {OPENSSL_VERSION} release'.encode())
        notices = self.root / 'RDP-NOTICES.txt'
        notices.write_text(
            f'OpenSSL {OPENSSL_VERSION}\nFreeRDP and WinPR 3.34.2\nApache License\n2. Grant of Copyright License.\n'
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
        self.enterContext(patch('check_distribution.WINDOWS_WORKER_HASH', digest(worker)))
        self.enterContext(patch('check_distribution.WINDOWS_NOTICES_HASH', digest(notices)))
        self.assertEqual(audit(worker)['problems'], [])
        self.stage('libfreerdp3.dll', 'libwinpr3.dll').write_bytes(b'other version')
        self.assertIn('version from RDP-NOTICES.txt', audit(worker)['problems'][0])
        self.stage('libfreerdp3.dll', 'libwinpr3.dll').write_bytes(b'unreviewed extension\x003.34.2\x00')
        self.assertEqual(audit(worker)['problems'], ['Unreviewed Windows DLL checksum: libfreerdp3.dll'])
        self.stage('libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('liburiparser-1.dll')
        self.assertIn('Unexpected library', audit(worker)['problems'][0])

    def test_require_matched_openssl_libraries_and_reviewed_files(self):
        worker = self.stage('itop-rdp.exe', 'libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('libfreerdp3.dll', 'libcrypto-3-x64.dll', 'libssl-3-x64.dll')
        self.stage('libwinpr3.dll')
        self.stage('libssl-3-x64.dll', 'kernel32.dll')
        self.stage('libcrypto-3-x64.dll').write_bytes(f'OpenSSL {OPENSSL_VERSION} release'.encode())
        problems = audit(worker)['problems']
        self.assertIn('Expected libssl-3-x64.dll linked to libcrypto-3-x64.dll', problems)
        self.assertIn('Unreviewed Windows DLL checksum: libssl-3-x64.dll', problems)
        self.assertIn('Unreviewed Windows RDP worker checksum', problems)
        self.assertIn('Unreviewed RDP-NOTICES.txt checksum', problems)
        (self.root / 'libcrypto-3-x64.dll').unlink()
        self.assertIn('Missing libcrypto-3-x64.dll', audit(worker)['problems'])

    def test_block_release_at_openssl_support_deadline(self):
        worker = self.stage('itop-rdp.exe', 'libfreerdp3.dll', 'libwinpr3.dll')
        self.stage('libcrypto-3-x64.dll').write_bytes(f'OpenSSL {OPENSSL_VERSION} release'.encode())
        deadline = datetime.datetime.combine(OPENSSL_SUPPORT_END, datetime.time.min, datetime.UTC)
        with patch('check_distribution.datetime.datetime') as clock:
            clock.now.return_value = deadline
            self.assertTrue(any('support deadline' in item for item in audit(worker)['problems']))
            clock.now.return_value = deadline - datetime.timedelta(seconds=1)
            self.assertFalse(any('support deadline' in item for item in audit(worker)['problems']))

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

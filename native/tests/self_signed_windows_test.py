"""Check publisher pinning, required timestamps and atomic Windows release packaging."""

import argparse
import datetime
import hashlib
import io
import json
import runpy
import ssl
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
signer = runpy.run_path(str(HERE.parent / 'scripts/sign-windows-release.py'))
checks = signer['checks']
example_pair = runpy.run_path(str(HERE / 'signpath_windows_test.py'))['example_pair']


class SelfSignedReleaseTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.payloads = {}
        self.args = argparse.Namespace(
            unsigned=root / 'unsigned.zip',
            output=root / 'finished.zip',
            certificate=root / 'public.pem',
            fingerprint=hashlib.sha256(b'fixture').hexdigest(),
            tsa_ca_file=root / 'tsa-roots.pem',
            timestamp_url='https://tsa.example.test/',
            pkcs12=root / 'private.p12',
            pass_file=root / 'password',
            osslsigncode='osslsigncode',
        )
        self.args.certificate.write_text(ssl.DER_cert_to_PEM_cert(b'fixture'))
        self.args.tsa_ca_file.touch()
        self.fixture()

    def fixture(self, rdp=False, omit=None, changes=None):
        names = checks['RDP_FILES'] if rdp else checks['BASE_FILES']
        data = dict.fromkeys(names, b'License fixture')
        data[checks['STATUS']] = json.dumps(
            dict(version='1.1.3', platform='windows-x64', publisherSignature='unsigned')
        )
        data[checks['BUILD']] = json.dumps(
            dict(platform='windows-x64', completionScope='stable-release-candidate', embeddedRdp=rdp)
        )
        for name in sorted(names & checks['ALL_BINARIES']):
            original, signed = example_pair(name.encode())
            data[name] = bytes(original)
            self.payloads[Path(name).name] = (bytes(original), bytes(signed))
        if rdp:
            data[checks['RDP_NOTICES']] = b'FreeRDP and WinPR 3.34.2 (fixture)'
            pins = {Path(n).name: hashlib.sha256(data[n]).hexdigest() for n in checks['RDP_BINARIES']}
            self.manifest = dict(
                platform='windows-x64',
                openssl='3.5.10',
                freerdp='3.34.2',
                problems=[],
                files={k: dict(sha256=v, imports=[]) for k, v in pins.items()},
                noticesSha256=hashlib.sha256(data[checks['RDP_NOTICES']]).hexdigest(),
            )
            data[checks['RDP_REPORT']] = json.dumps(self.manifest)
            self.policy = dict(
                OPENSSL_VERSION='3.5.10',
                OPENSSL_SUPPORT_END=datetime.date(2030, 4, 8),
                WINDOWS_NOTICES_HASH=self.manifest['noticesSha256'],
                WINDOWS_WORKER_HASH=pins.pop('itop-rdp.exe'),
                WINDOWS_DLL_HASHES=pins,
            )
        if omit:
            del data[omit]
        data.update(changes or {})
        with zipfile.ZipFile(self.args.unsigned, 'w') as archive:
            for name in sorted(data, reverse=True):
                archive.writestr(name, data[name])
            archive.comment = b'archive fixture'

    def signing_command(self, command, **options):
        if command[1] == 'sign':
            self.assertEqual(command[command.index('-ts') + 1], self.args.timestamp_url)
            self.assertEqual(command[command.index('-readpass') + 1], self.args.pass_file)
            output = command[command.index('-out') + 1]
            original, signed = self.payloads[output.name]
            self.assertEqual(command[command.index('-in') + 1].read_bytes(), original)
            output.write_bytes(signed)
            return subprocess.CompletedProcess(command, 0)
        self.assertEqual(command[1], 'verify')
        self.assertEqual(command[command.index('-CAfile') + 1], self.args.certificate)
        self.assertEqual(command[command.index('-TSA-CAfile') + 1], self.args.tsa_ca_file)
        self.assertEqual(command[command.index('-require-leaf-hash') + 1], 'sha256:' + self.args.fingerprint)
        return subprocess.CompletedProcess(command, 0, stdout=self.report)

    def test_exact_package_and_no_overwrite(self):
        self.report = 'Timestamp Server Signature verification: ok\nSignature verification: ok\n'
        with patch.object(subprocess, 'run', side_effect=self.signing_command) as commands:
            signer['sign_release'](self.args)
            self.assertEqual(commands.call_count, 10)
            with self.assertRaises(FileExistsError):
                signer['sign_release'](self.args)
        with zipfile.ZipFile(self.args.output) as result, zipfile.ZipFile(self.args.unsigned) as original:
            self.assertEqual(result.namelist(), original.namelist())
            self.assertEqual(result.comment, original.comment)
            for name in signer['checks']['EXECUTABLES']:
                self.assertEqual(result.read(name), self.payloads[Path(name).name][1])
            self.assertEqual(result.read('windows-x64/LICENSE'), original.read('windows-x64/LICENSE'))
            status = json.loads(result.read(signer['checks']['STATUS']))
            self.assertEqual(status['publisherCertificateSha256'], self.args.fingerprint)
            self.assertIn('self-signed', status['publisherSignature'])

    def check_signed_rdp(self):
        with zipfile.ZipFile(self.args.output) as result:
            self.assertEqual(len(result.namelist()), 23)
            self.assertEqual(set(result.namelist()), checks['RDP_FILES'])
            manifest = json.loads(result.read(checks['RDP_REPORT']))
            self.assertEqual(manifest['noticesSha256'], self.manifest['noticesSha256'])
            for path in checks['ALL_BINARIES']:
                name = Path(path).name
                original, signed = self.payloads[name]
                self.assertEqual(result.read(path), signed)
                if path in checks['RDP_BINARIES']:
                    entry = manifest['files'][name]
                    self.assertEqual(entry['sha256'], hashlib.sha256(signed).hexdigest())
                    self.assertEqual(entry['unsignedSha256'], hashlib.sha256(original).hexdigest())

    def test_self_signed_rdp_includes_dlls_and_updated_manifest(self):
        self.fixture(rdp=True)
        self.report = 'Timestamp Server Signature verification: ok'
        with (
            patch.object(runpy, 'run_path', return_value=self.policy),
            patch.object(subprocess, 'run', side_effect=self.signing_command) as commands,
        ):
            signer['sign_release'](self.args)
        self.assertEqual(commands.call_count, 24)
        self.check_signed_rdp()

    def test_signpath_rdp_verifies_twelve_binaries_and_updates_manifest(self):
        self.fixture(rdp=True)
        returned = self.args.unsigned.with_name('returned.zip')
        with zipfile.ZipFile(self.args.unsigned) as original, zipfile.ZipFile(returned, 'w') as signed:
            for name in original.namelist():
                payload = self.payloads.get(Path(name).name)
                signed.writestr(name, payload[1] if payload else original.read(name))

        def verify(command, **options):
            self.assertTrue(options['check'])
            self.assertEqual(command[0], 'pwsh')
            self.assertEqual({p.name for p in Path(command[-1]).iterdir()}, set(self.payloads))
            self.assertEqual(len(self.payloads), 12)

        with (
            patch.object(runpy, 'run_path', return_value=self.policy),
            patch.object(subprocess, 'run', side_effect=verify) as commands,
        ):
            checks['finalize'](self.args.unsigned, returned, self.args.output)
        commands.assert_called_once()
        self.check_signed_rdp()

    def test_incomplete_or_unreviewed_rdp_stops_before_signing(self):
        self.fixture(rdp=True)
        incorrect = self.manifest
        incorrect['files']['itop-rdp.exe']['sha256'] = '0' * 64
        for omit, changes in (
            (checks['RDP_NOTICES'], {}),
            (checks['RDP_REPORT'], {}),
            (checks['PROGRAMS'] + 'libssl-3-x64.dll', {}),
            (None, {'windows-x64/more.txt': b'extra'}),
            (None, {checks['PROGRAMS'] + 'libwinpr3.dll': b'changed DLL'}),
            (None, {checks['PROGRAMS'] + 'itop-rdp.exe': b'changed worker'}),
            (None, {checks['RDP_NOTICES']: b'changed notices'}),
            (None, {checks['RDP_REPORT']: json.dumps(incorrect)}),
            (None, {checks['RDP_REPORT']: json.dumps(dict(incorrect, files=[]))}),
            (None, {checks['RDP_REPORT']: json.dumps(dict(incorrect, problems=['broken']))}),
            (None, {checks['RDP_REPORT']: b'{"files":{},"files":{}}'}),
            (None, {checks['BUILD']: b' ' * 65537}),
            (None, {checks['BUILD']: b'{"platform":"windows-x64","completionScope":"development-preview"}'}),
        ):
            self.fixture(rdp=True, omit=omit, changes=changes)
            with (
                self.subTest(omit=omit, changes=list(changes)),
                patch.object(runpy, 'run_path', return_value=self.policy),
                patch.object(subprocess, 'run') as command,
            ):
                with self.assertRaises(ValueError):
                    signer['sign_release'](self.args)
                command.assert_not_called()
                self.assertFalse(self.args.output.exists())

    def test_absent_or_invalid_timestamp_leaves_no_package(self):
        for self.report in ('Signature verification: ok', 'Timestamp Server Signature verification: failed'):
            with self.subTest(report=self.report), patch.object(subprocess, 'run', side_effect=self.signing_command):
                with self.assertRaisesRegex(ValueError, 'timestamp verification failed'):
                    signer['sign_release'](self.args)
                self.assertFalse(self.args.output.exists())

    def test_wrong_public_certificate_stops_before_signing(self):
        self.args.fingerprint = '0' * 64
        with patch.object(subprocess, 'run') as command:
            with self.assertRaisesRegex(ValueError, 'fingerprint'):
                signer['sign_release'](self.args)
            command.assert_not_called()
        self.assertFalse(self.args.output.exists())

    def test_password_on_stdin_is_forwarded_to_all_five_sign_commands_only(self):
        self.args.pass_file = Path('-')
        self.report = 'Timestamp Server Signature verification: ok'
        password = b'fixture password\n'
        source = argparse.Namespace(buffer=io.BytesIO(password))
        with (
            patch.object(sys, 'stdin', source),
            patch.object(subprocess, 'run', side_effect=self.signing_command) as commands,
        ):
            signer['sign_release'](self.args)
        for call in commands.call_args_list:
            if call.args[0][1] == 'sign':
                self.assertEqual(call.kwargs['input'], password)
                self.assertNotIn(password.decode().strip(), call.args[0])
            else:
                self.assertNotIn('input', call.kwargs)

    def test_invalid_stdin_password_stops_before_signing(self):
        self.args.pass_file = Path('-')
        for password in (b'', b'\r\n', b'x' * 4096, b'x\x00y'):
            source = argparse.Namespace(buffer=io.BytesIO(password))
            with (
                self.subTest(length=len(password)),
                patch.object(sys, 'stdin', source),
                patch.object(subprocess, 'run') as command,
            ):
                with self.assertRaisesRegex(ValueError, 'password'):
                    signer['sign_release'](self.args)
                command.assert_not_called()
                self.assertFalse(self.args.output.exists())


if __name__ == '__main__':
    unittest.main()

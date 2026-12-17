"""Exercise the platform-specific publish file lists and macOS signing order."""

import contextlib
import io
import json
import pathlib
import plistlib
import runpy
import subprocess
import sys
import tempfile
import unittest
import zipfile
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parents[2]
PACKAGE = ROOT / 'native/scripts/package-ci.py'
SYMBOLS = {'Organizer.Backend.pdb', 'Organizer.Team.Client.pdb', 'Organizer.Team.Protocol.pdb'}
HELPERS = {
    'Organizer.Backend',
    'itop-legacy-import',
    'itop-key-export',
    'itop-team-crypto',
    'itop-session-watch',
    'itop-device-key',
}


def package_arguments(fixture, platform):
    return [
        str(PACKAGE),
        platform,
        '--output-root',
        str(fixture / 'packages'),
        '--publish-dir',
        str(fixture / 'publish'),
        '--rust-root',
        str(fixture),
        '--code-commit',
        'packaging-regression',
    ]


def rust_fixture(fixture, windows=False):
    output = 'x86_64-pc-windows-msvc/release' if windows else 'release'
    for project, names in (
        ('frontend', ('it-organizer-native',)),
        ('migration', ('itop-legacy-import', 'itop-key-export', 'itop-team-crypto')),
    ):
        directory = fixture / 'native' / project / 'target' / output
        directory.mkdir(parents=True)
        for name in names:
            (directory / (name + ('.exe' if windows else ''))).write_bytes(b'fixture')


class PublishFilesTests(unittest.TestCase):
    def test_rejects_unknown_extra_files_before_assembling_package(self):
        windows = {'Organizer.Backend.exe'}
        mac = {'Organizer.Backend', 'itop-session-watch', 'itop-device-key'}
        rdp = windows | {'itop-rdp.exe', 'RDP-NOTICES.txt', 'libfreerdp3.dll', 'libwinpr3.dll'}
        for platform, files, extra in [
            ('linux-x64', {'Organizer.Backend'}, 'private.png'),
            ('linux-x64', {'Organizer.Backend'}, '.env'),
            ('linux-x64', {'Organizer.Backend'}, 'itop-team-crypto'),
            ('linux-x64', {'Organizer.Backend'}, 'private.pdb'),
            ('linux-x64', {'Organizer.Backend', 'itop-rdp'}, 'libfreerdp3.so.3'),
            ('linux-x64', {'Organizer.Backend'}, 'itop-device-key'),
            ('macos-arm64', mac, 'runtime.json'),
            ('macos-x64', mac, 'libunknown.dylib'),
            ('windows-x64', windows, 'libwinpr3.dll'),
            ('windows-x64', windows, 'RDP-NOTICES.txt'),
            ('windows-x64', windows, 'helper.exe'),
            ('windows-x64', rdp, 'other.dll'),
            ('windows-x64', rdp, 'liburiparser-1.dll'),
            ('windows-x64', rdp, 'zlib1.dll'),
            ('windows-x64', rdp, 'recording.gif'),
        ]:
            with self.subTest(platform=platform, extra=extra):
                self.reject(platform, files | {extra}, 'Unexpected publish files')

    def test_missing_helpers_and_stable_rdp_are_rejected(self):
        self.reject('linux-x64', set(), 'Organizer.Backend')
        self.reject('windows-x64', {'Organizer.Backend.exe', 'itop-rdp.exe'}, 'RDP-NOTICES.txt')
        self.reject('macos-arm64', {'Organizer.Backend', 'itop-session-watch'}, 'itop-device-key')
        self.reject('macos-x64', {'Organizer.Backend', 'itop-device-key'}, 'itop-session-watch')
        self.reject('linux-x64', {'Organizer.Backend', 'itop-rdp'}, 'stable updater', stable=True)
        self.reject('windows-x64', {'Organizer.Backend.exe', 'itop-rdp.exe'}, 'libssl-3-x64.dll', stable=True)

    def test_rejects_directories_and_symlinks_even_under_expected_names(self):
        self.reject('linux-x64', set(), 'regular file', special='directory')
        self.reject('linux-x64', set(), 'regular file', special='symlink')

    def reject(self, platform, files, message, stable=False, special=None):
        with tempfile.TemporaryDirectory() as temp:
            fixture = pathlib.Path(temp)
            publish = fixture / 'publish'
            publish.mkdir()
            for name in files:
                (publish / name).write_bytes(b'fixture')
            if special == 'directory':
                (publish / 'Organizer.Backend').mkdir()
            elif special == 'symlink':
                other = fixture / 'outside'
                other.write_text('must stay outside')
                try:
                    (publish / 'Organizer.Backend').symlink_to(other)
                except OSError as error:
                    self.skipTest(f'Symlink unavailable: {error}')
            argv = package_arguments(fixture, platform)
            if stable:
                argv.append('--stable-candidate')
            errors = io.StringIO()
            with (
                patch.object(sys, 'argv', argv),
                contextlib.redirect_stderr(errors),
                patch.object(subprocess, 'run') as command,
                self.assertRaises(SystemExit) as failure,
            ):
                runpy.run_path(argv[0], run_name='__main__')
            self.assertEqual(failure.exception.code, 2)
            self.assertIn(message, errors.getvalue())
            command.assert_not_called()
            self.assertFalse((fixture / 'packages').exists())

    def test_only_backend_and_checked_rdp_files_are_taken_from_publish(self):
        for platform in ('linux-x64', 'windows-x64'):
            for rdp, stable in ((False, False), (False, True), (True, False), (True, True)):
                if platform != 'windows-x64' and stable and rdp:
                    continue
                with self.subTest(platform=platform, rdp=rdp, stable=stable), tempfile.TemporaryDirectory() as temp:
                    fixture = pathlib.Path(temp)
                    publish = fixture / 'publish'
                    publish.mkdir()
                    windows = platform == 'windows-x64'
                    suffix = '.exe' if windows else ''
                    files = {'Organizer.Backend' + suffix}
                    if rdp:
                        files.add('itop-rdp' + suffix)
                        if windows:
                            files.add('RDP-NOTICES.txt')
                            files.update(
                                runpy.run_path(str(ROOT / 'native/rdp/check_distribution.py'))['WINDOWS_RUNTIME']
                                - {'libgcc_s_seh-1.dll'}
                            )
                    for name in files | SYMBOLS:
                        (publish / name).write_bytes(b'fixture')
                    rust_fixture(fixture, windows)
                    argv = package_arguments(fixture, platform)
                    if stable:
                        argv.append('--stable-candidate')
                    with (
                        patch.object(sys, 'argv', argv),
                        patch.object(subprocess, 'run', side_effect=self.run_check) as run,
                    ):
                        runpy.run_path(argv[0], run_name='__main__')
                    checks = [pathlib.Path(call.args[0][1]).name for call in run.call_args_list]
                    self.assertEqual(checks.count('check_distribution.py'), int(rdp))
                    self.assertEqual(checks.count('check-windows-runtime.py'), int(windows))
                    self.assertEqual(checks.count('check-windows-bundle.py'), int(windows))
                    with zipfile.ZipFile(fixture / 'packages' / (platform + '.zip')) as archive:
                        prefix = platform + '/IT-Organizer-Pro/'
                        contents = {path.removeprefix(prefix) for path in archive.namelist() if path.startswith(prefix)}
                        expected = files | {
                            name + suffix
                            for name in (
                                'IT-Organizer-Pro',
                                'itop-legacy-import',
                                'itop-key-export',
                                'itop-team-crypto',
                            )
                        }
                        if not windows:
                            expected.update({'icon.png', 'install-launcher.sh'})
                        self.assertEqual(contents, expected)
                        if windows and stable:
                            readme = archive.read(f'{platform}/LIESMICH.md').decode('utf-8')
                            version = (ROOT / 'native/version.txt').read_text().strip()
                            self.assertIn(f'/blob/v{version}/native/rdp/README.md#zertifikate-und-rd-gateway)', readme)
                            self.assertNotRegex(readme, r'\]\((?:rdp/|VALIDATION\.md|MANUAL-ACCEPTANCE\.md)')
                            # WindowsUpdatePackage.Stage rejects extra, missing and duplicate entries.
                            documents = (
                                'LICENSE',
                                'LIESMICH.md',
                                'licenses/LICENSE',
                                'licenses/NotoEmoji-OFL.txt',
                                'licenses/SourceCodePro-LICENSE.md',
                                'licenses/THIRD-PARTY-NOTICES.txt',
                                'licenses/UnicodeFallback-OFL.txt',
                                'BUILD-INFO.json',
                                'build-status.json',
                            )
                            if rdp:
                                documents += ('RDP-BUILD.json',)
                            self.assertCountEqual(
                                archive.namelist(),
                                [prefix + name for name in expected] + [platform + '/' + name for name in documents],
                            )
                        else:
                            for guide in ('MANUAL-ACCEPTANCE.md', 'VALIDATION.md', 'TESTLAB.md'):
                                self.assertIn(f'{platform}/{guide}', archive.namelist())

    def run_check(self, command, **kwargs):
        if pathlib.Path(command[1]).name == 'collect-licenses.py':
            pathlib.Path(command[2]).write_text('Fixture license notices\n')
        return subprocess.CompletedProcess(command, 0, stdout='{}')


class MacSigningTests(unittest.TestCase):
    def test_nested_code_is_signed_before_bundle_in_either_directory_order(self):
        for platform in ('macos-x64', 'macos-arm64'):
            for reverse in (False, True):
                with self.subTest(platform=platform, reverse=reverse), tempfile.TemporaryDirectory() as temp:
                    self.check_package(pathlib.Path(temp), platform, reverse)

    def check_package(self, fixture, platform, reverse):
        publish = fixture / 'publish'
        publish.mkdir()
        stable = platform == 'macos-arm64'
        rdp = set() if stable else {'itop-rdp'}
        expected = HELPERS | rdp
        for name in {'Organizer.Backend', 'itop-session-watch', 'itop-device-key'} | SYMBOLS | rdp:
            (publish / name).write_bytes(b'fixture')
        rust_fixture(fixture)

        app = fixture / 'packages' / platform / 'IT-Organizer Pro.app'
        binaries = app / 'Contents/MacOS'
        signed = set()
        bundle_signed = False
        verified = False
        original_iterdir = pathlib.Path.iterdir

        def reordered_iterdir(directory):
            entries = original_iterdir(directory)
            if directory == binaries:
                return iter(sorted(entries, reverse=reverse))
            return entries

        def run(command, **kwargs):
            nonlocal bundle_signed, verified
            if command[0] != 'codesign':
                self.assertEqual(pathlib.Path(command[1]).name, 'collect-licenses.py')
                pathlib.Path(command[2]).write_text('Fixture license notices\n')
                return subprocess.CompletedProcess(command, 0)

            target = pathlib.Path(command[-1])
            if '--verify' in command:
                self.assertTrue(bundle_signed)
                self.assertEqual(target, app)
                self.assertIn('--deep', command)
                self.assertIn('--strict', command)
                verified = True
            elif target == app or target.name == 'IT-Organizer-Pro':
                resources = app / 'Contents/Resources'
                self.assertEqual((resources / 'LICENSE').read_bytes(), (ROOT / 'LICENSE').read_bytes())
                self.assertEqual(
                    (resources / 'licenses/THIRD-PARTY-NOTICES.txt').read_text(), 'Fixture license notices\n'
                )
                # Signing the main executable also seals its enclosing bundle.
                self.assertEqual(signed, expected, 'Unsigned nested code at bundle signing')
                self.assertEqual(target, app, 'Sign the complete bundle rather than its main executable')
                self.assertNotIn('--deep', command)
                self.assertFalse(bundle_signed)
                bundle_signed = True
            else:
                self.assertFalse(bundle_signed, 'Nested code changed after bundle signing')
                self.assertEqual(target.parent, binaries)
                self.assertIn(target.name, expected)
                self.assertNotIn(target.name, signed)
                signed.add(target.name)
            self.assertTrue(kwargs['check'])
            return subprocess.CompletedProcess(command, 0)

        argv = package_arguments(fixture, platform)
        if stable:
            argv.append('--stable-candidate')
        with (
            patch.object(sys, 'argv', argv),
            patch.object(pathlib.Path, 'iterdir', reordered_iterdir),
            patch.object(subprocess, 'run', side_effect=run),
        ):
            runpy.run_path(argv[0], run_name='__main__')
        self.assertTrue(verified, 'Package signature was not verified')
        self.assertEqual({path.name for path in binaries.iterdir()}, expected | {'IT-Organizer-Pro'})
        self.assertEqual(plistlib.loads((app / 'Contents/Info.plist').read_bytes())['LSMinimumSystemVersion'], '15.0')
        self.assertTrue((app.parent.with_suffix('.zip')).is_file())
        build_info = json.loads((app.parent / 'BUILD-INFO.json').read_text())
        self.assertEqual(build_info['completionScope'], 'stable-release-candidate' if stable else 'development-preview')
        for guide in ('PASSWORTMANAGER.md', 'TEAM-MCP.md', 'rdp/README.md', 'rdp/IMPORT.md', 'team/README.md'):
            self.assertEqual((app.parent / guide).is_file(), not stable)


if __name__ == '__main__':
    unittest.main()

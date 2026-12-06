"""Check macOS packaging order without requiring codesign on the test host."""
import json
import pathlib
import plistlib
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


ROOT = pathlib.Path(__file__).resolve().parents[2]
HELPERS = {'Organizer.Backend', 'itop-legacy-import', 'itop-key-export', 'itop-team-crypto', 'itop-session-watch'}
LIBRARIES = {'libfirst.dylib', 'libsecond.dylib'}


class MacSigningTests(unittest.TestCase):
    def test_nested_code_is_signed_before_bundle_in_either_directory_order(self):
        for platform in ('macos-x64', 'macos-arm64'):
            for reverse in (False, True):
                with self.subTest(platform=platform, reverse=reverse), tempfile.TemporaryDirectory() as temp:
                    self.check_package(pathlib.Path(temp), platform, reverse)

    def check_package(self, fixture, platform, reverse):
        publish = fixture / 'publish'
        publish.mkdir()
        for name in ('Organizer.Backend', 'itop-session-watch', *sorted(LIBRARIES), 'runtime.json'):
            (publish / name).write_bytes(b'fixture')
        for project, names in (
            ('frontend', ('it-organizer-native',)),
            ('migration', ('itop-legacy-import', 'itop-key-export', 'itop-team-crypto')),
        ):
            directory = fixture / 'native' / project / 'target/release'
            directory.mkdir(parents=True)
            for name in names:
                (directory / name).write_bytes(b'fixture')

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
                self.assertEqual((resources / 'licenses/THIRD-PARTY-NOTICES.txt').read_text(), 'Fixture license notices\n')
                # Signing the main executable also seals its enclosing bundle.
                self.assertEqual(signed, HELPERS | LIBRARIES, 'Unsigned nested code at bundle signing')
                self.assertEqual(target, app, 'Sign the complete bundle rather than its main executable')
                self.assertNotIn('--deep', command)
                self.assertFalse(bundle_signed)
                bundle_signed = True
            else:
                self.assertFalse(bundle_signed, 'Nested code changed after bundle signing')
                self.assertEqual(target.parent, binaries)
                self.assertIn(target.name, HELPERS | LIBRARIES)
                self.assertNotIn(target.name, signed)
                signed.add(target.name)
            self.assertTrue(kwargs['check'])
            return subprocess.CompletedProcess(command, 0)

        argv = [str(ROOT / 'native/scripts/package-ci.py'), platform,
                '--output-root', str(fixture / 'packages'), '--publish-dir', str(publish),
                '--rust-root', str(fixture), '--code-commit', 'packaging-regression']
        stable = platform == 'macos-arm64'
        if stable:
            argv.append('--stable-candidate')
        with patch.object(sys, 'argv', argv), patch.object(pathlib.Path, 'iterdir', reordered_iterdir), \
                patch.object(subprocess, 'run', side_effect=run):
            runpy.run_path(argv[0], run_name='__main__')
        self.assertTrue(verified, 'Package signature was not verified')
        self.assertEqual(plistlib.loads((app / 'Contents/Info.plist').read_bytes())['LSMinimumSystemVersion'], '15.0')
        self.assertTrue((app.parent.with_suffix('.zip')).is_file())
        build_info = json.loads((app.parent / 'BUILD-INFO.json').read_text())
        self.assertEqual(build_info['completionScope'], 'stable-release-candidate' if stable else 'development-preview')


if __name__ == '__main__':
    unittest.main()

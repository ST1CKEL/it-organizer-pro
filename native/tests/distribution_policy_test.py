"""Regression tests for the offline build gates. Never change the working tree."""

import hashlib
import json
import os
import runpy
import shutil
import tempfile
import unittest
import zipfile
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import Mock, patch
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[2]
artwork = runpy.run_path(str(ROOT / 'scripts/check-artwork.py'))
licenses = runpy.run_path(str(ROOT / 'native/scripts/collect-licenses.py'))


class DistributionTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()

    def test_scopes_and_unreviewed_assets(self):
        for folder in artwork['FOLDERS']:
            shutil.copytree(ROOT / folder, self.root / folder)
        for file in ('LICENSE', 'classic/icons.js', 'scripts/artwork-evidence.json', 'pages/LICENSE.txt'):
            path = self.root / file
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / file, path)
        verify = artwork['verify']
        all_scopes = set(artwork['FOLDERS'].values())
        self.assertGreater(verify(self.root, all_scopes), 0)
        for name in ('assets/font.ttf', 'classic/src-tauri/icons/a.ico', 'pages/assets/extra.dll'):
            path = self.root / name
            path.write_bytes(b'unknown')
            with self.assertRaisesRegex(ValueError, 'unbelegte'):
                verify(self.root, all_scopes)
            path.unlink()
        for name in ('assets/stickelbroeck-mark.png', 'assets/fonts/LICENSE', 'LICENSE'):
            path = self.root / name
            path.write_bytes(b'replaced')
            with self.assertRaisesRegex(ValueError, 'Prüfsumme'):
                verify(self.root, {'shared'})
            shutil.copyfile(ROOT / name, path)
        (self.root / 'pages/assets/Inter-LICENSE.txt').unlink()
        verify(self.root, {'shared', 'classic'})
        with self.assertRaisesRegex(ValueError, 'unbelegte'):
            verify(self.root, {'shared', 'pages'})

    def test_no_proprietary_license(self):
        with self.assertRaisesRegex(ValueError, 'Lizenz'):
            folder = self.root / 'scripts'
            folder.mkdir()
            evidence = {'groups': [{'scope': 'shared', 'license': 'Proprietary', 'source': 'Unknown'}]}
            (folder / 'artwork-evidence.json').write_text(json.dumps(evidence))
            artwork['verify'](self.root, {'shared'})

    def test_restored_graph_must_be_reviewed_even_with_an_unchanged_portable_lock(self):
        path = self.root / 'project.assets.json'
        data = {'project': {'frameworks': {}}, 'libraries': {}}
        for name, kind in [('Unknown/1.0', 'package'), ('Other/1.2', 'project'), ('SSH.NET/2026.0.0', 'package')]:
            data['libraries'] = {name: {'type': kind, 'sha512': 'wrong'}}
            path.write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                licenses['check_project_assets'](path)
        data['libraries'] = {}
        for name in ('Microsoft.NETCore.App.Runtime.linux-x64', 'Unreviewed.Download'):
            runtime = {'name': name, 'version': '[0.0.0]'}
            data['project']['frameworks'] = {'net10.0': {'downloadDependencies': [runtime]}}
            path.write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                licenses['check_project_assets'](path)

    def test_only_exact_sdk_archives_are_accepted(self):
        install = runpy.run_path(str(ROOT / 'native/scripts/setup-dotnet-ci.py'))
        sdk = json.loads((ROOT / 'global.json').read_text(encoding='utf-8'))['sdk']['version']
        packages = licenses['evidence']()['dotnet_sdk'][sdk]
        self.assertEqual(set(packages), {rid for _, rid in licenses['TARGETS'].values()})
        for checksum in packages.values():
            self.assertRegex(checksum, '^[0-9a-f]{128}$')
        path = self.root / 'archive'
        path.write_bytes(b'checked')
        checksum = hashlib.sha512(b'checked').hexdigest()
        install['verify_archive'](path, checksum)
        path.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'differs'):
            install['verify_archive'](path, checksum)

    def test_windows_ci_adds_the_verified_runtime_to_the_test_sdk(self):
        install = runpy.run_path(str(ROOT / 'native/scripts/setup-dotnet-ci.py'))['install']
        version = json.loads((ROOT / 'global.json').read_text())['sdk']['version']
        env = {key: str(self.root / key) for key in ('GITHUB_PATH', 'GITHUB_ENV')}
        env['RUNNER_TEMP'] = str(self.root)
        fxr = 'host/fxr/10.0.16/hostfxr.dll'
        runtime = 'shared/Microsoft.NETCore.App/10.0.16/coreclr.dll'

        def download(command, check):
            target = command[command.index('--output') + 1]
            with zipfile.ZipFile(target, 'w') as archive:
                archive.writestr('dotnet.exe', 'sdk' if 'sdk' in target.name else 'runtime')
                if 'runtime' in target.name:
                    archive.writestr(fxr, 'host')
                    archive.writestr(runtime, 'runtime')

        verify = Mock()
        with (
            patch.dict(os.environ, env),
            patch('subprocess.run', side_effect=download),
            patch('subprocess.check_output', return_value=version),
            patch.dict(install.__globals__, verify_archive=verify),
            redirect_stdout(None),
        ):
            install('win-x64')
        self.assertEqual(
            [call.args[0].name for call in verify.call_args_list],
            [f'dotnet-sdk-{version}-win-x64.zip', 'dotnet-runtime-10.0.16-win-x64.zip'],
        )
        dest = self.root / 'itop-dotnet'
        self.assertEqual((dest / 'dotnet.exe').read_text(), 'sdk')
        self.assertTrue((dest / fxr).is_file())
        self.assertTrue((dest / runtime).is_file())
        self.assertIn(f'DOTNET_ROOT_X64={dest}', Path(env['GITHUB_ENV']).read_text(encoding='utf-8').splitlines())

    def test_cross_target_packs_are_reviewed(self):
        for rid in ('win-x64', 'osx-x64', 'osx-arm64', 'linux-x64'):
            packs = [
                'Microsoft.AspNetCore.App.Runtime.',
                'Microsoft.NETCore.App.Host.',
                'Microsoft.NETCore.App.Runtime.',
            ]
            if rid == 'win-x64':
                # A native Windows SDK restores this pack even when a Linux cross-publish does not.
                packs.append('Microsoft.WindowsDesktop.App.Runtime.')
            downloads = [{'name': name + rid, 'version': '[10.0.13, 10.0.13]'} for name in packs]
            path = self.root / 'project.assets.json'
            path.write_text(
                json.dumps(
                    {'libraries': {}, 'project': {'frameworks': {'net10.0': {'downloadDependencies': downloads}}}}
                )
            )
            licenses['check_project_assets'](path)

    def test_windows_publish_runtime_override_is_reviewed(self):
        project = ElementTree.parse(ROOT / 'native/backend/Organizer.Backend.csproj')
        version = project.findtext('.//RuntimeFrameworkVersion')
        self.assertEqual(version, '10.0.16')
        packs = ['Microsoft.NET.ILLink.Tasks', 'Microsoft.WindowsDesktop.App.Runtime.win-x64']
        for rid in ('win-x64', 'linux-x64'):
            packs.extend(
                [
                    'Microsoft.NETCore.App.Runtime.' + rid,
                    'Microsoft.AspNetCore.App.Runtime.' + rid,
                    'Microsoft.NETCore.App.Host.' + rid,
                ]
            )
        downloads = [{'name': name, 'version': f'[{version}, {version}]'} for name in packs]
        path = self.root / 'project.assets.json'
        path.write_text(
            json.dumps({'libraries': {}, 'project': {'frameworks': {'net10.0': {'downloadDependencies': downloads}}}})
        )
        licenses['check_project_assets'](path)


if __name__ == '__main__':
    unittest.main()

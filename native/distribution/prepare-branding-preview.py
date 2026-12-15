"""Prepare the bounded icon/App-Info release from the exact locally checked packages.

This explicitly scoped path preserves the existing full-platform acceptance gates.
It requires fresh production/GUI evidence and exact archive/binary hashes for both
platforms; historical functional acceptance is reported separately.
"""

import hashlib
import json
import tarfile
import tempfile
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
RECORD = json.loads(Path(__file__).with_name('website-release.json').read_text())
assert RECORD['validationScope'] == 'native-branding'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def prepare(platform, settings):
    windows = platform == 'windows'
    source = ROOT / settings['sourcePackage']
    checks = json.loads((ROOT / settings['evidence']).read_text())
    assert checks['codeCommit'] == RECORD['productCodeCommit']
    assert checks['sourceArchiveSha256'] == digest(source), 'Archive changed after acceptance'
    assert checks['appInfoViews'] == 4 and checks['regularClose']
    if windows:
        assert checks['actualWindowsVm'] and checks['keyboardFocus']
        assert checks['associatedIconExtracted'] and checks['productionStarted'] and checks['bundledBackendStarted']
    else:
        assert checks['publisherLinkKeyboardFocus'] and checks['actualProductWindowIcon']
        assert checks['bundledProductionBackend'] and checks['minimumWindow'] == [820, 620]
    output = ROOT / 'native/output/website-release' / RECORD['releaseId'] / platform
    manifest_path = output / 'release.json'
    if manifest_path.exists():
        existing = json.loads(manifest_path.read_text())
        assert existing['sourceArchiveSha256'] == digest(source) and existing['binaries'] == checks['binaries']
        for line in (output / 'SHA256SUMS').read_text().splitlines():
            checksum, name = line.split('  ', 1)
            assert Path(name).name == name and digest(output / name) == checksum
        print('Existing immutable branding candidate verified:', output)
        return
    assert not output.exists(), 'Use a new release ID instead of replacing a candidate'
    with tempfile.TemporaryDirectory(prefix='itop-branding-public-') as temporary:
        expanded = Path(temporary)
        prefix = 'windows-x64' if windows else 'IT-Organizer-Pro'
        if windows:
            with zipfile.ZipFile(source) as archive:
                names = archive.namelist()
                assert len(names) == len(set(names))
                for name in names:
                    path = PurePosixPath(name)
                    assert not path.is_absolute() and '..' not in path.parts and path.parts[0] == prefix
                archive.extractall(expanded)
        else:
            with tarfile.open(source) as archive:
                archive.extractall(expanded, filter='data')
        package = expanded / prefix
        app = package / 'IT-Organizer-Pro' if windows else package
        for path in package.rglob('*'):
            if path.is_file():
                assert not path.is_symlink()
                assert path.suffix.lower() not in ['.key', '.pem', '.age', '.itvault', '.itbackup']
                assert path.name.lower() not in ['bootstrap.token', 'config.json']
                assert not any(
                    marker in path.name.lower() for marker in ['ui-tests', 'mesa', 'opengl32.dll', 'libgallium']
                )
        names = ['IT-Organizer-Pro', 'Organizer.Backend', 'itop-legacy-import', 'itop-key-export', 'itop-team-crypto']
        names = [name + '.exe' if windows else name for name in names]
        assert set(checks['binaries']) == set(names)
        for name in names:
            assert digest(app / name) == checks['binaries'][name], 'Checked executable changed: ' + name
        assert not any(
            marker in (app / names[0]).read_bytes()
            for marker in [b'ui-test-passphrase-only', b'ITOP_UI_TEAM_CONFIG', b'ITOP_UI_CLIPBOARD_TEST']
        )
        info_file = package / 'BUILD-INFO.json'
        info = json.loads(info_file.read_text())
        assert info['codeCommit'] == RECORD['productCodeCommit']
        info.update(
            publiclyPublished=True,
            distributionChannel='public-preview',
            releaseId=RECORD['releaseId'],
            validationScope='native-branding',
            full2026GoalComplete=False,
        )
        info_file.write_text(json.dumps(info, indent=2) + '\n')
        notice = 'PUBLIC-PREVIEW-WINDOWS.md' if windows else 'PUBLIC-PREVIEW.md'
        (package / 'PUBLIC-PREVIEW.md').write_text(Path(__file__).with_name(notice).read_text())
        (package / 'LIESMICH.md').write_text((ROOT / 'native/README.md').read_text())
        report = (
            Path(__file__)
            .with_name(settings['validation'])
            .read_text()
            .replace('{codeCommit}', RECORD['productCodeCommit'])
        )
        (package / 'VALIDATION.md').write_text(report)
        output.mkdir(parents=True)
        target = output / settings['file']
        if windows:
            with zipfile.ZipFile(target, 'w', zipfile.ZIP_DEFLATED) as archive:
                for path in sorted(package.rglob('*')):
                    if path.is_file():
                        archive.write(path, path.relative_to(expanded))
        else:
            with tarfile.open(target, 'w:gz') as archive:
                archive.add(package, arcname=prefix)
        # Re-read the output containers too: public packaging must preserve every executable.
        for name in names:
            member = prefix + ('/IT-Organizer-Pro/' if windows else '/') + name
            if windows:
                with zipfile.ZipFile(target) as archive:
                    data = archive.read(member)
            else:
                with tarfile.open(target) as archive:
                    data = archive.extractfile(member).read()
            assert hashlib.sha256(data).hexdigest() == checks['binaries'][name]
        (output / 'VALIDATION.txt').write_text(report)
        (output / 'SHA256SUMS').write_text(
            ''.join(digest(output / name) + '  ' + name + '\n' for name in [target.name, 'VALIDATION.txt'])
        )
        manifest = dict(
            format='it-organizer-public-preview-v1',
            releaseId=RECORD['releaseId'],
            codeCommit=RECORD['productCodeCommit'],
            validationScope='native-branding',
            platform=platform + '-x64',
            sourceArchiveSha256=digest(source),
            file=target.name,
            sha256=digest(target),
            size=target.stat().st_size,
            binaries=checks['binaries'],
            checks=checks,
            full2026GoalComplete=False,
            previousFunctionalAcceptance=RECORD['previousFunctionalAcceptance'],
        )
        manifest_path.write_text(json.dumps(manifest, indent=2) + '\n')
        print('Prepared verified branding preview:', output)


for platform, settings in RECORD['brandingPackages'].items():
    prepare(platform, settings)

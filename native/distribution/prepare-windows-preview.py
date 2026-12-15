"""Publishable Windows preview: require actual VM evidence and preserve checked executables."""

import hashlib
import json
import tempfile
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[2]
record = json.loads(Path(__file__).with_name('website-release.json').read_text())
assert record.get('validationScope') != 'native-branding', (
    'Use prepare-branding-preview.py for this explicitly scoped release'
)
windows = record['windows']
source = root / windows['sourcePackage']
evidence = root / windows['evidenceDirectory']
report = json.loads((evidence / 'result.json').read_text())
assert report['actualWindowsVm'] and report['loopbackEndpointsClosed']
assert set(report['phases']) == set(
    windows.get('requiredPhases', ['Encoding', 'Tests', 'Production', 'Views', 'Team', 'Live'])
)
assert report['frontendChecks'] == windows.get('frontendChecks', 20)
assert report['nativeViews'] == windows.get('nativeViews', 26) and report['keyboardFlows'] == 2
assert report['vncAuthentications'] >= 5
assert all(all(part.values()) for part in report['twoFrontendTeam'].values())
assert all(json.loads((evidence / 'encoding-result.json').read_text()).values())
assert all(json.loads((evidence / 'live-result.json').read_text()).values())
if 'LargeRpc' in report['phases']:
    assert all(json.loads((evidence / 'large-rpc-result.json').read_text()).values())
    assert all(json.loads((evidence / 'fault-result.json').read_text()).values())
if 'SystemTheme' in report['phases']:
    theme = json.loads((evidence / 'system-theme-result.json').read_text())
    assert len(theme) == 6 and all(all(step.values()) for step in theme)
for key in ['started', 'bundledBackendChild', 'gracefulClose', 'backendExited', 'noUiHarness']:
    assert report['production'][key]
assert report['production']['systemVisualCppRuntimePresent'] is False
source_hash = hashlib.sha256(source.read_bytes()).hexdigest()
assert source_hash == report['appZipSha256']
output = root / 'native/output/website-release' / record['releaseId'] / 'windows'
names = [
    'IT-Organizer-Pro.exe',
    'Organizer.Backend.exe',
    'itop-legacy-import.exe',
    'itop-key-export.exe',
    'itop-team-crypto.exe',
]
with zipfile.ZipFile(source) as archive:
    assert all(
        Path(name).parts[0] == 'windows-x64' and '..' not in Path(name).parts and not Path(name).is_absolute()
        for name in archive.namelist()
    )
    assert all(
        not any(
            value in name.lower()
            for value in ['workspace.itvault', 'bootstrap.token', 'mesa', 'ui-tests', 'config.json']
        )
        for name in archive.namelist()
    )
    info = json.loads(archive.read('windows-x64/BUILD-INFO.json'))
    assert info['codeCommit'] == windows['codeCommit']
    frontend = archive.read('windows-x64/IT-Organizer-Pro/IT-Organizer-Pro.exe')
    assert not any(
        marker in frontend for marker in [b'ITOP_UI_TEAM_CONFIG', b'ITOP_UI_CLIPBOARD_TEST', b'ui-test-passphrase-only']
    )
    binaries = {
        name: hashlib.sha256(archive.read('windows-x64/IT-Organizer-Pro/' + name)).hexdigest() for name in names
    }
    if (output / 'release.json').exists():
        existing = json.loads((output / 'release.json').read_text())
        assert existing['sourceZipSha256'] == source_hash and existing['binaries'] == binaries
        assert hashlib.sha256((output / windows['file']).read_bytes()).hexdigest() == existing['sha256']
        for line in (output / 'SHA256SUMS').read_text().splitlines():
            checksum, name = line.split('  ', 1)
            assert name in [windows['file'], 'VALIDATION.txt']
            assert hashlib.sha256((output / name).read_bytes()).hexdigest() == checksum
        print('Existing immutable Windows candidate verified:', output)
        raise SystemExit(0)
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='itop-public-windows-') as directory:
        archive.extractall(directory)
        app = Path(directory) / 'windows-x64'
        notice = Path(__file__).with_name('PUBLIC-PREVIEW-WINDOWS.md').read_text()
        validation = (
            Path(__file__)
            .with_name('VALIDATION-WINDOWS.txt')
            .read_text()
            .replace('{codeCommit}', windows['codeCommit'])
        )
        (app / 'PUBLIC-PREVIEW.md').write_text(notice)
        (app / 'LIESMICH.md').write_text(
            'Öffentliche Windows-Entwicklungsvorschau: siehe PUBLIC-PREVIEW.md für Stand und Start.\n\n'
            + (root / 'native/README.md').read_text()
        )
        (app / 'VALIDATION.md').write_text(validation)
        info.update(
            publiclyPublished=True,
            distributionChannel='public-preview',
            releaseId=record['releaseId'],
            full2026GoalComplete=False,
        )
        (app / 'BUILD-INFO.json').write_text(json.dumps(info, indent=2) + '\n')
        with zipfile.ZipFile(output / windows['file'], 'w', zipfile.ZIP_DEFLATED) as target:
            for path in sorted(app.rglob('*')):
                if path.is_file():
                    target.write(path, path.relative_to(app.parent))
        with zipfile.ZipFile(output / windows['file']) as target:
            for name, digest in binaries.items():
                assert hashlib.sha256(target.read('windows-x64/IT-Organizer-Pro/' + name)).hexdigest() == digest
(output / 'VALIDATION.txt').write_text(validation)
digest = hashlib.sha256((output / windows['file']).read_bytes()).hexdigest()
(output / 'SHA256SUMS').write_text(
    ''.join(
        hashlib.sha256((output / name).read_bytes()).hexdigest() + '  ' + name + '\n'
        for name in [windows['file'], 'VALIDATION.txt']
    )
)
(output / 'release.json').write_text(
    json.dumps(
        dict(
            format='it-organizer-public-preview-v1',
            releaseId=record['releaseId'],
            codeCommit=windows['codeCommit'],
            platform='windows-x64',
            full2026GoalComplete=False,
            sourceZipSha256=source_hash,
            file=windows['file'],
            sha256=digest,
            size=(output / windows['file']).stat().st_size,
            binaries=binaries,
        ),
        indent=2,
    )
    + '\n'
)
print('Prepared checked Windows preview:', output)
print('SHA-256:', digest)

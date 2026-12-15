"""Prepare an immutable public preview, preserving all previously checked binaries."""

import hashlib
import json
import pathlib
import shutil
import tarfile

root = pathlib.Path(__file__).resolve().parents[2]
record = json.loads(pathlib.Path(__file__).with_name('website-release.json').read_text())
assert record.get('validationScope') != 'native-branding', (
    'Use prepare-branding-preview.py for this explicitly scoped release'
)
base = root / record.get('sourceDirectory', 'native/output/fluent-preview')
source = json.loads((base / 'preview.json').read_text())
assert source['codeCommit'] == record['productCodeCommit'] and source['checks']['productionFrontendStart']
archive_name = source['package']
report_name = next(
    link['url'].rsplit('/', 1)[1] for link in record['project']['downloads'] if link['type'] == 'validation'
)
sums_name = next(link['url'].rsplit('/', 1)[1] for link in record['project']['downloads'] if link['type'] == 'sha256')
source_archive = base / archive_name
assert hashlib.sha256(source_archive.read_bytes()).hexdigest() == source['sha256']
output = root / 'native/output/website-release' / record['releaseId'] / 'linux'
if (output / 'release.json').exists():
    manifest = json.loads((output / 'release.json').read_text())
    assert manifest['sourceArchiveSha256'] == source['sha256']
    assert manifest.get('extraPackages', []) == source.get('extraPackages', [])
    assert hashlib.sha256((output / archive_name).read_bytes()).hexdigest() == manifest['sha256']
    for extra in manifest.get('extraPackages', []):
        assert hashlib.sha256((output / extra['file']).read_bytes()).hexdigest() == extra['sha256']
    assert (output / report_name).is_file() and (output / sums_name).is_file()
    print('Existing immutable publication candidate verified:', output)
    raise SystemExit(0)
output.mkdir(parents=True, exist_ok=True)
expanded = output / 'expanded'
with tarfile.open(source_archive) as tar:
    tar.extractall(expanded, filter='data')
app = expanded / 'IT-Organizer-Pro'
info = json.loads((app / 'BUILD-INFO.json').read_text())
info.update(
    publiclyPublished=True,
    distributionChannel='public-preview',
    releaseId=record['releaseId'],
    full2026GoalComplete=False,
)
(app / 'BUILD-INFO.json').write_text(json.dumps(info, indent=2) + '\n')
notice = (root / 'native/distribution/PUBLIC-PREVIEW.md').read_text()
(app / 'PUBLIC-PREVIEW.md').write_text(notice)
readme = app / 'LIESMICH.md'
readme.write_text(
    'Öffentliche Entwicklungsvorschau: siehe PUBLIC-PREVIEW.md für Veröffentlichungsstand und Installation.\n\n'
    + (root / 'native/README.md').read_text()
)
validation = (
    (root / 'native/distribution/VALIDATION-PREVIEW.txt').read_text().replace('{codeCommit}', source['codeCommit'])
)
(output / report_name).write_text(validation)
(app / 'VALIDATION.md').write_text(validation)
with tarfile.open(output / archive_name, 'w:gz') as tar:
    tar.add(app, arcname='IT-Organizer-Pro')
with tarfile.open(output / archive_name) as tar:
    assert len(tar.getnames()) == len(set(tar.getnames()))
    for name, digest in source['binarySha256'].items():
        assert hashlib.sha256(tar.extractfile('IT-Organizer-Pro/' + name).read()).hexdigest() == digest
    assert all(
        not any(part in name for part in ['SSH_KEY', 'updater.key', 'workspace.itvault', '.itbackup'])
        for name in tar.getnames()
    )
digest = hashlib.sha256((output / archive_name).read_bytes()).hexdigest()
size = (output / archive_name).stat().st_size
extra_packages = source.get('extraPackages', [])
for extra in extra_packages:
    path = base / extra['file']
    assert path.name == extra['file'] and hashlib.sha256(path.read_bytes()).hexdigest() == extra['sha256']
    shutil.copyfile(path, output / path.name)
(output / sums_name).write_text(
    ''.join(
        hashlib.sha256((output / name).read_bytes()).hexdigest() + '  ' + name + '\n'
        for name in [archive_name, *[extra['file'] for extra in extra_packages], report_name]
    )
)
(output / 'release.json').write_text(
    json.dumps(
        dict(
            format='it-organizer-public-preview-v1',
            releaseId=record['releaseId'],
            channel='preview',
            full2026GoalComplete=False,
            codeCommit=source['codeCommit'],
            sourceArchiveSha256=source['sha256'],
            platform='linux-x64',
            file=archive_name,
            sha256=digest,
            size=size,
            binaries=source['binarySha256'],
            extraPackages=extra_packages,
        ),
        indent=2,
    )
    + '\n'
)
shutil.rmtree(expanded)
print('Prepared public preview without changing the verified binaries:', output)
print('SHA-256:', digest)

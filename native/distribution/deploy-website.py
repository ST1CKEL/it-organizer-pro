"""Run on the existing website host after an isolated image build and source review.

Requires stage/{source,baseline.json,before.tar.gz,build-result.json}. Changes only
reviewed files; keeps the old image and restores both image and files on failure.
"""

import argparse
import hashlib
import json
import pathlib
import subprocess
import tarfile
import time
import urllib.request

parser = argparse.ArgumentParser()
parser.add_argument('--stage', type=pathlib.Path, required=True)
parser.add_argument('--site', type=pathlib.Path, default=pathlib.Path('/opt/stickelbroeck-labs'))
parser.add_argument('--expected-image', required=True)
parser.add_argument('--expected-link', default='2026-10-31-fluent-afb3f8c')
parser.add_argument('--expected-text', default='Gemeinsame Bestände sind noch nicht enthalten')
args = parser.parse_args()


def run(command):
    return subprocess.check_output(command, text=True).strip()


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


stage = args.stage
result = {'success': False, 'rolledBack': False}
source = stage / 'source'
baseline = json.loads((stage / 'baseline.json').read_text())
build = json.loads((stage / 'build-result.json').read_text())
assert build['exitCode'] == 0, 'Image build did not finish successfully'
preflight = json.loads((stage / 'preflight.json').read_text())
assert preflight['success'] and preflight['image'] == run(
    ['docker', 'image', 'inspect', build['image'], '--format', '{{.Id}}']
), 'This exact image must pass isolated preflight'
inspect = json.loads(run(['docker', 'inspect', 'stickelbroeck-labs']))[0]
assert inspect['Image'] == args.expected_image, 'Website image changed during preparation'
for relative, digest in baseline.items():
    path = args.site / relative
    assert path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == digest, (
        f'Website source changed: {relative}'
    )
for directory in ['src', 'public']:
    assert {str(p.relative_to(args.site)) for p in (args.site / directory).rglob('*') if p.is_file()} == {
        p for p in baseline if p.startswith(directory + '/')
    }, 'Source files were added or removed during preparation'
changed = [
    str(p.relative_to(source))
    for p in source.rglob('*')
    if p.is_file()
    and str(p.relative_to(source)) not in ['compose.yaml']
    and hashlib.sha256(p.read_bytes()).hexdigest() != baseline.get(str(p.relative_to(source)))
]
assert not any(name.startswith(('.env', 'SSH_KEY', 'Tauri-Signing', 'node_modules', '.next')) for name in changed)
result.update(
    beforeImage=inspect['Image'],
    newImage=run(['docker', 'image', 'inspect', build['image'], '--format', '{{.Id}}']),
    changedFiles=changed,
)
image_name = inspect['Config']['Image']
assert run(['docker', 'compose', '-f', str(args.site / 'compose.yaml'), 'config', '--images']) == image_name, (
    'Unexpected default image name'
)
backup_tag = 'stickelbroeck-labs-web:before-' + stage.name
run(['docker', 'tag', inspect['Image'], backup_tag])
write(stage / 'deployment-before.json', result)
activated = False


def atomic_copy(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    pending = path.with_name(path.name + '.itop-next')
    pending.write_bytes(data)
    pending.chmod(0o644)
    pending.replace(path)


def up():
    subprocess.run(
        ['docker', 'compose', '-f', str(args.site / 'compose.yaml'), 'up', '-d', '--no-deps', '--no-build', 'web'],
        check=True,
    )


try:
    for relative in changed:
        atomic_copy(args.site / relative, (source / relative).read_bytes())
    run(['docker', 'tag', build['image'], image_name])
    activated = True
    up()
    healthy = False
    for _attempt in range(30):
        current = json.loads(run(['docker', 'inspect', 'stickelbroeck-labs']))[0]
        if current['State'].get('Health', {}).get('Status') == 'healthy':
            healthy = True
            break
        if current['State']['Status'] in ['dead', 'exited']:
            break
        time.sleep(1)
    assert healthy, 'New website container did not become healthy'
    for _attempt in range(10):
        try:
            request = urllib.request.Request('https://stickelbroeck.com/', headers={'Cache-Control': 'no-cache'})
            with urllib.request.urlopen(request, timeout=10) as response:
                html = response.read().decode()
            if args.expected_link in html and args.expected_text in html:
                result.update(success=True, publicPageVerified=True, expectedPublicLink=args.expected_link)
                break
        except OSError:
            pass
        time.sleep(1)
    assert result['success'], 'Public page did not show the new download'
except BaseException:
    if activated:
        run(['docker', 'tag', inspect['Image'], image_name])
    with tarfile.open(stage / 'before.tar.gz') as backup:
        for relative in changed:
            path = args.site / relative
            if relative in baseline:
                atomic_copy(path, backup.extractfile(relative).read())
            else:
                path.unlink(missing_ok=True)
    if activated:
        up()
    result['rolledBack'] = True
    write(stage / 'deployment-result.json', result)
    raise
write(stage / 'deployment-result.json', result)
print(json.dumps(result, indent=2))

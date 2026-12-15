"""Check the built website image on loopback before changing the live site."""

import argparse
import json
import subprocess
import time
import urllib.request
import uuid
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('--stage', type=Path, required=True)
parser.add_argument('--release-id', required=True)
parser.add_argument('--image-path', action='append', default=[], help='Additional image paths changed by this release')
args = parser.parse_args()
build = json.loads((args.stage / 'build-result.json').read_text())
assert build['exitCode'] == 0
name = 'itop-preflight-' + uuid.uuid4().hex[:12]
subprocess.run(
    ['docker', 'run', '--rm', '-d', '--name', name, '-p', '127.0.0.1::3000', build['image']],
    check=True,
    capture_output=True,
)
try:
    info = json.loads(subprocess.check_output(['docker', 'inspect', name]))[0]
    port = info['NetworkSettings']['Ports']['3000/tcp'][0]['HostPort']
    base = 'http://127.0.0.1:' + port
    deadline = time.monotonic() + 30
    while True:
        try:
            with urllib.request.urlopen(base + '/api/health', timeout=3) as response:
                assert response.status == 200
            break
        except OSError:
            assert time.monotonic() < deadline
            time.sleep(0.2)
    with urllib.request.urlopen(base + '/', timeout=10) as response:
        html = response.read().decode()
    assert args.release_id in html
    for filename in [
        'IT-Organizer-Pro-2026-Fluent-preview-linux-x64.tar.gz',
        'IT-Organizer-Pro-2026-Fluent-preview-windows-x64.zip',
    ]:
        assert filename in html
    for path in [
        '/imprint',
        '/privacy',
        '/assets/projects/it-organizer/fluent-2026-overview-dark.png',
        '/assets/projects/it-organizer/fluent-2026-overview-light.png',
        '/assets/projects/it-organizer/fluent-team-members-dark.png',
        *args.image_path,
    ]:
        with urllib.request.urlopen(base + path, timeout=10) as response:
            assert response.status == 200
    result = dict(
        success=True,
        releaseId=args.release_id,
        image=info['Image'],
        linuxAndWindowsLinks=True,
        healthAndLegalPages=True,
        images=True,
        isolatedContainer=True,
        additionalImages=args.image_path,
    )
    (args.stage / 'preflight.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result))
finally:
    subprocess.run(['docker', 'rm', '-f', name], check=True, capture_output=True)

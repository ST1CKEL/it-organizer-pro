"""Exercise packaged desktop binaries with the platform runtime configuration."""

import argparse
import json
import os
import pathlib
import subprocess
import tempfile
from contextlib import contextmanager

root = pathlib.Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser()
parser.add_argument('legacy_fixture', nargs='?')
parser.add_argument('--platform', default='linux')
parser.add_argument('--output-root', type=pathlib.Path, default=root / 'native/output')
args = parser.parse_args()
if args.platform.startswith('macos'):
    backend = args.output_root / args.platform / 'IT-Organizer Pro.app/Contents/MacOS/Organizer.Backend'
    arch = {'macos-arm64': 'arm64', 'macos-x64': 'x86_64'}[args.platform]
    for folder in (backend.parent, backend.parent.parent / 'Frameworks'):
        for binary in folder.iterdir():
            if binary.is_file():
                subprocess.run(['lipo', str(binary), '-verify_arch', arch], check=True)
    print(f'PASS macOS app and helpers include native {arch} code')
elif args.platform.startswith('windows'):
    backend = args.output_root / args.platform / 'IT-Organizer-Pro/Organizer.Backend.exe'
else:
    backend = args.output_root / args.platform / 'IT-Organizer-Pro/Organizer.Backend'
backend = backend.resolve()
env = dict(os.environ)
if not args.platform.startswith('windows'):
    env.pop('DOTNET_ROOT', None)
env['DOTNET_MULTILEVEL_LOOKUP'] = '0'


@contextmanager
def backend_session(workspace):
    p = subprocess.Popen(
        [str(backend), '--data-dir', str(workspace)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        encoding='utf-8',
        env=env,
    )
    serial = 0

    def call(method, args=None):
        args = {} if args is None else args
        nonlocal serial
        serial += 1
        p.stdin.write(json.dumps(dict(id=serial, method=method, args=args), ensure_ascii=False) + '\n')
        p.stdin.flush()
        while True:
            line = p.stdout.readline()
            assert line, 'Packaged backend exited unexpectedly'
            result = json.loads(line)
            if result.get('id') == serial:
                break
        assert result['ok'], result
        return result['result']

    try:
        yield call
    finally:
        p.stdin.close()
        try:
            p.wait(timeout=5)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()
    assert p.returncode == 0, p.stderr.read()


with tempfile.TemporaryDirectory(prefix='itop-package-test-') as temp:
    workspace = pathlib.Path(temp) / 'workspace'
    with backend_session(workspace) as call:
        initial = call('status')['workspace']
        assert initial['exists'] is False
        opened = call('unlock', dict(password='packaged-test-passphrase', create=True))
        if args.platform.startswith('macos'):
            package = args.output_root / args.platform
            info = json.loads((package / 'BUILD-INFO.json').read_text())
            assert initial['version'] == json.loads((package / 'build-status.json').read_text())['version']
            assert (backend.parent.parent / 'Frameworks/libitop-touch-id.dylib').is_file()
            assert backend.with_name('itop-device-key').is_file()
            # The Mac may have Touch ID. Only query availability, never enroll or authenticate.
            assert isinstance(initial['deviceUnlock']['available'], bool)
            assert initial['deviceUnlock']['enabled'] is False
            assert opened['rdpAvailable'] == info['embeddedRdp']
            if info['embeddedRdp']:
                subprocess.run([backend.with_name('itop-rdp'), '--check-runtime'], check=True, timeout=10, env=env)
            print('PASS macOS package version, Touch ID components and status, RDP availability')
        team = call('team-prepare')
        assert len(team['id']) == 32 and team['recipient'].startswith('age1')
        assert call('snapshot')['context']['profiles'][0]['id'] == team['id']
        sid = call('save-server', dict(server=dict(name='Package smoke test', host='192.0.2.1')))
        snapshot = call('snapshot')
        assert snapshot['tabLabels'] == []
        context = snapshot['context']['id']
        labels = [
            dict(id=sid, protocol='SSH', slot=1, alias='Überwachung', group='Büro'),
            dict(id=sid, protocol='SSH', slot=2, alias='Wartung', group='Büro'),
            dict(id=sid, protocol='VNC', slot=1, alias='Anzeige', group=''),
            dict(id=sid, protocol='RDP', slot=1, alias='', group='Außenstelle'),
        ]
        for label in labels:
            saved = call('save-tab-label', dict(contextId=context, **label))
            assert label in saved['tabLabels']
        call('generate-key', dict(name='Package key', serverId=sid))
        backup = temp + '/portable.itbackup'
        call('backup', dict(path=backup))
        assert call('preview-backup', dict(path=backup, password='packaged-test-passphrase'))['privateKeys'] == 1
        assert 'PRIVATE KEY' not in pathlib.Path(backup).read_text()
        call('lock')
        call('unlock', dict(password='packaged-test-passphrase'))
        assert len(call('snapshot')['tabLabels']) == len(labels)

    with backend_session(workspace) as call:
        call('unlock', dict(password='packaged-test-passphrase'))
        snapshot = call('snapshot')
        assert len(snapshot['servers']) == 1 and snapshot['servers'][0]['name'] == 'Package smoke test'
        assert snapshot['context']['profiles'][0]['id'] == team['id']
        assert len(snapshot['tabLabels']) == len(labels) and all(label in snapshot['tabLabels'] for label in labels)
        call('save-tab-label', dict(labels[0], contextId=context, alias='', group=''))

    with backend_session(workspace) as call:
        call('unlock', dict(password='packaged-test-passphrase'))
        restored = call('snapshot')['tabLabels']
        assert len(restored) == len(labels) - 1 and all(label in restored for label in labels[1:])
        print('PASS tab names and groups across two packaged backend restarts, parallel SSH, VNC, RDP and reset')
        if args.legacy_fixture:
            preview = call(
                'preview-backup',
                dict(path=str(pathlib.Path(args.legacy_fixture).resolve()), password='fixture-backup-passphrase'),
            )
            assert [s['name'] for s in preview['servers']] == ['Git-Migration']
            call('restore-backup', dict(id=preview['id'], password='migrated-test-passphrase', confirmed=True))
            call('unlock', dict(password='migrated-test-passphrase'))
            migrated = call('snapshot')
            assert migrated['tabLabels'] == []
            remotes = [r['remote'] for r in migrated['servers'][0]['repositories']]
            assert remotes == [
                'ssh://git.example/ops/app.git',
                'git.example:ops/app.git',
                'ssh://git@git.example/ops/app.git',
            ]
        call('lock')
print(
    'PASS packaged release: startup, encrypted team identity/helper, keys, backup, lock/reopen, clean shutdown'
    + ('; legacy fixture imported' if args.legacy_fixture else '; no legacy fixture supplied')
)

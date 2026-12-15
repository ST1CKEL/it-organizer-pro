"""Two real native frontends, real shared coordinator, SSH/VNC and disposable data only."""

import argparse
import base64
import hashlib
import json
import os
import socket
import subprocess
import tempfile
import time
import urllib.request
from pathlib import Path

from catalog_mcp_test import Rpc
from gui_live_test import Fixtures

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', type=Path, required=True)
parser.add_argument('--backend', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
args = parser.parse_args()
root = Path(__file__).resolve().parents[2]
output = args.output.resolve()
output.mkdir(parents=True, exist_ok=True)
(output / 'result.json').unlink(missing_ok=True)
dotnet = Path(os.environ.get('DOTNET_ROOT', Path.home() / '.local/share/it-organizer-dev/dotnet')) / 'dotnet'
fixtures = Fixtures()
children = []
try:
    with (
        tempfile.TemporaryDirectory(prefix='itop-ui-team-lab-') as laboratory,
        tempfile.TemporaryDirectory(prefix='itop-ui-team-owner-') as owner_dir,
        tempfile.TemporaryDirectory(prefix='itop-ui-team-member-') as member_dir,
    ):
        lab = Path(laboratory)
        mailbox = lab / 'mailbox'
        mailbox.mkdir(mode=0o700)
        with socket.socket() as reserve:
            reserve.bind(('127.0.0.1', 0))
            port = reserve.getsockname()[1]
        service_log = (output / 'coordinator.log').open('w')
        service = subprocess.Popen(
            [
                str(dotnet),
                str(root / 'native/team/service/bin/Debug/net10.0/Organizer.Team.Service.dll'),
                '--urls',
                f'http://127.0.0.1:{port}',
                '--data-dir',
                str(lab / 'coordinator'),
                '--Logging:LogLevel:Default',
                'None',
            ],
            stdout=service_log,
            stderr=subprocess.STDOUT,
        )
        children.append(service)
        deadline = time.monotonic() + 15
        while True:
            try:
                with urllib.request.urlopen(f'http://127.0.0.1:{port}/health', timeout=1) as response:
                    assert response.status == 200
                break
            except OSError:
                assert time.monotonic() < deadline, 'Coordinator did not start'
                time.sleep(0.05)
        rpc = Rpc([str(args.backend.resolve()), '--data-dir', owner_dir])
        try:
            rpc.call('unlock', dict(password='ui-test-passphrase-only', create=True))
            server = rpc.call(
                'save-server',
                dict(
                    server=dict(
                        name='Gemeinsamer Linux-Testserver',
                        host='127.0.0.1',
                        port=fixtures.ssh.getsockname()[1],
                        user='test',
                        protocol='SSH',
                        project='Team-Labor',
                    )
                ),
            )
            rpc.call('generate-key', dict(name='Nur für gemeinsame Desktopprüfung', serverId=server))
            fixtures.allowed = rpc.call('snapshot')['keys'][0]['publicKey'].split()[1]
            vnc_credential = rpc.call(
                'save-credential', dict(credential=dict(name='VNC-Testzugang', serverId=server, secret='vnc-pass'))
            )
            credential = rpc.call(
                'save-credential',
                dict(
                    credential=dict(name='Gemeinsamer Testzugang', serverId=server, secret='ui-team-artificial-secret')
                ),
            )
            rpc.call(
                'save-vnc-profile',
                dict(
                    id=server,
                    profile=dict(
                        transport='direct',
                        host='127.0.0.1',
                        port=fixtures.vnc.getsockname()[1],
                        gatewayId='',
                        credentialId=vnc_credential,
                    ),
                ),
            )
        finally:
            rpc.close()
        logs = []
        for role, directory, theme in [('owner', owner_dir, 'light'), ('member', member_dir, 'dark')]:
            config = Path(directory) / 'scenario.json'
            config.write_text(
                json.dumps(
                    dict(
                        role=role,
                        mailbox=str(mailbox),
                        output=str(output),
                        server=server,
                        credential=credential,
                        address=f'http://127.0.0.1:{port}/',
                        bootstrap=(lab / 'coordinator/bootstrap.token').read_text(),
                        fingerprint='SHA256:'
                        + base64.b64encode(hashlib.sha256(fixtures.key.asbytes()).digest()).decode().rstrip('='),
                    )
                )
            )
            config.chmod(0o600)
            env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_UI_')}
            env.update(
                ITOP_DATA_DIR=directory,
                ITOP_BACKEND=str(args.backend.resolve()),
                ITOP_UI_TEAM_CONFIG=str(config),
                ITOP_UI_SHOT=str(output / 'unused.png'),
                ITOP_UI_THEME=theme,
                ITOP_UI_VIEW='team-live',
            )
            # X11 stops delivering frames to a completely covered window.
            if role == 'member':
                env['ITOP_UI_OFFSET_WINDOW'] = '1'
            log = (output / (role + '.log')).open('w')
            logs.append(log)
            child = subprocess.Popen([str(args.frontend.resolve())], env=env, stdout=log, stderr=subprocess.STDOUT)
            children.append(child)
        deadline = time.monotonic() + 170
        while any(child.poll() is None for child in children[1:]):
            for role, child in zip(['owner', 'member'], children[1:]):
                assert child.poll() in (None, 0), f'{role} frontend failed; see {output / (role + ".log")}'
            assert time.monotonic() < deadline, 'Two-frontend acceptance timed out'
            time.sleep(0.1)
        reports = {role: json.loads((mailbox / (role + '-result.json')).read_text()) for role in ['owner', 'member']}
        assert all(value for report in reports.values() for value in report.values()), reports
        for _ in range(50):
            if not fixtures.clients and all(p.poll() is not None for p in fixtures.processes):
                break
            time.sleep(0.1)
        assert not fixtures.clients and all(p.poll() is not None for p in fixtures.processes), (
            'Every SSH/VNC session must close'
        )
        assert fixtures.authenticated >= 1, 'Real VNC password authentication required'
        reports['loopbackEndpointsClosed'] = True
        reports['actualVncAuthentications'] = fixtures.authenticated
        (output / 'result.json').write_text(json.dumps(reports, indent=2) + '\n')
        print(
            'PASS two native frontends: create/join, roles, 15/30-second code privacy, keyboard forms, background updates, conflict merge, actual SSH/VNC, context teardown and revocation',
            flush=True,
        )
        for log in logs:
            log.close()
finally:
    for child in children:
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
    fixtures.close()

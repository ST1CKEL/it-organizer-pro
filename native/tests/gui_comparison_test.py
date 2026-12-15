"""Exercise actual comparison paging and batch submission against a loopback coordinator."""

import argparse
import copy
import json
import os
import socket
import subprocess
import tempfile
import time
import urllib.request
import uuid
from pathlib import Path

from catalog_mcp_test import Rpc


def run():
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
    children = []
    try:
        with (
            tempfile.TemporaryDirectory(prefix='itop-ui-comparison-lab-') as lab_dir,
            tempfile.TemporaryDirectory(prefix='itop-ui-comparison-owner-') as owner_dir,
            tempfile.TemporaryDirectory(prefix='itop-ui-comparison-member-') as member_dir,
            (output / 'coordinator.log').open('w') as service_log,
        ):
            lab = Path(lab_dir)
            with socket.socket() as reserve:
                reserve.bind(('127.0.0.1', 0))
                port = reserve.getsockname()[1]
            address = f'http://127.0.0.1:{port}/'
            service = subprocess.Popen(
                [
                    str(dotnet),
                    str(root / 'native/team/service/bin/Debug/net10.0/Organizer.Team.Service.dll'),
                    '--urls',
                    address,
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
                    with urllib.request.urlopen(address + 'health', timeout=1) as response:
                        assert response.status == 200
                    break
                except OSError:
                    assert time.monotonic() < deadline, 'Coordinator failed to start'
                    time.sleep(0.05)
            owner = Rpc([str(args.backend.resolve()), '--data-dir', owner_dir])
            member = Rpc([str(args.backend.resolve()), '--data-dir', member_dir])
            try:
                for rpc in (owner, member):
                    rpc.call('unlock', dict(password='ui-test-passphrase-only', create=True))
                note_ids = [uuid.uuid4().hex for _ in range(110)]
                owner.call(
                    'save-server',
                    dict(
                        server=dict(
                            name='Vergleichsprüfung',
                            host='192.0.2.10',
                            protocol='HTTPS',
                            notes=[
                                dict(
                                    id=ident,
                                    title=f'Notiz {i}',
                                    text='Original ' + ('Grüße € 漢字 🔑\n' * 1500 if i == 0 else str(i)),
                                )
                                for i, ident in enumerate(note_ids)
                            ],
                        )
                    ),
                )
                profile = owner.call('team-prepare')
                owner.call(
                    'team-create',
                    dict(
                        profileId=profile['id'],
                        address=address,
                        name='Vergleichslabor',
                        memberName='Verwaltung',
                        bootstrap=(lab / 'coordinator/bootstrap.token').read_text(),
                        shareLocal=True,
                        confirmed=True,
                    ),
                )
                owner.call('team-select', dict(id=profile['id']))

                def edit(rpc, method, values):
                    context = rpc.call('snapshot')['context']
                    return rpc.call(method, dict(values, contextId=context['id'], baseRevision=context['revision']))

                peer = member.call('team-prepare')
                edit(
                    owner,
                    'team-invite',
                    dict(name='Bearbeitung', recipient=peer['recipient'], role='editor', hours=24, confirmed=True),
                )
                invitation = owner.call('snapshot')['context']['invitations'][0]
                code = owner.call('team-invitation-code', dict(id=invitation['id']))
                member.call('team-join', dict(profileId=peer['id'], invitation=code))
                member.call('team-select', dict(id=peer['id']))
                owner.call('team-refresh')
                base = member.call('snapshot')
                context = base['context']
                lease = member.call(
                    'team-edit-begin', dict(contextId=context['id'], baseRevision=context['revision'], requestId=123)
                )
                mine = copy.deepcopy(base['servers'][0])
                theirs = copy.deepcopy(mine)
                for i, (local, remote) in enumerate(zip(mine['notes'], theirs['notes'])):
                    local['text'] = 'Entwurf ' + ('Grüße € 漢字 🔑\n' * 1500 if i == 0 else f'Notiz {i}')
                    remote['text'] = f'Gemeinsam Notiz {i}'
                edit(owner, 'save-server', dict(server=theirs))
                response = member.request(
                    'save-server',
                    dict(
                        server=mine,
                        contextId=context['id'],
                        baseRevision=context['revision'],
                        editToken=lease['editToken'],
                    ),
                )
                assert not response['ok'], 'Stale draft must remain pending for comparison'
                assert member.call('snapshot')['context']['pending'] == 'write', response
            finally:
                owner.close()
                member.close()
            config = Path(member_dir) / 'scenario.json'
            config.write_text(json.dumps(dict(profile=peer['id'], longNote=note_ids[0], output=str(output))))
            config.chmod(0o600)
            env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_UI_')}
            env.update(
                ITOP_DATA_DIR=member_dir,
                ITOP_BACKEND=str(args.backend.resolve()),
                ITOP_UI_COMPARISON_CONFIG=str(config),
                ITOP_UI_SHOT=str(output / 'unused.png'),
                ITOP_UI_THEME='dark',
                ITOP_UI_VIEW='comparison-live',
            )
            with (output / 'frontend.log').open('w') as log:
                child = subprocess.Popen([str(args.frontend.resolve())], env=env, stdout=log, stderr=subprocess.STDOUT)
                children.append(child)
                assert child.wait(timeout=160) == 0, 'Comparison frontend failed; inspect frontend.log'
            report = json.loads((output / 'result.json').read_text())
            assert report and all(report.values()), report
            print(
                'PASS actual comparison: 110 conflicts, paging in both directions, full Unicode text and multiple choice batches',
                flush=True,
            )
    finally:
        for child in children:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()


if __name__ == '__main__':
    run()

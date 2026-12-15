"""Actual packaged backends over stdio, with a real coordinator and delayed HTTP commit."""

import argparse
import http.client
import http.server
import json
import os
import queue
import socket
import subprocess
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
parser = argparse.ArgumentParser()
parser.add_argument('backend', type=Path)
parser.add_argument('--service', type=Path, help='Use a self-contained packaged coordinator instead of the SDK build')
parser.add_argument(
    '--dotnet', default=os.environ.get('ITOP_DOTNET', str(Path.home() / '.local/share/it-organizer-dev/dotnet/dotnet'))
)
args = parser.parse_args()
backend = args.backend.resolve()
service_dll = ROOT / 'native/team/service/bin/Debug/net10.0/Organizer.Team.Service.dll'
count = 0


def check(condition, name):
    global count
    assert condition, name
    count += 1
    print('PASS packaged team RPC', name, flush=True)


class Rpc:
    def __init__(self, folder):
        env = dict(os.environ)
        env.pop('DOTNET_ROOT', None)
        env['DOTNET_MULTILEVEL_LOOKUP'] = '0'
        self.p = subprocess.Popen(
            [str(backend), '--data-dir', str(folder)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            env=env,
        )
        self.guard = threading.Lock()
        self.pending = {}
        self.serial = 0
        self.notes = []
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.p.stdout:
            value = json.loads(line)
            if 'notification' in value:
                self.notes.append(value['notification'])
                continue
            with self.guard:
                waiter = self.pending.get(value.get('id'))
            if waiter:
                waiter.put(value)

    def send(self, method, params=None):
        with self.guard:
            self.serial += 1
            ident = self.serial
            self.pending[ident] = queue.Queue()
            self.p.stdin.write(json.dumps(dict(id=ident, method=method, args=params or {})) + '\n')
            self.p.stdin.flush()
            return ident

    def wait(self, ident, timeout=10):
        try:
            return self.pending[ident].get(timeout=timeout)
        finally:
            with self.guard:
                self.pending.pop(ident, None)

    def call(self, method, params=None, timeout=10):
        result = self.wait(self.send(method, params), timeout)
        assert result['ok'], result
        return result['result']

    def edit(self, method, params):
        context = self.call('snapshot')['context']
        return self.call(method, dict(params, contextId=context['id'], baseRevision=context['revision']))

    def close(self):
        self.p.stdin.close()
        try:
            self.p.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()
        assert self.p.returncode == 0, self.p.stderr.read()
        self.p.stdout.close()
        self.p.stderr.close()


with tempfile.TemporaryDirectory(prefix='itop-packaged-team-rpc-') as folder:
    root = Path(folder)
    with socket.socket() as reserve:
        reserve.bind(('127.0.0.1', 0))
        port = reserve.getsockname()[1]
    service_command = [str(args.service.resolve())] if args.service else [args.dotnet, str(service_dll)]
    service_env = dict(os.environ)
    if args.service:
        service_env.pop('DOTNET_ROOT', None)
        service_env['DOTNET_MULTILEVEL_LOOKUP'] = '0'
    service = subprocess.Popen(
        [
            *service_command,
            '--urls',
            f'http://127.0.0.1:{port}',
            '--data-dir',
            str(root / 'service'),
            '--Logging:LogLevel:Default',
            'None',
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env=service_env,
    )
    clients = []
    pause = threading.Event()
    entered = threading.Event()
    release = threading.Event()
    committed = threading.Event()

    class Proxy(http.server.BaseHTTPRequestHandler):
        protocol_version = 'HTTP/1.1'

        def log_message(self, *_):
            pass

        def forward(self):
            length = int(self.headers.get('Content-Length', '0'))
            assert 0 <= length <= 56_000_000
            body = self.rfile.read(length)
            delayed = self.command == 'PUT' and pause.is_set()
            if delayed:
                pause.clear()
                entered.set()
                assert release.wait(10), 'No release for delayed test request'
            connection = http.client.HTTPConnection('127.0.0.1', port, timeout=10)
            try:
                headers = {
                    name: self.headers[name]
                    for name in ['Authorization', 'If-Match', 'Content-Type']
                    if name in self.headers
                }
                connection.request(self.command, self.path, body=body or None, headers=headers)
                response = connection.getresponse()
                data = response.read(56_000_001)
                assert len(data) <= 56_000_000
                self.send_response(response.status)
                for name in ['ETag', 'Content-Type', 'Cache-Control']:
                    value = response.getheader(name)
                    if value:
                        self.send_header(name, value)
                self.send_header('Content-Length', str(len(data)))
                try:
                    self.end_headers()
                    self.wfile.write(data)
                except (BrokenPipeError, ConnectionResetError):
                    pass  # Intentional late response after the native client cancelled.
                if delayed and response.status == 200:
                    committed.set()
            finally:
                connection.close()

        do_GET = forward
        do_POST = forward
        do_PUT = forward

    proxy = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Proxy)
    threading.Thread(target=proxy.serve_forever, daemon=True).start()
    address = f'http://127.0.0.1:{proxy.server_port}/'
    try:
        deadline = time.monotonic() + 15
        while True:
            try:
                with urllib.request.urlopen(f'http://127.0.0.1:{port}/health', timeout=1) as response:
                    assert response.status == 200
                break
            except OSError:
                assert time.monotonic() < deadline, 'Coordinator failed to start'
                time.sleep(0.05)
        alice = Rpc(root / 'alice')
        clients.append(alice)
        bob = Rpc(root / 'bob')
        clients.append(bob)
        for client in clients:
            client.call('unlock', dict(password='packaged-team-master-passphrase', create=True))
        a = alice.call('team-prepare')
        b = bob.call('team-prepare')
        alice.call(
            'team-create',
            dict(
                profileId=a['id'],
                address=address,
                name='Packaged workspace',
                memberName='Alice',
                bootstrap=(root / 'service/bootstrap.token').read_text(),
                shareLocal=False,
            ),
        )
        alice.call('team-select', dict(id=a['id']))
        alice.edit('team-invite', dict(name='Bob', recipient=b['recipient'], role='editor', hours=24, confirmed=True))
        invitation = alice.call('snapshot')['context']['invitations'][0]
        code = alice.call('team-invitation-code', dict(id=invitation['id']))
        bob.call('team-join', dict(profileId=b['id'], invitation=code))
        bob.call('team-select', dict(id=b['id']))
        check(
            bob.call('snapshot')['context']['role'] == 'editor',
            'two self-contained backend processes create and join a shared vault',
        )
        sid = bob.edit('save-server', dict(server=dict(name='RPC shared server', host='192.0.2.90')))
        alice.call('team-refresh')
        check(
            alice.call('snapshot')['servers'][0]['id'] == sid,
            'ordered shared mutations are visible through the other real stdio client',
        )
        check(
            'workspace-changed' in alice.notes and 'workspace-changed' in bob.notes,
            'real context notifications are emitted on selection',
        )
        snapshot = bob.call('snapshot')
        server = snapshot['servers'][0]
        server['purpose'] = 'committed after cancellation'
        pause.set()
        pending = bob.send(
            'save-server', dict(server=server, contextId=b['id'], baseRevision=snapshot['context']['revision'])
        )
        assert entered.wait(5), 'No live shared write reached proxy'
        started = time.monotonic()
        check(
            bob.call('status', timeout=2)['workspace']['unlocked'],
            'status responds while a real stdio write awaits HTTP acknowledgement',
        )
        bob.call('lock', timeout=2)
        check(time.monotonic() - started < 2, 'real lock RPC bypasses the blocked mutation queue')
        check(
            not bob.wait(pending, timeout=3)['ok'],
            'blocked mutation reports cancellation through its original request ID',
        )
        release.set()
        assert committed.wait(5), 'Delayed service commit did not complete'
        check(
            not bob.call('status')['workspace']['unlocked'] and 'locked' in bob.notes,
            'late successful service response cannot repopulate the locked backend',
        )
        bob.call('unlock', dict(password='packaged-team-master-passphrase'))
        bob.call('team-select', dict(id=b['id']))
        before_retry = bob.call('snapshot')
        check(
            before_retry['context']['pending'] == 'write'
            and before_retry['servers'][0]['purpose'] == 'committed after cancellation',
            'new unlock sees committed remote data and the durable unconfirmed operation',
        )
        bob.call('team-retry')
        after_retry = bob.call('snapshot')
        check(
            after_retry['context']['pending'] == ''
            and after_retry['context']['revision'] == before_retry['context']['revision'],
            'idempotent recovery confirms a lost response without a second commit',
        )
        alice.call('team-refresh')
        history = alice.call('team-history')
        source = snapshot['context']['revision']
        check(
            source in {item['revision'] for item in history['entries']} and 'ciphertext' not in history,
            'history lists earlier revisions without encrypted payloads',
        )
        grant = alice.call(
            'grant-read',
            dict(label='Scoped read', scopes=['search'], serverId=sid, serverIds=[sid], confirmed=True),
        )
        alice.edit('team-restore-revision', dict(revision=source, confirmed=True))
        bob.call('team-refresh')
        check(
            not Path(grant['profile']).exists()
            and bob.call('snapshot')['servers'][0]['purpose'] == ''
            and bob.call('snapshot')['context']['revision'] == history['revision'] + 1,
            'restore invalidates local grants and publishes data for current members',
        )
        member_grant = bob.call(
            'grant-read',
            dict(label='Member read', scopes=['search'], serverId=sid, serverIds=[sid], confirmed=True),
        )
        member = next(m for m in alice.call('snapshot')['context']['members'] if m['name'] == 'Bob')
        alice.edit('team-revoke-member', dict(id=member['id'], confirmed=True))
        rejected = bob.wait(bob.send('team-refresh'))
        check(
            not rejected['ok']
            and bob.call('snapshot')['context']['connection'] == 'revoked'
            and not Path(member_grant['profile']).exists(),
            'revocation reaches the second packaged backend',
        )
        check(
            'token' not in json.dumps(alice.call('snapshot')).lower()
            and 'AGE-SECRET' not in json.dumps(bob.call('snapshot')),
            'normal packaged replies contain no team access credentials',
        )
        print(f'Packaged team RPC: {count} checks passed.', flush=True)
    finally:
        release.set()
        for client in clients:
            client.close()
        proxy.shutdown()
        proxy.server_close()
        service.terminate()
        try:
            service.wait(timeout=5)
        except subprocess.TimeoutExpired:
            service.kill()
            service.wait()
        service.stdout.close()
        service.stderr.close()

"""Catalog imports through real stdio MCP and same-user pipe; temporary vault only."""

import concurrent.futures
import copy
import json
import os
import queue
import subprocess
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BACKEND = Path(
    os.environ.get(
        'ITOP_TEST_BACKEND',
        ROOT / ('native/backend/bin/Debug/net10.0/Organizer.Backend' + ('.exe' if os.name == 'nt' else '')),
    )
)
ENV = dict(os.environ)
if 'DOTNET_ROOT' not in ENV:
    for candidate in [Path.home() / '.dotnet', Path.home() / '.local/share/it-organizer-dev/dotnet']:
        if (candidate / 'dotnet').is_file():
            ENV['DOTNET_ROOT'] = str(candidate)
            break


class Rpc:
    def __init__(self, args):
        self.p = subprocess.Popen(
            args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=ENV
        )
        self.waiters = {}
        self.serial = 0
        self.guard = threading.Lock()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.p.stdout:
            response = json.loads(line)
            waiter = self.waiters.get(response.get('id'))
            if waiter:
                waiter.put(response)

    def request(self, method, args=None, mcp=False):
        with self.guard:
            self.serial += 1
            ident = self.serial
            waiter = queue.Queue()
            self.waiters[ident] = waiter
            request = dict(id=ident, method=method)
            request.update(dict(jsonrpc='2.0', params=args or {}) if mcp else dict(args=args or {}))
            self.p.stdin.write(json.dumps(request) + '\n')
            self.p.stdin.flush()
        try:
            return waiter.get(timeout=15)
        finally:
            self.waiters.pop(ident, None)

    def call(self, method, args=None):
        result = self.request(method, args)
        assert result['ok'], result
        return result['result']

    def close(self):
        self.p.stdin.close()
        try:
            self.p.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()
        self.p.stderr.close()
        self.p.stdout.close()


count = 0


def check(condition, message):
    global count
    assert condition, message
    count += 1
    print('PASS', message, flush=True)


def tool(mcp, name, args=None):
    return mcp.request('tools/call', dict(name=name, arguments=args or {}), True)


def content(response):
    assert 'result' in response, response
    return json.loads(response['result']['content'][0]['text'])


def preview(mcp, batch):
    return content(tool(mcp, 'catalog_preview_import', {'batch': batch}))['previewId']


def check_shared_profile(profile, mcp):
    def ping_series(peer):
        ids = range(peer * 8 + 1, (peer + 1) * 8 + 1)
        requests = [json.dumps(dict(jsonrpc='2.0', id=i, method='ping')) for i in ids]
        completed = subprocess.run(
            [str(BACKEND), '--mcp', profile],
            input='\n'.join(requests) + '\n',
            capture_output=True,
            text=True,
            env=ENV,
            check=True,
            timeout=15,
        )
        responses = [json.loads(line) for line in completed.stdout.splitlines()]
        expected = [dict(jsonrpc='2.0', id=i, result={}) for i in ids]
        assert sorted(responses, key=lambda response: response['id']) == expected, responses

    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(ping_series, range(3)))
    response = mcp.request('ping', mcp=True)
    check(
        response == dict(jsonrpc='2.0', id=mcp.serial, result={}),
        'shared catalog profile answers concurrent clients and a subsequent ping',
    )


def pending(rpc):
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        items = rpc.call('status')['broker']['pending']
        if items:
            return items[0]
        time.sleep(0.02)
    raise AssertionError('No catalog approval displayed')


def apply(rpc, mcp, ident, allow=True, mutate=None):
    with concurrent.futures.ThreadPoolExecutor() as pool:
        task = pool.submit(tool, mcp, 'catalog_apply_import', {'previewId': ident})
        approval = pending(rpc)
        check(approval['kind'] == 'catalog', 'catalog approval distinguished from remote command')
        if mutate:
            mutate()
        rpc.call('approve', dict(id=approval['id'], allow=allow))
        return task.result(10)


def run():
    with tempfile.TemporaryDirectory(prefix='itop-catalog-mcp-') as directory:
        folder = Path(directory)
        subprocess.run(['ssh-keygen', '-q', '-t', 'ed25519', '-N', '', '-f', str(folder / 'key')], check=True)
        public = (folder / 'key.pub').read_text()
        rpc = Rpc([str(BACKEND), '--data-dir', str(folder / 'vault')])
        clients = []
        try:
            check(not rpc.request('grant-catalog', {'label': 'test'})['ok'], 'locked catalog cannot grant MCP access')
            rpc.call('unlock', dict(password='catalog-test-master-passphrase', create=True))

            def grant():
                result = rpc.call('grant-catalog', dict(label='Catalog integration test', minutes=1))
                client = Rpc([str(BACKEND), '--mcp', result['profile']])
                clients.append(client)
                return result, client

            g, mcp = grant()
            check(rpc.call('snapshot')['servers'] == [], 'catalog grant works without a server or SSH key')
            check_shared_profile(g['profile'], mcp)
            tools = mcp.request('tools/list', {}, True)['result']['tools']
            check(
                {t['name'] for t in tools} == {'catalog_preview_import', 'catalog_apply_import'},
                'catalog tools exclude SSH commands and secret access',
            )
            denied = dict(code=-32000, message='Anfrage abgelehnt, ungültig oder abgelaufen.')
            check(tool(mcp, 'diagnostics').get('error') == denied, 'catalog grant cannot run remote diagnostics')
            check(
                tool(mcp, 'request_change', {'command': 'true'}).get('error') == denied,
                'catalog grant cannot request remote commands',
            )
            check(tool(mcp, 'server_context').get('error') == denied, 'catalog grant cannot impersonate a server grant')
            batch = dict(
                keys=[dict(id='inventory-key', name='Artificial test key', publicKey=public)],
                servers=[
                    dict(
                        id='inventory-server',
                        name='Artificial server',
                        host='192.0.2.21',
                        port=51122,
                        user='root',
                        keyId='inventory-key',
                        notes=[dict(id='inventory-note', title='Inventory', text='Observed service metadata')],
                    )
                ],
            )
            ident = preview(mcp, batch)
            check(not rpc.call('snapshot')['servers'], 'preview does not persist servers or public keys')
            other_grant, other = grant()
            check(
                'error' in tool(other, 'catalog_apply_import', {'previewId': ident}),
                'preview bound to its originating grant',
            )
            rejected = apply(rpc, mcp, ident, False, mutate=lambda: rpc.call('revoke', {'id': other_grant['id']}))
            check('error' in rejected and not rpc.call('snapshot')['servers'], 'denial writes no imported data')
            check(
                'error' in tool(mcp, 'catalog_apply_import', {'previewId': ident}), 'denied preview cannot be replayed'
            )
            ident = preview(mcp, batch)
            result = apply(rpc, mcp, ident)
            check(content(result)['saved'], 'approved import writes through the real MCP pipe')
            snapshot = rpc.call('snapshot')
            server = snapshot['servers'][0]
            check(
                len(snapshot['servers']) == len(snapshot['keys']) == 1 and server['keyId'] == snapshot['keys'][0]['id'],
                'server and public-key association imported atomically',
            )
            check(not snapshot['privateKeyIds'], 'public-key import does not invent private key material')
            check(
                'Artificial server' not in (folder / 'vault/workspace.itvault').read_text(),
                'MCP imports encrypted at rest',
            )
            check(
                'error' in tool(mcp, 'catalog_apply_import', {'previewId': ident}),
                'successful preview cannot be replayed',
            )
            server['repositories'] = [
                dict(
                    id='existing-repo',
                    name='Preserved repo',
                    remote='git@example.com:team/repo.git',
                    path='/srv/repo',
                    branch='main',
                    keyId='',
                    account='git',
                    notes='Preserve',
                )
            ]
            server['notes'].append(
                dict(id='manual-note', title='Manual note', text='Must remain', source='Manual', date='2026-01-01')
            )
            server['guacamoleUrl'] = 'https://desktop.example.org/guacamole/#/client/MQBjAG15c3Fs'
            rpc.call('save-server', {'server': server})
            seed = 'GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ'
            private = dict(name='Private marker', serverId=server['id'], secret='private-history-marker', totp=seed)
            private['id'] = rpc.call('save-credential', {'credential': private})
            rpc.call('save-credential', {'credential': dict(private, secret='do-not-expose-token-marker')})
            repeat = copy.deepcopy(batch)
            repeat['keys'][0]['id'] = 'same-fingerprint-other-id'
            for field in ('host', 'port', 'user', 'keyId'):
                del repeat['servers'][0][field]
            repeat['servers'][0]['os'] = 'Debian 13'
            changes = content(tool(mcp, 'catalog_preview_import', {'batch': repeat}))
            applied = content(apply(rpc, mcp, changes['previewId']))
            snap = rpc.call('snapshot')
            saved = snap['servers'][0]
            check(
                len(snap['servers']) == len(snap['keys']) == 1 and len(saved['notes']) == 2,
                'repeated import deduplicates server, fingerprint and note IDs',
            )
            check(
                saved['repositories'][0]['id'] == 'existing-repo' and len(snap['credentials']) == 1,
                'import preserves repositories, manual notes and credentials',
            )
            blocked = [tool(mcp, 'catalog_list'), tool(mcp, 'catalog_get_server', {'serverId': server['id']})]
            check(all(item.get('error') == denied for item in blocked), 'catalog read operations fail closed')
            all_output = json.dumps(blocked)
            check(
                set(changes) == {'previewId', 'expiresInSeconds'} and applied == {'saved': True},
                'catalog diff and old values stay in the local approval dialog',
            )
            check(
                all(
                    value not in json.dumps([changes, applied, blocked])
                    for value in (
                        'Must remain',
                        'Artificial server',
                        '192.0.2.21',
                        'Inventory',
                        'Preserved repo',
                        public,
                    )
                ),
                'catalog results omit stored names, notes, hosts, repositories and public keys',
            )
            check(
                'do-not-expose-token-marker' not in all_output and 'PRIVATE KEY' not in all_output,
                'catalog read tools exclude stored secrets',
            )
            output = all_output + json.dumps([changes, applied, tools])
            check(
                all(
                    marker not in output for marker in (seed, 'private-history-marker', 'credentialHealth', 'totp-code')
                ),
                'catalog cannot see authenticator seeds, previous passwords or credential health',
            )
            check(
                'guacamoleUrl' not in output
                and 'desktop.example.org' not in output
                and saved['guacamoleUrl'] == server['guacamoleUrl'],
                'catalog reads, previews and updates preserve the Guacamole link without exposing it',
            )
            bad = copy.deepcopy(batch)
            bad['servers'][0]['guacamoleUrl'] = 'https://other.example.org/'
            check(
                'error' in tool(mcp, 'catalog_preview_import', {'batch': bad}),
                'the catalog cannot set a Guacamole link',
            )
            unchanged = content(tool(mcp, 'catalog_preview_import', {'batch': repeat}))
            check(
                set(unchanged) == {'previewId', 'expiresInSeconds'},
                'identical import does not disclose equality to the client',
            )
            content(apply(rpc, mcp, unchanged['previewId']))
            check(
                rpc.call('snapshot')['servers'][0]['history'] == saved['history'],
                'identical import produces no metadata changes',
            )
            patch = dict(servers=[dict(id=server['id'], purpose='Edit by ID')])
            content(apply(rpc, mcp, preview(mcp, patch)))
            before = rpc.call('snapshot')['servers'][0]
            check(
                before['purpose'] == 'Edit by ID' and before['host'] == server['host'],
                'updates by ID can omit every existing field',
            )
            for changed in (
                dict(host='elsewhere.invalid'),
                dict(port=22),
                dict(user='other'),
                dict(protocol='RDP'),
                dict(host=server['host']),
                dict(port=server['port']),
                dict(user=server['user']),
                dict(keyId=server['keyId']),
            ):
                batch_with_redirect = dict(servers=[dict(id=server['id'], **changed)])
                check(
                    tool(mcp, 'catalog_preview_import', {'batch': batch_with_redirect}).get('error') == denied,
                    'existing SSH endpoint and user cannot be redirected',
                )
            ident = preview(
                mcp,
                dict(servers=[dict(id='inventory-server', name='Artificial server', os='Should not commit')]),
            )
            result = apply(rpc, mcp, ident, mutate=lambda: rpc.call('favorite', {'id': server['id']}))
            check(
                'error' in result and rpc.call('snapshot')['servers'][0]['os'] == before['os'],
                'concurrent catalog edit invalidates approved stale preview',
            )
            bad = copy.deepcopy(batch)
            bad['privateKeys'] = {'secret': 'forbidden'}
            check(
                'error' in tool(mcp, 'catalog_preview_import', {'batch': bad}),
                'private-key fields rejected rather than silently accepted',
            )
            bad = copy.deepcopy(batch)
            bad['keys'][0]['publicKey'] = '-----BEGIN OPENSSH PRIVATE KEY-----'
            check(
                'error' in tool(mcp, 'catalog_preview_import', {'batch': bad}),
                'private material rejected in public-key field',
            )
            bad = copy.deepcopy(batch)
            bad['servers'].append(dict(bad['servers'][0]))
            check(
                'error' in tool(mcp, 'catalog_preview_import', {'batch': bad}), 'duplicate incoming server IDs rejected'
            )
            rdp = dict(id='rdp-server', name='Other server', host='192.0.2.22', protocol='RDP')
            content(apply(rpc, mcp, preview(mcp, dict(servers=[rdp]))))
            stored = rpc.call('snapshot')['servers'][1]
            check(stored['port'] == 3389, 'a new RDP server defaults to port 3389')
            alias = dict(rdp, id='other-id', name='Renamed server')
            matched = content(tool(mcp, 'catalog_preview_import', {'batch': dict(servers=[alias])}))
            check(
                set(matched) == {'previewId', 'expiresInSeconds'} and rdp['id'] not in json.dumps(matched),
                'endpoint reuse cannot discover the existing RDP ID',
            )
            rpc.call('save-server', {'server': dict(stored, port=3399)})
            pin = 'B' * 64
            rpc.call('save-rdp-profile', dict(id=rdp['id'], fingerprint=pin))
            changes = content(
                tool(mcp, 'catalog_preview_import', {'batch': dict(servers=[dict(id=rdp['id'], os='Windows')])})
            )
            applied = content(apply(rpc, mcp, changes['previewId']))
            detail = tool(mcp, 'catalog_get_server', {'serverId': rdp['id']})
            output = json.dumps([changes, applied, detail, tool(mcp, 'catalog_list')])
            check(
                pin not in output
                and 'gatewayCredentialId' not in output
                and rpc.call('snapshot')['servers'][1]['rdp']['fingerprint'] == pin,
                'RDP settings are preserved and private across catalog operations',
            )
            for edited in (dict(rdp, rdp={}), dict(rdp, host='other.example.org')):
                check(
                    'error' in tool(mcp, 'catalog_preview_import', {'batch': dict(servers=[edited])}),
                    'catalog cannot replace a bound RDP endpoint or profile',
                )
            check(rpc.call('snapshot')['servers'][1]['port'] == 3399, 'an RDP update preserves a custom port')
            bad = dict(servers=[dict(id=server['id'], name='Other server', host=rdp['host'])])
            check(
                'error' in tool(mcp, 'catalog_preview_import', {'batch': bad}),
                'conflicting ID and name cannot overwrite another server',
            )
            bad = dict(servers=[dict(id='another-id', name='Bad port', host='192.0.2.23', port=70000)])
            check(
                'error' in tool(mcp, 'catalog_preview_import', {'batch': bad}),
                'invalid target rejected before any partial persistence',
            )
            ident = preview(mcp, repeat)
            with concurrent.futures.ThreadPoolExecutor() as pool:
                task = pool.submit(tool, mcp, 'catalog_apply_import', {'previewId': ident})
                pending(rpc)
                rpc.call('revoke', {'id': g['id']})
                check('error' in task.result(10), 'revocation cancels pending catalog approval')
            check('error' in tool(mcp, 'catalog_list'), 'revoked grant cannot read catalog')
            g, mcp = grant()
            ident = preview(mcp, repeat)
            with concurrent.futures.ThreadPoolExecutor() as pool:
                task = pool.submit(tool, mcp, 'catalog_apply_import', {'previewId': ident})
                pending(rpc)
                rpc.call('lock')
                check('error' in task.result(10), 'locking cancels pending import')
            check(not Path(g['profile']).exists(), 'locking removes catalog credential profile')
            rpc.call('unlock', dict(password='catalog-test-master-passphrase'))
            check(len(rpc.call('snapshot')['servers']) == 2, 'imported data survives encrypted vault reload')
        finally:
            for client in clients:
                client.close()
            rpc.close()
    print(f'{count} catalog MCP checks passed.')


if __name__ == '__main__':
    run()

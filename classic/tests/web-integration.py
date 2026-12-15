#!/usr/bin/env python3
"""Real HTTP checks using isolated data and generated test keys. No production data."""

import base64
import concurrent.futures
import hashlib
import json
import os
import pathlib
import secrets
import shutil
import subprocess
import tempfile
import time
import urllib.error
import urllib.request

root = pathlib.Path(__file__).resolve().parent.parent  # classic/
checks = []
with tempfile.TemporaryDirectory(prefix='organizer-http-') as tmp:
    folder = pathlib.Path(tmp)
    data = folder / 'data'
    data.mkdir()
    runtime = pathlib.Path(tempfile.mkdtemp(prefix='organizer-http-', dir='/dev/shm'))
    code = secrets.token_hex(32)
    password = 'http-test-master-passphrase'
    origin = 'http://127.0.0.1:18841'
    cookie = ''
    proc = None
    env = {
        **os.environ,
        'IT_ORGANIZER_DATA': str(data),
        'IT_ORGANIZER_RUNTIME': str(runtime),
        'IT_ORGANIZER_ORIGIN': origin,
        'IT_ORGANIZER_BIND': '127.0.0.1:18841',
        'IT_ORGANIZER_STATIC': str(root / 'web/public'),
        'IT_ORGANIZER_SETUP_SHA256': hashlib.sha256(code.encode()).hexdigest(),
    }

    def start():
        global proc
        proc = subprocess.Popen(
            [str(root / 'web/target/debug/it-organizer-web')],
            env=env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
        )
        for _ in range(100):
            try:
                with urllib.request.urlopen(origin + '/api/health', timeout=1):
                    return
            except Exception:
                time.sleep(0.1)
        raise RuntimeError('HTTP-Dienst startet nicht')

    def call(command, args=None, expected=200, request_origin=None, send_cookie=True):
        global cookie
        headers = {'Content-Type': 'application/json', 'X-IT-Organizer': '1', 'Origin': request_origin or origin}
        if cookie and send_cookie:
            headers['Cookie'] = cookie
        req = urllib.request.Request(
            origin + '/api/invoke', data=json.dumps({'command': command, 'args': args or {}}).encode(), headers=headers
        )
        try:
            r = urllib.request.urlopen(req, timeout=120)
        except urllib.error.HTTPError as e:
            r = e
        body = json.loads(r.read())
        assert r.status == expected, (command, r.status, body)
        if r.headers.get('Set-Cookie'):
            cookie = r.headers['Set-Cookie'].split(';')[0]
        return body

    def value(command, args=None):
        return call(command, args)['value']

    def mcp(token, method, params=None):
        params = {} if params is None else params
        req = urllib.request.Request(
            origin + '/mcp',
            data=json.dumps({'jsonrpc': '2.0', 'id': 3, 'method': method, 'params': params}).encode(),
            headers={'Content-Type': 'application/json', 'Authorization': 'Bearer ' + token},
        )
        try:
            with urllib.request.urlopen(req, timeout=140) as r:
                return r.status, json.loads(r.read())
        except urllib.error.HTTPError as r:
            return r.code, json.loads(r.read())

    try:
        start()
        call('load_catalog', expected=401)
        call('master_status', request_origin='https://evil.example', expected=403)
        call('master_unlock', {'create': True, 'passphrase': password, 'setupCode': 'wrong'}, expected=403)
        call('master_unlock', {'create': True, 'passphrase': password, 'setupCode': code})
        assert value('master_status')['unlocked']
        assert json.loads(value('load_catalog'))['servers'] == []
        checks.append('setup-code-origin-and-master-guard')
        catalog = json.loads((root / 'src-tauri/tests/catalog-fixture.json').read_text())
        catalog['servers'][0]['name'] = 'web-test-only-record'
        subprocess.run(['ssh-keygen', '-q', '-t', 'ed25519', '-N', '', '-f', str(folder / 'testkey')], check=True)
        meta = value(
            'import_ssh_key',
            {'private': True, 'text': (folder / 'testkey').read_text(), 'filename': 'http-test-key', 'passphrase': ''},
        )
        key = {k: meta[k] for k in ['id', 'name', 'fingerprint', 'type', 'publicKey']}
        key.update(purpose='HTTP test', created='22.10.2026')
        catalog['keys'].append(key)
        catalog['servers'][0]['keyId'] = key['id']
        value('save_catalog', {'json': json.dumps(catalog)})
        assert json.loads(value('load_catalog')) == catalog
        assert not (data / 'catalog.json').exists()
        assert b'web-test-only-record' not in (data / 'workspace.itbackup').read_bytes()
        assert (data / 'master.age').exists()
        checks.append('encrypted-persistence-and-private-key-import')
        export = call('export_private_key', {'keyId': key['id'], 'passphrase': 'export-test-passphrase'})['file']
        (folder / 'exportkey').write_bytes(base64.b64decode(export['base64']))
        (folder / 'exportkey').chmod(0o600)
        subprocess.run(
            ['ssh-keygen', '-y', '-P', 'export-test-passphrase', '-f', str(folder / 'exportkey')],
            check=True,
            stdout=subprocess.DEVNULL,
        )
        checks.append('encrypted-openssh-export')
        grant = value(
            'create_agent_grant',
            {
                'serverId': catalog['servers'][0]['id'],
                'label': 'HTTP test',
                'minutes': 5,
                'scopes': ['diagnostics', 'write'],
            },
        )
        token = grant['claude']['mcpServers']['it-organizer']['headers']['Authorization'][7:]
        status, context = mcp(token, 'tools/call', {'name': 'server_context', 'arguments': {}})
        assert status == 200 and not context['result']['isError']
        assert token not in json.dumps(context) and 'PRIVATE KEY' not in json.dumps(context)
        with concurrent.futures.ThreadPoolExecutor() as pool:
            future = pool.submit(
                mcp,
                token,
                'tools/call',
                {'name': 'request_ssh_action', 'arguments': {'command': 'echo denied-http-test'}},
            )
            for _ in range(100):
                pending = value('agent_state')['pending']
                if pending:
                    break
                time.sleep(0.05)
            assert pending
            value('decide_agent_request', {'id': pending[0]['id'], 'allow': False})
            assert future.result()[1]['result']['isError']
        value('revoke_agent_grant', {'id': grant['id']})
        assert mcp(token, 'tools/list')[0] == 401
        checks.append('remote-mcp-context-human-denial-and-revocation')
        old_cookie = cookie
        call(
            'master_unlock',
            {'create': False, 'passphrase': 'incorrect-master-password'},
            expected=401,
            send_cookie=False,
        )
        assert value('master_status')['unlocked']
        value('master_lock')
        call('load_catalog', expected=401)
        checks.append('wrong-login-cannot-lock-active-session-and-logout-denies-data')
        proc.terminate()
        proc.wait()
        shutil.rmtree(runtime)
        runtime.mkdir()
        start()
        call('load_catalog', expected=401)
        value('master_unlock', {'create': False, 'passphrase': password})
        assert json.loads(value('load_catalog')) == catalog
        assert value('vault_status')['keyIds'] == [key['id']]
        checks.append('restart-requires-master-and-restores-encrypted-workspace')
        archive = call('create_full_backup', {'passphrase': 'backup-test-passphrase'})['file']
        preview = value('preview_full_backup', {'base64': archive['base64'], 'passphrase': 'backup-test-passphrase'})
        assert preview['privateKeys'] == 1
        value('restore_full_backup', {'id': preview['id'], 'newMaster': 'new-http-master-passphrase'})
        call('load_catalog', expected=401)
        call('master_unlock', {'create': False, 'passphrase': password}, expected=401)
        value('master_unlock', {'create': False, 'passphrase': 'new-http-master-passphrase'})
        assert json.loads(value('load_catalog')) == catalog
        checks.append('complete-restore-rekeys-master-and-vault-together')
        print(json.dumps({'ok': True, 'checks': checks}, ensure_ascii=False))
    finally:
        if proc:
            proc.terminate()
            proc.wait(timeout=5)
        shutil.rmtree(runtime, ignore_errors=True)

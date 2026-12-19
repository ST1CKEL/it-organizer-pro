"""Prove native MCP actions never return stored values. Synthetic workspace, no target traffic."""

import concurrent.futures
import json
import tempfile
from pathlib import Path

from catalog_mcp_test import BACKEND, Rpc, check, content, pending, tool


def run():
    with tempfile.TemporaryDirectory(prefix='itop-mcp-actions-') as directory:
        rpc = Rpc([str(BACKEND), '--data-dir', str(Path(directory) / 'vault')])
        clients = []

        def grant(method, **args):
            result = rpc.call(method, dict(label='Synthetic client', minutes=5, **args))
            client = Rpc([str(BACKEND), '--mcp', result['profile']])
            clients.append(client)
            return result, client

        def approve(client, name, args, expected_kind, allow=True):
            with concurrent.futures.ThreadPoolExecutor() as pool:
                task = pool.submit(tool, client, name, args)
                review = pending(rpc)
                check(review['kind'] == expected_kind, 'native approval identifies ' + expected_kind)
                check('private-secret' not in json.dumps(review), 'native approval never includes passwords')
                desktop = rpc.call('approve', dict(id=review['id'], allow=allow))
                response = task.result(10)
                check(not rpc.request('approve', dict(id=review['id'], allow=True))['ok'], 'approval is single use')
                check(
                    all(marker not in json.dumps(response) for marker in ('private-', '192.0.2.', 'credentialHealth')),
                    'MCP response never includes stored data',
                )
                return desktop, response

        def tools(client):
            return {t['name'] for t in client.request('tools/list', {}, True)['result']['tools']}

        try:
            rpc.call('unlock', dict(password='temporary-read-test-passphrase', create=True))
            ssh = rpc.call(
                'save-server',
                dict(
                    server=dict(
                        name='private-ssh',
                        host='192.0.2.1',
                        user='private-user',
                        notes=[dict(title='private-note', text='private-text')],
                    )
                ),
            )
            rdp = rpc.call('save-server', dict(server=dict(name='private-rdp', host='192.0.2.2', protocol='RDP')))
            vnc = dict(transport='direct', host='192.0.2.3', port=5901)
            rpc.call('save-vnc-profile', dict(id=ssh, profile=vnc))
            old = dict(label='Legacy reader', scopes=['search'], serverId=ssh, serverIds=[ssh], confirmed=True)
            check(not rpc.request('grant-read', old)['ok'], 'old read grants fail closed even with confirmation')
            for invalid in (
                dict(scopes=['connect', 'diagnostics'], protocol='SSH', serverId=ssh),
                dict(scopes=['connect'], protocol='RDP', serverId=ssh),
                dict(scopes=['connect'], protocol='VNC', serverId=rdp),
                dict(scopes=['connect'], protocol='HTTPS', serverId=rdp),
            ):
                check(not rpc.request('grant', dict(label='Invalid', **invalid))['ok'], 'invalid scope or route denied')

            for protocol, sid in [('SSH', ssh), ('RDP', rdp), ('VNC', ssh)]:
                profile, client = grant('grant', scopes=['connect'], serverId=sid, protocol=protocol)
                check(tools(client) == {'open_connection'}, 'connection-only scope for ' + protocol)
                for forbidden in ('diagnostics', 'server_context', 'catalog_list', 'vault_open', 'server_search'):
                    check('error' in tool(client, forbidden), 'no additional access via ' + forbidden)
                check('error' in tool(client, 'open_connection', dict(host='other.invalid')), 'no target override')
                _, rejected = approve(client, 'open_connection', {}, 'connect', allow=False)
                check('error' in rejected, 'local denial blocks the connection')
                desktop, result = approve(client, 'open_connection', {}, 'connect')
                check(
                    desktop['action'] == 'connect'
                    and desktop['protocol'] == protocol
                    and desktop['serverId'] == sid
                    and len(desktop['mcpBinding']) == 64
                    and content(result) == {'approved': True},
                    'only the trusted desktop receives the bound launch instruction',
                )
                mismatch = rpc.request(protocol.lower() + '-open', dict(id=sid, mcpBinding='invalid'))
                check(
                    not mismatch['ok'] and 'MCP' in mismatch['error'],
                    protocol + ' rechecks the approved route before any session starts',
                )
                if protocol == 'VNC':
                    rpc.call('save-vnc-profile', dict(id=ssh, profile=dict(vnc, host='192.0.2.4')))
                    check('error' in tool(client, 'open_connection'), 'a stale grant cannot redirect the VNC session')
                    stale = rpc.request('vnc-open', dict(id=ssh, mcpBinding=desktop['mcpBinding']))
                    check(not stale['ok'] and 'MCP' in stale['error'], 'route rechecked after approval before launch')
                rpc.call('revoke', dict(id=profile['id']))
                check('error' in tool(client, 'open_connection'), 'revocation blocks later launches')

            profile, client = grant('grant-catalog', scope='vault')
            check(tools(client) == {'vault_open', 'vault_save'}, 'vault scope does not include read or remote tools')
            for forbidden in (
                'catalog_preview_import',
                'server_context',
                'server_search',
                'open_maintenance',
                'expiring_certificates',
                'compare_servers',
                'draft_documentation',
                'approved_logs',
                'reveal-credential',
                'totp-code',
                'snapshot',
                'open_connection',
                'request_change',
            ):
                check('error' in tool(client, forbidden), 'vault cannot invoke ' + forbidden)
            create = dict(name='private-login', username='private-account', generate=True)
            _, rejected = approve(client, 'vault_save', create, 'vault-save', False)
            check('error' in rejected and not rpc.call('snapshot')['credentials'], 'denial creates no entry')
            _, result = approve(client, 'vault_save', create, 'vault-save')
            created = content(result)
            cid = created['credentialId']
            generated = rpc.call('reveal-credential', dict(id=cid))
            check(
                set(created) == {'saved', 'credentialId'}
                and len(generated) == 24
                and generated not in json.dumps(result),
                'password generated locally, caller sees only fresh opaque ID and status',
            )
            token = dict(credentialId=cid)
            desktop, response = approve(client, 'vault_open', token, 'vault')
            check(
                desktop == dict(action='vault', credentialId=cid)
                and content(response) == {'approved': True}
                and generated not in json.dumps(response),
                'vault open returns only approval status to MCP',
            )
            _, response = approve(client, 'vault_save', dict(token, name='private-new'), 'vault-save')
            check(
                content(response) == {'saved': True} and rpc.call('reveal-credential', dict(id=cid)) == generated,
                'editing metadata preserves omitted secrets',
            )
            _, response = approve(client, 'vault_save', dict(token, secret='private-secret'), 'vault-save')
            check(
                content(response) == {'saved': True}
                and rpc.call('reveal-credential', dict(id=cid)) == 'private-secret'
                and len(rpc.call('snapshot')['credentialHealth'][cid]['history']) == 1,
                'secret replacement preserves local password history without releasing it',
            )
            audit = rpc.call('snapshot')['audit']
            check(
                {('vault_open', 'approved'), ('vault_save', 'approved'), ('vault_save', 'denied')}
                <= {(event['action'], event['result']) for event in audit if 'Passwortmanager' in event['client']}
                and 'private-' not in json.dumps(audit)
                and generated not in json.dumps(audit),
                'audit distinguishes vault actions and excludes credentials',
            )
            for change in (
                dict(serverId=ssh),
                dict(serverIds=[rdp]),
                dict(url='https://other.invalid'),
                dict(totp='private-seed'),
                dict(passwordHistory=[]),
                dict(generate=True, secret='private-secret'),
            ):
                check(
                    'error' in tool(client, 'vault_save', dict(token, name='private', **change)),
                    'sensitive and conflicting changes refused',
                )
            with concurrent.futures.ThreadPoolExecutor() as pool:
                task = pool.submit(tool, client, 'vault_save', dict(token, generate=True))
                review = pending(rpc)
                rpc.call('save-credential', dict(credential=dict(id=cid, name='private-local', secret='private-new')))
                rpc.call('approve', dict(id=review['id'], allow=True))
                check(
                    'error' in task.result(10) and rpc.call('reveal-credential', dict(id=cid)) == 'private-new',
                    'stale approval cannot overwrite a concurrent local edit',
                )
                task = pool.submit(tool, client, 'vault_open', token)
                pending(rpc)
                rpc.call('lock')
                check(
                    'error' in task.result(10) and not Path(profile['profile']).exists(),
                    'lock cancels the vault approval and removes its client profile',
                )
        finally:
            for client in clients:
                client.close()
            rpc.close()


if __name__ == '__main__':
    run()

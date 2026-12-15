"""Scoped MCP reads through the real stdio client and broker. Local synthetic vault only."""

import concurrent.futures
import json
import tempfile
from datetime import date, timedelta
from pathlib import Path

from catalog_mcp_test import BACKEND, Rpc, check, content, pending, tool


def run():
    with tempfile.TemporaryDirectory(prefix='itop-read-mcp-') as directory:
        rpc = Rpc([str(BACKEND), '--data-dir', str(Path(directory) / 'vault')])
        clients = []

        def grant(args):
            result = rpc.call('grant-read', args)
            client = Rpc([str(BACKEND), '--mcp', result['profile']])
            clients.append(client)
            return result, client

        def approve(client, name, args, allow, cancel=None):
            with concurrent.futures.ThreadPoolExecutor() as pool:
                task = pool.submit(tool, client, name, args)
                request = pending(rpc)
                check(
                    request['kind'] == 'read' and name in request['command'], 'approval identifies the requested read'
                )
                check('private-marker' not in request['command'], 'approval preview contains no secrets')
                if cancel:
                    cancel()
                else:
                    rpc.call('approve', dict(id=request['id'], allow=allow))
                response = task.result(10)
                if allow:
                    preview = json.loads(request['command'].split('\n', 1)[1])
                    check(preview == content(response), 'only the reviewed response is released')
                else:
                    check('error' in response, 'denial or revocation blocks the requested response')
                return response

        try:
            rpc.call('unlock', dict(password='temporary-read-test-passphrase', create=True))

            def event(kind, days, done=False):
                return dict(
                    title='private-marker title',
                    owner='private-marker owner',
                    kind=kind,
                    due=(date.today() + timedelta(days=days)).isoformat(),
                    done=done,
                )

            def save(name, host, project='Alpha', **kwargs):
                return rpc.call('save-server', dict(server=dict(name=name, host=host, project=project, **kwargs)))

            first = save(
                'Web',
                '192.0.2.1',
                os='Linux',
                role='Web',
                user='private-marker',
                purpose='private-marker',
                owner='private-marker',
                notes=[dict(title='private-marker', text='private-marker')],
                reminders=[
                    event('maintenance', -1),
                    event('maintenance', 2, True),
                    event('certificate', 7),
                    event('certificate', 31),
                    event('certificate', 4, True),
                ],
            )
            second = save('Desktop', '192.0.2.2', protocol='RDP', os='Windows')
            other = save('Other', '192.0.2.3', 'Beta')
            rpc.call(
                'save-credential', dict(credential=dict(serverId=first, name='private-marker', secret='private-marker'))
            )
            scopes = ['search', 'maintenance', 'certificates', 'compare', 'documentation', 'logs']
            args = dict(
                label='Read client',
                project='Alpha',
                serverIds=[first, second],
                scopes=scopes,
                minutes=10,
                confirmed=True,
                confirmEach=False,
            )
            for invalid in (
                dict(confirmed=False),
                dict(serverIds=[first]),
                dict(serverIds=[first, second, other]),
                dict(project=''),
                dict(scopes=['write']),
                dict(scopes=[]),
            ):
                check(
                    not rpc.request('grant-read', {**args, **invalid})['ok'], 'incomplete or excessive scope rejected'
                )

            group, client = grant(args)
            names = {t['name'] for t in client.request('tools/list', {}, True)['result']['tools']}
            check(
                names
                == {
                    'server_search',
                    'open_maintenance',
                    'expiring_certificates',
                    'compare_servers',
                    'draft_documentation',
                    'approved_logs',
                },
                'only the six read tools are advertised',
            )
            for name in ('request_change', 'server_context', 'diagnostics', 'catalog_list', 'catalog_apply_import'):
                check('error' in tool(client, name), 'read capability cannot invoke ' + name)
            check('error' in tool(client, 'server_search', dict(command='ignored')), 'unknown parameters fail closed')
            check('error' in tool(client, 'expiring_certificates', dict(days=-1)), 'negative days rejected')
            check(
                'error' in tool(client, 'compare_servers', dict(leftId=first, rightId=other)),
                'cross-customer comparison denied',
            )
            check('error' in tool(client, 'draft_documentation', dict(serverId=other)), 'unapproved server denied')
            late = save('Late', '192.0.2.4')
            scoped = content(tool(client, 'server_search', dict(customer='alPha')))
            check({s['id'] for s in scoped['items']} == {first, second}, 'customer grant freezes the approved set')
            check(
                not content(tool(client, 'server_search', dict(customer='Beta')))['items'],
                'no other customers returned',
            )
            check(
                'error' in tool(client, 'approved_logs', dict(serverId=late)), 'new servers cannot inherit log access'
            )
            maintenance = content(tool(client, 'open_maintenance'))
            check(
                len(maintenance['items']) == 1 and maintenance['items'][0]['overdue'],
                'only open maintenance is included',
            )
            certs = content(tool(client, 'expiring_certificates'))
            check(len(certs['items']) == 1, 'certificate horizon defaults to thirty days')
            check(
                len(content(tool(client, 'expiring_certificates', dict(days=31)))['items']) == 2,
                'horizon includes last day',
            )
            comparison = content(tool(client, 'compare_servers', dict(leftId=first, rightId=second)))
            check('protocol' in {row['field'] for row in comparison['differences']}, 'comparison reports differences')
            draft = content(tool(client, 'draft_documentation', dict(serverId=first)))
            check('Linux' in draft['draft'] and 'Alpha' in draft['draft'], 'draft uses projected operational metadata')
            check(
                'private-marker' not in json.dumps([scoped, maintenance, certs, comparison, draft]),
                'no free text or secrets in results',
            )

            single = dict(
                label='Single',
                serverId=first,
                serverIds=[first],
                scopes=['search', 'documentation', 'maintenance'],
                confirmed=True,
            )
            access, peer = grant(single)
            check('error' in tool(peer, 'approved_logs', dict(serverId=first)), 'ungranted read scopes denied')
            approve(peer, 'server_search', {}, True)
            approve(peer, 'draft_documentation', {}, True)
            with concurrent.futures.ThreadPoolExecutor() as pool:
                task = pool.submit(tool, peer, 'open_maintenance')
                review = pending(rpc)
                rpc.call('save-reminder', dict(serverId=first, reminder=event('maintenance', 16)))
                rpc.call('approve', dict(id=review['id'], allow=True))
                check('error' in task.result(10), 'a stale approval cannot release a changed result')
            approve(client, 'approved_logs', dict(serverId=first), False)
            logs = content(approve(client, 'approved_logs', dict(serverId=first), True))
            check(
                logs['entries'] and all(set(e) == {'time', 'action', 'result'} for e in logs['entries']),
                'approved logs contain only structured, allowlisted fields',
            )
            approve(peer, 'server_search', {}, False, lambda: rpc.call('revoke', dict(id=access['id'])))
            audit = rpc.call('snapshot')['audit']
            check(
                {
                    ('grant', 'revoked'),
                    ('approval', 'approved'),
                    ('approval', 'denied'),
                    ('read_denied', 'denied'),
                    ('draft_documentation', 'completed'),
                }
                <= {(e['action'], e['result']) for e in audit},
                'audit includes grant revocation, approvals, successful and denied reads',
            )
            rpc.call('archive-server', dict(id=first))
            check(not Path(group['profile']).exists(), 'archiving a bound server removes the profile')
            check('error' in tool(client, 'server_search'), 'archiving revokes customer grants')
        finally:
            for client in clients:
                client.close()
            rpc.close()


if __name__ == '__main__':
    run()

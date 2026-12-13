"""Native Fluent visual/keyboard checks on an isolated desktop and temporary vaults.

Run inside a separate graphical session; never uses the production workspace.
The frontend must be built with the opt-in ui-test feature.
"""
import argparse
import json
import os
import pathlib
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', type=pathlib.Path, required=True)
parser.add_argument('--backend', type=pathlib.Path, required=True)
parser.add_argument('--output', type=pathlib.Path, required=True)
parser.add_argument('--only', action='append', help='Run only the named scenario; may be repeated')
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
results = {}
cases = [
    ('backups-small-light', 'backups', 'light', 'small', False, ''),
    ('security-small-dark', 'security-settings', 'dark', 'small', False, ''),
    ('empty-workspace', 'empty-workspace', 'light', '', True, ''),
    ('empty-workspace-small-dark', 'empty-workspace', 'dark', 'small', True, ''),
    ('home-single-light', 'home-single', 'light', '', True, ''),
    ('home-light', 'home', 'light', '', True, ''),
    ('home-dark', 'home', 'dark', '', True, ''),
    ('home-small-dark', 'home', 'dark', 'small', True, ''),
    ('home-archive', 'home-archive', 'light', '', True, ''),
    ('home-readonly', 'home-readonly', 'dark', 'small', True, ''),
    ('directory-filtered-light', 'directory-filtered', 'light', '', True, ''),
    ('directory-archive-small-dark', 'directory-archive', 'dark', 'small', True, ''),
    ('preview-import-small-light', 'preview-import', 'light', 'small', False, ''),
    ('preview-previous-dark', 'preview-previous', 'dark', '', False, ''),
    ('preview-backup-small-dark', 'preview-backup', 'dark', 'small', False, ''),
    ('notes-small-light', 'notes', 'light', 'small', False, ''),
    ('git-dark', 'git', 'dark', '', True, ''),
    ('connections-dark', 'connections', 'dark', '', True, ''),
    ('history-small-dark', 'history', 'dark', 'small', True, ''),
    ('templates-small-light', 'templates', 'light', 'small', True, ''),
    ('ai-access-dark', 'ai-access', 'dark', '', True, ''),
    ('team-members-light','team-members','light','',False,''),
    ('team-members-dark','team-members','dark','',False,''),
    ('team-small-light','team-members','light','small',False,''),
    ('team-conflicts-dark','team-conflicts','dark','',False,''),
    ('team-conflicts-small-light','team-conflicts','light','small',False,''),
    ('team-readonly-dark','team-readonly','dark','small',False,''),
    ('team-join-light','team-join','light','small',False,''),
    ('team-long-small-light','team-long','light','small',False,''),
    ('team-paged-dark','team-paged','dark','',False,''),
    ('team-paged-small-light','team-paged','light','small',False,''),
    ('team-value-small-light','team-value','light','small',False,''),
    ('server-light', 'server', 'light', '', True, ''),
    ('server-dark', 'server', 'dark', '', True, ''),
    ('server-small-light', 'server', 'light', 'small', True, ''),
    ('server-small-dark', 'server', 'dark', 'small', True, ''),
    ('collection-light', 'collection', 'light', '', True, ''),
    ('collection-small-dark', 'collection', 'dark', 'small', True, ''),
    ('maintenance-light', 'maintenance', 'light', '', True, ''),
    ('maintenance-small-dark', 'maintenance', 'dark', 'small', True, ''),
    ('vault-key-detail-small-dark', 'vault-key-detail', 'dark', 'small', True, ''),
    ('vault-credential-detail-small-light', 'vault-credential-detail', 'light', 'small', True, ''),
    ('credentials-light', 'credentials', 'light', '', True, ''),
    ('credentials-dark', 'credentials', 'dark', '', True, ''),
    ('keys-light', 'keys', 'light', '', True, ''),
    ('keys-dark', 'keys', 'dark', '', True, ''),
    ('credential-form-small-light', 'credential-form', 'light', 'small', True, ''),
    ('vnc-form-small-dark', 'vnc-form', 'dark', 'small', True, ''),
    ('credential-form-light', 'credential-form', 'light', '', True, ''),
    ('vnc-form-dark', 'vnc-form', 'dark', '', True, ''),
    ('settings-small-light', 'settings', 'light', 'small', False, ''),
    ('settings-small-dark', 'settings', 'dark', 'small', False, ''),
    ('app-info-light', 'app-info', 'light', '', False, ''),
    ('app-info-dark', 'app-info', 'dark', '', False, ''),
    ('app-info-small-light', 'app-info', 'light', 'small', False, ''),
    ('app-info-small-dark', 'app-info', 'dark', 'small', False, ''),
    ('host-key-small-light', 'dialog-host-key', 'light', 'small', False, ''),
    ('secret-small-dark', 'dialog-secret', 'dark', 'small', False, ''),
    ('output-small-dark', 'dialog-output', 'dark', 'small', False, ''),
    ('approval-small-light', 'dialog-approval', 'light', 'small', False, ''),
    ('settings-wide-light', 'settings', 'light', '', True, ''),
    ('settings-sidebar-small-dark', 'settings', 'dark', 'small', True, ''),
    ('commands-small-light', 'commands', 'light', 'small', False, ''),
    ('commands-small-dark', 'commands', 'dark', 'small', False, ''),
    ('commands-filtered-dark', 'commands', 'dark', '', False, 'berlin'),
    ('server-compact-light', 'server', 'light', 'small', True, ''),
    ('locked-light', 'locked', 'light', '', False, ''),
    ('locked-dark', 'locked', 'dark', '', False, ''),
    ('locked-small-dark', 'locked', 'dark', 'small', False, ''),
]

def run(name, view, theme, size='', sidebar=False, query='', keyboard=False):
    with tempfile.TemporaryDirectory(prefix='itop-ui-') as directory:
        env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_UI_')}
        env.update(ITOP_DATA_DIR=directory, ITOP_BACKEND=str(args.backend.resolve()),
                   ITOP_UI_SHOT=str((args.output / (name + '.png')).resolve()),
                   ITOP_UI_REPORT=str((args.output / (name + '.json')).resolve()),
                   ITOP_UI_VIEW=view, ITOP_UI_THEME=theme, ITOP_UI_SIZE=size,
                   ITOP_UI_COMMAND_QUERY=query)
        if sidebar:
            env['ITOP_UI_SHOW_SIDEBAR'] = '1'
        if view == 'collection':
            env['ITOP_UI_ACTIVE_SESSIONS'] = '1'
        if 'compact' in name:
            env['ITOP_UI_DENSITY'] = 'compact'
        if keyboard:
            env['ITOP_UI_COMMAND_TEST'] = '1'
        result = subprocess.run([str(args.frontend.resolve())], env=env,
                                capture_output=True, text=True, timeout=40)
        (args.output / (name + '.log')).write_text(result.stdout + result.stderr)
        assert result.returncode == 0, (name, result.stderr)
        report = json.loads((args.output / (name + '.json')).read_text())
        if keyboard or view in ('lock-keyboard', 'form-replies'):
            assert all(report.values()), report
        else:
            assert report['unlocked'] == (view != 'locked'), (name, report)
            if view in ('vault-key-detail', 'vault-credential-detail'):
                assert report['section'] == {'vault-key-detail': 'Alle Schlüssel', 'vault-credential-detail': 'Alle Zugänge'}[view], (name, report)
            sections = {'notes': 'Dokumentation', 'git': 'Git', 'connections': 'Verbindungen',
                        'history': 'Verlauf', 'templates': 'Vorlagen', 'ai-access': 'Alle KI-Freigaben'}
            if view in sections:
                assert report['section'] == sections[view], (name, report)
            if view in ('dialog-host-key', 'dialog-secret', 'dialog-output', 'dialog-approval'):
                modal = {'dialog-host-key': 'hostscan', 'dialog-secret': 'secret', 'dialog-output': 'output', 'dialog-approval': 'approval'}[view]
                assert report['currentDialog'] == modal and report['dialogFooterVisible'], (name, report)
            if view == 'collection':
                assert report['section'] == 'Sammlung' and report['servers'] == 4, (name, report)
            if view!='locked':assert report['workspacePickerVisible'],(name,report)
            if view in ('credential-form', 'vnc-form'):
                assert report['currentDialog'] == 'form' and report['dialogFooterVisible'], (name, report)
            if view == 'locked':
                assert report['lockFormVisible'], (name, report)
            if view == 'maintenance':
                assert report['section'] == 'Alle Termine', (name, report)
            if view in ('backups', 'security-settings'):
                assert report['section'] == 'Einstellungen', (name, report)
            if view.startswith('preview-'):
                assert report['previewVisible'], (name, report)
            if view in ('empty-workspace', 'home', 'home-single', 'home-archive', 'home-readonly'):
                assert report['section'] == 'Startseite', (name, report)
                assert not report['hasSelectedServer'], (name, report)
                expected = {'home': 3, 'home-archive': 3, 'home-single': 1}.get(view, 0)
                assert report['servers'] == expected, (name, report)
            if view == 'app-info':
                assert report['appInfoVisible'], (name, report)
            if view in ('directory-filtered', 'directory-archive'):
                assert report['sidebarSearchVisible'] and report['sidebarToolsVisible'], (name, report)
                # The default 288 pt panel leaves about 264 pt between its side margins.
                assert 250 <= report['directorySearchWidth'] <= 270, (name, report)
                assert report['visibleServers'] == (2 if view == 'directory-filtered' else 1), (name, report)
            assert (args.output / (name + '.png')).stat().st_size > 1000
            if sidebar and view == 'server':
                assert all(report[key] for key in ['sidebarToolsVisible', 'sidebarSearchVisible',
                                                   'sidebarSelectionVisible']), (name, report)
        results[name] = report
        print('PASS native Fluent check', name, flush=True)

for case in cases:
    if not args.only or case[0] in args.only:
        run(*case)
if not args.only or 'command-keyboard' in args.only:
    run('command-keyboard', 'server', 'dark', keyboard=True)
if not args.only or 'lock-keyboard' in args.only:
    run('lock-keyboard', 'lock-keyboard', 'light')
if not args.only or 'form-replies' in args.only:
    run('form-replies', 'form-replies', 'light')
(args.output / 'result.json').write_text(json.dumps(dict(nativeViews=sum(name not in ['command-keyboard', 'lock-keyboard', 'form-replies'] for name in results),
    keyboardRouting='command-keyboard' in results, keyboardAuthentication='lock-keyboard' in results, cases=results), indent=2) + '\n')

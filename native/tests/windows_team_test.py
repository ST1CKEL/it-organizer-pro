"""Host-side acceptance against an explicitly configured disposable Windows VM.

The external control directory owns VM credentials; they never enter the repo,
payload, output or process arguments. Run after building the Windows executables.
"""
import argparse
import ast
import base64
import functools
import hashlib
import http.server
import json
import re
from pathlib import Path
import shutil
import sys
import tempfile
import threading
import time
import zipfile
from gui_live_test import Fixtures

parser = argparse.ArgumentParser()
parser.add_argument('--control-dir', type=Path, required=True)
parser.add_argument('--build-dir', type=Path, required=True)
parser.add_argument('--package', type=Path, required=True)
parser.add_argument('--mesa', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--phases', nargs='+', choices=['Encoding', 'Tests', 'Production', 'Views', 'Team', 'Live'], default=['Encoding', 'Tests', 'Production', 'Views', 'Team', 'Live'])
args = parser.parse_args()
sys.path.insert(0, str(args.control_dir.resolve()))
from control import ps, interactive

output = args.output.resolve()
output.mkdir(parents=True, exist_ok=True)
build = args.build_dir.resolve()
fixtures = Fixtures()
state = None

def quote(value):
    return "'" + str(value).replace("'", "''") + "'"

class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass

try:
    with tempfile.TemporaryDirectory(prefix='itop-windows-team-payload-') as directory:
        payload = Path(directory)
        for source, name in [(args.package, 'app.zip'), (build/'ui-team-tests.exe', 'ui-tests.exe'),
                             (build/'frontend-tests.exe', 'frontend-tests.exe'), (args.mesa, 'mesa.zip'),
                             (build/'service/Organizer.Team.Service.exe', 'team-service.exe'),
                             (Path(__file__).with_name('windows_team_lab.ps1'), 'lab.ps1')]:
            shutil.copy2(source, payload/name)
        with zipfile.ZipFile(payload/'backend-tests.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
            for path in (build/'backend-tests').iterdir():
                if path.is_file() and path.suffix != '.pdb':
                    archive.write(path, path.name)
        tree = ast.parse(Path(__file__).with_name('gui_fluent_test.py').read_text())
        cases = next(ast.literal_eval(node.value) for node in tree.body
                     if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name) and t.id == 'cases' for t in node.targets))
        views = []
        for name, view, theme, size, sidebar, query in cases:
            environment = dict(ITOP_UI_SIZE=size, ITOP_UI_COMMAND_QUERY=query)
            if sidebar:
                environment['ITOP_UI_SHOW_SIDEBAR'] = '1'
            if 'compact' in name:
                environment['ITOP_UI_DENSITY'] = 'compact'
            views.append(dict(name=name, view=view, theme=theme, sidebar=sidebar, keyboard=False, environment=environment))
        views.extend([dict(name='commands-keyboard', view='server', theme='dark', sidebar=False, keyboard=True,
                           environment=dict(ITOP_UI_COMMAND_TEST='1')),
                      dict(name='lock-keyboard', view='lock-keyboard', theme='light', sidebar=False, keyboard=True, environment={})])
        (payload/'views.json').write_text(json.dumps(views))
        info = dict(sshPort=fixtures.ssh.getsockname()[1], vncPort=fixtures.vnc.getsockname()[1],
                    fingerprint='SHA256:'+base64.b64encode(hashlib.sha256(fixtures.key.asbytes()).digest()).decode().rstrip('='),
                    files=[dict(name=p.name, sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in sorted(payload.iterdir()) if p.name != 'lab.ps1'])
        (payload/'info.json').write_text(json.dumps(info))
        server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Handler, directory=str(payload)))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        base = 'http://10.0.2.2:'+str(server.server_port)
        try:
            guest_script = ps("$path=Join-Path $env:TEMP ('itop-team-lab-'+[guid]::NewGuid().ToString('N')+'.ps1');Invoke-WebRequest -UseBasicParsing "
                              + quote(base+'/lab.ps1')+" -OutFile $path;$path")
            setup = interactive('& '+quote(guest_script)+' -Mode Prepare -PayloadBase '+quote(base), timeout=150)
            state = json.loads(setup)
            (output/'control-state.json').write_text(json.dumps(state))
            fixtures.allowed = state['publicKey'].split()[1]
            for mode in args.phases:
                if mode == 'Live':
                    seed = interactive('& '+quote(guest_script)+' -Mode LivePrepare -StateFile '+quote(state['stateFile']), timeout=90)
                    fixtures.allowed = json.loads(seed)['publicKey'].split()[1]
                result = interactive('& '+quote(guest_script)+' -Mode '+mode+' -StateFile '+quote(state['stateFile']), timeout=300)
                (output/(mode.lower()+'.log')).write_text(result+'\n')
                print('PASS Windows phase', mode, flush=True)
            names = json.loads(ps('@(Get-ChildItem '+quote(state['output'])+' -File|Select-Object -ExpandProperty Name)|ConvertTo-Json -Compress'))
            for name in names:
                if Path(name).suffix == '.progress':
                    continue
                assert Path(name).name == name and Path(name).suffix in ['.png', '.json', '.log'], name
                encoded = ps('[Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path '+quote(state['output'])+' '+quote(name)+')))')
                (output/name).write_bytes(base64.b64decode(encoded))
            reports = json.loads((output/'team-result.json').read_text(encoding='utf-8-sig')) if 'Team' in args.phases else {}
            assert all(all(report.values()) for report in reports.values())
            for _ in range(60):
                if not fixtures.clients and all(p.poll() is not None for p in fixtures.processes):
                    break
                time.sleep(.1)
            assert not fixtures.clients and all(p.poll() is not None for p in fixtures.processes), (
                f'Windows teardown left {len(fixtures.clients)} SSH/VNC sockets and '
                f'{sum(p.poll() is None for p in fixtures.processes)} fixture shell processes')
            assert fixtures.authenticated >= int('Team' in args.phases) + 4*int('Live' in args.phases)
            (output/'result.json').write_text(json.dumps(dict(actualWindowsVm=True, phases=args.phases,
                frontendChecks=int(re.search(r'test result: ok\. (\d+) passed; 0 failed',
                    (output/'frontend-tests.exe.log').read_text())[1]) if 'Tests' in args.phases else 0,
                nativeViews=len(cases) if 'Views' in args.phases else 0,
                keyboardFlows=2 if 'Views' in args.phases else 0, twoFrontendTeam=reports,
                production=json.loads((output/'production-result.json').read_text()) if 'Production' in args.phases else None,
                loopbackEndpointsClosed=True, vncAuthentications=fixtures.authenticated,
                appZipSha256=hashlib.sha256(args.package.read_bytes()).hexdigest()), indent=2)+'\n')
        finally:
            if state:
                interactive('& '+quote(guest_script)+' -Mode Finish -StateFile '+quote(state['stateFile']), timeout=30)
            server.shutdown()
            server.server_close()
finally:
    fixtures.close()

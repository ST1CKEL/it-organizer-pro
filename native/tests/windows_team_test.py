"""Host-side acceptance against an explicitly configured disposable Windows VM.

The external control directory owns VM credentials; they never enter the repo,
payload, output or process arguments. Run after building the Windows executables.
"""

import argparse
import base64
import functools
import hashlib
import http.server
import io
import json
import re
import shutil
import sys
import tempfile
import threading
import time
import zipfile
from pathlib import Path

from gui_fluent_test import cases, check_report, flows, scenario_environment
from gui_live_test import Fixtures

parser = argparse.ArgumentParser()
parser.add_argument('--control-dir', type=Path, required=True)
parser.add_argument('--build-dir', type=Path, required=True)
parser.add_argument('--package', type=Path, required=True)
parser.add_argument('--mesa', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument(
    '--phases',
    nargs='+',
    choices=['Encoding', 'Tests', 'Production', 'Views', 'Team', 'Live', 'LargeRpc', 'SystemTheme'],
    default=['Encoding', 'Tests', 'Production', 'Views', 'Team', 'Live', 'LargeRpc', 'SystemTheme'],
)
args = parser.parse_args()
sys.path.insert(0, str(args.control_dir.resolve()))
from control import interactive, ps  # noqa: E402 - located via --control-dir above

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
        for source, name in [
            (args.package, 'app.zip'),
            (build / 'ui-team-tests.exe', 'ui-tests.exe'),
            (build / 'frontend-tests.exe', 'frontend-tests.exe'),
            (args.mesa, 'mesa.zip'),
            (build / 'service/Organizer.Team.Service.exe', 'team-service.exe'),
            (Path(__file__).with_name('windows_team_lab.ps1'), 'lab.ps1'),
        ]:
            if name == 'lab.ps1':
                # Windows PowerShell 5 reads scripts without a BOM using the
                # legacy system code page, even when HTTP supplied UTF-8.
                (payload / name).write_text(source.read_text(encoding='utf-8-sig'), encoding='utf-8-sig')
            else:
                shutil.copy2(source, payload / name)
        with zipfile.ZipFile(payload / 'backend-tests.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
            for path in (build / 'backend-tests').iterdir():
                if path.is_file() and path.suffix != '.pdb':
                    archive.write(path, path.name)
        views = [
            dict(
                name=name,
                view=view,
                theme=theme,
                sidebar=sidebar,
                keyboard=name in flows,
                environment=scenario_environment(name, view, size, sidebar, query),
            )
            for name, view, theme, size, sidebar, query in cases + list(flows.values())
        ]
        (payload / 'views.json').write_text(json.dumps(views))
        info = dict(
            sshPort=fixtures.ssh.getsockname()[1],
            vncPort=fixtures.vnc.getsockname()[1],
            fingerprint='SHA256:'
            + base64.b64encode(hashlib.sha256(fixtures.key.asbytes()).digest()).decode().rstrip('='),
            files=[
                dict(name=p.name, sha256=hashlib.sha256(p.read_bytes()).hexdigest())
                for p in sorted(payload.iterdir())
                if p.name != 'lab.ps1'
            ],
        )
        (payload / 'info.json').write_text(json.dumps(info))
        server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Handler, directory=str(payload)))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        base = 'http://10.0.2.2:' + str(server.server_port)
        try:
            guest_script = ps(
                "$path=Join-Path $env:TEMP ('itop-team-lab-'+[guid]::NewGuid().ToString('N')+'.ps1');Invoke-WebRequest -UseBasicParsing "
                + quote(base + '/lab.ps1')
                + " -OutFile $path;$path"
            )
            setup = interactive('& ' + quote(guest_script) + ' -Mode Prepare -PayloadBase ' + quote(base), timeout=240)
            state = json.loads(setup)
            (output / 'control-state.json').write_text(json.dumps(state))
            fixtures.allowed = state['publicKey'].split()[1]
            for mode in args.phases:
                if mode == 'Live':
                    seed = interactive(
                        '& ' + quote(guest_script) + ' -Mode LivePrepare -StateFile ' + quote(state['stateFile']),
                        timeout=90,
                    )
                    fixtures.allowed = json.loads(seed)['publicKey'].split()[1]
                if mode == 'SystemTheme':
                    seed = interactive(
                        '& ' + quote(guest_script) + ' -Mode ThemePrepare -StateFile ' + quote(state['stateFile']),
                        timeout=90,
                    )
                    fixtures.allowed = json.loads(seed)['publicKey'].split()[1]
                result = interactive(
                    '& ' + quote(guest_script) + ' -Mode ' + mode + ' -StateFile ' + quote(state['stateFile']),
                    # The screenshot harness waits at least three seconds per view.
                    timeout=max(300, len(views) * 15) if mode == 'Views' else 300,
                )
                (output / (mode.lower() + '.log')).write_text(result + '\n')
                print('PASS Windows phase', mode, flush=True)
            export = state['root'] + '\\evidence-export.zip'
            size = int(
                ps(
                    "Add-Type -AssemblyName System.IO.Compression.FileSystem;"
                    '[IO.Compression.ZipFile]::CreateFromDirectory('
                    + quote(state['output'])
                    + ','
                    + quote(export)
                    + ');'
                    '(Get-Item -LiteralPath ' + quote(export) + ').Length'
                )
            )
            assert 0 < size <= 64_000_000
            data = bytearray()
            for offset in range(0, size, 768_000):
                count = min(768_000, size - offset)
                encoded = ps(
                    '$stream=[IO.File]::OpenRead(' + quote(export) + ');try{'
                    '$null=$stream.Seek(' + str(offset) + ',[IO.SeekOrigin]::Begin);'
                    '$buffer=New-Object byte[] ' + str(count) + ';$done=0;while($done -lt $buffer.Length){'
                    '$read=$stream.Read($buffer,$done,$buffer.Length-$done);if(!$read){throw "Short evidence read"};$done+=$read};'
                    '[Convert]::ToBase64String($buffer)}finally{$stream.Dispose()}'
                )
                chunk = base64.b64decode(encoded, validate=True)
                assert len(chunk) == count
                data.extend(chunk)
            with zipfile.ZipFile(io.BytesIO(data)) as archive:
                assert sum(item.file_size for item in archive.infolist()) <= 64_000_000
                names = archive.namelist()
                assert len(names) == len(set(names))
                for name in names:
                    # UI synchronization markers carry no report or screenshot.
                    if Path(name).suffix in {'.progress', '.ready'} or name.startswith('go-'):
                        continue
                    assert Path(name).name == name and Path(name).suffix in ['.png', '.json', '.log'], name
                    (output / name).write_bytes(archive.read(name))
            if 'Views' in args.phases:
                for case in views:
                    report = json.loads((output / (case['name'] + '.json')).read_text(encoding='utf-8-sig'))
                    check_report(output, case['name'], case['view'], case['sidebar'], report)
            reports = (
                json.loads((output / 'team-result.json').read_text(encoding='utf-8-sig'))
                if 'Team' in args.phases
                else {}
            )
            assert all(all(report.values()) for report in reports.values())
            if 'LargeRpc' in args.phases:
                assert all(json.loads((output / 'large-rpc-result.json').read_text()).values())
                assert all(json.loads((output / 'fault-result.json').read_text()).values())
            if 'SystemTheme' in args.phases:
                assert all(all(part.values()) for part in json.loads((output / 'system-theme-result.json').read_text()))
            for _ in range(60):
                if not fixtures.clients and all(p.poll() is not None for p in fixtures.processes):
                    break
                time.sleep(0.1)
            assert not fixtures.clients and all(p.poll() is not None for p in fixtures.processes), (
                f'Windows teardown left {len(fixtures.clients)} SSH/VNC sockets and '
                f'{sum(p.poll() is None for p in fixtures.processes)} fixture shell processes'
            )
            assert fixtures.authenticated >= int('Team' in args.phases) + 4 * int('Live' in args.phases) + int(
                'SystemTheme' in args.phases
            )
            (output / 'result.json').write_text(
                json.dumps(
                    dict(
                        actualWindowsVm=True,
                        phases=args.phases,
                        frontendChecks=int(
                            re.search(
                                r'test result: ok\. (\d+) passed; 0 failed',
                                (output / 'frontend-tests.exe.log').read_text(),
                            )[1]
                        )
                        if 'Tests' in args.phases
                        else 0,
                        nativeViews=len(cases) if 'Views' in args.phases else 0,
                        keyboardFlows=2 if 'Views' in args.phases else 0,
                        formReplies='Views' in args.phases,
                        twoFrontendTeam=reports,
                        production=json.loads((output / 'production-result.json').read_text())
                        if 'Production' in args.phases
                        else None,
                        loopbackEndpointsClosed=True,
                        vncAuthentications=fixtures.authenticated,
                        appZipSha256=hashlib.sha256(args.package.read_bytes()).hexdigest(),
                    ),
                    indent=2,
                )
                + '\n'
            )
        finally:
            if state:
                interactive(
                    '& ' + quote(guest_script) + ' -Mode Finish -StateFile ' + quote(state['stateFile']), timeout=30
                )
            server.shutdown()
            server.server_close()
finally:
    fixtures.close()

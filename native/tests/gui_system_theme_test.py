"""Actual KDE portal changes in a private desktop; no injected egui theme events."""

import argparse
import base64
import hashlib
import json
import os
import re
import signal
import subprocess
import tempfile
import time
from pathlib import Path

from catalog_mcp_test import Rpc
from gui_live_test import Fixtures

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', type=Path, required=True)
parser.add_argument('--backend', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--initial-only', action='store_true')
args = parser.parse_args()
lab = Path(os.environ['XDG_RUNTIME_DIR']).parent
assert lab.name.startswith('itop-') and lab.parent == Path(tempfile.gettempdir()), (
    'A private temporary desktop is required'
)
assert all(Path(os.environ[key]).parent == lab for key in ['XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_CACHE_HOME'])
output = args.output.resolve()
output.mkdir(parents=True, exist_ok=True)
(output / 'result.json').unlink(missing_ok=True)


def call_dbus(method, *values, bus=False):
    command = [
        'gdbus',
        'call',
        '--session',
        '--dest',
        'org.freedesktop.DBus' if bus else 'org.freedesktop.portal.Desktop',
        '--object-path',
        '/org/freedesktop/DBus' if bus else '/org/freedesktop/portal/desktop',
        '--method',
        method,
        *values,
    ]
    return subprocess.run(command, check=True, capture_output=True, text=True, timeout=15).stdout


def color_scheme():
    text = call_dbus('org.freedesktop.portal.Settings.Read', 'org.freedesktop.appearance', 'color-scheme')
    return int(re.search(r'uint32 (\d+)', text)[1])


def apply_scheme(dark):
    subprocess.run(
        ['plasma-apply-colorscheme', 'BreezeDark' if dark else 'BreezeLight'],
        check=True,
        capture_output=True,
        text=True,
        timeout=15,
    )
    deadline = time.monotonic() + 10
    while color_scheme() != (1 if dark else 2):
        assert time.monotonic() < deadline, 'The actual desktop portal did not report the requested scheme'
        time.sleep(0.05)


def restart_portal():
    name = call_dbus('org.freedesktop.DBus.GetNameOwner', 'org.freedesktop.portal.Desktop', bus=True)
    pid = int(
        re.search(
            r'uint32 (\d+)',
            call_dbus('org.freedesktop.DBus.GetConnectionUnixProcessID', 'org.freedesktop.portal.Desktop', bus=True),
        )[1]
    )
    environment = Path(f'/proc/{pid}/environ').read_bytes().split(b'\0')
    assert os.fsencode('XDG_RUNTIME_DIR=' + os.environ['XDG_RUNTIME_DIR']) in environment, (
        'Only this private portal may be stopped'
    )
    os.kill(pid, signal.SIGTERM)
    deadline = time.monotonic() + 8
    while Path(f'/proc/{pid}').exists():
        assert time.monotonic() < deadline, 'Private portal did not stop'
        time.sleep(0.05)
    color_scheme()  # Starts a new actual service through D-Bus activation.
    replacement = call_dbus('org.freedesktop.DBus.GetNameOwner', 'org.freedesktop.portal.Desktop', bus=True)
    assert replacement != name
    return dict(previousOwner=name.strip(), newOwner=replacement.strip())


def wait_file(path, child):
    deadline = time.monotonic() + 22
    while not path.exists():
        assert child.poll() in (None, 0), 'Frontend failed; inspect its log'
        assert child.poll() is None, 'Frontend exited before its observation'
        assert time.monotonic() < deadline, f'Missing frontend observation {path.name}'
        time.sleep(0.05)


def scenario(mode, fixtures):
    target = output / mode
    target.mkdir(exist_ok=True)
    for path in target.iterdir():
        if path.is_file() and path.name.startswith(('preference-', 'observed-', 'go-', 'theme-')):
            path.unlink()
    with tempfile.TemporaryDirectory(prefix='itop-ui-system-theme-') as directory:
        rpc = Rpc([str(args.backend.resolve()), '--data-dir', directory])
        try:
            rpc.call('unlock', dict(password='ui-test-passphrase-only', create=True))
            server = rpc.call(
                'save-server',
                dict(
                    server=dict(
                        name='Farbschema-Prüfung',
                        host='127.0.0.1',
                        port=fixtures.ssh.getsockname()[1],
                        user='test',
                        protocol='SSH',
                    )
                ),
            )
            if mode == 'desktop':
                rpc.call('generate-key', dict(name='Farbschema-Testschlüssel', serverId=server))
                fixtures.allowed = rpc.call('snapshot')['keys'][0]['publicKey'].split()[1]
                scan = rpc.call('host-scan', dict(id=server))
                fingerprint = 'SHA256:' + base64.b64encode(
                    hashlib.sha256(fixtures.key.asbytes()).digest()
                ).decode().rstrip('=')
                assert scan['fingerprint'] == fingerprint
                rpc.call('host-confirm', dict(scanId=scan['scanId'], fingerprint=fingerprint, confirmed=True))
                credential = rpc.call(
                    'save-credential', dict(credential=dict(name='Farbschema-VNC', serverId=server, secret='vnc-pass'))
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
                            credentialId=credential,
                        ),
                    ),
                )
        finally:
            rpc.close()
        config = Path(directory) / 'scenario.json'
        cases = (
            [
                ('system', False, 2),
                ('system', True, 1),
                ('dark', True, 2),
                ('light', False, 1),
                ('system', True, 1),
                ('system', False, 2),
            ]
            if mode == 'desktop'
            else [('system', True, None), ('light', False, None), ('dark', True, None)]
        )
        if args.initial_only:
            cases = cases[:1]

        def write_step(step):
            preference, dark, portal = cases[step]
            pending = config.with_suffix('.next')
            pending.write_text(
                json.dumps(
                    dict(
                        mode=mode,
                        output=str(target),
                        server=server,
                        step=step,
                        preference=preference,
                        dark=dark,
                        portal=portal,
                        openConnections=mode == 'desktop',
                        last=step == len(cases) - 1,
                    )
                )
            )
            pending.replace(config)

        write_step(0)
        if mode == 'desktop':
            apply_scheme(False)
        env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_UI_')}
        env.update(
            ITOP_DATA_DIR=directory,
            ITOP_BACKEND=str(args.backend.resolve()),
            ITOP_UI_THEME='system',
            ITOP_UI_SHOT=str(target / 'unused.png'),
            ITOP_UI_SYSTEM_THEME_CONFIG=str(config),
            ITOP_UI_VIEW='system-theme-live',
        )
        if mode == 'missing':
            env['DBUS_SESSION_BUS_ADDRESS'] = 'unix:path=' + str(lab / 'absent-session-bus')
        reports = []
        restart = None
        with (target / 'frontend.log').open('w') as log:
            child = subprocess.Popen([str(args.frontend.resolve())], env=env, stdout=log, stderr=subprocess.STDOUT)
            try:
                for step, (_preference, _dark, portal) in enumerate(cases):
                    write_step(step)
                    wait_file(target / f'preference-{step}.json', child)
                    if mode == 'desktop':
                        if step == 5:
                            restart = restart_portal()
                        apply_scheme(portal == 1)
                    (target / f'go-{step}').touch()
                    observed = target / f'observed-{step}.json'
                    wait_file(observed, child)
                    # A viewport screenshot completes on the following frame.
                    # Keep this step (and its open form) until it has been captured.
                    if step <= 1:
                        wait_file(target / f'theme-{step}.png', child)
                    report = json.loads(observed.read_text())
                    assert all(report.values()), report
                    reports.append(report)
                assert child.wait(timeout=10) == 0
            finally:
                if child.poll() is None:
                    child.terminate()
                    try:
                        child.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        child.kill()
                        child.wait()
        return dict(cases=reports, portalRestart=restart)


fixtures = Fixtures()
try:
    results = dict(desktop=scenario('desktop', fixtures))
    if not args.initial_only:
        results['missingPortal'] = scenario('missing', fixtures)
    deadline = time.monotonic() + 5
    while fixtures.clients or any(p.poll() is None for p in fixtures.processes):
        assert time.monotonic() < deadline, 'Every SSH/VNC endpoint and shell process must close'
        time.sleep(0.05)
    assert fixtures.authenticated >= 1
    results['actualVncAuthentications'] = fixtures.authenticated
    results['loopbackEndpointsClosed'] = True
finally:
    fixtures.close()
(output / 'result.json').write_text(json.dumps(results, indent=2) + '\n')
print(
    'PASS real desktop theme: system light/dark, keyboard overrides, draft/prefs/selection, portal restart and missing-portal fallback'
)

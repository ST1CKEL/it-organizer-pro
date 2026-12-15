"""Start the actual Linux production frontend in an isolated graphical session.

Uses a temporary data directory. No ui-test feature or fixture environment is used.
Default SIGTERM cleanup does not claim a manual window-close acceptance.
Optional private-KWin checks capture system changes and request a regular close.
"""

import argparse
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', required=True, type=pathlib.Path)
parser.add_argument('--output', required=True, type=pathlib.Path)
parser.add_argument('--kwin-close', action='store_true')
parser.add_argument('--theme-screenshots', action='store_true')
args = parser.parse_args()
assert sys.platform == 'linux', 'This production launch probe uses Linux /proc.'
args.output.mkdir(parents=True, exist_ok=True)
(args.output / 'production-launch.json').unlink(missing_ok=True)
if args.kwin_close or args.theme_screenshots:
    lab = pathlib.Path(os.environ['XDG_RUNTIME_DIR']).parent
    assert lab.parent == pathlib.Path(tempfile.gettempdir()) and lab.name.startswith('itop-'), (
        'Private KWin desktop required'
    )
    assert all(
        pathlib.Path(os.environ[key]).parent == lab for key in ['XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_CACHE_HOME']
    )
assert not args.theme_screenshots or args.kwin_close


def kwin_call(path, method, *values):
    return subprocess.run(
        ['gdbus', 'call', '--session', '--dest', 'org.kde.KWin', '--object-path', path, '--method', method, *values],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    ).stdout


def capture_theme(name, expected):
    subprocess.run(
        ['plasma-apply-colorscheme', 'BreezeDark' if expected == 1 else 'BreezeLight'],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    deadline = time.monotonic() + 10
    while True:
        value = subprocess.run(
            [
                'gdbus',
                'call',
                '--session',
                '--dest',
                'org.freedesktop.portal.Desktop',
                '--object-path',
                '/org/freedesktop/portal/desktop',
                '--method',
                'org.freedesktop.portal.Settings.Read',
                'org.freedesktop.appearance',
                'color-scheme',
            ],
            check=True,
            capture_output=True,
            text=True,
            timeout=10,
        ).stdout
        if int(re.search(r'uint32 (\d+)', value)[1]) == expected:
            break
        assert time.monotonic() < deadline, 'Desktop portal scheme mismatch'
        time.sleep(0.05)
    time.sleep(0.5)
    image = args.output.resolve() / ('production-' + name + '.png')
    image.unlink(missing_ok=True)
    subprocess.run(
        ['spectacle', '--background', '--nonotify', '--fullscreen', '--output', str(image)],
        check=True,
        capture_output=True,
        text=True,
        timeout=15,
    )
    assert image.is_file() and image.stat().st_size > 1000


regular_close = False
frontend = args.frontend.resolve()
raw = frontend.read_bytes()
assert b'ITOP_UI_CLIPBOARD_TEST' not in raw and b'ui-test-passphrase-only' not in raw
with tempfile.TemporaryDirectory(prefix='itop-production-smoke-') as directory:
    env = {
        k: v
        for k, v in os.environ.items()
        if not k.startswith('ITOP_UI_') and k not in ['ITOP_BACKEND', 'ITOP_DATA_DIR']
    }
    env['ITOP_DATA_DIR'] = directory
    children = []
    with (args.output / 'production-launch.log').open('w') as log:
        process = subprocess.Popen(
            [str(frontend)],
            cwd=frontend.parent,
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=log,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        try:
            time.sleep(4)
            assert process.poll() is None, 'Production frontend exited during initialization'
            child_file = pathlib.Path(f'/proc/{process.pid}/task/{process.pid}/children')
            children = [int(pid) for pid in child_file.read_text().split()]
            matches = []
            for pid in children:
                command = pathlib.Path(f'/proc/{pid}/cmdline').read_bytes()
                if b'Organizer.Backend' in command and os.fsencode(directory) in command:
                    matches.append(pid)
            assert len(matches) == 1, 'The bundled backend must start after graphics initialization'
            if args.theme_screenshots:
                capture_theme('light', 2)
                capture_theme('dark', 1)
            if args.kwin_close:
                script = pathlib.Path(directory) / 'close-own-window.js'
                # Only the process just started by this probe can be affected.
                script.write_text(
                    'for (const window of workspace.stackingOrder) { if (window.pid === '
                    + str(process.pid)
                    + ') window.closeWindow(); }\n'
                )
                name = 'itop-production-close-' + str(process.pid)
                loaded = kwin_call('/Scripting', 'org.kde.kwin.Scripting.loadScript', str(script), name)
                ident = int(re.findall(r'-?\d+', loaded)[-1])
                assert ident >= 0, 'KWin close probe could not load'
                try:
                    kwin_call('/Scripting/Script' + str(ident), 'org.kde.kwin.Script.run')
                    assert process.wait(timeout=10) == 0, 'Production frontend failed during normal close'
                    regular_close = True
                finally:
                    kwin_call('/Scripting', 'org.kde.kwin.Scripting.unloadScript', name)
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
            for pid in children:
                path = pathlib.Path(f'/proc/{pid}')
                deadline = time.monotonic() + 5
                while path.exists() and time.monotonic() < deadline:
                    time.sleep(0.1)
                if path.exists():
                    command = (path / 'cmdline').read_bytes()
                    if os.fsencode(directory) in command:
                        os.kill(pid, 15)
                    raise AssertionError('Bundled backend did not exit after frontend test cleanup')
log = (args.output / 'production-launch.log').read_text(errors='replace').lower()
assert not any(error in log for error in ['panicked at', 'failed to create', 'failed to initialize'])
(args.output / 'production-launch.json').write_text(
    json.dumps(
        dict(
            productionFrontendStarted=True,
            bundledBackendStarted=True,
            noUiTestHarness=True,
            testProcessesClosed=True,
            regularWindowClose=regular_close,
            productionThemeScreenshotsCaptured=args.theme_screenshots,
            frontendSha256=hashlib.sha256(raw).hexdigest(),
        ),
        indent=2,
    )
    + '\n'
)
print('PASS actual production frontend: graphics initialization, bundled backend and test cleanup')

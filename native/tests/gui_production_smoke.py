"""Start the actual Linux production frontend in an isolated graphical session.

Uses a temporary data directory. No ui-test feature or fixture environment is used.
SIGTERM is test cleanup; this does not claim a manual window-close acceptance.
"""
import argparse
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', required=True, type=pathlib.Path)
parser.add_argument('--output', required=True, type=pathlib.Path)
args = parser.parse_args()
assert sys.platform == 'linux', 'This production launch probe uses Linux /proc.'
args.output.mkdir(parents=True, exist_ok=True)
frontend = args.frontend.resolve()
raw = frontend.read_bytes()
assert b'ITOP_UI_CLIPBOARD_TEST' not in raw and b'ui-test-passphrase-only' not in raw
with tempfile.TemporaryDirectory(prefix='itop-production-smoke-') as directory:
    env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_UI_')
           and k not in ['ITOP_BACKEND', 'ITOP_DATA_DIR']}
    env['ITOP_DATA_DIR'] = directory
    children = []
    with (args.output / 'production-launch.log').open('w') as log:
        process = subprocess.Popen([str(frontend)], cwd=frontend.parent, env=env,
                                   stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT,
                                   start_new_session=True)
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
                    time.sleep(.1)
                if path.exists():
                    command = (path / 'cmdline').read_bytes()
                    if os.fsencode(directory) in command:
                        os.kill(pid, 15)
                    raise AssertionError('Bundled backend did not exit after frontend test cleanup')
log = (args.output / 'production-launch.log').read_text(errors='replace').lower()
assert not any(error in log for error in ['panicked at', 'failed to create', 'failed to initialize'])
(args.output / 'production-launch.json').write_text(json.dumps(dict(
    productionFrontendStarted=True, bundledBackendStarted=True,
    noUiTestHarness=True, testProcessesClosed=True,
    frontendSha256=hashlib.sha256(raw).hexdigest()), indent=2) + '\n')
print('PASS actual production frontend: graphics initialization, bundled backend and test cleanup')

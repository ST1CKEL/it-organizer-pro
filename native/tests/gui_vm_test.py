"""Native rendering and actual OS clipboard checks on disposable desktop VMs only."""

import argparse
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', required=True)
parser.add_argument('--backend', required=True)
parser.add_argument('--packaged-frontend')
parser.add_argument('--probe-only', action='store_true')
parser.add_argument('--output', required=True)
args = parser.parse_args()
output = pathlib.Path(args.output).resolve()
output.mkdir(parents=True, exist_ok=True)
frontend = str(pathlib.Path(args.frontend).resolve())
backend = str(pathlib.Path(args.backend).resolve())
if args.packaged_frontend:
    with tempfile.TemporaryDirectory(prefix='itop-ui-package-') as directory:
        env = dict(os.environ, ITOP_DATA_DIR=directory)
        process = subprocess.Popen(
            [str(pathlib.Path(args.packaged_frontend).resolve())],
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        try:
            time.sleep(5)
            assert process.poll() is None, process.communicate()
            if sys.platform == 'darwin':
                subprocess.run(['screencapture', '-x', str(output / 'packaged-start.png')], check=True)
            print('PASS unpacked native frontend remains running on the VM desktop', flush=True)
        finally:
            if process.poll() is None:
                process.terminate()
            process.communicate(timeout=15)
    if args.probe_only:
        (output / 'packaged-start.json').write_text(
            json.dumps(dict(platform=sys.platform, packagedFrontendStarted=True)) + '\n'
        )
        raise SystemExit(0)


def render(directory, view, theme, size=''):
    size_suffix = f'-{size}' if size else ''
    shot = output / f'{view}-{theme}{size_suffix}.png'
    env = dict(
        os.environ,
        ITOP_DATA_DIR=str(pathlib.Path(directory).resolve()),
        ITOP_BACKEND=backend,
        ITOP_UI_SHOT=str(shot),
        ITOP_UI_VIEW=view,
        ITOP_UI_THEME=theme,
        ITOP_UI_SIZE=size,
        ITOP_UI_REPORT=str(shot.with_suffix('.json')),
    )
    result = subprocess.run([frontend], env=env, capture_output=True, encoding='utf-8', timeout=35)
    assert result.returncode == 0 and shot.exists() and shot.stat().st_size > 1000, (
        view,
        result.stdout,
        result.stderr,
    )
    report = json.loads(shot.with_suffix('.json').read_text(encoding='utf-8'))
    if view == 'locked':
        assert not report['unlocked'] and report['lockFormVisible'], report
    else:
        assert report['unlocked'], 'render requires an initialized and unlocked backend'
    print('PASS native VM render', view, theme, size or 'standard', flush=True)
    return report


for view, theme, size in [
    ('locked', 'dark', ''),
    ('locked', 'light', 'portrait'),
    ('server', 'dark', ''),
    ('server', 'light', 'small'),
    ('credentials', 'light', ''),
    ('keys', 'dark', ''),
    ('vnc-form', 'dark', 'small'),
    ('credential-form', 'light', 'small'),
    ('ssh', 'dark', ''),
]:
    with tempfile.TemporaryDirectory(prefix='itop-ui-') as directory:
        render(directory, view, theme, size)
with tempfile.TemporaryDirectory(prefix='itop-ui-tabs-') as directory:
    for view in ('tabs-save', 'tabs-reopen'):
        report = render(directory, view, 'dark')
        assert report['tabLabelsVerified'] is True, view
    print('PASS native tab names and groups after frontend and backend restart', flush=True)
with tempfile.TemporaryDirectory(prefix='itop-ui-') as directory:
    report = output / 'clipboard-report.json'
    shot = output / 'clipboard-lock.png'
    env = dict(
        os.environ,
        ITOP_DATA_DIR=str(pathlib.Path(directory).resolve()),
        ITOP_BACKEND=backend,
        ITOP_UI_SHOT=str(shot),
        ITOP_UI_VIEW='server',
        ITOP_UI_THEME='dark',
        ITOP_UI_CLIPBOARD_TEST='1',
        ITOP_UI_REPORT=str(report),
    )
    result = subprocess.run([frontend], env=env, capture_output=True, text=True, timeout=60)
    assert result.returncode == 0 and report.exists(), (result.stdout, result.stderr)
    data = json.loads(report.read_text())
    assert all(data.values())
    print('PASS native VM clipboard: 15/30-second timers, ownership, lock cleanup', flush=True)
(output / 'gui-result.json').write_text(
    json.dumps(
        dict(platform=sys.platform, nativeRendering=True, tabLabelsVerified=True, clipboard=data),
        indent=2,
    )
    + '\n'
)

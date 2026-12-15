"""Physical keyboard regression against the uninstrumented Linux application.

Creates a private authenticated Xvfb display, D-Bus session and temporary vault.
Requires python-xlib, Pillow, Xvfb, xauth and Tesseract (English data suffices).
No input is sent to the user's desktop and no ui-test feature is used.
"""

import argparse
import errno
import hashlib
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def arguments():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ['frontend', 'backend', 'xvfb', 'output']:
        parser.add_argument('--' + name, required=True, type=Path)
    parser.add_argument(
        '--search-benchmark',
        type=Path,
        metavar='FIXTURE_BUILDER',
        help='Measure keystroke-to-render latency on 3000 servers, using Organizer.Tests.dll',
    )
    parser.add_argument('--private-session', action='store_true', help=argparse.SUPPRESS)
    args = parser.parse_args()
    for name in ['frontend', 'backend', 'xvfb', 'output']:
        setattr(args, name, getattr(args, name).resolve())
    return args


def run(args):
    from catalog_mcp_test import Rpc
    from PIL import Image
    from Xlib import XK, X, Xatom, display, protocol
    from Xlib.ext import xtest

    lab = Path(os.environ['XDG_RUNTIME_DIR']).parent
    assert lab.parent == Path(tempfile.gettempdir()) and lab.name.startswith('itop-admin-')
    assert all(Path(os.environ[key]).parent == lab for key in ['XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_CACHE_HOME'])
    raw = args.frontend.read_bytes()
    assert b'ui-test-passphrase-only' not in raw, 'Production frontend required'
    number = 100 + secrets.randbelow(10000)
    while Path(f'/tmp/.X11-unix/X{number}').exists():
        number += 1
    name = f':{number}'
    auth = lab / 'Xauthority'
    auth.touch(mode=0o600)
    subprocess.run(
        ['xauth', '-f', str(auth), 'add', name, 'MIT-MAGIC-COOKIE-1', secrets.token_hex(16)],
        check=True,
        capture_output=True,
    )
    os.environ.update(DISPLAY=name, XAUTHORITY=str(auth))
    checks = []

    def check(condition, label):
        assert condition, label
        checks.append(label)
        print('PASS', label, flush=True)

    with (args.output / 'xvfb.log').open('w') as log:
        server = subprocess.Popen(
            [str(args.xvfb), name, '-screen', '0', '1280x900x24', '-nolisten', 'tcp', '-auth', str(auth), '-noreset'],
            stdout=log,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        app = None
        d = None
        window = None
        frontend_log = None

        def close():
            window.send_event(
                protocol.event.ClientMessage(
                    window=window,
                    client_type=d.intern_atom('WM_PROTOCOLS'),
                    data=(32, [d.intern_atom('WM_DELETE_WINDOW'), X.CurrentTime, 0, 0, 0]),
                ),
                event_mask=0,
            )
            d.sync()

        try:
            deadline = time.monotonic() + 10
            while True:
                assert server.poll() is None, 'Xvfb exited'
                try:
                    d = display.Display(name)
                    break
                except Exception:
                    assert time.monotonic() < deadline, 'Xvfb startup timeout'
                    time.sleep(0.1)
            subprocess.run(
                [
                    'dbus-update-activation-environment',
                    'DISPLAY',
                    'XAUTHORITY',
                    'XDG_RUNTIME_DIR',
                    'XDG_CONFIG_HOME',
                    'XDG_DATA_HOME',
                    'XDG_CACHE_HOME',
                    'XDG_CURRENT_DESKTOP',
                    'GDK_BACKEND',
                    'QT_QPA_PLATFORM',
                    'GSETTINGS_BACKEND',
                ],
                check=True,
            )
            root = d.screen().root
            atom = d.intern_atom('_NET_WM_PID')
            vault = lab / 'vault'
            if args.search_benchmark:
                dotnet = Path(os.environ['DOTNET_ROOT']) / 'dotnet' if 'DOTNET_ROOT' in os.environ else 'dotnet'
                subprocess.run(
                    [dotnet, args.search_benchmark.resolve(), '--search-benchmark-fixture', vault],
                    check=True,
                    timeout=60,
                )
            env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_') and k != 'WAYLAND_DISPLAY'}
            env.update(ITOP_DATA_DIR=str(vault), ITOP_BACKEND=str(args.backend), WINIT_UNIX_BACKEND='x11')
            # Capture only the external handoff. No desktop client or remote endpoint is needed.
            rdp_args = lab / 'rdp.args'
            client = lab / 'remmina'
            client.write_text('''#!/bin/sh
printf '%s\\n' "$@" > "$XDG_RUNTIME_DIR/../rdp.args"
''')
            client.chmod(0o700)
            env['PATH'] = str(lab) + os.pathsep + env['PATH']
            assert shutil.which('remmina', path=env['PATH']) == str(client)
            frontend_log = (args.output / 'frontend.log').open('w')
            app = subprocess.Popen(
                [str(args.frontend)], env=env, stdout=frontend_log, stderr=subprocess.STDOUT, start_new_session=True
            )
            deadline = time.monotonic() + 20
            while window is None:
                assert app.poll() is None, 'Frontend startup failed'
                for w in root.query_tree().children:
                    p = w.get_full_property(atom, Xatom.CARDINAL)
                    if p and int(p.value[0]) == app.pid and w.get_attributes().map_state == X.IsViewable:
                        window = w
                        break
                assert time.monotonic() < deadline, 'No owned X11 window'
                time.sleep(0.1)
            window.set_input_focus(X.RevertToParent, X.CurrentTime)
            # Park the pointer outside the form so a hover hint cannot obscure keyboard input in OCR.
            xtest.fake_input(d, X.MotionNotify, x=2, y=2)
            d.sync()
            child_file = Path(f'/proc/{app.pid}/task/{app.pid}/children')
            children = [int(pid) for pid in child_file.read_text().split()]
            check(
                len(children) == 1 and Path(f'/proc/{children[0]}/exe').resolve() == args.backend,
                'Exactly the selected backend belongs to the production frontend',
            )

            def code(key):
                symbol = ord(key) if len(key) == 1 else XK.string_to_keysym(key)
                first = d.display.info.min_keycode
                count = d.display.info.max_keycode - first + 1
                matches = [
                    (level, first + offset)
                    for offset, row in enumerate(d.get_keyboard_mapping(first, count))
                    for level, value in enumerate(row[:2])
                    if value == symbol
                ]
                assert matches, ('Unmapped test key', key)
                return min(matches)

            def key(value, count=1):
                for _ in range(count):
                    c = code(value)[1]
                    xtest.fake_input(d, X.KeyPress, c)
                    xtest.fake_input(d, X.KeyRelease, c)
                    d.sync()
                    time.sleep(0.1)

            def chord(*values):
                codes = [code(value)[1] for value in values]
                for c in codes:
                    xtest.fake_input(d, X.KeyPress, c)
                for c in reversed(codes):
                    xtest.fake_input(d, X.KeyRelease, c)
                d.sync()
                time.sleep(0.2)

            def text(value):
                for char in value:
                    shift, c = code(char)
                    if shift:
                        xtest.fake_input(d, X.KeyPress, code('Shift_L')[1])
                    xtest.fake_input(d, X.KeyPress, c)
                    xtest.fake_input(d, X.KeyRelease, c)
                    if shift:
                        xtest.fake_input(d, X.KeyRelease, code('Shift_L')[1])
                    d.sync()
                    time.sleep(0.005)
                time.sleep(0.15)

            def replace(value):
                chord('Control_L', 'a')
                text(value)

            def capture(label, sidebar=False):
                time.sleep(0.4)
                g = window.get_geometry()
                width = min(280, g.width) if sidebar else g.width
                pixels = window.get_image(0, 0, width, g.height, X.ZPixmap, 0xFFFFFFFF)
                path = args.output / (label + '.png')
                Image.frombytes('RGB', (width, g.height), pixels.data, 'raw', 'BGRX').save(path)
                return subprocess.run(
                    ['tesseract', str(path), 'stdout', '--psm', '11'],
                    check=True,
                    capture_output=True,
                    text=True,
                    timeout=15,
                ).stdout

            if args.search_benchmark:
                from gui_search_benchmark import measure

                def send_key(symbol):
                    c = code(symbol)[1]
                    xtest.fake_input(d, X.KeyPress, c)
                    xtest.fake_input(d, X.KeyRelease, c)
                    d.sync()

                timings = measure(window, X, capture, key, chord, text, send_key, args.output)
                result = dict(
                    timings,
                    frontendSha256=hashlib.sha256(raw).hexdigest(),
                    backendSha256=hashlib.sha256(args.backend.read_bytes()).hexdigest(),
                )
                (args.output / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
                return
            master = 'native-ui-only-passphrase'
            time.sleep(0.5)
            text(master)
            key('Tab')
            text(master)
            key('Tab')
            key('Return')
            deadline = time.monotonic() + 15
            while not (vault / 'workspace.itvault').exists():
                assert time.monotonic() < deadline, 'Vault setup did not complete'
                time.sleep(0.1)
            time.sleep(0.4)
            chord('Control_L', 'Shift_L', 'p')
            text('schnellverbindung extern')
            key('Return')
            key('Tab')
            text('192.0.2.50')
            key('Tab')
            replace('53389')
            key('Tab')
            key('Return')
            deadline = time.monotonic() + 5
            while not rdp_args.exists() or not rdp_args.stat().st_size:
                assert time.monotonic() < deadline, 'Quick connection did not launch the local RDP client'
                time.sleep(0.1)
            check(
                rdp_args.read_text().splitlines() == ['--connect', 'rdp://192.0.2.50:53389'],
                'Quick connection hands off only the RDP endpoint and custom port',
            )
            for suffix, width, height in [(2, 1280, 860), (10, 820, 620)]:
                window.configure(width=width, height=height)
                d.sync()
                time.sleep(0.3)
                chord('Control_L', 'Shift_L', 'p')
                text('Server hinzuf')
                key('Return')
                key('Tab')
                text(f'apps-{suffix}')
                key('Tab')
                text(f'192.0.2.{suffix}')
                key('Tab')  # Protocol.
                key('Tab')  # Port.
                replace(str(2200 + suffix))
                key('Tab')
                key('space')
                key('Tab')  # User, not the server name after expanding.
                text('deploy')
                key('Tab', 2)  # Key choice, collection.
                replace('Keyboard collection')
                key('Tab')
                replace(f'KEYBOARD-ENV-{suffix}')
                ocr = capture(f'environment-{width}')
                (args.output / f'environment-{width}.txt').write_text(ocr)
                check(f'KEYBOARD-ENV-{suffix}' in ocr, f'Focused environment remains visible at {width}x{height}')
                key('Tab', 7)
                key('Return')
                time.sleep(0.4)
            chord('Control_L', 'k')
            replace('apps')
            key('Down', 2)
            ocr = capture('selected-server-small', sidebar=True)
            check(
                'apps10' in re.sub('[^a-z0-9]', '', ocr.lower()),
                'Keyboard-selected server is visible inside the small sidebar',
            )
            close()
            check(app.wait(timeout=10) == 0, 'Regular window close returns success')
            deadline = time.monotonic() + 5
            while any(Path(f'/proc/{pid}').exists() for pid in children):
                assert time.monotonic() < deadline, 'Backend survived frontend close'
                time.sleep(0.1)
            check(True, 'Frontend close also exits its backend')
            rpc = Rpc([str(args.backend), '--data-dir', str(vault)])
            try:
                snapshot = rpc.call('unlock', dict(password=master))
            finally:
                rpc.close()
            servers = snapshot['servers']
            check(
                [s['name'] for s in servers] == ['apps-2', 'apps-10'],
                'Encrypted reopen retains only saved servers in natural order and omits the quick connection',
            )
            for s, suffix in zip(servers, [2, 10]):
                check(
                    s['host'] == f'192.0.2.{suffix}'
                    and s['port'] == 2200 + suffix
                    and s['user'] == 'deploy'
                    and s['project'] == 'Keyboard collection'
                    and s['environment'] == f'KEYBOARD-ENV-{suffix}',
                    f'Expanded fields save on their intended controls for apps-{suffix}',
                )
            check(
                'KEYBOARD-ENV' not in (vault / 'workspace.itvault').read_text(),
                'Keyboard-created values are encrypted at rest',
            )
            result = dict(
                checks=checks,
                production=True,
                frontendSha256=hashlib.sha256(raw).hexdigest(),
                backendSha256=hashlib.sha256(args.backend.read_bytes()).hexdigest(),
                xvfbSha256=hashlib.sha256(args.xvfb.read_bytes()).hexdigest(),
            )
            (args.output / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
        finally:
            if app is not None and app.poll() is None:
                if window is not None:
                    close()
                try:
                    app.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    app.kill()
                    app.wait()
            if d is not None:
                d.close()
            if frontend_log is not None:
                frontend_log.close()
            server.terminate()
            server.wait(timeout=5)


if __name__ == '__main__':
    args = arguments()
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / 'result.json').unlink(missing_ok=True)
    if args.private_session:
        run(args)
    else:
        with tempfile.TemporaryDirectory(prefix='itop-admin-') as directory:
            env = dict(os.environ)
            for suffix in ['RUNTIME_DIR', 'CONFIG_HOME', 'DATA_HOME', 'CACHE_HOME']:
                folder = Path(directory) / suffix.lower()
                folder.mkdir(mode=0o700)
                env['XDG_' + suffix] = str(folder)
            env.update(
                XDG_SESSION_TYPE='x11',
                XDG_CURRENT_DESKTOP='GNOME',
                GDK_BACKEND='x11',
                QT_QPA_PLATFORM='xcb',
                GSETTINGS_BACKEND='memory',
                LIBGL_ALWAYS_SOFTWARE='1',
            )
            for name in ['WAYLAND_DISPLAY', 'DISPLAY', 'DBUS_SESSION_BUS_ADDRESS']:
                env.pop(name, None)
            try:
                result = subprocess.run(
                    [
                        'dbus-run-session',
                        '--',
                        sys.executable,
                        str(Path(__file__).resolve()),
                        '--private-session',
                        '--frontend',
                        str(args.frontend),
                        '--backend',
                        str(args.backend),
                        '--xvfb',
                        str(args.xvfb),
                        '--output',
                        str(args.output),
                        *(
                            ['--search-benchmark', str(args.search_benchmark.resolve())]
                            if args.search_benchmark
                            else []
                        ),
                    ],
                    env=env,
                ).returncode
            finally:
                # D-Bus may return just before its document portal releases its
                # private FUSE mount. Never touch the user's /run/user/.../doc.
                mount = Path(env['XDG_RUNTIME_DIR']) / 'doc'
                if any(line.split()[4] == str(mount) for line in Path('/proc/self/mountinfo').read_text().splitlines()):
                    unmount = shutil.which('fusermount3') or shutil.which('fusermount')
                    if unmount:
                        subprocess.run([unmount, '-uz', str(mount)], capture_output=True)
                deadline = time.monotonic() + 5
                while True:
                    try:
                        shutil.rmtree(directory)
                        break
                    except FileNotFoundError:
                        break
                    except OSError as error:
                        if error.errno not in [errno.ENOTCONN, errno.ENOTEMPTY] or time.monotonic() >= deadline:
                            raise
                        time.sleep(0.1)
            raise SystemExit(result)

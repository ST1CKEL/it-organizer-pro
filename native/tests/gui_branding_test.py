"""Native branding acceptance on a private X11 display and temporary vaults.

Requires python-xlib, Pillow, Xvfb and xauth. No input reaches the user's desktop.
Checks four rendered App-Info views, real Shift+Tab navigation and the production
window's actual icon property, bundled backend and regular window close.
"""

import argparse
import json
import os
import secrets
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ['frontend', 'production-frontend', 'backend', 'xvfb', 'output']:
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--private-session', action='store_true', help=argparse.SUPPRESS)
    args = parser.parse_args()
    for key, value in vars(args).items():
        if isinstance(value, Path):
            setattr(args, key, value.resolve())
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / 'branding-result.json').unlink(missing_ok=True)
    if not args.private_session:
        with tempfile.TemporaryDirectory(prefix='itop-branding-lab-', ignore_cleanup_errors=True) as temp:
            env = {
                k: v
                for k, v in os.environ.items()
                if not k.startswith('ITOP_') and k not in ['DISPLAY', 'WAYLAND_DISPLAY', 'DBUS_SESSION_BUS_ADDRESS']
            }
            for suffix in ['RUNTIME_DIR', 'CONFIG_HOME', 'DATA_HOME', 'CACHE_HOME']:
                folder = Path(temp) / suffix.lower()
                folder.mkdir(mode=0o700)
                env['XDG_' + suffix] = str(folder)
            env.update(
                LIBGL_ALWAYS_SOFTWARE='1',
                WINIT_UNIX_BACKEND='x11',
                XDG_SESSION_TYPE='x11',
                XDG_CURRENT_DESKTOP='GNOME',
                GSETTINGS_BACKEND='memory',
                GDK_BACKEND='x11',
                QT_QPA_PLATFORM='xcb',
            )
            command = ['dbus-run-session', '--', sys.executable, str(Path(__file__).resolve()), '--private-session']
            for key in ['frontend', 'production_frontend', 'backend', 'xvfb', 'output']:
                command.extend(['--' + key.replace('_', '-'), str(getattr(args, key))])
            raise SystemExit(subprocess.run(command, env=env).returncode)

    from PIL import Image
    from Xlib import XK, X, Xatom, display, protocol
    from Xlib.ext import xtest

    lab = Path(os.environ['XDG_RUNTIME_DIR']).parent
    assert lab.name.startswith('itop-branding-lab-') and lab.parent == Path(tempfile.gettempdir())
    name = ':' + str(100 + secrets.randbelow(20000))
    auth = lab / 'Xauthority'
    auth.touch(mode=0o600)
    subprocess.run(
        ['xauth', '-f', str(auth), 'add', name, 'MIT-MAGIC-COOKIE-1', secrets.token_hex(16)],
        check=True,
        capture_output=True,
    )
    os.environ.update(DISPLAY=name, XAUTHORITY=str(auth))
    with (args.output / 'xvfb.log').open('w') as log:
        server = subprocess.Popen(
            [str(args.xvfb), name, '-screen', '0', '1440x1000x24', '-nolisten', 'tcp', '-auth', str(auth), '-noreset'],
            stdout=log,
            stderr=subprocess.STDOUT,
        )
        connection = None
        try:
            deadline = time.monotonic() + 10
            while connection is None:
                try:
                    connection = display.Display(name)
                except Exception:
                    assert server.poll() is None and time.monotonic() < deadline
                    time.sleep(0.05)
            subprocess.run(['dbus-update-activation-environment', 'DISPLAY', 'XAUTHORITY'], check=True)

            def window_for(process):
                deadline = time.monotonic() + 20
                while True:
                    for window in connection.screen().root.query_tree().children:
                        pid = window.get_full_property(connection.intern_atom('_NET_WM_PID'), Xatom.CARDINAL)
                        if (
                            pid is not None
                            and int(pid.value[0]) == process.pid
                            and window.get_attributes().map_state == X.IsViewable
                        ):
                            return window
                    assert process.poll() is None and time.monotonic() < deadline
                    time.sleep(0.05)

            def close(window):
                window.send_event(
                    protocol.event.ClientMessage(
                        window=window,
                        client_type=connection.intern_atom('WM_PROTOCOLS'),
                        data=(32, [connection.intern_atom('WM_DELETE_WINDOW'), X.CurrentTime, 0, 0, 0]),
                    ),
                    event_mask=0,
                )
                connection.sync()

            command = [
                sys.executable,
                str(Path(__file__).with_name('gui_fluent_test.py')),
                '--frontend',
                str(args.frontend),
                '--backend',
                str(args.backend),
                '--output',
                str(args.output),
            ]
            for case in ['app-info-light', 'app-info-dark', 'app-info-small-light', 'app-info-small-dark']:
                command.extend(['--only', case])
            subprocess.run(command, check=True, timeout=100)

            shot = args.output / 'app-info-keyboard.png'
            # Only the current frontend can signal readiness for Shift+Tab.
            for suffix in ('.ready', '.json', '.png'):
                shot.with_suffix(suffix).unlink(missing_ok=True)
            with (
                tempfile.TemporaryDirectory(prefix='itop-ui-') as data,
                (args.output / 'keyboard.log').open('w') as log,
            ):
                env = dict(
                    os.environ,
                    ITOP_DATA_DIR=data,
                    ITOP_BACKEND=str(args.backend),
                    ITOP_UI_VIEW='app-info',
                    ITOP_UI_THEME='light',
                    ITOP_UI_SIZE='small',
                    ITOP_UI_SHOT=str(shot),
                    ITOP_UI_REPORT=str(shot.with_suffix('.json')),
                )
                process = subprocess.Popen([str(args.frontend)], env=env, stdout=log, stderr=subprocess.STDOUT)
                try:
                    window = window_for(process)
                    window.set_input_focus(X.RevertToParent, X.CurrentTime)
                    connection.sync()
                    deadline = time.monotonic() + 20
                    while not shot.with_suffix('.ready').exists():
                        assert process.poll() is None and time.monotonic() < deadline
                        time.sleep(0.02)
                    for key, kind in [
                        ('Shift_L', X.KeyPress),
                        ('Tab', X.KeyPress),
                        ('Tab', X.KeyRelease),
                        ('Shift_L', X.KeyRelease),
                    ]:
                        xtest.fake_input(connection, kind, connection.keysym_to_keycode(XK.string_to_keysym(key)))
                    connection.sync()
                    assert process.wait(timeout=20) == 0
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
            report = json.loads(shot.with_suffix('.json').read_text())
            assert report['appInfoVisible'] and report['publisherLinkKeyboardFocus'], report
            print('PASS real Shift+Tab focuses the publisher hyperlink without opening it', flush=True)

            raw = args.production_frontend.read_bytes()
            assert b'ui-test-passphrase-only' not in raw, 'Packaged production frontend required'
            with (
                tempfile.TemporaryDirectory(prefix='itop-icon-production-') as data,
                (args.output / 'production.log').open('w') as log,
            ):
                env = {k: v for k, v in os.environ.items() if not k.startswith('ITOP_')}
                env['ITOP_DATA_DIR'] = data
                process = subprocess.Popen(
                    [str(args.production_frontend)],
                    cwd=args.production_frontend.parent,
                    env=env,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                )
                try:
                    window = window_for(process)
                    window_class = window.get_wm_class()[1]
                    assert window_class == 'de.stickelbroeck.itorganizer.native', window_class
                    icon = window.get_full_property(connection.intern_atom('_NET_WM_ICON'), Xatom.CARDINAL).value
                    image = Image.open(Path(__file__).resolve().parents[2] / 'assets/app-icon/icon-256.png').convert(
                        'RGBA'
                    )
                    width, height = map(int, icon[:2])
                    pixels = list(map(int, icon[2 : 2 + width * height]))
                    rgba = image.tobytes()
                    expected = [
                        (rgba[i + 3] << 24) | (rgba[i] << 16) | (rgba[i + 1] << 8) | rgba[i + 2]
                        for i in range(0, len(rgba), 4)
                    ]
                    assert (width, height) == image.size and pixels == expected, (
                        'Actual window icon differs from product asset'
                    )
                    child_file = Path(f'/proc/{process.pid}/task/{process.pid}/children')
                    deadline = time.monotonic() + 10
                    children = []
                    while not children:
                        children = [int(pid) for pid in child_file.read_text().split()]
                        assert time.monotonic() < deadline
                        time.sleep(0.05)
                    assert len(children) == 1 and Path(f'/proc/{children[0]}/exe').resolve() == args.backend
                    close(window)
                    assert process.wait(timeout=10) == 0
                    deadline = time.monotonic() + 5
                    while any(Path(f'/proc/{pid}').exists() for pid in children):
                        assert time.monotonic() < deadline, 'Bundled backend survived window close'
                        time.sleep(0.05)
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
            (args.output / 'branding-result.json').write_text(
                json.dumps(
                    dict(
                        appInfoViews=4,
                        minimumWindow=[820, 620],
                        publisherLinkKeyboardFocus=True,
                        actualProductWindowIcon=True,
                        windowClass=window_class,
                        bundledProductionBackend=True,
                        regularClose=True,
                    ),
                    indent=2,
                )
                + '\n'
            )
            print('PASS packaged production icon, bundled backend and regular close', flush=True)
        finally:
            if connection:
                connection.close()
            server.terminate()
            server.wait(timeout=10)


if __name__ == '__main__':
    main()

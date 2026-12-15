"""Loopback-only Linux smoke test with disposable Xvfb, NLA account and certificate.

python3 test_shadow.py --worker ./itop-rdp --shadow /path/to/freerdp-shadow-cli
"""

import argparse
import hashlib
import json
import os
import secrets
import select
import socket
import struct
import subprocess
import tempfile
import time
from contextlib import ExitStack
from pathlib import Path


def stop(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=3)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


def exercise(worker, login, env, start, monitors, disconnect=None):
    fields = [login['host'], str(login['port']), login['username'], login['password'], login['sha256'], '', '0', '', '']
    payload = struct.pack('<4s4H', b'RDP2', 1280, 720, monitors, 1)
    payload += b''.join(struct.pack('<I', len(s)) + s.encode('ascii') for s in fields)
    with subprocess.Popen(
        [worker], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env
    ) as p:

        def header():
            assert select.select([p.stdout], [], [], 10)[0], 'RDP timeout'
            return struct.unpack('<III', p.stdout.read(12))

        def command(*values):
            p.stdin.write(struct.pack('<4H', *values))
            p.stdin.flush()

        try:
            p.stdin.write(payload)
            p.stdin.flush()
            ready = header()
            assert ready == (1, 1280, 720), ready
            full = delta = unchanged = False
            for n in range(34):
                time.sleep(0.09)
                if n == 7:
                    start(['xmessage', '-geometry', '160x70+160+100', '-timeout', '1', 'Display test'])
                if n == 12:
                    command(1, 0x0800, 500, 300)
                    command(2, 0, 17, 0)
                    command(2, 0x8000, 17, 0)
                    command(3, 0, 252, 0)
                    command(3, 0x8000, 252, 0)
                    command(5, monitors, 1280, 720)
                command(0, 0, 0, 0)
                kind, a, b = header()
                if kind == 2:
                    assert (a, b) == (1280, 720)
                    pixels = p.stdout.read(a * b * 4)
                    assert len(pixels) == a * b * 4
                    full |= pixels[:4].hex() == 'abcdefff'
                elif kind == 6:
                    x, y, w, h = a & 65535, a >> 16, b & 65535, b >> 16
                    assert x + w <= 1280 and y + h <= 720 and w and h and full
                    assert len(p.stdout.read(w * h * 4)) == w * h * 4
                    delta |= w * h < 1280 * 720 // 4
                else:
                    assert kind == 3, (kind, a, b)
                    unchanged = True
            assert full and delta and unchanged, (full, delta, unchanged)
            command(0, 1, 0, 0)
            assert header() == (2, 1280, 720)
            assert len(p.stdout.read(1280 * 720 * 4)) == 1280 * 720 * 4
            if disconnect is not None:
                disconnect.kill()
                disconnect.wait(timeout=5)
                time.sleep(0.6)
                command(0, 0, 0, 0)
                assert header() == (5, 8, 0), 'Transport loss not identified'
            else:
                command(4, 0, 0, 0)
            assert p.wait(timeout=5) == 0 and not p.stderr.read() and not p.stdout.read()
        finally:
            stop(p)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', type=Path)
    parser.add_argument('--shadow', default='freerdp-shadow-cli')
    parser.add_argument('--serve', action='store_true')
    args = parser.parse_args()
    if not args.serve and not args.worker:
        parser.error('--worker required')
    with tempfile.TemporaryDirectory(prefix='itop-shadow-private-') as name, ExitStack() as stack:
        root = Path(name)
        env = dict(PATH=os.environ['PATH'], HOME=name, USER='fixture', XDG_CONFIG_HOME=name, XDG_RUNTIME_DIR=name)

        def start(cmd):
            p = subprocess.Popen(cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            stack.callback(stop, p)
            return p

        xvfb = start(
            [
                'xvfb-run',
                '-a',
                '-s',
                '-screen 0 1280x720x24 -nolisten tcp -noreset',
                'sh',
                '-c',
                'echo "$DISPLAY" > "$HOME/display"; echo "$XAUTHORITY" > "$HOME/authority"; '
                'while ! test -f "$HOME/end"; do sleep 0.1; done',
            ]
        )

        def end_display():
            (root / 'end').touch()
            xvfb.wait(timeout=5)

        stack.callback(end_display)
        for _ in range(80):
            if (root / 'authority').is_file() and (root / 'authority').stat().st_size:
                break
            time.sleep(0.1)
        env.update(DISPLAY=(root / 'display').read_text().strip(), XAUTHORITY=(root / 'authority').read_text().strip())
        assert env['DISPLAY'] and env['DISPLAY'] != os.getenv('DISPLAY')
        subprocess.run(['xsetroot', '-solid', '#ABCDEF'], env=env, check=True)
        password = secrets.token_urlsafe(24)
        digest = (
            subprocess.check_output(
                ['openssl', 'dgst', '-provider', 'legacy', '-md4', '-binary'], input=password.encode('utf-16le')
            )
            .hex()
            .upper()
        )
        sam = root / 'fixture.sam'
        sam.write_text('fixture:::' + digest + ':::\n')
        with socket.socket() as sock:
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]
        server = start(
            [args.shadow, '/bind-address:127.0.0.1', f'/port:{port}', '/sam-file:' + str(sam), '/sec:nla', '-gfx']
        )
        crt = root / 'freerdp/shadow/shadow.crt'
        for _ in range(100):
            assert server.poll() is None
            if crt.exists() and '127.0.0.1:' + str(port) in subprocess.check_output(
                ['ss', '-ltn', 'sport = :' + str(port)], text=True
            ):
                break
            time.sleep(0.1)
        else:
            raise TimeoutError('Shadow unavailable')
        der = subprocess.check_output(['openssl', 'x509', '-in', str(crt), '-outform', 'DER'])
        login = dict(
            host='127.0.0.1', port=port, username='fixture', password=password, sha256=hashlib.sha256(der).hexdigest()
        )
        if args.serve:
            info = root / 'connection.json'
            info.touch(mode=0o600)
            info.write_text(json.dumps(login))
            print('Private loopback fixture active, temporary configuration file:', info, flush=True)
            for i in range(600):
                if (root / 'stop').exists():
                    break
                if i % 2 == 0:
                    subprocess.run(['xsetroot', '-solid', '#ABCDEF' if i % 4 == 0 else '#4567AB'], env=env, check=True)
                time.sleep(1)
        else:
            for monitors in (1, 2):
                exercise(args.worker.resolve(), login, env, start, monitors, server if monitors == 2 else None)
                print(f'PASS NLA, full RGBA, patch, unchanged, input, layout request ({monitors} monitors)')
            print('PASS explicit refresh and transport loss')


if __name__ == '__main__':
    main()

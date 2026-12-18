"""Loopback smoke test for the Linux single-file backend via desktop JSON and binary RPC.

Requires the same tools as test_shadow.py and a mounted /proc. The digest is
the SHA-256 of the audited worker before embedding it in Organizer.Backend.
Run python3 native/rdp/test_embedded.py PACKAGE_DIR --worker-sha256 HASH [--decoy].
"""

import argparse
import ctypes
import errno
import fcntl
import hashlib
import json
import os
import secrets
import select
import shutil
import signal
import subprocess as sp
import sys
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path


@contextmanager
def shadow(root, env):
    script = Path(__file__).resolve().with_name('test_shadow.py')
    fixture = sp.Popen(
        [sys.executable, '-B', script, '--serve'], env=dict(env, TMPDIR=str(root)), cwd=root, stdout=sp.PIPE, text=True
    )
    info = None
    try:
        assert select.select([fixture.stdout], [], [], 25)[0], 'Shadow startup timed out'
        line = fixture.stdout.readline()
        assert line.startswith('Private loopback fixture active, temporary configuration file: ')
        info = Path(line.split(': ', 1)[1].strip()).resolve(strict=True)
        assert info.is_relative_to(root) and info.name == 'connection.json' and not info.stat().st_mode & 0o077
        login = json.loads(info.read_text())
        port = login['port']
        assert login['host'] == '127.0.0.1' and isinstance(port, int)
        sockets = sp.check_output(['ss', '-H', '-ltn', f'sport = :{port}'], text=True, env=env)
        assert [row.split()[3] for row in sockets.splitlines()] == [f'127.0.0.1:{port}']
        yield login
    finally:
        if info and info.is_relative_to(root) and info.parent.exists():
            (info.parent / 'stop').touch()
        elif fixture.poll() is None:
            fixture.send_signal(signal.SIGINT)
        try:
            assert fixture.wait(timeout=12) == 0
        except sp.TimeoutExpired:
            fixture.kill()
            fixture.wait()
            raise


@contextmanager
def desktop(backend, home, env, *, reject_seals=False):
    p = sp.Popen(
        [backend, '--data-dir', home / 'workspace'],
        env=env,
        cwd=home,
        stdin=sp.PIPE,
        stdout=sp.PIPE,
        stderr=sp.PIPE,
        preexec_fn=deny_sealing if reject_seals else None,
    )
    seq = 0

    def rpc(method, args=None, fail=False):
        nonlocal seq
        seq += 1
        p.stdin.write(json.dumps(dict(id=seq, method=method, args=args or {})).encode() + b'\n')
        p.stdin.flush()
        while True:
            reply = p.stdout.readline()
            assert reply, 'Backend stopped during ' + method
            result = json.loads(reply)
            if 'notification' in result:
                continue
            assert result['id'] == seq and result['ok'] is not fail, method
            return result['error' if fail else 'result']

    try:
        yield p, rpc
        p.stdin.close()
        assert p.wait(timeout=8) == 0
        assert p.stderr.read() == b'', 'Unexpected backend stderr'
    finally:
        if p.poll() is None:
            p.stdin.close()
            try:
                p.wait(timeout=5)
            except sp.TimeoutExpired:
                p.kill()
                p.wait()


def deny_sealing():
    """Only in the disposable test child, simulate a kernel denying F_ADD_SEALS.

    Breaking a system library like zlib can disable the .NET runtime itself.
    This exercises the worker's fail-closed path without damaging the vault.
    """

    class Comparison(ctypes.Structure):
        _fields_ = [('arg', ctypes.c_uint), ('op', ctypes.c_int), ('a', ctypes.c_uint64), ('b', ctypes.c_uint64)]

    lib = ctypes.CDLL('libseccomp.so.2')
    lib.seccomp_init.restype = ctypes.c_void_p
    context = ctypes.c_void_p(lib.seccomp_init(0x7FFF0000))  # SCMP_ACT_ALLOW
    assert context.value
    try:
        syscall = lib.seccomp_syscall_resolve_name(b'fcntl')
        assert syscall >= 0
        match = Comparison(1, 4, fcntl.F_ADD_SEALS, 0)  # SCMP_CMP_EQ, second argument
        deny = 0x50000 | errno.EPERM  # SCMP_ACT_ERRNO
        assert lib.seccomp_rule_add_array(context, deny, syscall, 1, ctypes.byref(match)) == 0
        assert lib.seccomp_load(context) == 0
    finally:
        lib.seccomp_release(context)


def check_worker(pid, expected, secrets):
    # The .NET thread launching the worker can differ between sessions.
    children = set()
    for path in Path(f'/proc/{pid}/task').glob('*/children'):
        try:
            children.update(path.read_text().split())
        except FileNotFoundError:
            pass
    workers = []
    for child in children:
        try:
            libraries = {
                row.split('/')[-1].strip() for row in Path(f'/proc/{child}/maps').read_text().splitlines() if '/' in row
            }
            if os.readlink(f'/proc/{child}/exe').startswith('/memfd:itop-rdp'):
                assert not any(n.startswith(('libfreerdp', 'libwinpr')) for n in libraries)
                assert {'libssl', 'libcrypto'} <= {name.split('.')[0] for name in libraries}
                workers.append((child, sorted(n for n in libraries if n.startswith(('libssl', 'libcrypto')))))
        except FileNotFoundError:
            pass
    assert len(workers) == 1, 'Expected exactly one RDP worker'
    child, libs = workers[0]
    with open(f'/proc/{child}/exe', 'rb') as exe:
        seals = fcntl.fcntl(exe, fcntl.F_GET_SEALS)
        required = fcntl.F_SEAL_WRITE | fcntl.F_SEAL_SEAL | fcntl.F_SEAL_SHRINK | fcntl.F_SEAL_GROW
        assert (seals & required) == required
        assert hashlib.file_digest(exe, 'sha256').hexdigest() == expected
    for process in (child, pid):
        for name in ('cmdline', 'environ'):
            value = Path(f'/proc/{process}/{name}').read_bytes()
            assert all(secret.encode() not in value for secret in secrets)
    print('PASS sealed worker', expected, ','.join(libs), 'no passwords in process arguments or environment')
    return child


def connect(rpc, login, master, monitors):
    layout = dict(width=1280, height=720, monitors=monitors, dynamic=True)
    endpoint = dict(host=login['host'], port=login['port'])
    pin = dict(confirmed=True, fingerprint=login['sha256'])
    wrong = dict(confirmed=True, fingerprint='0' * 64)
    if monitors == 1:
        data = dict(
            endpoint,
            id='quick-rdp-local',
            quick=True,
            layout=layout,
            username=login['username'],
            password=login['password'],
        )
        assert rpc('rdp-open', data)['certificate'].lower() == login['sha256']
        assert 'Zertifikat' in rpc('rdp-open', dict(data, **wrong), fail=True)
        session = rpc('rdp-open', dict(data, **pin))
    else:
        sid = rpc('save-server', dict(server=dict(endpoint, name='Local RDP test', protocol='RDP')))
        account = dict(
            serverId=sid, kind='password', name='RDP login', username=login['username'], secret=login['password']
        )
        cid = rpc('save-credential', dict(credential=account))
        profile = dict(endpoint, id=sid, credentialId=cid)
        assert rpc('save-rdp-profile', profile)
        request = dict(id=sid, layout=layout)
        assert rpc('rdp-open', request)['certificate'].lower() == login['sha256']
        assert 'Zertifikat' in rpc('save-rdp-profile', dict(profile, **wrong), fail=True)
        assert rpc('save-rdp-profile', dict(profile, **pin))
        assert rpc('lock')
        reopened = rpc('unlock', dict(password=master))
        assert login['password'] not in json.dumps(reopened)
        assert reopened['servers'][0]['rdp']['fingerprint'].lower() == login['sha256']
        session = rpc('rdp-open', request)
        print('PASS saved profile and automatic credentials after locking and reopening the vault')
    assert (session['width'], session['height']) == (1280, 720)
    print('PASS matching certificate challenge, wrong pin refused, NLA login, requested monitors', monitors)
    return session['sessionId']


def frames(rpc, stream, token):
    # The Xvfb fixture alternates these two background colors every two seconds.
    colors = set()
    count = 0
    deadline = time.monotonic() + 10
    events = [[1, 2048, 500, 300], [2, 0, 17, 0], [2, 32768, 17, 0], [3, 0, 252, 0], [3, 32768, 252, 0]]
    while time.monotonic() < deadline:
        frame = rpc(
            'rdp-io', dict(binary=True, sessionId=token, full=count % 3 == 0, events=events if count == 1 else [])
        )
        assert frame['sessionId'] == token
        size = frame['payloadLength']
        assert size == 4 * frame['patchWidth'] * frame['patchHeight'] <= 1280 * 720 * 4
        pixels = stream.read(size)
        assert len(pixels) == size
        if size == 1280 * 720 * 4:
            colors.add(pixels[:4].hex())
        count += 1
        if {'abcdefff', '4567abff'} <= colors and count >= 3:
            print('PASS 1280x720 RGBA, two Xvfb colors, keyboard and pointer sent, frames', count)
            return
        time.sleep(0.13)
    raise TimeoutError('Missing Xvfb color change')


def exercise(backend, login, home, env, expected):
    master = secrets.token_urlsafe(34)
    with desktop(backend, home, env) as (p, rpc):
        version = rpc('status')['workspace']['version']
        assert rpc('unlock', dict(password=master, create=True))['rdpAvailable']
        print('PASS version', version, 'new isolated workspace, rdpAvailable=true')
        for monitors in (1, 2):
            token = connect(rpc, login, master, monitors)
            child = check_worker(p.pid, expected, [login['password'], master])
            frames(rpc, p.stdout, token)
            assert rpc('rdp-close', dict(sessionId=token)) is True
            assert not Path(f'/proc/{child}').exists()
            assert rpc('rdp-close', dict(sessionId=token)) is False
            assert 'beendet' in rpc('rdp-io', dict(sessionId=token), fail=True)
            print('PASS graceful close, worker exited, stale token rejected')
        assert rpc('lock')
    for path in (home / 'workspace').rglob('*'):
        if path.is_file():
            content = path.read_bytes()
            assert login['password'].encode() not in content and master.encode() not in content
    print('PASS no plaintext fixture credentials in workspace files, backend exited')


def timeout(sig, frame):
    raise TimeoutError('Timed out waiting for packaged RDP test')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('package', type=Path)
    parser.add_argument('--worker-sha256', required=True)
    parser.add_argument(
        '--decoy',
        action='store_true',
        help='Test a stale worker and denial of memfd sealing in a child (requires libseccomp.so.2).',
    )
    args = parser.parse_args()
    if not __debug__:
        parser.error('Run with assertions enabled')
    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(90)
    with tempfile.TemporaryDirectory(prefix='itop-embedded-') as name:
        root = Path(name).resolve()
        backend = args.package.resolve(strict=True) / 'Organizer.Backend'
        with backend.open('rb') as binary:
            print('Backend SHA256', hashlib.file_digest(binary, 'sha256').hexdigest())
        if args.decoy:
            backend = Path(shutil.copy2(backend, root))
            decoy = root / 'itop-rdp'
            decoy.write_text('#!/bin/sh\ntouch "$HOME/used-decoy"\nexit 1\n')
            decoy.chmod(0o700)
        home = root / 'home'
        home.mkdir()
        env = dict(
            HOME=str(home),
            USER='fixture',
            PATH=os.environ['PATH'],
            XDG_CONFIG_HOME=str(home / 'config'),
            XDG_DATA_HOME=str(home / 'data'),
            XDG_RUNTIME_DIR=str(home),
            XDG_CACHE_HOME=str(home / 'cache'),
            LANG='C.UTF-8',
            DOTNET_EnableDiagnostics='0',
        )
        with shadow(root, env) as login:
            exercise(backend, login, home, env, args.worker_sha256)
        if args.decoy:
            broken = root / 'broken'
            broken.mkdir()
            with desktop(backend, broken, env, reject_seals=True) as (_, rpc):
                assert rpc('unlock', dict(password=secrets.token_urlsafe(34), create=True))['rdpAvailable'] is False
            assert not (home / 'used-decoy').exists()
            print('PASS stale adjacent worker ignored, denial of sealing disables RDP but vault still opens')
    signal.alarm(0)


if __name__ == '__main__':
    os.umask(0o077)
    main()

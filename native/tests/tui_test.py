"""Linux acceptance: actual Bash/vim/htop behind a loopback SSH PTY, never real hosts.
Set ITOP_TUI_CONTAINER to an isolated Podman image with Bash, vim and htop if absent on host.
"""

import base64
import fcntl
import hashlib
import os
import pathlib
import pty
import select
import signal
import socket
import struct
import subprocess
import tempfile
import termios
import threading
import time
import uuid

import paramiko
from catalog_mcp_test import BACKEND, Rpc

hostkey = paramiko.RSAKey.generate(2048)
allowed = None
shells = []


class PtyServer(paramiko.ServerInterface):
    def __init__(self):
        self.master, self.slave = pty.openpty()
        self.process = None
        self.shell = False
        self.closed = False
        self.guard = threading.Lock()

    def check_auth_publickey(self, user, key):
        return paramiko.AUTH_SUCCESSFUL if user == 'test' and key.get_base64() == allowed else paramiko.AUTH_FAILED

    def get_allowed_auths(self, user):
        return 'publickey'

    def check_channel_request(self, kind, channel):
        return paramiko.OPEN_SUCCEEDED if kind == 'session' else paramiko.OPEN_FAILED_ADMINISTRATIVELY_PROHIBITED

    def check_channel_pty_request(self, channel, term, width, height, *args):
        assert term == b'xterm-256color'
        self.resize(width, height)
        return True

    def resize(self, width, height):
        fcntl.ioctl(self.master, termios.TIOCSWINSZ, struct.pack('HHHH', height, width, 0, 0))
        if self.process:
            try:
                os.killpg(self.process.pid, signal.SIGWINCH)
            except ProcessLookupError:
                pass

    def check_channel_window_change_request(self, channel, width, height, *args):
        self.resize(width, height)
        return True

    def check_channel_shell_request(self, channel):
        command = ['bash', '--noprofile', '--norc']
        if image := os.environ.get('ITOP_TUI_CONTAINER'):
            command = ['podman', 'run', '--rm', '--network', 'none', '-it', '-e', 'PS1=itop-test$ ', image] + command
        self.process = subprocess.Popen(
            command,
            stdin=self.slave,
            stdout=self.slave,
            stderr=self.slave,
            start_new_session=True,
            env=dict(os.environ, TERM='xterm-256color', PS1='itop-test$ '),
        )
        self.shell = True

        def copy():
            try:
                while not channel.closed and self.process.poll() is None:
                    readable, _, _ = select.select([self.master, channel], [], [], 0.1)
                    if self.master in readable:
                        data = os.read(self.master, 65536)
                        if not data:
                            break
                        channel.sendall(data)
                    if channel in readable:
                        data = channel.recv(65536)
                        if not data:
                            break
                        os.write(self.master, data)
            except (OSError, EOFError):
                pass
            finally:
                channel.close()
                if self.process.poll() is None:
                    os.killpg(self.process.pid, signal.SIGTERM)

        threading.Thread(target=copy, daemon=True).start()
        return True

    def close(self):
        with self.guard:
            if self.closed:
                return
            self.closed = True
        for fd in [self.master, self.slave]:
            try:
                os.close(fd)
            except OSError:
                pass
        if self.process and self.process.poll() is None:
            os.killpg(self.process.pid, signal.SIGTERM)
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(self.process.pid, signal.SIGKILL)


listener = socket.socket()
listener.bind(('127.0.0.1', 0))
listener.listen()
port = listener.getsockname()[1]


def serve():
    while True:
        try:
            conn, _ = listener.accept()
        except OSError:
            return

        def handle(conn):
            transport = paramiko.Transport(conn)
            transport.add_server_key(hostkey)
            server = PtyServer()
            shells.append(server)
            try:
                transport.start_server(server=server)
                while transport.is_active():
                    time.sleep(0.05)
            except (paramiko.SSHException, EOFError):
                pass
            finally:
                transport.close()
                server.close()

        threading.Thread(target=handle, args=(conn,), daemon=True).start()


threading.Thread(target=serve, daemon=True).start()
try:
    with tempfile.TemporaryDirectory(prefix='itop-tui-') as directory:
        rpc = Rpc([str(BACKEND), '--data-dir', directory])
        transcript = bytearray()
        document = '/tmp/itop-document-' + uuid.uuid4().hex
        try:
            rpc.call('unlock', dict(password='tui-test-passphrase', create=True))
            sid = rpc.call(
                'save-server', dict(server=dict(name='TUI loopback', host='127.0.0.1', port=port, user='test'))
            )
            rpc.call('generate-key', dict(name='TUI', serverId=sid))
            allowed = rpc.call('snapshot')['keys'][0]['publicKey'].split()[1]
            scan = rpc.call('host-scan', dict(id=sid))
            fingerprint = 'SHA256:' + base64.b64encode(hashlib.sha256(hostkey.asbytes()).digest()).decode().rstrip('=')
            assert scan['fingerprint'] == fingerprint
            rpc.call('host-confirm', dict(scanId=scan['scanId'], fingerprint=fingerprint, confirmed=True))
            opened = rpc.call('ssh-open', dict(id=sid, columns=100, rows=30))
            session = opened['sessionId']
            pending = bytearray()

            def send(data):
                pending.extend(
                    base64.b64decode(
                        rpc.call('ssh-io', dict(sessionId=session, inputBase64=base64.b64encode(data).decode()))[
                            'outputBase64'
                        ]
                    )
                )

            def wait(needle, seconds=12):
                output = bytearray(pending)
                pending.clear()
                until = time.monotonic() + seconds
                while time.monotonic() < until:
                    if needle in output:
                        transcript.extend(output)
                        return bytes(output)
                    output.extend(base64.b64decode(rpc.call('ssh-io', dict(sessionId=session))['outputBase64']))
                    if needle in output:
                        transcript.extend(output)
                        return bytes(output)
                    time.sleep(0.05)
                raise AssertionError((needle, bytes(output[-1000:])))

            wait(b'$ ')
            send(b"printf 'shell-ready\\n'\r")
            wait(b'shell-ready')
            print('PASS real Bash through SSH PTY')
            send(('vim -u NONE -i NONE ' + document + '\r').encode())
            screen = wait(b'\x1b[?1049h')
            assert b'\x1b[' in screen
            if output := os.environ.get('ITOP_TUI_TRANSCRIPT'):
                pathlib.Path(output + '.vim').write_bytes(screen)
            rpc.call('ssh-resize', dict(sessionId=session, columns=90, rows=28))
            send(b'iOrganizer TUI test\x1b:wq\r')
            wait(b'written')
            print('PASS real vim: screen, insert, resize, save and exit')
            send(('cat ' + document + "; rm -f -- " + document + "; printf '\\nvim-verified\\n'\r").encode())
            wait(b'vim-verified')
            send(b'htop\r')
            screen = wait(b'Load average:')
            assert b'\x1b[' in screen
            if output := os.environ.get('ITOP_TUI_TRANSCRIPT'):
                pathlib.Path(output + '.htop').write_bytes(screen)
            send(b'q')
            time.sleep(0.2)
            send(b"printf 'htop-exited\\n'\r")
            wait(b'htop-exited')
            print('PASS real htop: full-screen output and keyboard exit')
            if output := os.environ.get('ITOP_TUI_TRANSCRIPT'):
                pathlib.Path(output).write_bytes(transcript)
            rpc.call('lock')
            assert not rpc.request('ssh-io', dict(sessionId=session))['ok']
            print('PASS app lock terminates actual PTY session')
        finally:
            rpc.close()
finally:
    listener.close()
    for shell in shells:
        shell.close()

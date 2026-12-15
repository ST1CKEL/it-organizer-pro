"""Real desktop/SSH/VNC acceptance on an isolated POSIX desktop VM.
The opt-in frontend harness drives production session code; no real hosts or vaults.
"""

import argparse
import base64
import fcntl
import hashlib
import json
import os
import pathlib
import pty
import select
import shutil
import signal
import socket
import struct
import subprocess
import tempfile
import termios
import threading
import time

import paramiko
from catalog_mcp_test import Rpc
from cryptography.hazmat.decrepit.ciphers.algorithms import TripleDES
from cryptography.hazmat.primitives.ciphers import Cipher, modes


class Fixtures:
    def __init__(self):
        self.key = paramiko.RSAKey.generate(2048)
        self.allowed = ''
        self.clients = []
        self.processes = []
        self.events = []
        self.authenticated = 0
        self.container_dir = tempfile.TemporaryDirectory(prefix='itop-tui-containers-')
        self.ssh = self.listen()
        self.vnc = self.listen()
        threading.Thread(target=self.serve, args=(self.ssh, self.handle_ssh), daemon=True).start()
        threading.Thread(target=self.serve, args=(self.vnc, self.handle_vnc), daemon=True).start()

    def listen(self):
        listener = socket.socket()
        listener.bind(('127.0.0.1', 0))
        listener.listen()
        return listener

    def serve(self, listener, callback):
        while True:
            try:
                conn, _ = listener.accept()
            except OSError:
                return
            self.clients.append(conn)

            def run(conn):
                try:
                    callback(conn)
                except (OSError, EOFError, paramiko.SSHException):
                    pass
                finally:
                    conn.close()
                    self.clients.remove(conn)

            threading.Thread(target=run, args=(conn,), daemon=True).start()

    def stop_process(self, process):
        if process.poll() is None:
            try:
                os.killpg(process.pid, signal.SIGHUP)
            except ProcessLookupError:
                pass
            try:
                process.wait(timeout=2)
            except subprocess.TimeoutExpired:
                pass
        cid = getattr(process, 'itop_cid', None)
        if cid and pathlib.Path(cid).exists():
            try:
                value = pathlib.Path(cid).read_text().strip()
            except FileNotFoundError:
                value = ''
            if len(value) == 64 and all(c in '0123456789abcdef' for c in value):
                subprocess.run(
                    ['podman', 'rm', '--force', '--time', '0', '--ignore', value],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=8,
                )
        if process.poll() is None:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait(timeout=3)

    def handle_ssh(self, conn):
        owner = self

        class Server(paramiko.ServerInterface):
            def __init__(self):
                self.targets = {}
                self.master = None
                self.process = None

            def check_auth_publickey(self, user, key):
                return (
                    paramiko.AUTH_SUCCESSFUL
                    if user == 'test' and key.get_base64() == owner.allowed
                    else paramiko.AUTH_FAILED
                )

            def get_allowed_auths(self, user):
                return 'publickey'

            def check_channel_request(self, kind, ident):
                return (
                    paramiko.OPEN_SUCCEEDED if kind == 'session' else paramiko.OPEN_FAILED_ADMINISTRATIVELY_PROHIBITED
                )

            def check_channel_direct_tcpip_request(self, ident, origin, destination):
                if destination != ('127.0.0.1', owner.vnc.getsockname()[1]):
                    return paramiko.OPEN_FAILED_ADMINISTRATIVELY_PROHIBITED
                self.targets[ident] = destination
                return paramiko.OPEN_SUCCEEDED

            def resize(self, width, height):
                if self.master is not None:
                    fcntl.ioctl(self.master, termios.TIOCSWINSZ, struct.pack('HHHH', height, width, 0, 0))
                if self.process and self.process.poll() is None:
                    os.killpg(self.process.pid, signal.SIGWINCH)

            def check_channel_pty_request(self, channel, term, width, height, *args):
                assert term == b'xterm-256color'
                self.size = (width, height)
                return True

            def check_channel_window_change_request(self, channel, width, height, *args):
                self.resize(width, height)
                return True

            def check_channel_shell_request(self, channel):
                master, slave = pty.openpty()
                self.master = master
                self.resize(*self.size)
                command = ['bash', '--noprofile', '--norc']
                cid = None
                if image := os.environ.get('ITOP_TUI_CONTAINER'):
                    cid = str(pathlib.Path(owner.container_dir.name) / (os.urandom(12).hex() + '.cid'))
                    command = [
                        'podman',
                        'run',
                        '--rm',
                        '--cidfile',
                        cid,
                        '--network',
                        'none',
                        '-it',
                        '-e',
                        'PS1=itop-vm$ ',
                        image,
                    ] + command
                self.process = subprocess.Popen(
                    command,
                    stdin=slave,
                    stdout=slave,
                    stderr=slave,
                    start_new_session=True,
                    env=dict(os.environ, TERM='xterm-256color', PS1='itop-vm$ '),
                )
                owner.processes.append(self.process)
                os.close(slave)
                self.process.itop_cid = cid

                def copy():
                    try:
                        while not channel.closed and self.process.poll() is None:
                            readable, _, _ = select.select([master, channel], [], [], 0.1)
                            if master in readable:
                                data = os.read(master, 65536)
                                if not data:
                                    break
                                channel.sendall(data)
                            if channel in readable:
                                data = channel.recv(65536)
                                if not data:
                                    break
                                os.write(master, data)
                    except (OSError, EOFError):
                        pass
                    finally:
                        channel.close()
                        os.close(master)
                        owner.stop_process(self.process)

                threading.Thread(target=copy, daemon=True).start()
                return True

        transport = paramiko.Transport(conn)
        transport.add_server_key(self.key)
        server = Server()
        try:
            transport.start_server(server=server)
            while transport.is_active():
                channel = transport.accept(0.05)
                if channel is not None and channel.chanid in server.targets:
                    target = socket.create_connection(server.targets.pop(channel.chanid), timeout=5)

                    def pump(source, destination):
                        try:
                            while data := source.recv(65536):
                                destination.sendall(data)
                        except (OSError, EOFError):
                            pass
                        finally:
                            try:
                                destination.shutdown(1)
                            except (OSError, TypeError):
                                pass
                            source.close()

                    threading.Thread(target=pump, args=(channel, target), daemon=True).start()
                    threading.Thread(target=pump, args=(target, channel), daemon=True).start()
        finally:
            transport.close()

    def handle_vnc(self, conn):
        def exact(n):
            data = bytearray()
            while len(data) < n:
                chunk = conn.recv(n - len(data))
                if not chunk:
                    raise EOFError()
                data.extend(chunk)
            return bytes(data)

        conn.sendall(b'RFB 003.008\n')
        assert exact(12) == b'RFB 003.008\n'
        conn.sendall(b'\1\2')
        assert exact(1) == b'\2'
        challenge = os.urandom(16)
        conn.sendall(challenge)
        key = bytes(int(f'{v:08b}'[::-1], 2) for v in b'vnc-pass')
        assert exact(16) == Cipher(TripleDES(key * 3), modes.ECB()).encryptor().update(challenge)
        self.authenticated += 1
        conn.sendall(bytes(4))
        exact(1)
        name = b'Isolated VM desktop'
        conn.sendall(
            struct.pack('>HH', 640, 360)
            + struct.pack('>BBBBHHHBBBxxx', 32, 24, 0, 1, 255, 255, 255, 0, 8, 16)
            + struct.pack('>I', len(name))
            + name
        )
        pixels = (
            bytes([24, 32, 43, 0]) * 640 * 120
            + bytes([72, 218, 222, 0]) * 640 * 120
            + bytes([85, 145, 220, 0]) * 640 * 120
        )
        while True:
            kind = exact(1)[0]
            if kind == 0:
                exact(19)
            elif kind == 2:
                header = exact(3)
                exact(struct.unpack('>H', header[1:])[0] * 4)
            elif kind == 3:
                exact(9)
                conn.sendall(b'\0\0\0\1' + struct.pack('>HHHHi', 0, 0, 640, 360, 0) + pixels)
            elif kind == 5:
                self.events.append(('pointer', exact(5).hex()))
            elif kind == 4:
                self.events.append(('key', exact(7).hex()))
            else:
                raise AssertionError(kind)

    def close(self):
        self.ssh.close()
        self.vnc.close()
        for conn in self.clients[:]:
            try:
                conn.shutdown(2)
            except OSError:
                pass
            conn.close()
        for process in self.processes:
            self.stop_process(process)
        self.container_dir.cleanup()


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--frontend', required=True)
    parser.add_argument('--backend', required=True)
    parser.add_argument('--output', required=True)
    args = parser.parse_args()
    if not os.environ.get('ITOP_TUI_CONTAINER'):
        assert all(shutil.which(tool) for tool in ['bash', 'vim', 'htop']), (
            'Install bash/vim/htop on the test endpoint or set ITOP_TUI_CONTAINER to the prepared test image.'
        )
    output = pathlib.Path(args.output).resolve()
    output.mkdir(parents=True, exist_ok=True)
    backend = str(pathlib.Path(args.backend).resolve())
    frontend = str(pathlib.Path(args.frontend).resolve())
    fixtures = Fixtures()
    try:
        with (
            tempfile.TemporaryDirectory(prefix='itop-ui-') as directory,
            tempfile.TemporaryDirectory(prefix='itop-vm-backup-') as backup_directory,
        ):
            rpc = Rpc([backend, '--data-dir', directory])
            try:
                password = 'ui-test-passphrase-only'
                rpc.call('unlock', dict(password=password, create=True))
                ssh = rpc.call(
                    'save-server',
                    dict(
                        server=dict(
                            name='Linux 2 – Native VM',
                            host='127.0.0.1',
                            port=fixtures.ssh.getsockname()[1],
                            user='test',
                            protocol='SSH',
                            project='VM-Labor',
                        )
                    ),
                )
                rpc.call('generate-key', dict(name='VM only', serverId=ssh))
                key = rpc.call('snapshot')['keys'][0]
                fixtures.allowed = key['publicKey'].split()[1]
                gateway = rpc.call(
                    'save-server',
                    dict(
                        server=dict(
                            name='Linux 10 – Gateway mit langem Namen',
                            host='127.0.0.1',
                            port=fixtures.ssh.getsockname()[1],
                            user='test',
                            protocol='SSH',
                            project='VM-Labor',
                            keyId=key['id'],
                        )
                    ),
                )
                target = rpc.call(
                    'save-server', dict(server=dict(name='Desktop via Gateway', host='192.0.2.10', protocol='HTTPS'))
                )
                direct = rpc.call(
                    'save-server', dict(server=dict(name='Desktop direkt', host='127.0.0.1', protocol='HTTPS'))
                )
                fingerprint = 'SHA256:' + base64.b64encode(
                    hashlib.sha256(fixtures.key.asbytes()).digest()
                ).decode().rstrip('=')
                for ident in [ssh, gateway]:
                    scan = rpc.call('host-scan', dict(id=ident))
                    assert scan['fingerprint'] == fingerprint
                    rpc.call('host-confirm', dict(scanId=scan['scanId'], fingerprint=fingerprint, confirmed=True))
                for ident, transport, gw in [(ssh, 'ssh', ''), (target, 'ssh', gateway), (direct, 'direct', '')]:
                    cred = rpc.call(
                        'save-credential', dict(credential=dict(name='VM VNC', serverId=ident, secret='vnc-pass'))
                    )
                    rpc.call(
                        'save-vnc-profile',
                        dict(
                            id=ident,
                            profile=dict(
                                transport=transport,
                                host='127.0.0.1',
                                port=fixtures.vnc.getsockname()[1],
                                gatewayId=gw,
                                credentialId=cred,
                            ),
                        ),
                    )
                backup = str(pathlib.Path(backup_directory) / 'full.itbackup')
                rpc.call('backup', dict(path=backup, password='vm-backup-passphrase'))
                baseline = rpc.call('snapshot')
                rpc.call('save-server', dict(server=dict(name='Restore probe', host='192.0.2.99')))
                preview = rpc.call('preview-backup', dict(path=backup, password='vm-backup-passphrase'))
                rpc.call('restore-backup', dict(id=preview['id'], password=password, confirmed=True))
                rpc.call('unlock', dict(password=password))
                restored = rpc.call('snapshot')
                assert (
                    restored['servers'] == baseline['servers']
                    and restored['keys'] == baseline['keys']
                    and restored['credentials'] == baseline['credentials']
                )
            finally:
                rpc.close()
            config = pathlib.Path(directory) / 'scenario.json'
            config.write_text(
                json.dumps(
                    dict(
                        ssh=ssh,
                        gateway=gateway,
                        target=target,
                        direct=direct,
                        document='/tmp/itop-vim-' + pathlib.Path(directory).name,
                        output=str(output),
                    )
                )
            )
            env = dict(
                os.environ,
                ITOP_DATA_DIR=directory,
                ITOP_BACKEND=backend,
                ITOP_UI_SHOT=str(output / 'unused.png'),
                ITOP_UI_THEME='dark',
                ITOP_UI_LIVE_CONFIG=str(config),
            )
            result = subprocess.run([frontend], env=env, capture_output=True, text=True, timeout=120)
            assert result.returncode == 0, (result.stdout, result.stderr)
            report = json.loads((output / 'live-result.json').read_text())
            assert all(report.values())
            for _ in range(60):
                if not fixtures.clients:
                    break
                time.sleep(0.05)
            assert not fixtures.clients, 'lock/exit must close every SSH connection and VNC tunnel'
            assert fixtures.authenticated >= 4 and len(fixtures.events) >= 9, (fixtures.authenticated, fixtures.events)
            report.update(
                fullBackupRestored=True,
                loopbackEndpointsClosed=True,
                vncAuthenticatedSessions=fixtures.authenticated,
                vncInputEvents=len(fixtures.events),
            )
            (output / 'live-result.json').write_text(json.dumps(report, indent=2) + '\n')
            print(
                'PASS native desktop: real Bash/vim/htop, all three VNC paths, input, session lifecycle and full restore',
                flush=True,
            )
    finally:
        fixtures.close()

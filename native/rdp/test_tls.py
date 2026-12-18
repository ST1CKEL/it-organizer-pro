"""Loopback-only TLS regression tests. Run with Python 3.11+ and the openssl CLI.

python3 native/rdp/test_tls.py --worker /path/to/itop-rdp
"""

import argparse
import hashlib
import os
import select
import socket
import ssl
import struct
import subprocess
import tempfile
import time
from pathlib import Path

LOOPBACK = '127.0.0.1'


def server(folder, address):
    cert, key = folder / 'cert.pem', folder / 'key.pem'
    subprocess.run(
        [
            'openssl',
            'req',
            '-x509',
            '-newkey',
            'rsa:2048',
            '-nodes',
            '-days',
            '1',
            '-subj',
            '/CN=itop-test',
            '-addext',
            f'subjectAltName=IP:{address}',
            '-keyout',
            str(key),
            '-out',
            str(cert),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(cert, key)
    fingerprint = hashlib.sha256(ssl.PEM_cert_to_DER_cert(cert.read_text())).hexdigest()
    return context, fingerprint


def check(worker, folder, context, *, pin='', trusted=False, gateway=False, expected, nla=True, cancel=False):
    env = dict(
        os.environ,
        HOME=str(folder),
        XDG_CONFIG_HOME=str(folder),
        SSL_CERT_DIR=str(folder),
        SSL_CERT_FILE=str(folder / ('cert.pem' if trusted else 'absent.pem')),
    )
    with socket.socket() as listener, socket.socket() as target:
        for sock in (listener, target):
            sock.bind((LOOPBACK, 0))
            sock.listen()
        port = str(listener.getsockname()[1])
        fields = [
            LOOPBACK,
            str(target.getsockname()[1]) if gateway else port,
            'LAB\\test',
            'test-only',
            pin,
            LOOPBACK if gateway else '',
            port if gateway else '0',
            'GW\\user' if gateway else '',
            'test-only-gateway' if gateway else '',
        ]
        payload = b''.join(struct.pack('<I', len(s)) + s.encode('ascii') for s in fields)
        with subprocess.Popen(
            [worker], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env
        ) as p:
            try:
                p.stdin.write(payload)
                p.stdin.flush()
                deadline = time.monotonic() + 12
                received = False
                while p.poll() is None:
                    assert time.monotonic() < deadline, 'Worker timeout'
                    ready, _, _ = select.select([listener, target], [], [], 0.05)
                    assert target not in ready, 'Direct connection bypassed the gateway'
                    if not ready:
                        continue
                    conn, _ = listener.accept()
                    with conn:
                        conn.settimeout(3)
                        if not gateway:
                            with conn.makefile('rb') as stream:
                                prefix = stream.read(4)
                                assert prefix[:2] == b'\x03\x00', prefix
                                stream.read(int.from_bytes(prefix[2:], 'big') - 4)
                            # X.224 Connection Confirm, selecting NLA or TLS-only.
                            protocol = 2 if nla else 1
                            conn.sendall(bytes.fromhex('030000130ed0000012340002000800') + struct.pack('<I', protocol))
                            if not nla:
                                assert not conn.recv(1), 'Worker negotiated without NLA'
                                continue
                        with context.wrap_socket(conn, server_side=True) as tls:
                            # End immediately, without accepting any account or forwarding traffic.
                            try:
                                received |= bool(tls.recv(1))
                            except (ssl.SSLError, ConnectionResetError):
                                pass
                            if cancel:
                                assert received and gateway and trusted
                                # Hold the HTTPS response open. The worker must
                                # notice EOF during authentication, before READY.
                                p.stdin.close()
                                p.stdin = None
                                p.wait(timeout=3)
                response, errors = p.communicate()
                assert p.returncode == 0 and not errors, 'Worker failed or wrote diagnostic output'
                # The stub stops after TLS. A valid certificate must allow the next
                # protocol message and then report a connection error.
                if isinstance(expected, str):
                    wanted = struct.pack('<III', 4, 0, 0) + expected.encode()
                else:
                    wanted = struct.pack('<III', 5, expected, 0)
                assert response == wanted, (gateway, trusted, expected, response[:12])
                assert received == (expected in (2, 21) and nla), 'Incorrect TLS acceptance'
            finally:
                if p.poll() is None:
                    p.kill()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker', required=True, type=Path)
    worker = parser.parse_args().worker.resolve()
    with tempfile.TemporaryDirectory(prefix='itop-rdp-tls-') as name:
        folder = Path(name)
        context, fingerprint = server(folder, LOOPBACK)
        for trusted in [False, True]:
            for pin in ['', fingerprint.upper(), '0' * 64]:
                if pin:
                    expected = 2 if pin.lower() == fingerprint else 6
                else:
                    expected = 2 if trusted else fingerprint
                check(worker, folder, context, pin=pin, trusted=trusted, expected=expected)
                check(worker, folder, context, pin=pin, trusted=trusted, gateway=True, expected=21 if trusted else 5)
        check(worker, folder, context, trusted=True, gateway=True, expected=21, cancel=True)
        check(worker, folder, context, trusted=True, nla=False, expected=2)
        context, fingerprint = server(folder, '192.0.2.1')
        check(worker, folder, context, trusted=True, expected=fingerprint)
        check(worker, folder, context, trusted=True, gateway=True, expected=5)
    print('PASS 16 RDP TLS cases: CA, hostname, pin, gateway separation, pending login cancellation and NLA')


if __name__ == '__main__':
    main()

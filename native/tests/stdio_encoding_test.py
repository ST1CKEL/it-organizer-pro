"""Literal UTF-8 and split code points through the actual packaged backend's pipes."""

import argparse
import json
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument('backend')
args = parser.parse_args()
expected = 'Grüße € 漢字 🔑'
with tempfile.TemporaryDirectory(prefix='itop-stdio-encoding-') as directory:
    process = subprocess.Popen(
        [args.backend, '--data-dir', directory], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE
    )
    serial = 0

    def call(method, values=None, split=False):
        global serial
        serial += 1
        wire = (json.dumps(dict(id=serial, method=method, args=values or {}), ensure_ascii=False) + '\n').encode(
            'utf-8'
        )
        if split:
            boundary = wire.index('🔑'.encode()) + 1
            process.stdin.write(wire[:boundary])
            process.stdin.flush()
            process.stdin.write(wire[boundary:])
        else:
            process.stdin.write(wire)
        process.stdin.flush()
        while True:
            line = process.stdout.readline()
            assert line and line.startswith(b'{'), 'Backend must emit JSON without a BOM'
            response = json.loads(line.decode('utf-8'))
            if response.get('id') == serial:
                assert response['ok'], response
                return response['result']

    try:
        call('unlock', dict(password=expected + '-Test', create=True))
        server = call('save-server', dict(server=dict(name=expected, host='192.0.2.50')), split=True)
        credential = call(
            'save-credential', dict(credential=dict(name=expected, username=expected, secret=expected, serverId=server))
        )
        call('lock')
        call('unlock', dict(password=expected + '-Test'))
        snapshot = call('snapshot')
        assert snapshot['servers'][0]['name'] == expected
        assert snapshot['credentials'][0]['name'] == expected
        assert snapshot['credentials'][0]['username'] == expected
        assert 'secret' not in snapshot['credentials'][0]
        assert call('reveal-credential', dict(id=credential)) == expected
        print(
            'PASS UTF-8 stdio: literal umlauts/euro/CJK/emoji, split code point, Unicode passphrase, persisted names/username/secret and BOM-free JSON'
        )
    finally:
        process.stdin.close()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
    assert process.returncode == 0

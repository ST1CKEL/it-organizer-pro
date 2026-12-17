"""Regression cases for distribution of the Windows framework-dependent backend."""

import hashlib
import json
import runpy
import struct
import unittest
from pathlib import Path
from unittest.mock import patch

bundle = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'scripts/check-windows-bundle.py'))
verify = bundle['verify']


def fixture(runtime, extra=None):
    files = dict(bundle['FILES'])
    if extra:
        del files['Organizer.Team.Client.dll']
        files[extra] = 1
    data = bytearray(b'MZ' + bytes(0x25000))
    marker = len(data)
    data.extend(bundle['MARKER'])
    header = bytearray(struct.pack('<III', 6, 0, len(files)) + b'\x02id' + bytes(40))
    for name, kind in files.items():
        offset = len(data)
        item = b'test'
        if name == bundle['CONFIG']:
            item = json.dumps({'runtimeOptions': runtime}).encode()
            struct.pack_into('<QQ', header, 31, offset, len(item))
        if name == bundle['DEPS']:
            item = b'{"libraries":{"Organizer.Backend/1.1.3":{}}}'
            struct.pack_into('<QQ', header, 15, offset, len(item))
        data.extend(item)
        header.extend(struct.pack('<QQQBB', offset, len(item), 0, kind, len(name)) + name.encode())
    struct.pack_into('<Q', data, marker - 8, len(data))
    return bytes(data + header)


class BundleTests(unittest.TestCase):
    def test_require_the_reviewed_apphost_and_the_release_version(self):
        data = fixture({'framework': bundle['RUNTIME']})
        with self.assertRaisesRegex(ValueError, 'apphost'):
            verify(data, '1.1.3')
        with patch.dict(verify.__globals__, HOST_CODE=hashlib.sha256(data[0x400:0x18800]).hexdigest()):
            self.assertCountEqual(verify(data, '1.1.3'), bundle['FILES'])
            with self.assertRaisesRegex(ValueError, 'version'):
                verify(data, '1.1.2')

    def test_reject_runtime_and_foreign_components(self):
        for config, extra in [
            ({'includedFrameworks': [bundle['RUNTIME']]}, None),
            ({'framework': bundle['RUNTIME']}, 'coreclr.dll'),
            ({'framework': {'name': 'Microsoft.NETCore.App', 'version': '10.0.13'}}, None),
        ]:
            with self.subTest(config=config, extra=extra):
                data = fixture(config, extra)
                with patch.dict(verify.__globals__, HOST_CODE=hashlib.sha256(data[0x400:0x18800]).hexdigest()):
                    with self.assertRaises(ValueError):
                        verify(data, '1.1.3')


if __name__ == '__main__':
    unittest.main()

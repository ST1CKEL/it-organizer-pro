"""Regression tests for the one-time Linux 1.1.2 bundle compatibility constraint."""

import runpy
import struct
import unittest
import zlib
from pathlib import Path
from unittest.mock import patch

layout = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'scripts/linux-update-layout.py'))
arrange = layout['arrange']


def bundle():
    body = bytearray(b'\x7fELF' + bytes(8) + layout['MARKER'])
    header = bytearray(struct.pack('<III', 6, 0, 3) + b'\x03abc' + bytes(40))
    for name, raw in [(b'first', bytes(range(255))), (b'System.IO.Pipes.dll', b'p' * 64), (b'last', b'end')]:
        block = zlib.compress(raw, 9, -15)
        header.extend(layout['ENTRY'].pack(len(body), len(raw), len(block), 1, len(name)))
        header.extend(name)
        body.extend(block)
    struct.pack_into('<Q', body, 4, len(body))
    return bytes(body + header)


class LinuxLayout(unittest.TestCase):
    def test_move_only_affected_assemblies(self):
        data = bundle()
        limit = len(zlib.compress(b'p' * 64, 9, -15))
        with patch.dict(arrange.__globals__, OFFSET=100, RAW=64, LIMIT=limit):
            result = arrange(data)
            decoder = zlib.decompressobj(-15)
            self.assertEqual(decoder.decompress(result[100 : 100 + limit]), b'p' * 64)
            self.assertTrue(decoder.eof and not decoder.unused_data)
            self.assertEqual(arrange(result), result)
            entries = layout['manifest'](result)[2]
            self.assertEqual(layout['contents'](result, entries['first']), bytes(range(255)))
            self.assertEqual(layout['contents'](result, entries['last']), b'end')
            self.assertEqual(entries['last'], layout['manifest'](data)[2]['last'])

    def test_reject_unsupported_or_corrupt_layout(self):
        data = bundle()
        header = struct.unpack_from('<Q', data, 4)[0]
        for offset in (0, 12, header, header + 56 + 24):
            with (
                self.subTest(offset=offset),
                patch.dict(arrange.__globals__, OFFSET=100, RAW=64, LIMIT=len(zlib.compress(b'p' * 64, 9, -15))),
            ):
                changed = bytearray(data)
                changed[offset] ^= 1
                with self.assertRaises(ValueError):
                    arrange(changed)
        for size, limit in ((65, 24), (64, 2)):
            with patch.dict(arrange.__globals__, OFFSET=100, RAW=size, LIMIT=limit), self.assertRaises(ValueError):
                arrange(data)


if __name__ == '__main__':
    unittest.main()

"""Check the committed artwork and both platform containers without a graphics runtime."""

import re
import struct
import unittest
from pathlib import Path
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / 'assets/app-icon'
SIZES = (16, 24, 32, 48, 64, 128, 256, 512, 1024)


def png(size):
    return (ART / f'icon-{size}.png').read_bytes()


class AppIconTest(unittest.TestCase):
    def test_self_contained_vector_masters(self):
        for file in ('it-organizer.svg', 'it-organizer-small.svg', 'workspace.svg', '../network.svg'):
            source = (ART / file).read_text(encoding='utf-8')
            self.assertIn('SPDX-License-Identifier: MIT', source)
            self.assertNotRegex(source, r'<!DOCTYPE|<!ENTITY|@import|data:|<\?xml-stylesheet')
            elements = list(ElementTree.fromstring(source).iter())
            ids = {e.attrib['id'] for e in elements if 'id' in e.attrib}
            for element in elements:
                self.assertIn(
                    element.tag.split('}')[-1],
                    {
                        'svg',
                        'title',
                        'desc',
                        'defs',
                        'path',
                        'rect',
                        'circle',
                        'g',
                        'use',
                        'linearGradient',
                        'radialGradient',
                        'stop',
                        'pattern',
                    },
                )
                for key, value in element.attrib.items():
                    self.assertFalse(key.startswith('on'))
                    if key.endswith('href'):
                        self.assertTrue(value.startswith('#') and value[1:] in ids)
                    for ref in re.findall(r'url\(([^)]*)\)', value):
                        self.assertTrue(ref.startswith('#') and ref[1:] in ids)

    def test_png_sizes_and_website(self):
        for size in SIZES:
            image = png(size)
            self.assertEqual(image[:8], b'\x89PNG\r\n\x1a\n')
            self.assertEqual(struct.unpack_from('>2I2B', image, 16), (size, size, 8, 6))
        self.assertEqual((ROOT / 'pages/assets/app-icon.png').read_bytes(), png(128))
        self.assertEqual(struct.unpack_from('>II', (ART / 'workspace.png').read_bytes(), 16), (1024, 1536))

    def test_classic_exports(self):
        classic = ROOT / 'classic/src-tauri/icons'
        for suffix in ('svg', 'icns', 'ico'):
            self.assertEqual((ART / f'it-organizer.{suffix}').read_bytes(), (classic / f'icon.{suffix}').read_bytes())
        for size in (32, 64, 128):
            self.assertEqual((classic / f'{size}x{size}.png').read_bytes(), png(size))
        self.assertEqual((classic / '128x128@2x.png').read_bytes(), png(256))
        self.assertEqual((classic / 'icon.png').read_bytes(), png(512))

    def test_windows_ico(self):
        data = (ART / 'it-organizer.ico').read_bytes()
        self.assertEqual(struct.unpack_from('<3H', data), (0, 1, 7))
        for index, size in enumerate(SIZES[:7]):
            w, h, _, _, planes, bits, length, pos = struct.unpack_from('<4B2H2I', data, 6 + 16 * index)
            self.assertEqual((w or 256, h or 256, planes, bits), (size, size, 1, 32))
            self.assertEqual(data[pos : pos + length], png(size))

    def test_macos_icns(self):
        data = (ART / 'it-organizer.icns').read_bytes()
        self.assertEqual(struct.unpack_from('>4sI', data), (b'icns', len(data)))
        frames = dict(
            icp4=16, icp5=32, icp6=64, ic07=128, ic08=256, ic09=512, ic10=1024, ic11=32, ic12=64, ic13=256, ic14=512
        )
        pos = 8
        while pos < len(data):
            tag, length = struct.unpack_from('>4sI', data, pos)
            self.assertGreater(length, 8)
            self.assertEqual(data[pos + 8 : pos + length], png(frames.pop(tag.decode('ascii'))))
            pos += length
        self.assertEqual(pos, len(data))
        self.assertFalse(frames)


if __name__ == '__main__':
    unittest.main()

#!/usr/bin/env python3
"""Export the native product icon. Requires ImageMagick (RSVG) and Pillow.

Committed outputs are used directly by builds; this is a design-time tool only.
Run from any directory; --check verifies that the committed exports are current.
"""
import argparse
import hashlib
import io
from pathlib import Path
import subprocess
import struct
import tempfile

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / 'assets/app-icon'
SIZES = (16, 24, 32, 48, 64, 128, 256, 512, 1024)


def render(source, size):
    data = subprocess.check_output([
        'magick', '-background', 'none', str(source), '-resize', f'{size}x{size}',
        '-strip', 'PNG32:-',
    ])
    return Image.open(io.BytesIO(data)).convert('RGBA')


def preview(images, path):
    board = Image.new('RGB', (1440, 980), '#FAFAFA')
    draw = ImageDraw.Draw(board)
    draw.rectangle((720, 0, 1440, 980), fill='#1F1F1F')
    font_path = ROOT / 'assets/fonts/RedHatText-Regular.otf'
    title = ImageFont.truetype(str(ROOT / 'assets/fonts/RedHatText-Bold.otf'), 38)
    text = ImageFont.truetype(str(font_path), 20)
    small = ImageFont.truetype(str(font_path), 16)
    for left, fg, secondary in [(0, '#242424', '#616161'), (720, '#F5F5F5', '#BDBDBD')]:
        draw.text((left + 48, 38), 'IT-Organizer Pro', font=title, fill=fg)
        draw.text((left + 48, 93), 'Serverregister', font=text, fill=secondary)
        hero = images[512].resize((352, 352), Image.Resampling.LANCZOS)
        board.paste(hero, (left + 184, 166), hero)
        draw.text((left + 48, 570), 'Desktop-Größen in tatsächlicher Auflösung', font=text, fill=fg)
        x = left + 48
        for size in (16, 24, 32, 48, 64, 128, 256):
            image = images[size]
            board.paste(image, (x, 658 + (256 - size) // 2), image)
            draw.text((x + size / 2, 936), str(size), font=small, fill=secondary, anchor='mm')
            x += size + 19
    board.save(path)


def export(folder):
    images = {}
    for size in SIZES:
        source = ASSETS / ('it-organizer-small.svg' if size <= 32 else 'it-organizer.svg')
        images[size] = render(source, size)
        images[size].save(folder / f'icon-{size}.png')
    # Supply each optically sized frame explicitly; do not resize the large master for ICO.
    images[256].save(folder / 'it-organizer.ico', sizes=[(s, s) for s in SIZES if s <= 256],
                     append_images=[images[s] for s in SIZES if s < 256])
    # Include native 16/32/64 frames as well as Retina frames. Pillow's default
    # ICNS writer omits the 16px 1x representation.
    chunks = []
    for kind, size in [(b'icp4', 16), (b'icp5', 32), (b'icp6', 64),
                       (b'ic07', 128), (b'ic08', 256), (b'ic09', 512), (b'ic10', 1024),
                       (b'ic11', 32), (b'ic12', 64), (b'ic13', 256), (b'ic14', 512)]:
        stream = io.BytesIO()
        images[size].save(stream, 'PNG')
        payload = stream.getvalue()
        chunks.append(struct.pack('>4sI', kind, len(payload) + 8) + payload)
    payload = b''.join(chunks)
    (folder / 'it-organizer.icns').write_bytes(struct.pack('>4sI', b'icns', len(payload) + 8) + payload)
    preview(images, folder / 'preview.png')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    if args.check:
        with tempfile.TemporaryDirectory(prefix='itop-icon-export-') as tmp:
            folder = Path(tmp)
            export(folder)
            for file in sorted(folder.iterdir()):
                committed = ASSETS / file.name
                if not committed.is_file() or hashlib.sha256(file.read_bytes()).digest() != hashlib.sha256(committed.read_bytes()).digest():
                    raise SystemExit(f'Icon export differs: {committed}')
        print('All product icon exports match their SVG sources.')
    else:
        export(ASSETS)
        print('Exported native app icons and preview to', ASSETS)


if __name__ == '__main__':
    main()

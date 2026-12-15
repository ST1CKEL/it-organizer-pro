#!/usr/bin/env python3
"""Verify the reviewed project artwork, font notices and MIT license without network access."""

import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FOLDERS = {'assets': 'shared', 'classic/src-tauri/icons': 'classic', 'pages/assets': 'pages'}
LICENSES = {'MIT', 'OFL-1.1', 'CC-BY-SA-4.0'}


def digest(path):
    data = path.read_bytes()
    if path.suffix not in {'.png', '.ico', '.icns', '.webp', '.woff2', '.ttf', '.otf'}:
        data = data.replace(b'\r\n', b'\n')
    return hashlib.sha256(data).hexdigest()


def verify(root, scopes):
    evidence = json.loads((root / 'scripts/artwork-evidence.json').read_text(encoding='utf-8'))
    expected = {}
    for group in evidence['groups']:
        if group['scope'] not in scopes:
            continue
        if group['license'] not in LICENSES or not group['source'].strip():
            raise ValueError(f'Ungeklärte Herkunft oder Lizenz: {group["source"]}')
        for name, checksum in group['sha256'].items():
            if name in expected:
                raise ValueError(f'Doppelter Eintrag: {name}')
            expected[name] = checksum
    actual = {'LICENSE'}
    if 'classic' in scopes:
        actual.add('classic/icons.js')
    if 'pages' in scopes:
        actual.add('pages/LICENSE.txt')
        allowed = {'LICENSE.txt', 'assets', 'site.css', 'index.html'}
        unexpected = {p.name for p in (root / 'pages').iterdir() if p.name not in allowed or p.is_symlink()}
        if unexpected:
            raise ValueError(f'Ungeprüfte Inhalte auf der Projektseite: {sorted(unexpected)}')
    for folder, scope in FOLDERS.items():
        if scope not in scopes:
            continue
        base = root / folder
        if not base.is_dir() or base.resolve() != base:
            raise ValueError(f'Verzeichnis fehlt oder ist verlinkt: {folder}')
        for path in base.rglob('*'):
            if path.is_symlink() or not (path.is_dir() or path.is_file()):
                raise ValueError(f'Unzulässige Datei: {path}')
            if path.is_file():
                actual.add(path.relative_to(root).as_posix())
    if difference := actual.symmetric_difference(expected):
        raise ValueError('Fehlende oder unbelegte Dateien: ' + ', '.join(sorted(difference)))
    for name, checksum in expected.items():
        path = root / name
        if path.is_symlink() or digest(path) != checksum:
            raise ValueError(f'Prüfsumme geändert: {name}. Herkunft und Weitergaberecht prüfen.')
    if not (root / 'LICENSE').read_text(encoding='utf-8').startswith('MIT License\n'):
        raise ValueError('Projektlizenz muss MIT sein.')
    return len(actual)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    for mode in ('classic', 'native', 'pages'):
        modes.add_argument('--' + mode, dest='scope', action='store_const', const=mode)
    scope = parser.parse_args().scope
    try:
        count = verify(ROOT, {'shared', scope} if scope else set(FOLDERS.values()))
    except (ValueError, KeyError, OSError) as exc:
        parser.error(str(exc))
    print(f'MIT, Grafiken und Schriften geprüft ({count} Dateien).')

"""Offline Classic license gate. --propose verifies cached Cargo archives and prints a review candidate."""

import argparse
import base64
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path

if sys.version_info < (3, 11):
    sys.exit('Python 3.11+ für die Lizenzprüfung erforderlich.')

import tomllib

ROOT = Path(__file__).resolve().parents[1]
APPROVALS = ROOT / 'classic' / 'licenses.json'
REGISTRY = 'registry+https://github.com/rust-lang/crates.io-index'
PREFERENCE = ('MIT', 'BSD-2-Clause', 'BSD-3-Clause', 'BSD-1-Clause', 'Apache-2.0')
# Existing exceptions are limited to the exact package versions and lock hashes reviewed below.
EXCEPTIONS = (
    'Apache-2.0 WITH LLVM-exception',
    'BSL-1.0',
    'CDLA-Permissive-2.0',
    'ISC',
    'MPL-2.0',
    'Unicode-3.0',
    'Zlib',
)
BOTH = {
    'Apache-2.0 AND ISC',
    'Apache-2.0 AND MIT',
    'BSD-3-Clause AND MIT',
    'MIT AND BSD-3-Clause',
}
LOCAL = {'src-tauri': {'it-organizer-pro', 'glib'}, 'web': {'it-organizer-web'}}


def choose(expression):
    """Handle only reviewed forms. Unknown expressions and unknown OR branches fail closed."""
    if expression in BOTH:
        return expression
    if expression == '(MIT OR Apache-2.0) AND Unicode-3.0':
        return 'MIT AND Unicode-3.0'
    if expression in ('MIT/Apache-2.0', 'Apache-2.0/MIT', 'Apache-2.0 / MIT', 'BSD-3-Clause/MIT', 'Unlicense/MIT'):
        return 'MIT'
    if not isinstance(expression, str):
        raise ValueError('Lizenzangabe fehlt.')
    alternatives = expression.split(' OR ')
    permitted = PREFERENCE + EXCEPTIONS
    # Some packages explicitly offer other licenses as alternatives. Never select those alternatives.
    alternatives_only = ('0BSD', 'GPL-2.0-only', 'LGPL-2.1-or-later', 'CC0-1.0', 'MIT-0', 'Unlicense')
    if all(item in permitted + alternatives_only for item in alternatives):
        for preferred in permitted:
            if preferred in alternatives:
                return preferred
    raise ValueError(f'Nicht freigegebene Lizenz oder unbekannter Ausdruck: {expression!r}')


def digest(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f'Reguläre Datei erforderlich: {path.name}')
    return hashlib.sha256(path.read_bytes().replace(b'\r\n', b'\n')).hexdigest()


def glib_digest():
    folder = ROOT / 'classic/src-tauri/vendor/glib'
    entries = []
    for path in folder.rglob('*'):
        if path.is_symlink() or not path.is_dir():
            entries.append(f'{path.relative_to(folder).as_posix()} {digest(path)}')
    return hashlib.sha256('\n'.join(sorted(entries)).encode()).hexdigest()


def crate_license(package):
    stem = package['name'] + '-' + package['version']
    cache = Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo')) / 'registry/cache'
    for path in cache.glob(f'index.crates.io-*/{stem}.crate'):
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != package['checksum']:
            raise ValueError(f'{stem}: Archiv-Prüfsumme stimmt nicht mit Cargo.lock überein.')
        with tarfile.open(fileobj=io.BytesIO(data), mode='r:gz') as archive:
            member = archive.getmember(stem + '/Cargo.toml')
            if not member.isfile() or member.size > 2_000_000:
                raise ValueError(f'{stem}: Cargo.toml ungültig.')
            manifest = tomllib.loads(archive.extractfile(member).read().decode())['package']
        if manifest['name'] != package['name'] or manifest['version'] != package['version']:
            raise ValueError(f'{stem}: Unpassendes Paketarchiv.')
        return manifest.get('license')
    raise ValueError(f'{stem}: Cargo-Archiv fehlt. Zuerst cargo fetch --locked für beide Classic-Projekte ausführen.')


def verify_tarball(name, package):
    class RegistryOnly(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, *args):
            raise ValueError(f'{name}: npm-Weiterleitung ist nicht erlaubt.')

    with urllib.request.build_opener(RegistryOnly).open(package['resolved'], timeout=30) as response:
        data = response.read(64 * 1024 * 1024 + 1)
    if 'sha512-' + base64.b64encode(hashlib.sha512(data).digest()).decode() != package['integrity']:
        raise ValueError(f'{name}: npm-Prüfsumme falsch oder Archiv über 64 MiB.')
    with tarfile.open(fileobj=io.BytesIO(data), mode='r:gz') as archive:
        member = archive.getmember('package/package.json')
        if not member.isfile() or member.size > 2_000_000:
            raise ValueError(f'{name}: ungültiges npm-Manifest.')
        compare_npm(name, package, json.load(archive.extractfile(member)))


def compare_npm(name, expected, actual):
    if actual['name'] != name or any(actual.get(field) != expected[field] for field in ('version', 'license')):
        raise ValueError(f'{name}: npm-Manifest weicht von der Freigabe ab.')


def inventory(reviewed, verify_npm):
    files = ['package-lock.json', 'package.json']
    for project in LOCAL:
        files += [f'classic/{project}/Cargo.toml', f'classic/{project}/Cargo.lock']
    hashes = {name: digest(ROOT / name) for name in files}
    hashes['classic/src-tauri/vendor/glib'] = glib_digest()
    if reviewed is not None:
        for name, value in hashes.items():
            if reviewed['sha256'].get(name) != value:
                raise ValueError(f'{name} geändert. Paketversionen, Integrität und Lizenzen neu prüfen.')

    def entry(key, expression):
        try:
            return [expression, choose(expression)]
        except ValueError as error:
            raise ValueError(f'{key}: {error}') from error

    package = json.loads((ROOT / 'package.json').read_text(encoding='utf8'))
    lock = json.loads((ROOT / 'package-lock.json').read_text(encoding='utf8'))['packages']
    if package.get('license') != 'MIT' or lock[''].get('license') != 'MIT':
        raise ValueError('Abweichende npm-Projektlizenz.')
    for field in ('dependencies', 'devDependencies', 'optionalDependencies', 'peerDependencies'):
        if package.get(field, {}) != lock[''].get(field, {}):
            raise ValueError('package.json und package-lock.json stimmen nicht überein.')
    npm = {}
    for location, item in lock.items():
        if not location:
            continue
        if not item.get('resolved', '').startswith('https://registry.npmjs.org/') or not re.fullmatch(
            r'sha512-[A-Za-z0-9+/]{86}==', item.get('integrity', '')
        ):
            raise ValueError(f'{location}: npm-Herkunft oder Integrität fehlt.')
        key = location + '@' + item['version']
        npm[key] = entry(key, item.get('license'))
        if not re.fullmatch(r'(?:node_modules/(?:@[\w.-]+/)?[\w.-]+/?)+', location) or '..' in location.split('/'):
            raise ValueError('Ungültiger npm-Pfad.')
        name = location.split('node_modules/')[-1]
        installed = ROOT / location / 'package.json'
        if installed.exists() and reviewed is not None:
            compare_npm(name, item, json.loads(installed.read_text(encoding='utf8')))
        if verify_npm:
            verify_tarball(name, item)

    cargo = {}
    checksums = {}
    for project, expected_local in LOCAL.items():
        folder = ROOT / 'classic' / project
        manifest = tomllib.loads((folder / 'Cargo.toml').read_text(encoding='utf8'))['package']
        if manifest.get('license') != 'MIT':
            raise ValueError(f'{project}: abweichende Projektlizenz.')
        local = set()
        for item in tomllib.loads((folder / 'Cargo.lock').read_text(encoding='utf8'))['package']:
            key = item['name'] + '@' + item['version']
            if 'source' not in item:
                if item['name'] in local:
                    raise ValueError(f'{key}: zusätzliches lokales Paket.')
                local.add(item['name'])
                if item['name'] == 'glib':
                    vendor = tomllib.loads((folder / 'vendor/glib/Cargo.toml').read_text(encoding='utf8'))['package']
                    if vendor['version'] != item['version'] or vendor.get('license') != 'MIT':
                        raise ValueError('GLib-Version oder Lizenz unerwartet.')
                    cargo[key] = entry(key, vendor['license'])
                continue
            if item['source'] != REGISTRY or not re.fullmatch('[a-f0-9]{64}', item.get('checksum', '')):
                raise ValueError(f'{key}: Paketquelle oder Prüfsumme nicht freigegeben.')
            if key in checksums:
                if checksums[key] != item['checksum']:
                    raise ValueError(f'{key}: widersprüchliche Prüfsummen.')
                continue
            checksums[key] = item['checksum']
            if reviewed is None:
                expression = crate_license(item)
            else:
                if key not in reviewed['cargo']:
                    raise ValueError(f'{key}: nicht geprüft.')
                expression = reviewed['cargo'][key][0]
            cargo[key] = entry(key, expression)
        if local != expected_local:
            raise ValueError(f'{project}: unerwartete lokale Abhängigkeiten.')
    return {'sha256': hashes, 'npm': npm, 'cargo': cargo}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        '--propose', action='store_true', help='Cargo-Cache und npm-Registry prüfen, JSON-Vorschlag ausgeben'
    )
    mode.add_argument('--verify-archives', action='store_true', help='Alle .crate-Archive erneut prüfen')
    parser.add_argument('--verify-npm', action='store_true', help='npm-Archive von registry.npmjs.org prüfen')
    args = parser.parse_args()
    saved = None if args.propose else json.loads(APPROVALS.read_text(encoding='utf8'))
    current = inventory(None if args.verify_archives else saved, args.verify_npm or args.propose)
    if args.propose:
        print(json.dumps(current, indent=2, sort_keys=True))
    elif current != saved:
        raise ValueError('Geänderte Pakete, Lizenzen oder Lizenzauswahl. Freigaben überprüfen.')
    else:
        subprocess.run([sys.executable, str(ROOT / 'scripts/check-artwork.py'), '--classic'], cwd=ROOT, check=True)
        print(f"Lizenzprüfung Classic erfolgreich · {len(current['cargo'])} Rust- und {len(current['npm'])} npm-Pakete")


if __name__ == '__main__':
    try:
        main()
    except (
        OSError,
        ValueError,
        KeyError,
        TypeError,
        IndexError,
        tarfile.TarError,
        subprocess.CalledProcessError,
    ) as error:
        sys.exit(f'Lizenzprüfung Classic fehlgeschlagen: {error}')
